//! Patina: the apps of the suite in one window. Each app draws its own section; what
//! Patina adds is the way from one to the other with the folder you were looking at.

#[cfg(not(target_os = "macos"))]
compile_error!("Patina includes Redline, which reads macOS process APIs: it only builds on macOS.");

mod ai;
mod connect;
mod external;
mod host;
mod mcp;
// The protocol file is the same in every module; Patina is the host and does not serve.
#[allow(dead_code)]
mod module;
mod modules;
mod parts;
mod settings;
mod source;
mod theme;

/// The menus as data under the name the protocol file uses; every app's menu.rs is the same.
mod menu {
    pub use redline::{Menu, MenuItem};
}

use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Section {
    Redline,
    RustDu,
    Hangar,
    Ignition,
    Spare,
    Relay,
    Scout,
    Lookout,
    Seatbelt,
}

impl Section {
    const ALL: [Section; 9] = [
        Section::Redline,
        Section::RustDu,
        Section::Hangar,
        Section::Ignition,
        Section::Spare,
        Section::Relay,
        Section::Scout,
        Section::Lookout,
        Section::Seatbelt,
    ];

    fn name(self) -> &'static str {
        match self {
            Section::Redline => "Redline",
            Section::RustDu => "RustDU",
            Section::Hangar => "Hangar",
            Section::Ignition => "Ignition",
            Section::Spare => "Spare",
            Section::Relay => "Relay",
            Section::Scout => "Scout",
            Section::Lookout => "Lookout",
            Section::Seatbelt => "Seatbelt",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Section::Redline => "Processes: what is running and what it is doing",
            Section::RustDu => "Disk: where the space went",
            Section::Hangar => "Projects: every AI coding project on this machine",
            Section::Ignition => "Startup: everything that starts by itself",
            Section::Spare => "Backups: what would be lost if this disk died",
            Section::Relay => "Network: every connection and listening port, by process",
            Section::Scout => "Findings: what stands out across the apps, and Follow",
            Section::Lookout => "Remote: your other computers and clusters, many at once",
            Section::Seatbelt => "Protection: whether this Mac's own is on, and what is open",
        }
    }

    /// Its place in `ALL`: its icon, its slot and its ⌘ number.
    fn index(self) -> usize {
        Section::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    /// ⌘1, ⌘2, …: the key that opens it.
    fn key(self) -> egui::Key {
        const KEYS: [egui::Key; 9] = [
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
            egui::Key::Num6,
            egui::Key::Num7,
            egui::Key::Num8,
            egui::Key::Num9,
        ];
        KEYS[self.index().min(KEYS.len() - 1)]
    }

    fn parse(text: &str) -> Option<Section> {
        Section::ALL
            .into_iter()
            .find(|s| s.name().eq_ignore_ascii_case(text))
    }

    /// The version of the app compiled into this Patina.
    fn version(self) -> Option<&'static str> {
        static BUILT: std::sync::LazyLock<Vec<(String, String)>> =
            std::sync::LazyLock::new(|| modules::built_versions(include_str!("../Cargo.lock")));
        BUILT
            .iter()
            .find(|(app, _)| app.eq_ignore_ascii_case(self.name()))
            .map(|(_, v)| v.as_str())
    }
}

/// Which of the icons Patina carries belongs to an app of this name: a section's, or one of
/// the apps that come only as a module, whose icons follow the sections'. Any other module shows
/// its initial.
fn icon_index(name: &str) -> Option<usize> {
    const MODULE_ONLY: [&str; 1] = ["Contain"];
    Section::parse(name).map(Section::index).or_else(|| {
        MODULE_ONLY
            .iter()
            .position(|m| m.eq_ignore_ascii_case(name))
            .map(|i| Section::ALL.len() + i)
    })
}

/// A request to show something in another section, whichever app it came from.
#[derive(Debug, PartialEq)]
enum Jump {
    Disk(PathBuf),
    Processes(PathBuf),
    Project(PathBuf),
    /// One process (Redline).
    Process(i32),
    /// Whether this folder exists anywhere else (Spare).
    Backup(PathBuf),
    /// A search in a section that has nothing better to open with.
    Search(Section, String),
    /// Something for Contain to act on (`Suite::contain`).
    Contain(Contain),
}

/// What a Contain link fills Contain in with. Contain is the one app of the suite that acts, so it
/// is only ever a module installed from the catalog, never compiled in, and it asks in its own
/// dialog before it does anything.
#[derive(Clone, Debug, PartialEq)]
enum Contain {
    Process(i32),
    /// A file to quarantine.
    File(PathBuf),
    /// A remote address to block.
    Address(String),
}

impl Contain {
    /// How the line in the Apps window names it.
    fn describe(&self) -> String {
        match self {
            Contain::Process(pid) => format!("process {pid}"),
            Contain::File(path) => path.display().to_string(),
            Contain::Address(address) => address.clone(),
        }
    }
}

/// What Contain links become: with the Contain module at `module`, each its request, in order;
/// without it, the line the Apps window opens on. Nothing installs Contain but the user.
#[derive(Debug, PartialEq)]
enum ToContain {
    Send(usize, Vec<module::Request>),
    Install(String),
}

fn to_contain(module: Option<usize>, targets: &[Contain]) -> ToContain {
    match module {
        Some(i) => ToContain::Send(
            i,
            targets
                .iter()
                .map(|t| Jump::Contain(t.clone()).request())
                .collect(),
        ),
        None => {
            let names: Vec<String> = targets.iter().map(Contain::describe).collect();
            let what = match names.split_last() {
                Some((last, [])) => last.clone(),
                Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
                None => "something".to_string(),
            };
            ToContain::Install(format!(
                "Contain acts on processes, files and addresses after asking you. Install it to contain {what}."
            ))
        }
    }
}

/// Whether a module is Contain: the one from its catalog repository, or a local build that calls
/// itself Contain.
fn is_contain(repo: Option<&str>, name: &str) -> bool {
    match repo {
        Some(repo) => repo.eq_ignore_ascii_case(modules::CONTAIN_REPO),
        None => name.eq_ignore_ascii_case("Contain"),
    }
}

/// Contain links waiting for Contain to be installed, while the Apps window shows them.
struct ContainAsk {
    line: String,
    targets: Vec<Contain>,
    /// The Apps window has not scrolled to Contain yet.
    scroll: bool,
}

impl Jump {
    /// The section that answers it; None for Contain, which is a module and never a section.
    fn section(&self) -> Option<Section> {
        match self {
            Jump::Disk(_) => Some(Section::RustDu),
            Jump::Processes(_) | Jump::Process(_) => Some(Section::Redline),
            Jump::Project(_) => Some(Section::Hangar),
            Jump::Backup(_) => Some(Section::Spare),
            Jump::Search(section, _) => Some(*section),
            Jump::Contain(_) => None,
        }
    }

    /// What a folder given on the command line means for a section.
    fn with_folder(section: Section, folder: PathBuf) -> Jump {
        match section {
            Section::Redline => Jump::Processes(folder),
            Section::RustDu => Jump::Disk(folder),
            Section::Hangar => Jump::Project(folder),
            Section::Spare => Jump::Backup(folder),
            Section::Ignition
            | Section::Relay
            | Section::Scout
            | Section::Lookout
            | Section::Seatbelt => Jump::Search(section, folder.to_string_lossy().into_owned()),
        }
    }
}

/// One place in the rail: a built-in section, a module that is none of them, or an app added
/// from GitHub before there were modules, which opens in a window of its own.
#[derive(Clone, Debug, PartialEq)]
enum Entry {
    Built(Section),
    Added(String),
    /// A module by its key: `owner/name`, or `local:<path>` for one named in the settings.
    Module(String),
}

/// The rail as it was saved: `redline, rustdu, github:owner/name, module:owner/name`, and the
/// built-in sections the user hid. A section in neither is new since the rail was saved and
/// goes at the end; with no built-in section left at all, they all come back.
fn parse_rail(text: Option<&str>, hidden: Option<&str>) -> Vec<Entry> {
    let mut rail: Vec<Entry> = Vec::new();
    for word in text.unwrap_or_default().split(',').map(str::trim) {
        let entry = if let Some(repo) = word.strip_prefix("github:") {
            external::parse_repo(repo).map(|(o, n)| Entry::Added(format!("{o}/{n}")))
        } else if let Some(key) = word.strip_prefix("module:") {
            (!key.is_empty()).then(|| Entry::Module(key.to_string()))
        } else {
            Section::parse(word).map(Entry::Built)
        };
        if let Some(entry) = entry.filter(|e| !rail.contains(e)) {
            rail.push(entry);
        }
    }
    let hidden: Vec<Section> = hidden
        .unwrap_or_default()
        .split(',')
        .filter_map(|word| Section::parse(word.trim()))
        .collect();
    if text.is_some() {
        for section in Section::ALL {
            if !hidden.contains(&section) && !rail.contains(&Entry::Built(section)) {
                rail.push(Entry::Built(section));
            }
        }
    }
    if !rail.iter().any(|e| matches!(e, Entry::Built(_))) {
        rail.splice(0..0, Section::ALL.map(Entry::Built));
    }
    rail
}

/// The built-in sections that are not in the rail, to save next to it.
fn format_hidden(rail: &[Entry]) -> String {
    Section::ALL
        .into_iter()
        .filter(|s| !rail.contains(&Entry::Built(*s)))
        .map(|s| s.name().to_lowercase())
        .collect::<Vec<_>>()
        .join(", ")
}

fn format_rail(rail: &[Entry]) -> String {
    rail.iter()
        .map(|entry| match entry {
            Entry::Built(section) => section.name().to_lowercase(),
            Entry::Added(repo) => format!("github:{repo}"),
            Entry::Module(key) => format!("module:{key}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// An added app and its icon, if it has one.
struct Added {
    info: external::Installed,
    icon: Option<egui::TextureHandle>,
}

/// A module, and its process once its section has been opened.
struct Mod {
    info: modules::Installed,
    host: Option<host::Host>,
}

impl Mod {
    /// The built-in section this module stands in for: the one with its name.
    fn section(&self) -> Option<Section> {
        Section::parse(&self.info.name)
    }

    fn name(&self) -> &str {
        self.host.as_ref().map_or(&self.info.name, |h| &h.name)
    }

    fn version(&self) -> Option<String> {
        self.host
            .as_ref()
            .and_then(|h| h.version.clone())
            .or_else(|| self.info.tag.clone())
    }

    fn start(&mut self, ctx: &egui::Context) -> &mut host::Host {
        self.host.get_or_insert_with(|| {
            host::Host::start(ctx, &self.info.name, self.info.binary.clone())
        })
    }
}

/// What is on screen: a compiled-in app, or a module (which may stand in for a section).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shown {
    Built(Section),
    Module(usize),
}

/// What an install is for.
#[derive(Clone, Debug, PartialEq)]
enum Target {
    /// A module, by its repository.
    Module(String),
    Patina,
}

/// What the threads of installs and update checks hand back.
enum Step {
    Staged(Target, Result<modules::Staged, String>),
    /// The tag that was put in place, and the module it is.
    Installed(Target, Result<(String, Option<modules::Installed>), String>),
    Relaunched(Result<(), String>),
    Checked {
        /// Module key or Patina's repository, and the newer tag.
        updates: Vec<(String, String)>,
        catalog: Option<String>,
        problems: Vec<String>,
    },
    Catalog(Option<String>),
}

/// How often releases are looked up while Patina runs.
const CHECK_EVERY: std::time::Duration = std::time::Duration::from_secs(6 * 3600);

/// What a click in the rail or the Apps window asks for; applied after drawing.
enum Edit {
    Go(Section),
    ShowModule(String),
    OpenApps,
    Show(Section),
    Hide(Section),
    Move(usize, bool),
    Open(String),
    Reveal(String),
    RevealPath(PathBuf),
    Update(String),
    AskRemove(String),
    Remove(String),
    /// Download, check and unpack the latest release of a module: repository, program name.
    Install(String, String),
    /// The user agreed to run an app macOS does not accept.
    Allow,
    Disallow,
    AskRemoveModule(String),
    RemoveModule(String),
    RestartModule(String),
    CheckUpdates,
    UpdatePatina,
    RestartPatina,
    AutoCheck(bool),
}

/// What was typed after `patina`: a section to open on, a folder to open it with, or both.
fn parse_args(args: &[String]) -> (Section, Option<PathBuf>) {
    match args {
        [] => (Section::Redline, None),
        [first, rest @ ..] => match Section::parse(first) {
            Some(section) => (section, rest.first().map(PathBuf::from)),
            // A folder on its own is a question about disk space more often than not.
            None => (Section::RustDu, Some(PathBuf::from(first))),
        },
    }
}

/// One icon in the rail, as it is drawn.
struct RailItem {
    entry: Entry,
    name: String,
    icon: Option<egui::TextureHandle>,
    selected: bool,
    /// A newer release is there.
    dot: bool,
    hover: String,
    /// The module behind it, if any: its key, and its app on disk.
    module: Option<(String, PathBuf, bool)>,
}

struct Suite {
    section: Section,
    /// A module that stands in for no section, on screen instead of `section`.
    module_on: Option<String>,
    titled: Option<String>,
    // Each app starts the first time its section is opened, so one that is never looked at
    // runs no threads and reads nothing.
    parts: Vec<Option<Box<dyn parts::Part>>>,
    modules: Vec<Mod>,
    icons: Vec<egui::TextureHandle>,
    themes: theme::Themes,
    theme_open: bool,
    ai: ai::Ai,
    settings: settings::Settings,
    rail: Vec<Entry>,
    added: Vec<Added>,
    apps_open: bool,
    apps_were_open: bool,
    add_text: String,
    /// The download under way: the repository, and where its result arrives.
    adding: Option<(String, Receiver<Result<external::Installed, String>>)>,
    add_status: Option<String>,
    confirm_remove: Option<String>,
    confirm_remove_module: Option<String>,
    contain_ask: Option<ContainAsk>,
    catalog: Vec<modules::Known>,
    /// The published catalog was asked for in this run (it is fetched at most once a day).
    catalog_asked: bool,
    /// Newer releases: module key or Patina's repository, and the tag.
    updates: Vec<(String, String)>,
    checking: bool,
    next_check: Option<std::time::Instant>,
    jobs: (Sender<Step>, Receiver<Step>),
    /// The install under way; one at a time.
    busy: Option<Target>,
    job_status: Option<String>,
    /// A download macOS does not accept, waiting for the user's word.
    confirm: Option<(Target, modules::Staged)>,
    /// The bundle Patina runs from, if it runs from one: only then can it update itself.
    bundle: Option<PathBuf>,
    /// Patina's update is in place and waits for a restart.
    patina_ready: Option<String>,
    /// The menu bar at the top of the screen.
    bar: redline::menu::Native,
}

impl Suite {
    fn new(ctx: &egui::Context, section: Section, folder: Option<PathBuf>) -> Self {
        let icon = |name: &str, png: &[u8]| {
            let icon = eframe::icon_data::from_png_bytes(png).expect("bundled icon is a valid png");
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            );
            ctx.load_texture(name, image, egui::TextureOptions::LINEAR)
        };
        let mut settings = settings::Settings::load();
        let ai = ai::Ai::new(&mut settings);
        let dir = settings::dir();
        // A module named in the settings comes first: it is the one being worked on.
        let mut found: Vec<modules::Installed> = modules::local(settings.get("module"));
        found.extend(dir.as_deref().map(modules::installed).unwrap_or_default());
        let mut mods: Vec<Mod> = Vec::new();
        for info in found {
            if !mods.iter().any(|m| m.info.key == info.key) {
                mods.push(Mod { info, host: None });
            }
        }
        let bundle = std::env::current_exe()
            .ok()
            .and_then(|exe| modules::bundle_of(&exe));
        // This Patina has started: the one it replaced in an update is no longer needed.
        if let Some(bundle) = &bundle {
            modules::forget_previous(bundle);
        }
        let auto = settings.get("check_updates") != Some("off");
        let mut suite = Suite {
            section,
            module_on: None,
            titled: None,
            parts: Section::ALL.iter().map(|_| None).collect(),
            modules: mods,
            icons: vec![
                icon("redline", include_bytes!("../assets/redline.png")),
                icon("rustdu", include_bytes!("../assets/rustdu.png")),
                icon("hangar", include_bytes!("../assets/hangar.png")),
                icon("ignition", include_bytes!("../assets/ignition.png")),
                icon("spare", include_bytes!("../assets/spare.png")),
                icon("relay", include_bytes!("../assets/relay.png")),
                icon("scout", include_bytes!("../assets/scout.png")),
                icon("lookout", include_bytes!("../assets/lookout.png")),
                icon("seatbelt", include_bytes!("../assets/seatbelt.png")),
                // After the sections: apps that come only as a module (`icon_index`).
                icon("contain", include_bytes!("../assets/contain.png")),
            ],
            themes: theme::Themes::load(settings.get("theme")),
            theme_open: false,
            ai,
            rail: Vec::new(),
            added: Vec::new(),
            apps_open: false,
            apps_were_open: false,
            add_text: String::new(),
            adding: None,
            add_status: None,
            confirm_remove: None,
            confirm_remove_module: None,
            contain_ask: None,
            catalog: modules::cached_catalog(dir.as_deref()),
            catalog_asked: false,
            updates: Vec::new(),
            checking: false,
            next_check: auto.then(std::time::Instant::now),
            jobs: channel(),
            busy: None,
            job_status: None,
            confirm: None,
            bundle,
            patina_ready: None,
            bar: redline::menu::Native::new(ctx),
            settings,
        };
        for entry in parse_rail(suite.settings.get("rail"), suite.settings.get("hidden")) {
            // An app whose folder was deleted by hand drops out of the rail.
            let found = match &entry {
                Entry::Built(_) => true,
                Entry::Added(repo) => match dir.as_deref().and_then(|d| external::load(d, repo)) {
                    Some(info) => {
                        suite.added.push(Added::new(ctx, info));
                        true
                    }
                    None => false,
                },
                Entry::Module(key) => suite.free_module(key).is_some(),
            };
            if found {
                suite.rail.push(entry);
            }
        }
        // A module installed since the rail was saved goes at the end.
        let free: Vec<String> = suite
            .modules
            .iter()
            .filter(|m| m.section().is_none())
            .map(|m| m.info.key.clone())
            .collect();
        for key in free {
            if !suite.rail.contains(&Entry::Module(key.clone())) {
                suite.rail.push(Entry::Module(key));
            }
        }
        // The section asked for on the command line is shown even if it was hidden.
        if !suite.rail.contains(&Entry::Built(section)) {
            suite.rail.push(Entry::Built(section));
        }
        if let Some(folder) = folder {
            suite.go(ctx, Jump::with_folder(section, folder));
        }
        suite
    }

    /// The module that stands in for a built-in section: when a module and a compiled-in
    /// section are the same app, the module wins.
    fn stand_in(&self, section: Section) -> Option<usize> {
        self.modules
            .iter()
            .position(|m| m.section() == Some(section))
    }

    /// A module that stands in for no section, by its key.
    fn free_module(&self, key: &str) -> Option<usize> {
        self.modules
            .iter()
            .position(|m| m.info.key == key && m.section().is_none())
    }

    fn shown(&self) -> Shown {
        if let Some(i) = self.module_on.as_deref().and_then(|k| self.free_module(k)) {
            return Shown::Module(i);
        }
        match self.stand_in(self.section) {
            Some(i) => Shown::Module(i),
            None => Shown::Built(self.section),
        }
    }

    fn shown_name(&self) -> String {
        match self.shown() {
            Shown::Built(section) => section.name().to_string(),
            Shown::Module(i) => self.modules[i].name().to_string(),
        }
    }

    fn shown_part(&self) -> Option<&dyn parts::Part> {
        match self.shown() {
            Shown::Built(section) => self.parts[section.index()].as_deref(),
            Shown::Module(i) => self.modules[i].host.as_ref().map(|h| h as &dyn parts::Part),
        }
    }

    fn shown_part_mut(&mut self) -> Option<&mut dyn parts::Part> {
        match self.shown() {
            Shown::Built(section) => self.parts[section.index()]
                .as_mut()
                .map(|p| p.as_mut() as &mut dyn parts::Part),
            Shown::Module(i) => self.modules[i]
                .host
                .as_mut()
                .map(|h| h as &mut dyn parts::Part),
        }
    }

    /// The app behind a section, started the first time it is asked for.
    fn part(&mut self, section: Section, ctx: &egui::Context) -> &mut dyn parts::Part {
        match self.stand_in(section) {
            Some(i) => self.modules[i].start(ctx) as &mut dyn parts::Part,
            None => self.parts[section.index()]
                .get_or_insert_with(|| parts::start(section, ctx))
                .as_mut(),
        }
    }

    fn start_shown(&mut self, ctx: &egui::Context) {
        match self.shown() {
            Shown::Built(section) => {
                self.part(section, ctx);
            }
            Shown::Module(i) => {
                self.modules[i].start(ctx);
            }
        }
    }

    /// Open the section a jump belongs to and hand it what to show.
    fn go(&mut self, ctx: &egui::Context, jump: Jump) {
        let Some(section) = jump.section() else {
            if let Jump::Contain(target) = jump {
                self.contain(ctx, vec![target]);
            }
            return;
        };
        self.section = section;
        self.module_on = None;
        if !self.rail.contains(&Entry::Built(section)) {
            self.rail.push(Entry::Built(section));
        }
        self.part(section, ctx).open(jump);
    }

    /// The installed Contain module, if there is one.
    fn contain_module(&self) -> Option<usize> {
        self.modules
            .iter()
            .position(|m| is_contain(m.info.repo.as_deref(), m.name()))
    }

    /// Shows Contain and fills it in with every target of one action, in order; a module that has
    /// not started yet gets them after its hello, as any jump to a module does. Without Contain the
    /// Apps window opens on it.
    fn contain(&mut self, ctx: &egui::Context, targets: Vec<Contain>) {
        match to_contain(self.contain_module(), &targets) {
            ToContain::Send(i, requests) => {
                let key = self.modules[i].info.key.clone();
                if !self.rail.contains(&Entry::Module(key.clone())) {
                    self.rail.push(Entry::Module(key.clone()));
                }
                self.module_on = Some(key);
                let host = self.modules[i].start(ctx);
                for request in requests {
                    host.request(request);
                }
            }
            ToContain::Install(line) => {
                self.apps_open = true;
                self.contain_ask = Some(ContainAsk {
                    line,
                    targets,
                    scroll: true,
                });
            }
        }
    }

    fn update_for(&self, key: &str) -> Option<&str> {
        self.updates
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, tag)| tag.as_str())
    }

    fn rail_items(&self) -> Vec<RailItem> {
        let shown = self.shown();
        self.rail
            .iter()
            .filter_map(|entry| {
                let item = match entry {
                    Entry::Built(section) => {
                        let module = self.stand_in(*section);
                        let mut hover = format!("{}  (⌘{})", section.about(), section.index() + 1);
                        if let Some(m) = module.map(|i| &self.modules[i]) {
                            hover.push_str(&format!(
                                "\nRuns as a module: {} {}",
                                m.name(),
                                m.version().unwrap_or_default()
                            ));
                        }
                        RailItem {
                            entry: entry.clone(),
                            name: section.name().to_string(),
                            icon: Some(self.icons[section.index()].clone()),
                            selected: match (shown, module) {
                                (Shown::Built(s), _) => s == *section,
                                (Shown::Module(i), Some(j)) => i == j,
                                _ => false,
                            },
                            dot: module.is_some_and(|i| {
                                self.update_for(&self.modules[i].info.key).is_some()
                            }),
                            hover,
                            module: module.map(|i| {
                                let m = &self.modules[i];
                                (
                                    m.info.key.clone(),
                                    m.info.app.clone(),
                                    m.info.repo.is_some(),
                                )
                            }),
                        }
                    }
                    Entry::Added(repo) => {
                        let a = self.added.iter().find(|a| &a.info.repo == repo)?;
                        RailItem {
                            entry: entry.clone(),
                            name: a.info.name.clone(),
                            icon: a.icon.clone(),
                            selected: false,
                            dot: false,
                            hover: format!(
                                "{} {}\ngithub.com/{repo}\nOpens in a window of its own",
                                a.info.name, a.info.tag
                            ),
                            module: None,
                        }
                    }
                    Entry::Module(key) => {
                        let i = self.free_module(key)?;
                        let m = &self.modules[i];
                        RailItem {
                            entry: entry.clone(),
                            name: m.name().to_string(),
                            icon: icon_index(m.name()).and_then(|i| self.icons.get(i).cloned()),
                            selected: shown == Shown::Module(i),
                            dot: self.update_for(key).is_some(),
                            hover: format!(
                                "{} {}\n{}",
                                m.name(),
                                m.version().unwrap_or_default(),
                                m.info
                                    .repo
                                    .as_ref()
                                    .map(|r| format!("github.com/{r}"))
                                    .unwrap_or_else(|| m.info.app.display().to_string())
                            ),
                            module: Some((key.clone(), m.info.app.clone(), m.info.repo.is_some())),
                        }
                    }
                };
                Some(item)
            })
            .collect()
    }

    fn rail(&mut self, ui: &mut egui::Ui, edits: &mut Vec<Edit>) {
        const WIDTH: f32 = 68.0;
        let items = self.rail_items();
        egui::Panel::left("patina-rail")
            .exact_size(WIDTH)
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(6.0);
                for item in &items {
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 62.0),
                        egui::Sense::click(),
                    );
                    let name = item.name.as_str();
                    if item.selected || response.hovered() {
                        let fill = if item.selected {
                            ui.visuals().selection.bg_fill.gamma_multiply(0.55)
                        } else {
                            ui.visuals().widgets.hovered.weak_bg_fill
                        };
                        ui.painter().rect_filled(rect, 8.0, fill);
                    }
                    let image = egui::Rect::from_center_size(
                        rect.center_top() + egui::vec2(0.0, 24.0),
                        egui::vec2(32.0, 32.0),
                    );
                    match &item.icon {
                        Some(icon) => egui::Image::new(icon).paint_at(ui, image),
                        // An app without an icon of its own shows its initial.
                        None => {
                            ui.painter().rect_filled(
                                image,
                                8.0,
                                ui.visuals().widgets.inactive.bg_fill,
                            );
                            ui.painter().text(
                                image.center(),
                                egui::Align2::CENTER_CENTER,
                                name.chars().next().unwrap_or('?').to_uppercase(),
                                egui::FontId::proportional(18.0),
                                ui.visuals().strong_text_color(),
                            );
                        }
                    }
                    if item.dot {
                        ui.painter().circle(
                            image.right_top() + egui::vec2(-1.0, 1.0),
                            5.0,
                            ui.visuals().hyperlink_color,
                            egui::Stroke::new(1.5, ui.visuals().panel_fill),
                        );
                    }
                    let color = if item.selected {
                        ui.visuals().strong_text_color()
                    } else {
                        ui.visuals().text_color()
                    };
                    let label = ui.painter().layout(
                        name.to_string(),
                        egui::FontId::proportional(11.0),
                        color,
                        rect.width() - 4.0,
                    );
                    // Long names of added apps keep to one line.
                    let label = if label.rows.len() > 1 {
                        let short: String = name.chars().take(9).collect();
                        ui.painter().layout_no_wrap(
                            format!("{short}…"),
                            egui::FontId::proportional(11.0),
                            color,
                        )
                    } else {
                        label
                    };
                    let at = rect.center_bottom()
                        - egui::vec2(label.size().x / 2.0, 5.0 + label.size().y);
                    ui.painter().galley(at, label, color);

                    let mut hover = item.hover.clone();
                    if item.dot {
                        hover.push_str("\nAn update is available: see Apps");
                    }
                    let response = response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(hover);
                    if response.clicked() {
                        edits.push(match &item.entry {
                            Entry::Built(section) => Edit::Go(*section),
                            Entry::Added(repo) => Edit::Open(repo.clone()),
                            Entry::Module(key) => Edit::ShowModule(key.clone()),
                        });
                    }
                    response.context_menu(|ui| {
                        let mut menu: Vec<(String, Edit)> = Vec::new();
                        match &item.entry {
                            Entry::Built(section) => menu
                                .push((format!("Hide {}", section.name()), Edit::Hide(*section))),
                            Entry::Added(repo) => menu.extend([
                                ("Open".to_string(), Edit::Open(repo.clone())),
                                ("Show in Finder".to_string(), Edit::Reveal(repo.clone())),
                                (
                                    "Update to the Latest Release".to_string(),
                                    Edit::Update(repo.clone()),
                                ),
                                ("Remove…".to_string(), Edit::AskRemove(repo.clone())),
                            ]),
                            Entry::Module(_) => {}
                        }
                        if let Some((key, app, installed)) = &item.module {
                            menu.push((
                                format!("Restart {name}"),
                                Edit::RestartModule(key.clone()),
                            ));
                            menu.push((
                                "Show in Finder".to_string(),
                                Edit::RevealPath(app.clone()),
                            ));
                            if *installed {
                                menu.push((
                                    "Remove Module…".to_string(),
                                    Edit::AskRemoveModule(key.clone()),
                                ));
                            }
                        }
                        menu.push(("Apps…".to_string(), Edit::OpenApps));
                        for (label, edit) in menu {
                            if ui.button(label).clicked() {
                                edits.push(edit);
                                ui.close();
                            }
                        }
                    });
                    ui.add_space(2.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    let ai = if ai::Ai::on(&self.settings) {
                        egui::RichText::new("AI •")
                            .size(11.0)
                            .color(ui.visuals().hyperlink_color)
                    } else {
                        egui::RichText::new("AI").size(11.0)
                    };
                    if ui
                        .selectable_label(self.ai.open, ai)
                        .on_hover_text(
                            "AI mode: let an AI tool you use ask the apps, off by default",
                        )
                        .clicked()
                    {
                        self.ai.open = !self.ai.open;
                    }
                    if ui
                        .selectable_label(self.theme_open, egui::RichText::new("Theme").size(11.0))
                        .on_hover_text("Light, dark, or colors of your own")
                        .clicked()
                    {
                        self.theme_open = !self.theme_open;
                    }
                    let apps = if self.updates.is_empty() {
                        egui::RichText::new("Apps").size(11.0)
                    } else {
                        egui::RichText::new("Apps •")
                            .size(11.0)
                            .color(ui.visuals().hyperlink_color)
                    };
                    if ui
                        .selectable_label(self.apps_open, apps)
                        .on_hover_text(
                            "Show, hide and order the apps here, install modules and updates",
                        )
                        .clicked()
                    {
                        self.apps_open = !self.apps_open;
                    }
                });
            });
    }

    /// The Apps window: what is in the rail and in which order, the modules, updates, and
    /// adding from GitHub.
    fn apps_window(&mut self, ctx: &egui::Context, edits: &mut Vec<Edit>) {
        let mut open = self.apps_open;
        egui::Window::new("Apps")
            .id(egui::Id::unique("patina-apps"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(ctx.content_rect().height() - 120.0)
                    .show(ui, |ui| self.apps_contents(ui, edits));
            });
        self.apps_open = open;
    }

    fn apps_contents(&mut self, ui: &mut egui::Ui, edits: &mut Vec<Edit>) {
        let built = self
            .rail
            .iter()
            .filter(|e| matches!(e, Entry::Built(_)))
            .count();
        egui::Grid::new("patina-apps-rail")
            .num_columns(3)
            .show(ui, |ui| {
                for (i, entry) in self.rail.iter().enumerate() {
                    match entry {
                        Entry::Built(section) => {
                            let name = match (self.stand_in(*section), section.version()) {
                                (Some(_), _) => format!("{} · module", section.name()),
                                (None, Some(v)) => format!("{} {v}", section.name()),
                                (None, None) => section.name().to_string(),
                            };
                            ui.label(name);
                        }
                        Entry::Added(repo) => {
                            let name = self
                                .added
                                .iter()
                                .find(|a| &a.info.repo == repo)
                                .map(|a| format!("{} {}", a.info.name, a.info.tag));
                            ui.label(name.unwrap_or_else(|| repo.clone()))
                                .on_hover_text(format!("github.com/{repo}"));
                        }
                        Entry::Module(key) => {
                            let name = self
                                .free_module(key)
                                .map(|m| format!("{} · module", self.modules[m].name()));
                            ui.label(name.unwrap_or_else(|| key.clone()));
                        }
                    }
                    ui.horizontal(|ui| {
                        if ui.add_enabled(i > 0, egui::Button::new("▲")).clicked() {
                            edits.push(Edit::Move(i, true));
                        }
                        let last = i + 1 == self.rail.len();
                        if ui.add_enabled(!last, egui::Button::new("▼")).clicked() {
                            edits.push(Edit::Move(i, false));
                        }
                    });
                    ui.horizontal(|ui| match entry {
                        Entry::Built(section) => {
                            // The window needs something to show.
                            let hide = ui
                                .add_enabled(built > 1, egui::Button::new("Hide"))
                                .on_disabled_hover_text("One built-in app stays");
                            if hide.clicked() {
                                edits.push(Edit::Hide(*section));
                            }
                        }
                        Entry::Added(repo) if self.confirm_remove.as_ref() == Some(repo) => {
                            if ui.button("Remove and delete it").clicked() {
                                edits.push(Edit::Remove(repo.clone()));
                            }
                            if ui.button("Keep").clicked() {
                                self.confirm_remove = None;
                            }
                        }
                        Entry::Added(repo) => {
                            if ui.button("Update").clicked() {
                                edits.push(Edit::Update(repo.clone()));
                            }
                            if ui.button("Remove…").clicked() {
                                edits.push(Edit::AskRemove(repo.clone()));
                            }
                        }
                        Entry::Module(key) => {
                            if ui.button("Restart").clicked() {
                                edits.push(Edit::RestartModule(key.clone()));
                            }
                        }
                    });
                    ui.end_row();
                }
            });
        let hidden: Vec<Section> = Section::ALL
            .into_iter()
            .filter(|s| !self.rail.contains(&Entry::Built(*s)))
            .collect();
        if !hidden.is_empty() {
            ui.separator();
            ui.strong("Hidden");
            for section in hidden {
                ui.horizontal(|ui| {
                    ui.label(section.name());
                    if ui.button("Show").clicked() {
                        edits.push(Edit::Show(section));
                    }
                });
            }
        }

        ui.separator();
        ui.strong("Modules");
        ui.weak("Apps that run in a process of their own and draw in this window.");
        let busy = self.busy.is_some();
        let patina = env!("CARGO_PKG_VERSION");
        // A Contain link with Contain not installed: Contain first, with what it would act on.
        let asked = self
            .contain_ask
            .as_ref()
            .and_then(|_| modules::contain_entry(&self.catalog));
        if let (Some(known), Some(ask)) = (&asked, &self.contain_ask) {
            let frame = egui::Frame::group(ui.style())
                .fill(ui.visuals().selection.bg_fill.gamma_multiply(0.25))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&known.name).strong())
                            .on_hover_text(format!("github.com/{}", known.repo));
                        ui.label(&known.description);
                    });
                    ui.label(&ask.line);
                    ui.horizontal(|ui| Self::install_button(ui, known, busy, edits));
                });
            if ask.scroll {
                frame.response.scroll_to_me(Some(egui::Align::Center));
            }
        }
        if let Some(ask) = &mut self.contain_ask {
            ask.scroll = false;
        }
        egui::Grid::new("patina-catalog")
            .num_columns(3)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                for known in &self.catalog {
                    if asked.as_ref().is_some_and(|a| a.repo == known.repo) {
                        continue;
                    }
                    let installed = self
                        .modules
                        .iter()
                        .find(|m| m.info.repo.as_deref() == Some(known.repo.as_str()));
                    ui.label(egui::RichText::new(&known.name).strong())
                        .on_hover_text(format!("github.com/{}", known.repo));
                    ui.label(&known.description);
                    let built = Section::parse(&known.binary).and_then(Section::version);
                    ui.horizontal(|ui| match (installed, built) {
                        (Some(m), _) => self.module_actions(ui, m, busy, edits),
                        (None, Some(version)) => Self::built_in(ui, known, version, busy, edits),
                        (None, None) => Self::install_button(ui, known, busy, edits),
                    });
                    ui.end_row();
                }
                // Modules added by hand or named in the settings.
                for m in &self.modules {
                    let listed = self
                        .catalog
                        .iter()
                        .any(|k| m.info.repo.as_deref() == Some(k.repo.as_str()));
                    if listed {
                        continue;
                    }
                    ui.label(egui::RichText::new(m.name()).strong());
                    match &m.info.repo {
                        Some(repo) => ui.label(format!("github.com/{repo}")),
                        None => ui
                            .label("named in the settings")
                            .on_hover_text(m.info.app.display().to_string()),
                    };
                    ui.horizontal(|ui| self.module_actions(ui, m, busy, edits));
                    ui.end_row();
                }
            });
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.add_text)
                    .hint_text("owner/name or a github.com link")
                    .desired_width(230.0),
            );
            let repo = external::parse_repo(&self.add_text);
            let add = ui
                .add_enabled(repo.is_some() && !busy, egui::Button::new("Install"))
                .on_hover_text("Installs the latest macOS release of that repository as a module");
            if let Some((owner, name)) = repo.filter(|_| add.clicked()) {
                edits.push(Edit::Install(
                    format!("{owner}/{name}"),
                    name.to_lowercase(),
                ));
                self.add_text.clear();
            }
        });
        if let Some(target) = &self.busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(match (target, &self.confirm) {
                    (_, Some(_)) => "Waiting for your answer…".to_string(),
                    (Target::Module(repo), None) => format!("Installing {repo}…"),
                    (Target::Patina, None) => "Installing the new Patina…".to_string(),
                });
            });
        } else if let Some(status) = &self.job_status {
            ui.label(status);
        }

        ui.separator();
        ui.strong("Patina");
        ui.horizontal(|ui| {
            ui.label(format!("You have {patina}."));
            match (self.update_for(modules::PATINA_REPO), &self.patina_ready) {
                (_, Some(tag)) => {
                    ui.label(format!("Patina {tag} is installed."));
                    if ui.button("Restart Patina").clicked() {
                        edits.push(Edit::RestartPatina);
                    }
                }
                (Some(tag), None) => {
                    ui.label(
                        egui::RichText::new(format!("Patina {tag} is available"))
                            .color(ui.visuals().hyperlink_color),
                    );
                    if self.bundle.is_some() {
                        if ui
                            .add_enabled(!busy, egui::Button::new("Install"))
                            .clicked()
                        {
                            edits.push(Edit::UpdatePatina);
                        }
                    } else {
                        ui.weak("(this Patina is not run from an app bundle)");
                    }
                }
                (None, None) => {}
            }
        });
        ui.horizontal(|ui| {
            let mut auto = self.settings.get("check_updates") != Some("off");
            if ui
                .checkbox(&mut auto, "Check for updates automatically")
                .on_hover_text("At start and every 6 hours, from GitHub")
                .changed()
            {
                edits.push(Edit::AutoCheck(auto));
            }
            if self.checking {
                ui.spinner();
            } else if ui.button("Check Now").clicked() {
                edits.push(Edit::CheckUpdates);
            }
        });

        if !self.added.is_empty() {
            ui.separator();
            ui.weak(
                "Apps added from GitHub before modules open in a window of their own. macOS checks them the first time they open, as for any download.",
            );
        }
    }

    /// An app compiled into Patina: the version that came with it, and Install as Module where the
    /// app can run as one, which then stands in for the built-in section.
    fn built_in(
        ui: &mut egui::Ui,
        known: &modules::Known,
        version: &str,
        busy: bool,
        edits: &mut Vec<Edit>,
    ) {
        ui.label(format!("Built in {version}"));
        if modules::usable(known, env!("CARGO_PKG_VERSION"), module::PROTOCOL).is_ok()
            && ui
                .add_enabled(!busy, egui::Button::new("Install as Module"))
                .on_hover_text(format!(
                    "The latest release from github.com/{}, in a process of its own, in place of the built-in {version}",
                    known.repo
                ))
                .clicked()
        {
            edits.push(Edit::Install(known.repo.clone(), known.binary.clone()));
        }
    }

    /// Install for a module the catalog lists, or why this Patina cannot run it.
    fn install_button(
        ui: &mut egui::Ui,
        known: &modules::Known,
        busy: bool,
        edits: &mut Vec<Edit>,
    ) {
        match modules::usable(known, env!("CARGO_PKG_VERSION"), module::PROTOCOL) {
            Ok(()) => {
                if ui
                    .add_enabled(!busy, egui::Button::new("Install"))
                    .on_hover_text(format!("The latest release from github.com/{}", known.repo))
                    .clicked()
                {
                    edits.push(Edit::Install(known.repo.clone(), known.binary.clone()));
                }
            }
            Err(why) => {
                ui.weak(why);
            }
        }
    }

    /// Installed version, Update and Remove of one module.
    fn module_actions(&self, ui: &mut egui::Ui, m: &Mod, busy: bool, edits: &mut Vec<Edit>) {
        let key = &m.info.key;
        if let Some(have) = m.version() {
            ui.label(format!("Installed {have}"));
        }
        if let (Some(tag), Some(repo)) = (self.update_for(key), &m.info.repo) {
            ui.label(
                egui::RichText::new(format!(
                    "{} {} is available — you have {}",
                    m.name(),
                    tag.trim_start_matches('v'),
                    m.info.tag.as_deref().unwrap_or("?").trim_start_matches('v')
                ))
                .color(ui.visuals().hyperlink_color),
            );
            if ui.add_enabled(!busy, egui::Button::new("Update")).clicked() {
                let binary = m
                    .info
                    .binary
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                edits.push(Edit::Install(repo.clone(), binary));
            }
        }
        if m.info.repo.is_some() {
            if self.confirm_remove_module.as_ref() == Some(key) {
                if ui.button("Remove and delete it").clicked() {
                    edits.push(Edit::RemoveModule(key.clone()));
                }
            } else if ui.button("Remove…").clicked() {
                edits.push(Edit::AskRemoveModule(key.clone()));
            }
        }
    }

    /// Asks before an app macOS does not accept is allowed to run.
    fn confirm_window(&mut self, ctx: &egui::Context, edits: &mut Vec<Edit>) {
        let Some((target, staged)) = &self.confirm else {
            return;
        };
        let name = match target {
            Target::Module(_) => staged
                .app
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
            Target::Patina => "Patina".to_string(),
        };
        egui::Modal::new(egui::Id::unique("patina-allow")).show(ctx, |ui| {
            ui.set_max_width(460.0);
            ui.heading(format!("Install {name} {}?", staged.tag));
            ui.add_space(6.0);
            ui.label(format!(
                "From github.com/{}. It matches the checksum its release publishes, but it is not notarized by Apple, so macOS would refuse to run it. Patina will allow it.",
                staged.repo
            ));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if ui.button("Install and allow").clicked() {
                    edits.push(Edit::Allow);
                }
                if ui.button("Cancel").clicked() {
                    edits.push(Edit::Disallow);
                }
            });
        });
    }

    fn edit(&mut self, ctx: &egui::Context, edit: Edit) {
        let app_of = |added: &[Added], repo: &str| {
            added
                .iter()
                .find(|a| a.info.repo == repo)
                .map(|a| a.info.app.clone())
        };
        match edit {
            Edit::Go(section) => {
                self.section = section;
                self.module_on = None;
            }
            Edit::ShowModule(key) => self.module_on = Some(key),
            Edit::OpenApps => self.apps_open = true,
            Edit::Show(section) => self.rail.push(Entry::Built(section)),
            Edit::Hide(section) => {
                let others = self
                    .rail
                    .iter()
                    .any(|e| matches!(e, Entry::Built(s) if *s != section));
                if others {
                    self.rail.retain(|e| *e != Entry::Built(section));
                }
            }
            Edit::Move(i, up) => {
                let j = if up { i.wrapping_sub(1) } else { i + 1 };
                if i < self.rail.len() && j < self.rail.len() {
                    self.rail.swap(i, j);
                }
            }
            Edit::Open(repo) => {
                if let Some(app) = app_of(&self.added, &repo) {
                    let _ = std::process::Command::new("/usr/bin/open").arg(app).spawn();
                }
            }
            Edit::Reveal(repo) => {
                if let Some(app) = app_of(&self.added, &repo) {
                    self.edit(ctx, Edit::RevealPath(app));
                }
            }
            Edit::RevealPath(path) => {
                let _ = std::process::Command::new("/usr/bin/open")
                    .arg("-R")
                    .arg(path)
                    .spawn();
            }
            Edit::Update(repo) => {
                let (Some(dir), Some((owner, name)), None) =
                    (settings::dir(), external::parse_repo(&repo), &self.adding)
                else {
                    return;
                };
                let (tx, rx) = channel();
                let wake = ctx.clone();
                self.adding = Some((format!("{owner}/{name}"), rx));
                // The download takes as long as it takes; the window does not wait for it.
                std::thread::spawn(move || {
                    let _ = tx.send(external::install(&dir, &owner, &name));
                    wake.request_repaint();
                });
                self.add_status = None;
                self.apps_open = true;
            }
            Edit::AskRemove(repo) => {
                self.confirm_remove = Some(repo);
                self.apps_open = true;
            }
            Edit::Remove(repo) => {
                if let Some(dir) = settings::dir() {
                    external::remove(&dir, &repo);
                }
                self.added.retain(|a| a.info.repo != repo);
                self.rail.retain(|e| *e != Entry::Added(repo.clone()));
                self.confirm_remove = None;
            }
            Edit::Install(repo, binary) => {
                let Some(base) = settings::dir() else { return };
                if self.busy.is_some() {
                    return;
                }
                let installed = self
                    .modules
                    .iter()
                    .find(|m| m.info.repo.as_deref() == Some(repo.as_str()))
                    .and_then(|m| m.info.tag.clone());
                let target = Target::Module(repo.clone());
                self.busy = Some(target.clone());
                self.job_status = None;
                self.apps_open = true;
                self.spawn(ctx, move || {
                    let work = modules::work_dir(&base, &repo);
                    Step::Staged(
                        target,
                        modules::stage(&repo, &binary, installed.as_deref(), &work),
                    )
                });
            }
            Edit::UpdatePatina => {
                let Some(bundle) = self.bundle.clone() else {
                    return;
                };
                if self.busy.is_some() {
                    return;
                }
                if modules::translocated(&bundle) {
                    self.job_status = Some(modules::TRANSLOCATED.to_string());
                    self.apps_open = true;
                    return;
                }
                self.busy = Some(Target::Patina);
                self.job_status = None;
                self.apps_open = true;
                self.spawn(ctx, move || {
                    Step::Staged(
                        Target::Patina,
                        modules::stage(
                            modules::PATINA_REPO,
                            "patina",
                            Some(env!("CARGO_PKG_VERSION")),
                            &modules::update_dir(&bundle),
                        ),
                    )
                });
            }
            Edit::Allow => {
                if let Some((target, staged)) = self.confirm.take() {
                    self.finish(ctx, target, staged, true);
                }
            }
            Edit::Disallow => {
                if let Some((_, staged)) = self.confirm.take() {
                    std::thread::spawn(move || staged.discard());
                }
                self.busy = None;
                self.job_status = Some("Not installed.".to_string());
            }
            Edit::RestartPatina => {
                let Some(bundle) = self.bundle.clone() else {
                    return;
                };
                self.busy = Some(Target::Patina);
                self.spawn(ctx, move || Step::Relaunched(modules::relaunch(&bundle)));
            }
            Edit::AskRemoveModule(key) => {
                self.confirm_remove_module = Some(key);
                self.apps_open = true;
            }
            Edit::RemoveModule(key) => {
                self.confirm_remove_module = None;
                let Some(i) = self.modules.iter().position(|m| m.info.key == key) else {
                    return;
                };
                // Dropping the host stops its process.
                let m = self.modules.remove(i);
                if let (Some(base), Some(repo)) = (settings::dir(), m.info.repo.clone()) {
                    std::thread::spawn(move || modules::remove(&base, &repo));
                }
                self.rail.retain(|e| *e != Entry::Module(key.clone()));
                self.updates.retain(|(k, _)| *k != key);
                if self.module_on.as_deref() == Some(key.as_str()) {
                    self.module_on = None;
                }
            }
            Edit::RestartModule(key) => {
                if let Some(m) = self.modules.iter_mut().find(|m| m.info.key == key) {
                    match &mut m.host {
                        Some(host) => host.restart(),
                        None => {
                            m.start(ctx);
                        }
                    }
                }
            }
            Edit::CheckUpdates => self.check_updates(ctx),
            Edit::AutoCheck(on) => {
                self.settings
                    .set("check_updates", if on { "on" } else { "off" });
                self.next_check = on.then(|| std::time::Instant::now() + CHECK_EVERY);
            }
        }
    }

    /// Runs a job on a thread of its own and hands its result to `housekeeping`.
    fn spawn(&self, ctx: &egui::Context, job: impl FnOnce() -> Step + Send + 'static) {
        let tx = self.jobs.0.clone();
        let wake = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            wake.request_repaint();
        });
    }

    /// Puts a checked download in place; `allow` when the user agreed to run it unnotarized.
    fn finish(
        &mut self,
        ctx: &egui::Context,
        target: Target,
        staged: modules::Staged,
        allow: bool,
    ) {
        let (Some(base), bundle) = (settings::dir(), self.bundle.clone()) else {
            self.busy = None;
            return;
        };
        self.spawn(ctx, move || {
            let tag = staged.tag.clone();
            let result = match &target {
                Target::Module(_) => modules::install(&base, staged, allow).map(|m| (tag, Some(m))),
                Target::Patina => match bundle {
                    Some(bundle) => {
                        modules::install_patina(&bundle, staged, allow).map(|_| (tag, None))
                    }
                    None => Err("Patina is not run from an app bundle".to_string()),
                },
            };
            Step::Installed(target, result)
        });
    }

    /// Looks up the latest release of every installed module and of Patina, and refreshes the
    /// catalog if a day has passed.
    fn check_updates(&mut self, ctx: &egui::Context) {
        if self.checking {
            return;
        }
        self.checking = true;
        self.catalog_asked = true;
        let mut wanted: Vec<(String, String, String)> = self
            .modules
            .iter()
            .filter_map(|m| {
                Some((
                    m.info.key.clone(),
                    m.info.repo.clone()?,
                    m.info.tag.clone()?,
                ))
            })
            .collect();
        wanted.push((
            modules::PATINA_REPO.to_string(),
            modules::PATINA_REPO.to_string(),
            env!("CARGO_PKG_VERSION").to_string(),
        ));
        let base = settings::dir();
        self.spawn(ctx, move || {
            let mut updates = Vec::new();
            let mut problems = Vec::new();
            for (key, repo, tag) in wanted {
                match modules::latest_update(&repo, &tag) {
                    Ok(Some(newer)) => updates.push((key, newer)),
                    Ok(None) => {}
                    Err(why) => problems.push(format!("{repo}: {why}")),
                }
            }
            let catalog = base.and_then(|b| modules::refresh_catalog(&b).ok().flatten());
            Step::Checked {
                updates,
                catalog,
                problems,
            }
        });
    }

    /// The menu bar: Patina's own items, the menus of the app on screen, and the sections.
    fn menus(&self) -> Vec<redline::Menu> {
        use redline::MenuItem;
        let mut patina = vec![
            MenuItem::action("patina.apps", "Apps…"),
            MenuItem::action("patina.theme", "Theme…"),
            MenuItem::action("patina.ai", "AI Mode…").checked(ai::Ai::on(&self.settings)),
            redline::MenuItem::Separator,
            MenuItem::action("patina.check_updates", "Check for Updates").enabled(!self.checking),
        ];
        if let Some(tag) = self.update_for(modules::PATINA_REPO) {
            patina.push(MenuItem::action(
                "patina.update",
                &format!("Patina {} is available…", tag.trim_start_matches('v')),
            ));
        }
        let mut menus = vec![redline::Menu {
            title: "Patina".to_string(),
            items: patina,
        }];
        if let Some(part) = self.shown_part() {
            menus.extend(part.menus());
        }
        let shown = self.shown();
        let mut go: Vec<MenuItem> = Section::ALL
            .into_iter()
            .filter(|section| self.rail.contains(&Entry::Built(*section)))
            .map(|section| {
                let on = match (shown, self.stand_in(section)) {
                    (Shown::Built(s), _) => s == section,
                    (Shown::Module(i), Some(j)) => i == j,
                    _ => false,
                };
                MenuItem::action(&format!("patina.go.{}", section.name()), section.name())
                    .checked(on)
                    .shortcut(egui::KeyboardShortcut::new(
                        egui::Modifiers::COMMAND,
                        section.key(),
                    ))
            })
            .collect();
        for entry in &self.rail {
            if let Entry::Module(key) = entry
                && let Some(i) = self.free_module(key)
            {
                go.push(
                    MenuItem::action(&format!("patina.module.{key}"), self.modules[i].name())
                        .checked(shown == Shown::Module(i)),
                );
            }
        }
        // Before Help, which macOS expects last.
        let at = menus
            .iter()
            .position(|m| m.title == "Help")
            .unwrap_or(menus.len());
        menus.insert(
            at,
            redline::Menu {
                title: "Go".to_string(),
                items: go,
            },
        );
        menus
    }

    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        match id.strip_prefix("patina.") {
            Some("apps") | Some("update") => self.apps_open = true,
            Some("theme") => self.theme_open = true,
            Some("ai") => self.ai.open = true,
            Some("check_updates") => {
                self.apps_open = true;
                self.check_updates(ctx);
            }
            Some(other) => {
                if let Some(section) = other.strip_prefix("go.").and_then(Section::parse) {
                    self.section = section;
                    self.module_on = None;
                } else if let Some(key) = other.strip_prefix("module.") {
                    self.module_on = Some(key.to_string());
                }
            }
            // Anything else belongs to the app whose menus are showing.
            None => {
                if let Some(part) = self.shown_part_mut() {
                    part.menu_action(ctx, id);
                }
            }
        }
    }

    /// Takes in finished downloads and checks, and keeps the saved rail and section in step.
    fn housekeeping(&mut self, ctx: &egui::Context) {
        let done = self.adding.as_ref().and_then(|(_, rx)| rx.try_recv().ok());
        if let Some(result) = done {
            self.adding = None;
            match result {
                Ok(info) => {
                    self.add_status = Some(format!("{} {} is in the rail", info.name, info.tag));
                    let entry = Entry::Added(info.repo.clone());
                    self.added.retain(|a| a.info.repo != info.repo);
                    self.added.push(Added::new(ctx, info));
                    if !self.rail.contains(&entry) {
                        self.rail.push(entry);
                    }
                }
                Err(why) => self.add_status = Some(format!("Not added: {why}")),
            }
        }
        let steps: Vec<Step> = self.jobs.1.try_iter().collect();
        for step in steps {
            self.take_step(ctx, step);
        }
        if self.apps_open && !self.apps_were_open && !self.catalog_asked {
            self.catalog_asked = true;
            if let Some(base) = settings::dir() {
                self.spawn(ctx, move || {
                    Step::Catalog(modules::refresh_catalog(&base).ok().flatten())
                });
            }
        }
        self.apps_were_open = self.apps_open;
        // Closing the Apps window says no to installing Contain for what was waiting.
        if !self.apps_open {
            self.contain_ask = None;
        }
        if let Some(at) = self.next_check {
            let now = std::time::Instant::now();
            if at <= now {
                self.next_check = Some(now + CHECK_EVERY);
                self.check_updates(ctx);
            } else {
                ctx.request_repaint_after(at - now);
            }
        }
        if self
            .module_on
            .as_deref()
            .is_some_and(|k| self.free_module(k).is_none())
        {
            self.module_on = None;
        }
        if !self.rail.contains(&Entry::Built(self.section))
            && let Some(Entry::Built(first)) =
                self.rail.iter().find(|e| matches!(e, Entry::Built(_)))
        {
            self.section = *first;
        }
        let rail = format_rail(&self.rail);
        self.settings.set("rail", &rail);
        let hidden = format_hidden(&self.rail);
        self.settings.set("hidden", &hidden);
        let theme = self.themes.chosen().to_string();
        self.settings.set("theme", &theme);
    }

    fn take_step(&mut self, ctx: &egui::Context, step: Step) {
        match step {
            Step::Staged(target, Ok(staged)) => {
                if staged.notarized() {
                    // macOS accepts it as it is: no question, and its quarantine stays.
                    self.finish(ctx, target, staged, false);
                } else {
                    self.confirm = Some((target, staged));
                    self.apps_open = true;
                }
            }
            Step::Staged(_, Err(why)) | Step::Installed(_, Err(why)) => {
                self.busy = None;
                self.job_status = Some(format!("Not installed: {why}"));
            }
            Step::Installed(Target::Module(_), Ok((tag, Some(info)))) => {
                self.busy = None;
                self.job_status = Some(format!("{} {tag} is installed.", info.name));
                let key = info.key.clone();
                self.updates.retain(|(k, _)| *k != key);
                match self.modules.iter_mut().find(|m| m.info.key == key) {
                    Some(m) => {
                        m.info = info.clone();
                        if let Some(host) = &mut m.host {
                            host.replace(info.binary.clone());
                        }
                    }
                    None => self.modules.push(Mod { info, host: None }),
                }
                // Show what was installed.
                let i = self
                    .modules
                    .iter()
                    .position(|m| m.info.key == key)
                    .unwrap_or(0);
                match self.modules[i].section() {
                    Some(section) => {
                        self.section = section;
                        self.module_on = None;
                        if !self.rail.contains(&Entry::Built(section)) {
                            self.rail.push(Entry::Built(section));
                        }
                    }
                    None => {
                        if !self.rail.contains(&Entry::Module(key.clone())) {
                            self.rail.push(Entry::Module(key.clone()));
                        }
                        self.module_on = Some(key);
                    }
                }
                // Installed from the line that asked for it: Contain gets what it was asked to contain.
                if is_contain(self.modules[i].info.repo.as_deref(), self.modules[i].name())
                    && let Some(ask) = self.contain_ask.take()
                {
                    self.contain(ctx, ask.targets);
                }
            }
            Step::Installed(_, Ok((tag, _))) => {
                self.busy = None;
                self.updates.retain(|(k, _)| k != modules::PATINA_REPO);
                self.job_status = Some(format!(
                    "Patina {tag} is in place. Restart Patina to use it."
                ));
                self.patina_ready = Some(tag);
            }
            Step::Relaunched(Ok(())) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Step::Relaunched(Err(why)) => {
                self.busy = None;
                self.patina_ready = None;
                self.job_status = Some(why);
            }
            Step::Checked {
                updates,
                catalog,
                problems,
            } => {
                self.checking = false;
                self.updates = updates;
                if let Some(known) = catalog.and_then(|text| modules::parse_catalog(&text).ok()) {
                    self.catalog = known;
                }
                self.job_status = match (problems.first(), self.updates.is_empty()) {
                    (Some(problem), _) => Some(format!("Could not check {problem}")),
                    (None, true) => Some("Everything is up to date.".to_string()),
                    (None, false) => None,
                };
            }
            Step::Catalog(text) => {
                if let Some(known) = text.and_then(|text| modules::parse_catalog(&text).ok()) {
                    self.catalog = known;
                }
            }
        }
    }
}

impl Added {
    fn new(ctx: &egui::Context, info: external::Installed) -> Added {
        let icon = info
            .icon
            .as_ref()
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|png| eframe::icon_data::from_png_bytes(&png).ok())
            .map(|icon| {
                let image = egui::ColorImage::from_rgba_unmultiplied(
                    [icon.width as usize, icon.height as usize],
                    &icon.rgba,
                );
                // The release tag in the name: an update gets a fresh texture.
                ctx.load_texture(
                    format!("added:{}:{}", info.repo, info.tag),
                    image,
                    egui::TextureOptions::LINEAR,
                )
            });
        Added { info, icon }
    }
}

impl eframe::App for Suite {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        self.themes.apply(ctx);
        self.housekeeping(ctx);
        for id in self.bar.clicked() {
            self.menu_action(ctx, &id);
        }
        for section in Section::ALL {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, section.key()))
                && self.rail.contains(&Entry::Built(section))
            {
                self.section = section;
                self.module_on = None;
            }
        }
        self.start_shown(ctx);

        // Every started app keeps receiving its background results, so a scan started in one
        // section finishes while another is on screen.
        let shown = self.shown();
        let standing: Vec<bool> = Section::ALL
            .iter()
            .map(|s| self.stand_in(*s).is_some())
            .collect();
        let mut jumps: Vec<Jump> = Vec::new();
        for ((section, part), standing) in
            Section::ALL.into_iter().zip(&mut self.parts).zip(standing)
        {
            // A module has taken the section over.
            if standing {
                *part = None;
            }
            if let Some(part) = part {
                part.logic(ctx, shown == Shown::Built(section));
                jumps.extend(part.take_jumps());
            }
        }
        for (i, m) in self.modules.iter_mut().enumerate() {
            if let Some(host) = &mut m.host {
                parts::Part::logic(host, ctx, shown == Shown::Module(i));
                jumps.extend(parts::Part::take_jumps(host));
            }
        }
        // One action may raise several Contain links (a process and its peer): they go together.
        let mut contain = Vec::new();
        for jump in jumps {
            match jump {
                Jump::Contain(target) => contain.push(target),
                jump => self.go(ctx, jump),
            }
        }
        if !contain.is_empty() {
            self.contain(ctx, contain);
        }
        // A module has no window to hang a file panel on: it is shown on this one, as a
        // compiled-in app's is, while the module is on screen.
        if let Shown::Module(i) = shown
            && let Some(host) = &mut self.modules[i].host
            && let Some(dialog) = host.take_dialog()
        {
            let path = module::show(&dialog, rfd::FileDialog::new().set_parent(&*frame));
            host.answer_dialog(dialog.id, path);
        }

        let menus = self.menus();
        self.bar.set("Patina", &menus);

        let name = self.shown_name();
        if self.titled.as_ref() != Some(&name) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!("Patina · {name}")));
            self.titled = Some(name);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut edits: Vec<Edit> = Vec::new();
        self.rail(ui, &mut edits);
        if self.theme_open {
            self.themes.window(&ctx, &mut self.theme_open);
        }
        self.ai.window(&ctx, &mut self.settings);
        if self.apps_open {
            self.apps_window(&ctx, &mut edits);
        }
        self.confirm_window(&ctx, &mut edits);
        for edit in edits {
            self.edit(&ctx, edit);
        }
        // The apps name their panels alike ("top", "inspector"); the section keeps the sizes
        // the user gave them apart.
        match self.shown() {
            Shown::Built(section) => {
                ui.push_id(section.name(), |ui| {
                    if let Some(part) = &mut self.parts[section.index()] {
                        part.ui(ui);
                    }
                });
            }
            Shown::Module(i) => {
                let key = self.modules[i].info.key.clone();
                ui.push_id(("module", key), |ui| {
                    if let Some(host) = &mut self.modules[i].host {
                        parts::Part::ui(host, ui);
                    }
                });
            }
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // An AI tool starts `patina mcp` itself and talks to it on stdin and stdout: no window.
    if args.first().map(String::as_str) == Some("mcp") {
        return Ok(mcp::serve()?);
    }
    let (section, folder) = parse_args(&args);
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Patina")
            .with_inner_size([1560.0, 940.0])
            .with_min_inner_size([980.0, 540.0])
            .with_app_id("patina")
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/patina.png"))
                    .expect("bundled icon is a valid png"),
            ),
        ..Default::default()
    };
    eframe::run_native(
        "Patina",
        opts,
        Box::new(move |cc| Ok(Box::new(Suite::new(&cc.egui_ctx, section, folder)))),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modules_show_the_icon_patina_has_for_them() {
        assert_eq!(icon_index("Spare"), Some(Section::Spare.index()));
        assert_eq!(icon_index("redline"), Some(Section::Redline.index()));
        assert_eq!(icon_index("Contain"), Some(Section::ALL.len()));
        assert_eq!(icon_index("Someone Else's App"), None);
    }

    #[test]
    fn every_link_leads_to_the_app_that_answers_it() {
        let folder = || PathBuf::from("/code/app");
        let cases = [
            (
                Jump::from(redline::Link::DiskUsage(folder())),
                Section::RustDu,
            ),
            (
                Jump::from(redline::Link::Project(folder())),
                Section::Hangar,
            ),
            (
                Jump::from(rustdu::Link::Processes(folder())),
                Section::Redline,
            ),
            (Jump::from(rustdu::Link::Project(folder())), Section::Hangar),
            (
                Jump::from(hangar::Link::DiskUsage(folder())),
                Section::RustDu,
            ),
            (
                Jump::from(hangar::Link::Processes(folder())),
                Section::Redline,
            ),
            (Jump::from(ignition::Link::Process(42)), Section::Redline),
            (
                Jump::from(ignition::Link::DiskUsage(folder())),
                Section::RustDu,
            ),
            (
                Jump::with_folder(Section::Ignition, folder()),
                Section::Ignition,
            ),
            (
                Jump::from(spare::Link::DiskUsage(folder())),
                Section::RustDu,
            ),
            (Jump::from(spare::Link::Project(folder())), Section::Hangar),
            (Jump::with_folder(Section::Spare, folder()), Section::Spare),
            (Jump::from(relay::Link::Process(42)), Section::Redline),
            (Jump::with_folder(Section::Relay, folder()), Section::Relay),
            (Jump::from(scout::Link::Process(42)), Section::Redline),
            (
                Jump::from(scout::Link::Startup("com.x".into())),
                Section::Ignition,
            ),
            (
                Jump::from(scout::Link::Network("agent".into())),
                Section::Relay,
            ),
            (Jump::with_folder(Section::Scout, folder()), Section::Scout),
            (
                Jump::with_folder(Section::Lookout, folder()),
                Section::Lookout,
            ),
            (
                Jump::from(seatbelt::Link::Startup("RustDesk".into())),
                Section::Ignition,
            ),
            (
                Jump::from(seatbelt::Link::Network("ssh".into())),
                Section::Relay,
            ),
            (
                Jump::with_folder(Section::Seatbelt, folder()),
                Section::Seatbelt,
            ),
        ];
        for (jump, section) in cases {
            assert_eq!(jump.section(), Some(section), "{jump:?}");
        }
        assert_eq!(
            Jump::from(hangar::Link::DiskUsage(folder())),
            Jump::Disk(folder())
        );
        // Contain is no section: its links go to the Contain module.
        let file = || PathBuf::from("/tmp/x");
        let addr = || "203.0.113.9".to_string();
        let contain = [
            (
                Jump::from(redline::Link::ContainProcess(42)),
                Contain::Process(42),
            ),
            (
                Jump::from(relay::Link::ContainProcess(42)),
                Contain::Process(42),
            ),
            (
                Jump::from(relay::Link::ContainAddress(addr())),
                Contain::Address(addr()),
            ),
            (
                Jump::from(scout::Link::ContainProcess(42)),
                Contain::Process(42),
            ),
            (
                Jump::from(scout::Link::ContainFile(file())),
                Contain::File(file()),
            ),
            (
                Jump::from(scout::Link::ContainAddress(addr())),
                Contain::Address(addr()),
            ),
            (
                Jump::from(module::Link::ContainProcess(42)),
                Contain::Process(42),
            ),
            (
                Jump::from(module::Link::ContainFile(file())),
                Contain::File(file()),
            ),
            (
                Jump::from(module::Link::ContainAddress(addr())),
                Contain::Address(addr()),
            ),
        ];
        for (jump, target) in contain {
            assert_eq!(jump.section(), None, "{jump:?}");
            assert_eq!(jump, Jump::Contain(target));
        }
    }

    #[test]
    fn contain_gets_every_target_of_an_action_in_order() {
        use module::Request;
        // A Scout finding: its process, its file and the address it talks to.
        let targets: Vec<Contain> = [
            scout::Link::ContainProcess(42),
            scout::Link::ContainFile(PathBuf::from("/Users/me/.updater/agent")),
            scout::Link::ContainAddress("203.0.113.9".to_string()),
        ]
        .into_iter()
        .map(|link| match Jump::from(link) {
            Jump::Contain(target) => target,
            other => panic!("{other:?}"),
        })
        .collect();
        assert_eq!(
            to_contain(Some(3), &targets),
            ToContain::Send(
                3,
                vec![
                    Request::Pid(42),
                    Request::Folder(PathBuf::from("/Users/me/.updater/agent")),
                    Request::Search("203.0.113.9".to_string()),
                ]
            )
        );
        // Not installed: the Apps window says what Contain would get, and installs nothing.
        assert_eq!(
            to_contain(None, &targets[..1]),
            ToContain::Install(
                "Contain acts on processes, files and addresses after asking you. Install it to contain process 42."
                    .to_string()
            )
        );
        let ToContain::Install(line) = to_contain(None, &targets) else {
            panic!()
        };
        assert!(line.ends_with("contain process 42, /Users/me/.updater/agent and 203.0.113.9."));
    }

    #[test]
    fn contain_is_found_by_its_repository_or_its_name() {
        assert!(is_contain(Some("7ucardie/Contain"), "Whatever"));
        assert!(!is_contain(Some("someone/Contain"), "Contain"));
        // A local build named in the settings says who it is in its hello.
        assert!(is_contain(None, "Contain"));
        assert!(!is_contain(None, "Relay"));
    }

    #[test]
    fn the_rail_is_saved_and_read_back() {
        let rail = parse_rail(
            Some("hangar, github:7ucardie/RustDU, redline, hangar, nonsense, github:bad"),
            Some("rustdu, ignition, spare, relay, scout, lookout, seatbelt"),
        );
        assert_eq!(
            rail,
            [
                Entry::Built(Section::Hangar),
                Entry::Added("7ucardie/RustDU".to_string()),
                Entry::Built(Section::Redline),
            ]
        );
        assert_eq!(
            format_rail(&rail),
            "hangar, github:7ucardie/RustDU, redline"
        );
        assert_eq!(
            format_hidden(&rail),
            "rustdu, ignition, spare, relay, scout, lookout, seatbelt"
        );
        assert_eq!(
            parse_rail(Some(&format_rail(&rail)), Some(&format_hidden(&rail))),
            rail
        );
        assert_eq!(parse_rail(None, None), Section::ALL.map(Entry::Built));
        // Modules keep their place by key, local ones included.
        let rail = parse_rail(
            Some("module:o/tool, redline, module:local:/x/Tool.app, module:"),
            Some("rustdu, hangar, ignition, spare, relay, scout, lookout, seatbelt"),
        );
        assert_eq!(
            rail,
            [
                Entry::Module("o/tool".to_string()),
                Entry::Built(Section::Redline),
                Entry::Module("local:/x/Tool.app".to_string()),
            ]
        );
        assert_eq!(
            format_rail(&rail),
            "module:o/tool, redline, module:local:/x/Tool.app"
        );
        // A section added to Patina after the rail was saved shows up, at the end.
        assert_eq!(
            parse_rail(Some("redline, rustdu, hangar"), None),
            Section::ALL.map(Entry::Built)
        );
        // Only added apps: the built-in ones come back, the window needs something to show.
        assert_eq!(
            parse_rail(
                Some("github:a/b"),
                Some("redline, rustdu, hangar, ignition, spare, relay, scout, lookout, seatbelt")
            )
            .len(),
            Section::ALL.len() + 1
        );
    }

    #[test]
    fn arguments_choose_the_section_and_the_folder() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(parse_args(&args(&[])), (Section::Redline, None));
        assert_eq!(parse_args(&args(&["hangar"])), (Section::Hangar, None));
        assert_eq!(
            parse_args(&args(&["Redline", "/code/app"])),
            (Section::Redline, Some(PathBuf::from("/code/app")))
        );
        assert_eq!(
            parse_args(&args(&["/code/app"])),
            (Section::RustDu, Some(PathBuf::from("/code/app")))
        );
    }
}
