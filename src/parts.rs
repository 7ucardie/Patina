//! The apps Patina shows, each behind one adapter. Patina talks to `Part` only; what a new
//! app needs is an impl here, a `Section` and a line in `start`.

use crate::{Contain, Jump, Section};
use eframe::egui;

/// What Patina needs from an app it shows as a section.
pub trait Part {
    /// Background work for every frame; `active` while its section is on screen.
    fn logic(&mut self, ctx: &egui::Context, active: bool);
    fn ui(&mut self, ui: &mut egui::Ui);
    /// Its menus, for the menu bar while its section is on screen.
    fn menus(&self) -> Vec<redline::Menu>;
    fn menu_action(&mut self, ctx: &egui::Context, id: &str);
    /// The requests for other sections raised since the last call.
    fn take_jumps(&mut self) -> Vec<Jump>;
    /// Show what a jump addressed to this section asks for.
    fn open(&mut self, jump: Jump);
}

/// Starts the app behind a section, the first time it is opened.
pub fn start(section: Section, ctx: &egui::Context) -> Box<dyn Part> {
    match section {
        Section::Redline => Box::new(redline::App::embedded(ctx)),
        Section::RustDu => Box::new(rustdu::App::embedded(ctx)),
        Section::Hangar => Box::new(hangar::App::embedded(ctx)),
        Section::Ignition => Box::new(ignition::App::embedded(ctx)),
        Section::Spare => Box::new(spare::App::embedded(ctx)),
        Section::Relay => Box::new(relay::App::embedded(ctx)),
        Section::Scout => Box::new(scout::App::embedded(
            ctx,
            std::sync::Arc::new(crate::source::Apps),
        )),
        Section::Lookout => Box::new(lookout::App::embedded(ctx)),
        Section::Seatbelt => Box::new(seatbelt::App::embedded(ctx)),
    }
}

/// The apps each describe their menus with a type of their own, alike field for field; the
/// menu bar takes Redline's.
macro_rules! menus_from {
    ($name:ident, $app:ident) => {
        fn $name(menus: Vec<$app::Menu>) -> Vec<redline::Menu> {
            fn convert(item: $app::MenuItem) -> redline::MenuItem {
                match item {
                    $app::MenuItem::Action {
                        id,
                        label,
                        enabled,
                        checked,
                        shortcut,
                    } => redline::MenuItem::Action {
                        id,
                        label,
                        enabled,
                        checked,
                        shortcut,
                    },
                    $app::MenuItem::Submenu(menu) => redline::MenuItem::Submenu(redline::Menu {
                        title: menu.title,
                        items: menu.items.into_iter().map(convert).collect(),
                    }),
                    $app::MenuItem::Separator => redline::MenuItem::Separator,
                }
            }
            menus
                .into_iter()
                .map(|menu| redline::Menu {
                    title: menu.title,
                    items: menu.items.into_iter().map(convert).collect(),
                })
                .collect()
        }
    };
}
menus_from!(rustdu_menus, rustdu);
menus_from!(hangar_menus, hangar);
menus_from!(ignition_menus, ignition);
menus_from!(spare_menus, spare);
menus_from!(relay_menus, relay);
menus_from!(scout_menus, scout);
menus_from!(lookout_menus, lookout);
menus_from!(seatbelt_menus, seatbelt);

/// A link a module raised: the protocol names every kind of link in the suite.
impl From<crate::module::Link> for Jump {
    fn from(link: crate::module::Link) -> Self {
        use crate::module::Link;
        match link {
            Link::DiskUsage(folder) => Jump::Disk(folder),
            Link::Processes(folder) => Jump::Processes(folder),
            Link::Process(pid) => Jump::Process(pid),
            Link::Project(folder) => Jump::Project(folder),
            Link::Backup(folder) => Jump::Backup(folder),
            Link::ContainProcess(pid) => Jump::Contain(Contain::Process(pid)),
            Link::ContainFile(file) => Jump::Contain(Contain::File(file)),
            Link::ContainAddress(address) => Jump::Contain(Contain::Address(address)),
        }
    }
}

impl Jump {
    /// What a jump asks of a module: a folder, a process or a search. Contain takes a file as a
    /// folder and an address as a search.
    pub fn request(self) -> crate::module::Request {
        use crate::module::Request;
        match self {
            Jump::Disk(folder)
            | Jump::Processes(folder)
            | Jump::Project(folder)
            | Jump::Backup(folder) => Request::Folder(folder),
            Jump::Process(pid) => Request::Pid(pid),
            Jump::Search(_, text) => Request::Search(text),
            Jump::Contain(Contain::Process(pid)) => Request::Pid(pid),
            Jump::Contain(Contain::File(file)) => Request::Folder(file),
            Jump::Contain(Contain::Address(address)) => Request::Search(address),
        }
    }
}

impl From<redline::Link> for Jump {
    fn from(link: redline::Link) -> Self {
        match link {
            redline::Link::DiskUsage(folder) => Jump::Disk(folder),
            redline::Link::Project(folder) => Jump::Project(folder),
            redline::Link::ContainProcess(pid) => Jump::Contain(Contain::Process(pid)),
        }
    }
}

impl From<rustdu::Link> for Jump {
    fn from(link: rustdu::Link) -> Self {
        match link {
            rustdu::Link::Processes(folder) => Jump::Processes(folder),
            rustdu::Link::Project(folder) => Jump::Project(folder),
        }
    }
}

impl From<hangar::Link> for Jump {
    fn from(link: hangar::Link) -> Self {
        match link {
            hangar::Link::DiskUsage(folder) => Jump::Disk(folder),
            hangar::Link::Processes(folder) => Jump::Processes(folder),
        }
    }
}

impl From<ignition::Link> for Jump {
    fn from(link: ignition::Link) -> Self {
        match link {
            ignition::Link::Process(pid) => Jump::Process(pid),
            ignition::Link::DiskUsage(folder) => Jump::Disk(folder),
        }
    }
}

impl From<spare::Link> for Jump {
    fn from(link: spare::Link) -> Self {
        match link {
            spare::Link::DiskUsage(folder) => Jump::Disk(folder),
            spare::Link::Project(folder) => Jump::Project(folder),
        }
    }
}

impl From<relay::Link> for Jump {
    fn from(link: relay::Link) -> Self {
        match link {
            relay::Link::Process(pid) => Jump::Process(pid),
            relay::Link::ContainProcess(pid) => Jump::Contain(Contain::Process(pid)),
            relay::Link::ContainAddress(address) => Jump::Contain(Contain::Address(address)),
        }
    }
}

/// Lookout raises no links: what it shows lives on another machine, where the Mac's apps cannot follow.
impl From<lookout::Link> for Jump {
    fn from(link: lookout::Link) -> Self {
        match link {}
    }
}

impl From<seatbelt::Link> for Jump {
    fn from(link: seatbelt::Link) -> Self {
        match link {
            seatbelt::Link::Startup(name) => Jump::Search(Section::Ignition, name),
            seatbelt::Link::Network(name) => Jump::Search(Section::Relay, name),
        }
    }
}

impl From<scout::Link> for Jump {
    fn from(link: scout::Link) -> Self {
        match link {
            scout::Link::Process(pid) => Jump::Process(pid),
            scout::Link::Startup(name) => Jump::Search(Section::Ignition, name),
            scout::Link::Network(name) => Jump::Search(Section::Relay, name),
            scout::Link::ContainProcess(pid) => Jump::Contain(Contain::Process(pid)),
            scout::Link::ContainFile(file) => Jump::Contain(Contain::File(file)),
            scout::Link::ContainAddress(address) => Jump::Contain(Contain::Address(address)),
        }
    }
}

impl Part for redline::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        redline::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        redline::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        redline::App::menus(self)
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        redline::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        match jump {
            Jump::Processes(folder) => self.show_folder(folder),
            Jump::Process(pid) => self.show_pid(pid),
            _ => {}
        }
    }
}

impl Part for rustdu::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        rustdu::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        rustdu::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        rustdu_menus(rustdu::App::menus(self))
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        rustdu::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        if let Jump::Disk(folder) = jump {
            self.open_folder(folder);
        }
    }
}

impl Part for hangar::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        hangar::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        hangar::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        hangar_menus(hangar::App::menus(self))
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        hangar::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        if let Jump::Project(folder) = jump {
            self.open_project(&folder);
        }
    }
}

impl Part for ignition::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        ignition::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        ignition::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        ignition_menus(ignition::App::menus(self))
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        ignition::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        if let Jump::Search(_, text) = jump {
            self.show_search(&text);
        }
    }
}

impl Part for spare::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        spare::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        spare::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        spare_menus(spare::App::menus(self))
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        spare::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        match jump {
            Jump::Backup(folder) => self.show_folder(folder),
            Jump::Search(_, text) => self.show_search(&text),
            _ => {}
        }
    }
}

impl Part for relay::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        relay::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        relay::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        relay_menus(relay::App::menus(self))
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        relay::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        if let Jump::Search(_, text) = jump {
            self.show_search(&text);
        }
    }
}

impl Part for scout::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        scout::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        scout::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        scout_menus(scout::App::menus(self))
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        scout::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        if let Jump::Search(_, text) = jump {
            self.show_search(&text);
        }
    }
}

impl Part for lookout::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        lookout::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        lookout::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        lookout_menus(lookout::App::menus(self))
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        lookout::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        if let Jump::Search(_, text) = jump {
            self.show_search(&text);
        }
    }
}

impl Part for seatbelt::App {
    fn logic(&mut self, ctx: &egui::Context, active: bool) {
        seatbelt::App::logic(self, ctx, active);
    }
    fn ui(&mut self, ui: &mut egui::Ui) {
        seatbelt::App::ui(self, ui);
    }
    fn menus(&self) -> Vec<redline::Menu> {
        seatbelt_menus(seatbelt::App::menus(self))
    }
    fn menu_action(&mut self, ctx: &egui::Context, id: &str) {
        seatbelt::App::menu_action(self, ctx, id);
    }
    fn take_jumps(&mut self) -> Vec<Jump> {
        self.take_links().into_iter().map(Jump::from).collect()
    }
    fn open(&mut self, jump: Jump) {
        if let Jump::Search(_, text) = jump {
            self.show_search(&text);
        }
    }
}
