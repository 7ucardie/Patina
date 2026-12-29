//! AI mode: the switch, the sheet that asks what to share when it is turned on, and the window that
//! changes it later. The choices are lines in the settings file (`ai`, `ai.share`, `ai.start_on`),
//! which `patina mcp` reads again for every message.

use crate::connect::{self, Found, Tool};
use crate::mcp::Kind;
use crate::settings::Settings;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

/// What each kind of data is called in the window, and what it shares.
pub fn label(kind: Kind) -> &'static str {
    match kind {
        Kind::Processes => "Processes",
        Kind::Disk => "Disk usage",
        Kind::Projects => "AI projects",
        Kind::Startup => "Startup items",
        Kind::Backups => "Backups",
        Kind::Network => "Network",
        Kind::NetworkAddresses => "Addresses and host names",
        Kind::Findings => "Findings",
        Kind::Remote => "Other computers and clusters",
    }
}

pub fn shares(kind: Kind) -> &'static str {
    match kind {
        Kind::Processes => {
            "Redline: names, paths, CPU, memory, open files, ports. Never command lines or environments; addresses only with the switch for those."
        }
        Kind::Disk => "RustDU: folder sizes, biggest files, git state. Remotes without passwords.",
        Kind::Projects => "Hangar: projects, agents, time spent, unpushed work.",
        Kind::Startup => {
            "Ignition: what starts by itself and who signed it. Never arguments or environment variables."
        }
        Kind::Backups => "Spare: Time Machine, and per folder whether the work exists elsewhere.",
        Kind::Network => {
            "Relay: connections and ports per process, with their traffic. No addresses."
        }
        Kind::NetworkAddresses => {
            "The remote addresses too, and host names when the AI tool asks (your DNS server answers)."
        }
        Kind::Findings => {
            "Scout: what stands out, with the names and paths of the processes and items involved."
        }
        Kind::Remote => {
            "Lookout: what your other computers and clusters show, asked through your ssh, kubectl or cloud CLI when the AI tool asks. Never pod logs."
        }
    }
}

/// The `ai.share` value for these kinds, in the window's order.
pub fn share_text(kinds: &[Kind]) -> String {
    Kind::ALL
        .into_iter()
        .filter(|k| kinds.contains(k))
        // Addresses refine the network tool and mean nothing without it.
        .filter(|k| *k != Kind::NetworkAddresses || kinds.contains(&Kind::Network))
        .map(Kind::key)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Every start begins with AI mode off, unless the user chose to start with it on.
pub fn off_at_start(ai: Option<&str>, start_on: Option<&str>) -> bool {
    ai == Some("on") && start_on != Some("true")
}

/// How Claude Code adds Patina for every project, with this copy of Patina's own path.
pub fn connect_command(exe: &Path) -> String {
    format!(
        "claude mcp add --scope user patina -- \"{}\" mcp",
        exe.display()
    )
}

pub struct Ai {
    pub open: bool,
    /// The sheet that asks what to share before AI mode goes on.
    sheet: Option<Sheet>,
    connect: Connect,
    /// Why the last change was not saved, and so not made: `patina mcp` goes by the file.
    failed: Option<String>,
}

/// What `ollama list` said, or why it could not be asked.
type LocalModels = Result<Vec<String>, String>;

/// One look: the AI tools found, and Ollama's models when it is there.
type Looked = (Vec<(Tool, Found)>, Option<LocalModels>);

/// The Connect part of the window: looking for the tools, asking, and connecting run on threads.
#[derive(Default)]
struct Connect {
    looking: Option<Receiver<Looked>>,
    found: Option<Vec<(Tool, Found)>>,
    /// Ollama's models; None when it is not installed.
    models: Option<LocalModels>,
    /// The tool, where it was found and what will happen, while the dialog asks.
    asking: Option<(Tool, PathBuf, String)>,
    running: Option<(Tool, Receiver<Result<String, String>>)>,
    said: Vec<(Tool, Result<String, String>)>,
}

struct Sheet {
    kinds: Vec<Kind>,
    start_on: bool,
}

impl Ai {
    /// Applies the start rule to the settings, so `patina mcp` serves nothing until asked again.
    pub fn new(settings: &mut Settings) -> Ai {
        let failed = if off_at_start(settings.get("ai"), settings.get("ai.start_on")) {
            settings.try_set("ai", "off").err()
        } else {
            None
        };
        Ai {
            // It should be off and is not: say so at once.
            open: failed.is_some(),
            sheet: None,
            connect: Connect::default(),
            failed,
        }
    }

    /// Whether all of these were saved; it stops at the first that was not.
    fn save(&mut self, settings: &mut Settings, changes: &[(&str, &str)]) -> bool {
        self.failed = changes
            .iter()
            .find_map(|(key, value)| settings.try_set(key, value).err());
        self.failed.is_none()
    }

    pub fn on(settings: &Settings) -> bool {
        settings.get("ai") == Some("on")
    }

    pub fn window(&mut self, ctx: &egui::Context, settings: &mut Settings) {
        if self.sheet.is_some() {
            self.sheet(ctx, settings);
        }
        self.connect.poll();
        self.connect.dialog(ctx);
        if !self.open {
            return;
        }
        let mut open = true;
        egui::Window::new("AI Mode")
            .id(egui::Id::unique("patina-ai"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .default_width(440.0)
            .show(ctx, |ui| self.contents(ui, settings));
        self.open = open;
    }

    fn contents(&mut self, ui: &mut egui::Ui, settings: &mut Settings) {
        ui.label(
            "AI mode lets an AI tool you already use (Claude Code, Claude Desktop, opencode…) ask \
             the apps about this Mac. Every answer only reads; nothing is ever changed.",
        );
        ui.weak(
            "Experimental: an AI can be wrong about what it reads, so check what it concludes.",
        );
        if let Some(why) = &self.failed {
            ui.colored_label(
                ui.visuals().error_fg_color,
                format!("Not changed, because the settings could not be saved: {why}"),
            );
        }
        ui.add_space(6.0);
        if !Ai::on(settings) {
            ui.horizontal(|ui| {
                ui.strong("Off.");
                ui.weak("Patina serves nothing and nothing leaves this Mac.");
            });
            ui.add_space(6.0);
            if ui.button("Turn On…").clicked() {
                self.sheet = Some(Sheet {
                    kinds: current(settings),
                    start_on: settings.get("ai.start_on") == Some("true"),
                });
            }
            return;
        }
        ui.horizontal(|ui| {
            ui.strong("On.");
            ui.weak("The AI tool gets only what is ticked below. A change counts at once.");
        });
        ui.add_space(4.0);
        let mut kinds = current(settings);
        if kind_boxes(ui, &mut kinds) {
            self.save(settings, &[("ai.share", &share_text(&kinds))]);
        }
        ui.add_space(4.0);
        let mut start_on = settings.get("ai.start_on") == Some("true");
        if ui
            .checkbox(&mut start_on, "Start with AI mode on next time")
            .changed()
        {
            let start_on = if start_on { "true" } else { "false" };
            self.save(settings, &[("ai.start_on", start_on)]);
        }
        ui.add_space(6.0);
        warning(ui);
        ui.separator();
        ui.strong("Connect an AI tool");
        let exe = std::env::current_exe().unwrap_or_default();
        self.connect.list(ui, &exe);
        ui.add_space(4.0);
        let command = connect_command(&exe);
        ui.label("Or, for Claude Code, in a terminal:");
        ui.horizontal(|ui| {
            ui.add(egui::Label::new(egui::RichText::new(&command).monospace()).wrap());
            if ui.small_button("Copy").clicked() {
                ui.ctx().copy_text(command.clone());
            }
        });
        ui.weak(format!(
            "Other tools take the same command in their MCP settings: \"{}\" mcp",
            exe.display()
        ));
        ui.separator();
        if ui.button("Turn Off").clicked() {
            self.save(settings, &[("ai", "off")]);
        }
    }

    fn sheet(&mut self, ctx: &egui::Context, settings: &mut Settings) {
        let Some(sheet) = &mut self.sheet else {
            return;
        };
        let mut decided: Option<bool> = None;
        egui::Modal::new(egui::Id::unique("patina-ai-sheet")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.heading("Turn on AI mode");
            ui.add_space(4.0);
            ui.label("Choose what the AI tool may see. Everything is off until you tick it.");
            ui.add_space(6.0);
            kind_boxes(ui, &mut sheet.kinds);
            ui.add_space(6.0);
            ui.checkbox(&mut sheet.start_on, "Start with AI mode on next time");
            ui.weak("Otherwise Patina starts with AI mode off, every time.");
            ui.add_space(6.0);
            warning(ui);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let any = !share_text(&sheet.kinds).is_empty();
                if ui
                    .add_enabled(any, egui::Button::new("Turn On"))
                    .on_disabled_hover_text("Tick at least one kind of data")
                    .clicked()
                {
                    decided = Some(true);
                }
                if ui.button("Cancel").clicked() {
                    decided = Some(false);
                }
            });
        });
        if decided == Some(true) {
            let share = share_text(&sheet.kinds);
            let start_on = if sheet.start_on { "true" } else { "false" };
            // On comes last: never on with a choice that was not saved.
            self.save(
                settings,
                &[
                    ("ai.share", &share),
                    ("ai.start_on", start_on),
                    ("ai", "on"),
                ],
            );
            self.open = true;
        }
        if decided.is_some() {
            self.sheet = None;
        }
    }
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
}

impl Connect {
    fn poll(&mut self) {
        if let Some(rx) = &self.looking {
            match rx.try_recv() {
                Ok((found, models)) => {
                    self.found = Some(found);
                    self.models = models;
                    self.looking = None;
                }
                Err(TryRecvError::Disconnected) => self.looking = None,
                Err(TryRecvError::Empty) => {}
            }
        }
        if let Some((tool, rx)) = &self.running {
            let tool = *tool;
            let said = match rx.try_recv() {
                Ok(r) => Some(r),
                Err(TryRecvError::Disconnected) => Some(Err("it stopped without an answer".into())),
                Err(TryRecvError::Empty) => None,
            };
            if let Some(r) = said {
                self.said.retain(|(t, _)| *t != tool);
                self.said.push((tool, r));
                self.running = None;
            }
        }
    }

    fn look(&mut self, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let path = std::env::var("PATH").ok();
            let found = connect::look(&home(), path.as_deref());
            let models = connect::local_models(&home(), path.as_deref());
            let _ = tx.send((found, models));
            ctx.request_repaint();
        });
        self.looking = Some(rx);
    }

    fn list(&mut self, ui: &mut egui::Ui, exe: &Path) {
        if self.found.is_none() && self.looking.is_none() {
            self.look(ui.ctx());
        }
        let Some(found) = self.found.clone() else {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.weak("Looking for AI tools…");
            });
            return;
        };
        ui.weak("Patina adds itself as a server named \"patina\", after you confirm.");
        egui::Grid::new("patina-ai-tools")
            .num_columns(3)
            .spacing([12.0, 4.0])
            .show(ui, |ui| {
                for (tool, at) in &found {
                    ui.label(tool.name());
                    match at {
                        Found::Missing => {
                            ui.weak("not found");
                            ui.label("");
                        }
                        Found::At(path) => {
                            let busy = self.running.as_ref().map(|(t, _)| *t) == Some(*tool);
                            match self.said.iter().find(|(t, _)| t == tool) {
                                _ if busy => {
                                    ui.spinner();
                                }
                                Some((_, Ok(_))) => {
                                    ui.label("connected");
                                }
                                Some((_, Err(_))) => {
                                    ui.colored_label(ui.visuals().warn_fg_color, "failed");
                                }
                                None => {
                                    ui.weak("found");
                                }
                            }
                            let free = self.running.is_none() && self.asking.is_none();
                            if ui
                                .add_enabled(free, egui::Button::new("Connect…"))
                                .clicked()
                            {
                                let plan = connect::plan(*tool, path, exe, &home());
                                self.asking = Some((*tool, path.clone(), plan));
                            }
                        }
                    }
                    ui.end_row();
                }
            });
        for (tool, said) in &self.said {
            let (text, color) = match said {
                Ok(t) => (t, ui.visuals().weak_text_color()),
                Err(t) => (t, ui.visuals().warn_fg_color),
            };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!("{}: {text}", tool.name()))
                        .small()
                        .color(color),
                )
                .wrap(),
            );
        }
        if ui.small_button("Look Again").clicked() {
            self.found = None;
            self.models = None;
            self.said.clear();
        }
        ui.add_space(6.0);
        ui.strong("Fully local");
        match &self.models {
            None => {
                ui.weak("With a local model nothing you share leaves this Mac. Ollama (ollama.com) runs models here; opencode can use them.");
            }
            Some(Ok(models)) if models.is_empty() => {
                ui.weak("Ollama is installed but has no model yet: ollama pull qwen3 (or another that supports tools).");
            }
            Some(Ok(models)) => {
                ui.label(format!("Ollama has: {}", models.join(", ")));
                ui.weak("Connect opencode above and choose one of these models in it: then the AI tool and the model both run on this Mac, and nothing you share leaves it.");
            }
            Some(Err(e)) => {
                ui.weak(format!(
                    "Ollama is installed, but did not answer ({}). Start the Ollama app.",
                    e.lines().next().unwrap_or("")
                ));
            }
        }
    }

    fn dialog(&mut self, ctx: &egui::Context) {
        let Some((tool, at, plan)) = &self.asking else {
            return;
        };
        let mut decided: Option<bool> = None;
        egui::Modal::new(egui::Id::unique("patina-ai-connect")).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.heading(format!("Connect {}?", tool.name()));
            ui.add_space(4.0);
            ui.add(egui::Label::new(egui::RichText::new(plan.as_str()).monospace()).wrap());
            ui.add_space(6.0);
            ui.label(
                "The tool can then ask Patina whenever AI mode is on, and gets only what is ticked.",
            );
            warning(ui);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Connect").clicked() {
                    decided = Some(true);
                }
                if ui.button("Cancel").clicked() {
                    decided = Some(false);
                }
            });
        });
        if decided == Some(true) {
            let (tool, at) = (*tool, at.clone());
            let exe = std::env::current_exe().unwrap_or_default();
            let (tx, rx) = mpsc::channel();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let path = std::env::var("PATH").ok();
                let _ = tx.send(connect::connect(tool, &at, &exe, &home(), path.as_deref()));
                ctx.request_repaint();
            });
            self.running = Some((tool, rx));
        }
        if decided.is_some() {
            self.asking = None;
        }
    }
}

fn current(settings: &Settings) -> Vec<Kind> {
    settings
        .get("ai.share")
        .map(|v| {
            v.split(',')
                .filter_map(|k| Kind::from_key(k.trim()))
                .collect()
        })
        .unwrap_or_default()
}

/// One switch per kind, with what it shares; addresses only under Network. True when one changed.
fn kind_boxes(ui: &mut egui::Ui, kinds: &mut Vec<Kind>) -> bool {
    let mut changed = false;
    for kind in Kind::ALL {
        let addresses = kind == Kind::NetworkAddresses;
        let network = kinds.contains(&Kind::Network);
        let mut on = kinds.contains(&kind);
        ui.horizontal(|ui| {
            if addresses {
                ui.add_space(22.0);
            }
            let enabled = !addresses || network;
            if ui
                .add_enabled(enabled, egui::Checkbox::new(&mut on, label(kind)))
                .changed()
            {
                changed = true;
                kinds.retain(|k| *k != kind);
                if on {
                    kinds.push(kind);
                }
                if kind == Kind::Network && !on {
                    kinds.retain(|k| *k != Kind::NetworkAddresses);
                }
            }
        });
        ui.horizontal(|ui| {
            ui.add_space(if addresses { 44.0 } else { 22.0 });
            ui.add(egui::Label::new(egui::RichText::new(shares(kind)).weak().small()).wrap());
        });
    }
    changed
}

fn warning(ui: &mut egui::Ui) {
    ui.label(
        egui::RichText::new(
            "What you share goes to the AI tool you connect, which often sends it to a cloud model.",
        )
        .color(ui.visuals().warn_fg_color),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_text_keeps_the_windows_order_and_drops_lone_addresses() {
        assert_eq!(
            share_text(&[Kind::Network, Kind::Processes, Kind::NetworkAddresses]),
            "processes, network, network.addresses"
        );
        assert_eq!(share_text(&[Kind::NetworkAddresses]), "");
        assert_eq!(share_text(&[]), "");
        // What the window writes is what `patina mcp` reads.
        let mut v = std::collections::BTreeMap::new();
        v.insert("ai".to_string(), "on".to_string());
        v.insert(
            "ai.share".to_string(),
            share_text(&[Kind::Disk, Kind::Backups]),
        );
        let s = crate::mcp::Share::from_settings(&v);
        assert!(s.allows(Kind::Disk) && s.allows(Kind::Backups) && !s.allows(Kind::Processes));
    }

    #[test]
    fn every_start_is_off_unless_chosen() {
        assert!(off_at_start(Some("on"), None));
        assert!(off_at_start(Some("on"), Some("false")));
        assert!(!off_at_start(Some("on"), Some("true")));
        assert!(!off_at_start(Some("off"), None));
        assert!(!off_at_start(None, None));
    }

    #[test]
    fn every_kind_is_named_and_explained() {
        for k in Kind::ALL {
            assert!(!label(k).is_empty() && shares(k).ends_with('.'), "{k:?}");
        }
        assert!(shares(Kind::Processes).contains("Never command lines"));
        assert_eq!(
            connect_command(Path::new("/Applications/Patina.app/Contents/MacOS/patina")),
            "claude mcp add --scope user patina -- \"/Applications/Patina.app/Contents/MacOS/patina\" mcp"
        );
    }
}
