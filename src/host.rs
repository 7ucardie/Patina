//! A module: an app running as a process of its own that draws inside a section of the Patina
//! window (src/module.rs is the protocol). All pipe I/O is on threads of its own; the window
//! shows the last frame that arrived and never waits for the next one.

use crate::module::{self, FromModule, ToModule};
use eframe::egui;
use std::collections::{HashMap, VecDeque};
use std::io::BufRead;
use std::path::PathBuf;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// A module that takes longer than this to answer is shown as not responding.
const PATIENCE: Duration = Duration::from_secs(5);
/// What a module that was asked to quit gets before it is stopped.
const GRACE: Duration = Duration::from_secs(2);
const STDERR_LINES: usize = 12;

/// What the pipe threads hand to the window.
enum Incoming {
    Hello { name: String, version: String },
    Incompatible(u32),
    Output(Box<module::Output>, usize, Instant),
    Repaint(Duration),
    Dialog(module::Dialog),
    Closed(Option<ExitStatus>),
}

enum State {
    Starting(Instant),
    Running,
    Failed(String),
}

/// The process and the ends of its pipes.
struct Process {
    to: Sender<ToModule>,
    from: Receiver<Incoming>,
    child: Arc<Mutex<Option<Child>>>,
    stderr: Arc<Mutex<VecDeque<String>>>,
}

impl Process {
    /// `after`: a process being stopped that must be gone first, so that an update never runs
    /// next to the release it replaces.
    fn start(
        binary: PathBuf,
        label: String,
        ctx: egui::Context,
        after: Option<Arc<Mutex<Option<Child>>>>,
    ) -> Process {
        let (to, to_rx) = channel::<ToModule>();
        let (from_tx, from) = channel::<Incoming>();
        let child: Arc<Mutex<Option<Child>>> = Arc::new(Mutex::new(None));
        let stderr: Arc<Mutex<VecDeque<String>>> = Arc::default();
        let (held, lines) = (child.clone(), stderr.clone());
        let _ = to.send(ToModule::Hello {
            protocol: module::PROTOCOL,
            patina: env!("CARGO_PKG_VERSION").to_string(),
        });
        // Starting a program can take a while (macOS checks it first): not on the window's thread.
        std::thread::spawn(move || {
            if let Some(old) = after {
                let until = Instant::now() + GRACE + Duration::from_secs(1);
                while Instant::now() < until {
                    let gone = match old.lock().unwrap().as_mut() {
                        Some(proc) => !matches!(proc.try_wait(), Ok(None)),
                        None => true,
                    };
                    if gone {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(50));
                }
            }
            let spawned = Command::new(&binary)
                .arg(module::ARG)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn();
            let mut proc = match spawned {
                Ok(proc) => proc,
                Err(e) => {
                    lines
                        .lock()
                        .unwrap()
                        .push_back(format!("{}: {e}", binary.display()));
                    let _ = from_tx.send(Incoming::Closed(None));
                    ctx.request_repaint();
                    return;
                }
            };
            let (Some(mut stdin), Some(mut stdout), Some(err)) =
                (proc.stdin.take(), proc.stdout.take(), proc.stderr.take())
            else {
                return;
            };
            *held.lock().unwrap() = Some(proc);

            std::thread::spawn(move || {
                for message in to_rx {
                    let bytes = match &message {
                        ToModule::Hello { .. } => module::encode_hello(&message),
                        _ => module::encode(&message),
                    };
                    if module::write_frame(&mut stdin, &bytes).is_err() {
                        break;
                    }
                }
            });
            let name = label.clone();
            std::thread::spawn(move || {
                let label = name;
                for line in std::io::BufReader::new(err).lines().map_while(Result::ok) {
                    eprintln!("[{label}] {line}");
                    let mut lines = lines.lock().unwrap();
                    lines.push_back(line);
                    while lines.len() > STDERR_LINES {
                        lines.pop_front();
                    }
                }
            });

            let mut first = true;
            // Wrong protocol, not a module at all, or talking nonsense: we started it, so we
            // stop it rather than wait for it to end.
            let mut stop_it = true;
            while let Ok(Some(bytes)) = module::read_frame(&mut stdout) {
                stop_it = false;
                let message = if std::mem::take(&mut first) {
                    match module::hello_protocol(&bytes) {
                        Some(module::PROTOCOL) => module::decode::<FromModule>(&bytes),
                        Some(other) => {
                            let _ = from_tx.send(Incoming::Incompatible(other));
                            ctx.request_repaint();
                            stop_it = true;
                            break;
                        }
                        None => Err("the first message was not a hello".to_string()),
                    }
                } else {
                    module::decode::<FromModule>(&bytes)
                };
                let incoming = match message {
                    Ok(FromModule::Hello { name, version, .. }) => {
                        Incoming::Hello { name, version }
                    }
                    Ok(FromModule::Output(output)) => {
                        Incoming::Output(output, bytes.len(), Instant::now())
                    }
                    Ok(FromModule::Dialog(dialog)) => Incoming::Dialog(dialog),
                    Ok(FromModule::Repaint { after_ms }) => {
                        let after = Duration::from_millis(after_ms);
                        let _ = from_tx.send(Incoming::Repaint(after));
                        ctx.request_repaint_after(after);
                        continue;
                    }
                    Err(why) => {
                        eprintln!("[{label}] {why}");
                        stop_it = true;
                        break;
                    }
                };
                if from_tx.send(incoming).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
            // The module closed its end, or said something unreadable: it is done either way.
            let status = loop {
                let mut guard = held.lock().unwrap();
                let Some(proc) = guard.as_mut() else {
                    break None;
                };
                match proc.try_wait() {
                    Ok(Some(status)) => break Some(status),
                    Ok(None) if !stop_it => {
                        drop(guard);
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    // Wrong protocol or not a module at all: we started it, so we stop it.
                    _ => {
                        let _ = proc.kill();
                        break proc.wait().ok();
                    }
                }
            };
            // Its last words on stderr come in on their own thread.
            std::thread::sleep(Duration::from_millis(150));
            let _ = from_tx.send(Incoming::Closed(status));
            ctx.request_repaint();
        });
        Process {
            to,
            from,
            child,
            stderr,
        }
    }

    /// Asks the module to quit and stops it if it has not after a moment. Does not wait.
    fn stop(self) -> Arc<Mutex<Option<Child>>> {
        let _ = self.to.send(ToModule::Quit);
        let child = self.child.clone();
        let held = self.child;
        std::thread::spawn(move || {
            let until = Instant::now() + GRACE;
            loop {
                let mut guard = child.lock().unwrap();
                let Some(proc) = guard.as_mut() else { return };
                if matches!(proc.try_wait(), Ok(Some(_))) {
                    return;
                }
                if Instant::now() >= until {
                    let _ = proc.kill();
                    let _ = proc.wait();
                    return;
                }
                drop(guard);
                std::thread::sleep(Duration::from_millis(50));
            }
        });
        held
    }

    fn pid(&self) -> Option<u32> {
        self.child.lock().unwrap().as_ref().map(Child::id)
    }
}

/// Moves pointer positions into the module's area, whose top left is its 0,0.
pub fn translate_event(event: &egui::Event, by: egui::Vec2) -> egui::Event {
    let mut event = event.clone();
    match &mut event {
        egui::Event::PointerMoved(pos)
        | egui::Event::PointerButton { pos, .. }
        | egui::Event::Touch { pos, .. }
        | egui::Event::MiddleClickPaste { pos, .. } => *pos += by,
        _ => {}
    }
    event
}

/// Which of the window's events a module gets: pointer events over its area or while a
/// press that started there lasts, keys only when no widget of Patina has the focus.
pub fn for_module(event: &egui::Event, inside: bool, captured: bool, keys: bool) -> bool {
    use egui::Event as E;
    match event {
        E::PointerMoved(_)
        | E::PointerButton { .. }
        | E::Touch { .. }
        | E::MiddleClickPaste { .. } => inside || captured,
        E::MouseWheel { .. } | E::Zoom(_) | E::Rotate(_) | E::MouseMoved(_) => inside,
        E::Key { .. }
        | E::Text(_)
        | E::Copy
        | E::Cut
        | E::Paste(_)
        | E::Ime(_)
        | E::ModifiersChanged(_) => keys,
        E::WindowFocused(_) => true,
        _ => false,
    }
}

#[derive(Default)]
struct Stats {
    frames: u64,
    bytes: usize,
    round_trip: Duration,
}

pub struct Host {
    /// The app's name: from the catalog or the bundle until the module says its own.
    pub name: String,
    pub version: Option<String>,
    binary: PathBuf,
    ctx: egui::Context,
    process: Option<Process>,
    state: State,
    /// The last frame drawn, in window points, with Patina's own texture ids.
    meshes: Vec<(egui::Rect, Arc<egui::epaint::Mesh>)>,
    /// Where the module's 0,0 was when `meshes` were placed.
    placed_at: egui::Vec2,
    textures: HashMap<egui::TextureId, egui::TextureHandle>,
    menus: Vec<redline::Menu>,
    links: Vec<module::Link>,
    /// File panels asked for and not shown yet; the module asks for one at a time.
    dialogs: VecDeque<module::Dialog>,
    cursor: egui::CursorIcon,
    ime: Option<egui::output::IMEOutput>,
    /// Sent and not answered yet: only one frame is ever on its way.
    in_flight: Option<Instant>,
    /// When the module wants its next frame.
    due: Option<Instant>,
    /// Input that arrived while a frame was on its way.
    events: Vec<egui::Event>,
    size: egui::Vec2,
    sent: Option<(egui::Vec2, f32, bool)>,
    visuals: Option<egui::Visuals>,
    inside: bool,
    captured: bool,
    /// On screen in the last frame: coming back on screen always asks for a fresh frame,
    /// since frames off screen are not drawn.
    on_screen: bool,
    stats: Stats,
    log_stats: bool,
}

impl Host {
    pub fn start(ctx: &egui::Context, name: &str, binary: PathBuf) -> Host {
        let mut host = Host {
            name: name.to_string(),
            version: None,
            binary,
            ctx: ctx.clone(),
            process: None,
            state: State::Starting(Instant::now()),
            meshes: Vec::new(),
            placed_at: egui::Vec2::ZERO,
            textures: HashMap::new(),
            menus: Vec::new(),
            links: Vec::new(),
            dialogs: VecDeque::new(),
            cursor: egui::CursorIcon::Default,
            ime: None,
            in_flight: None,
            due: None,
            events: Vec::new(),
            size: egui::vec2(1200.0, 800.0),
            sent: None,
            visuals: None,
            inside: false,
            captured: false,
            on_screen: false,
            stats: Stats::default(),
            log_stats: std::env::var_os("PATINA_MODULE_STATS").is_some(),
        };
        host.restart();
        host
    }

    /// Stops the process if there is one and starts a fresh one, from the same binary,
    /// which may have been replaced by an update in between.
    pub fn restart(&mut self) {
        let old = self.process.take().map(Process::stop);
        self.meshes.clear();
        self.textures.clear();
        self.menus.clear();
        self.dialogs.clear();
        self.in_flight = None;
        self.due = Some(Instant::now());
        self.sent = None;
        self.visuals = None;
        self.state = State::Starting(Instant::now());
        self.process = Some(Process::start(
            self.binary.clone(),
            self.name.clone(),
            self.ctx.clone(),
            old,
        ));
        self.ctx.request_repaint_after(PATIENCE);
    }

    /// Runs another program from now on (an update can rename the app), stopping this one.
    pub fn replace(&mut self, binary: PathBuf) {
        self.binary = binary;
        self.restart();
    }

    #[allow(dead_code)]
    pub fn pid(&self) -> Option<u32> {
        self.process.as_ref().and_then(Process::pid)
    }

    /// Asks the module to show something. Before its hello this waits in the pipe behind Patina's
    /// own hello, so a module started for it gets it once it runs.
    pub fn request(&mut self, request: module::Request) {
        if let Some(process) = &self.process {
            let _ = process.to.send(ToModule::Open(request));
        }
    }

    /// A file panel the module asked for, for the window to show while the module is on
    /// screen and answer with `answer_dialog`.
    pub fn take_dialog(&mut self) -> Option<module::Dialog> {
        self.dialogs.pop_front()
    }

    pub fn answer_dialog(&mut self, id: String, path: Option<PathBuf>) {
        if let Some(process) = &self.process {
            let _ = process.to.send(ToModule::DialogResult { id, path });
            self.due = Some(Instant::now());
        }
    }

    fn fail(&mut self, why: String) {
        if let Some(process) = self.process.take() {
            let _ = process.stop();
        }
        self.in_flight = None;
        self.menus.clear();
        self.state = State::Failed(why);
    }

    /// Takes in what the threads received.
    fn poll(&mut self) {
        let mut closed = None;
        let incoming: Vec<Incoming> = self
            .process
            .as_ref()
            .map(|p| p.from.try_iter().collect())
            .unwrap_or_default();
        {
            for message in incoming {
                match message {
                    Incoming::Hello { name, version } => {
                        self.name = name;
                        self.version = Some(version);
                        self.state = State::Running;
                    }
                    Incoming::Incompatible(theirs) => {
                        let why = if theirs > module::PROTOCOL {
                            format!("{} needs a newer Patina", self.name)
                        } else {
                            format!("{} needs an update", self.name)
                        };
                        closed = Some(why);
                    }
                    Incoming::Output(output, bytes, at) => self.take(*output, bytes, at),
                    Incoming::Dialog(dialog) => self.dialogs.push_back(dialog),
                    Incoming::Repaint(after) => {
                        let at = Instant::now() + after;
                        self.due = Some(self.due.map_or(at, |due| due.min(at)));
                    }
                    Incoming::Closed(status) => {
                        if closed.is_none() {
                            closed = Some(self.exit_text(status));
                        }
                    }
                }
            }
        }
        if let Some(why) = closed {
            self.fail(why);
        }
        if let State::Starting(since) = self.state
            && since.elapsed() > PATIENCE
        {
            self.fail(format!(
                "{} did not answer as a Patina module within {} seconds",
                self.name,
                PATIENCE.as_secs()
            ));
        }
    }

    fn exit_text(&self, status: Option<ExitStatus>) -> String {
        use std::os::unix::process::ExitStatusExt;
        let how = match status {
            Some(s) if s.code() == Some(0) => "quit".to_string(),
            Some(s) => match (s.code(), s.signal()) {
                (Some(code), _) => format!("stopped with exit code {code}"),
                (_, Some(signal)) => format!("was stopped by signal {signal}"),
                _ => "stopped".to_string(),
            },
            None => "could not be started".to_string(),
        };
        let tail = self
            .process
            .as_ref()
            .map(|p| p.stderr.lock().unwrap().iter().cloned().collect::<Vec<_>>())
            .unwrap_or_default();
        let mut text = format!("{} {how}.", self.name);
        if !tail.is_empty() {
            text.push_str("\n\n");
            text.push_str(&tail.join("\n"));
        }
        text
    }

    fn take(&mut self, mut output: module::Output, bytes: usize, at: Instant) {
        if let Some(sent) = self.in_flight.take() {
            self.stats.frames += 1;
            self.stats.bytes = bytes;
            self.stats.round_trip = at.saturating_duration_since(sent);
        }
        // New textures before the meshes that use them; freed ones after.
        for (id, deltas) in std::mem::take(&mut output.textures.set) {
            for delta in deltas {
                match (delta.pos, self.textures.get_mut(&id)) {
                    (Some(pos), Some(handle)) => {
                        handle.set_partial(pos, delta.image, delta.options)
                    }
                    (None, Some(handle)) => handle.set(delta.image, delta.options),
                    (None, None) => {
                        let handle = self.ctx.load_texture(
                            format!("module:{}:{id:?}", self.name),
                            delta.image,
                            delta.options,
                        );
                        self.textures.insert(id, handle);
                    }
                    // A patch to a texture never set: nothing to patch.
                    (Some(_), None) => {}
                }
            }
        }
        if output.drawn {
            let at = self.placed_at;
            self.meshes = std::mem::take(&mut output.meshes)
                .into_iter()
                .filter_map(|(clip, mut mesh)| {
                    mesh.texture_id = self.textures.get(&mesh.texture_id)?.id();
                    mesh.translate(at);
                    Some((clip.translate(at), Arc::new(mesh)))
                })
                .collect();
            if self.log_stats {
                let vertices: usize = self.meshes.iter().map(|(_, m)| m.vertices.len()).sum();
                eprintln!(
                    "module {}: frame {} of {} bytes, {} meshes, {} vertices, round trip {:.1} ms",
                    self.name,
                    self.stats.frames,
                    self.stats.bytes,
                    self.meshes.len(),
                    vertices,
                    self.stats.round_trip.as_secs_f64() * 1000.0
                );
            }
        }
        for id in std::mem::take(&mut output.textures.free) {
            self.textures.remove(&id);
        }
        self.cursor = output.cursor;
        self.ime = output.ime.take();
        if let Some(menus) = output.menus.take() {
            self.menus = module::menus_from_wire(menus);
        }
        self.links.append(&mut output.links);
        for command in std::mem::take(&mut output.commands) {
            match command {
                egui::OutputCommand::CopyText(text) => self.ctx.copy_text(text),
                egui::OutputCommand::OpenUrl(url) => self.ctx.open_url(url),
                _ => {}
            }
        }
        if let Some(ms) = output.repaint_after_ms {
            let at = Instant::now() + Duration::from_millis(ms);
            self.due = Some(self.due.map_or(at, |due| due.min(at)));
            self.ctx.request_repaint_after(Duration::from_millis(ms));
        }
    }

    /// Sends a frame if the module needs one and none is on its way.
    fn send(&mut self, active: bool) {
        let (Some(process), State::Running, None) = (&self.process, &self.state, self.in_flight)
        else {
            return;
        };
        let now = Instant::now();
        let ppp = self.ctx.pixels_per_point();
        let visuals = self.ctx.global_style().visuals.clone();
        let changed =
            self.sent != Some((self.size, ppp, active)) || self.visuals.as_ref() != Some(&visuals);
        let due = self.due.is_some_and(|due| due <= now);
        let wanted = if active {
            due || changed || !self.events.is_empty()
        } else {
            due
        };
        if !wanted {
            if let Some(due) = self.due {
                self.ctx.request_repaint_after(due - now);
            }
            return;
        }
        let input = self.ctx.input(|i| egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
            max_texture_side: Some(i.max_texture_side),
            time: Some(i.time),
            predicted_dt: i.predicted_dt,
            focused: i.raw.focused,
            system_theme: i.raw.system_theme,
            events: std::mem::take(&mut self.events),
            ..Default::default()
        });
        let frame = module::Frame {
            input,
            pixels_per_point: ppp,
            visuals: (self.visuals.as_ref() != Some(&visuals)).then(|| visuals.clone()),
            active,
        };
        if process.to.send(ToModule::Frame(Box::new(frame))).is_ok() {
            self.visuals = Some(visuals);
            self.sent = Some((self.size, ppp, active));
            self.in_flight = Some(now);
            self.due = None;
            self.ctx.request_repaint_after(PATIENCE);
        }
    }

    fn not_responding(&self) -> bool {
        self.in_flight.is_some_and(|at| at.elapsed() > PATIENCE)
    }

    /// What is shown instead of the module when it cannot be: the reason, and Restart.
    fn trouble(&mut self, ui: &mut egui::Ui, rect: egui::Rect, text: &str, busy: bool) {
        let mut restart = false;
        let area = egui::Rect::from_center_size(rect.center(), egui::vec2(520.0, 320.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            ui.vertical_centered(|ui| {
                if busy {
                    ui.spinner();
                }
                ui.label(egui::RichText::new(text.lines().next().unwrap_or_default()).heading());
                let rest: Vec<&str> = text.lines().skip(1).collect();
                if !rest.join("").trim().is_empty() {
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .max_height(180.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::Label::new(egui::RichText::new(rest.join("\n")).monospace())
                                    .wrap(),
                            );
                        });
                }
                ui.add_space(10.0);
                restart = ui.button("Restart").clicked();
            });
        });
        if restart {
            self.restart();
        }
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        if let Some(process) = self.process.take() {
            let _ = process.stop();
        }
    }
}

impl crate::parts::Part for Host {
    fn logic(&mut self, _ctx: &egui::Context, active: bool) {
        self.poll();
        if active && !self.on_screen {
            self.due = Some(Instant::now());
        }
        self.on_screen = active;
        if !active {
            self.send(false);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui) {
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());
        self.size = rect.size();
        let offset = rect.min.to_vec2();
        if offset != self.placed_at {
            let by = offset - self.placed_at;
            for (clip, mesh) in &mut self.meshes {
                *clip = clip.translate(by);
                Arc::make_mut(mesh).translate(by);
            }
            self.placed_at = offset;
        }

        let inside = response.contains_pointer();
        let keys = ui.ctx().memory(|m| m.focused().is_none());
        let events = ui.ctx().input(|i| i.events.clone());
        for event in &events {
            if !for_module(event, inside, self.captured, keys) {
                continue;
            }
            if let egui::Event::PointerButton { pressed, .. } = event {
                self.captured = *pressed;
            }
            self.events.push(translate_event(event, -offset));
        }
        if self.inside && !inside && !self.captured {
            self.events.push(egui::Event::PointerGone);
        }
        self.inside = inside;
        // Input to nothing that runs is dropped rather than replayed later.
        if !matches!(self.state, State::Running) {
            self.events.clear();
        }
        self.send(true);

        let painter = ui.painter_at(rect);
        for (clip, mesh) in &self.meshes {
            painter
                .with_clip_rect(clip.intersect(rect))
                .add(egui::Shape::Mesh(mesh.clone()));
        }
        if inside {
            ui.ctx().set_cursor_icon(self.cursor);
        }
        if let Some(ime) = &self.ime
            && keys
        {
            let ime = egui::output::IMEOutput {
                rect: ime.rect.translate(offset),
                cursor_rect: ime.cursor_rect.translate(offset),
                ..*ime
            };
            ui.ctx().output_mut(|o| o.ime = Some(ime));
        }

        match &self.state {
            State::Failed(why) => {
                let why = why.clone();
                ui.painter()
                    .rect_filled(rect, 0.0, ui.visuals().panel_fill.gamma_multiply(0.92));
                self.trouble(ui, rect, &why, false);
            }
            State::Starting(_) if self.meshes.is_empty() => {
                let text = format!("Starting {}…", self.name);
                ui.put(
                    egui::Rect::from_center_size(rect.center(), egui::vec2(300.0, 40.0)),
                    egui::Label::new(text),
                );
            }
            _ if self.not_responding() => {
                ui.painter()
                    .rect_filled(rect, 0.0, ui.visuals().panel_fill.gamma_multiply(0.85));
                let text = format!(
                    "{} is not responding\nIt has not answered for {} seconds.",
                    self.name,
                    PATIENCE.as_secs()
                );
                self.trouble(ui, rect, &text, true);
            }
            _ => {}
        }
    }

    fn menus(&self) -> Vec<redline::Menu> {
        self.menus.clone()
    }

    fn menu_action(&mut self, _ctx: &egui::Context, id: &str) {
        if let Some(process) = &self.process {
            let _ = process.to.send(ToModule::MenuAction(id.to_string()));
        }
    }

    fn take_jumps(&mut self) -> Vec<crate::Jump> {
        std::mem::take(&mut self.links)
            .into_iter()
            .map(crate::Jump::from)
            .collect()
    }

    fn open(&mut self, jump: crate::Jump) {
        self.request(jump.request());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_events_move_into_the_module_area() {
        let by = egui::vec2(-68.0, -10.0);
        let moved = translate_event(&egui::Event::PointerMoved(egui::pos2(100.0, 50.0)), by);
        assert_eq!(moved, egui::Event::PointerMoved(egui::pos2(32.0, 40.0)));
        let click = egui::Event::PointerButton {
            pos: egui::pos2(70.0, 12.0),
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        };
        let egui::Event::PointerButton { pos, .. } = translate_event(&click, by) else {
            panic!()
        };
        assert_eq!(pos, egui::pos2(2.0, 2.0));
        let text = egui::Event::Text("a".to_string());
        assert_eq!(translate_event(&text, by), text);
    }

    #[test]
    fn a_module_gets_only_the_events_meant_for_it() {
        let moved = egui::Event::PointerMoved(egui::Pos2::ZERO);
        assert!(for_module(&moved, true, false, false));
        assert!(!for_module(&moved, false, false, true));
        // A drag that started in the module follows the pointer out of it.
        assert!(for_module(&moved, false, true, false));
        let key = egui::Event::Text("a".to_string());
        assert!(for_module(&key, false, false, true));
        assert!(!for_module(&key, true, false, false));
        let wheel = egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, 3.0),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
            source: egui::MouseWheelSource::Unknown,
        };
        assert!(!for_module(&wheel, false, true, true));
        assert!(for_module(
            &egui::Event::WindowFocused(true),
            false,
            false,
            false
        ));
    }
}
