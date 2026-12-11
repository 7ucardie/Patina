//! Patina: Redline, RustDU and Hangar in one window. Each app draws its own section; what
//! Patina adds is the way from one to the other with the folder you were looking at.

#[cfg(not(target_os = "macos"))]
compile_error!("Patina includes Redline, which reads macOS process APIs: it only builds on macOS.");

mod external;
mod settings;
mod theme;

use eframe::egui;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, channel};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Section {
    Redline,
    RustDu,
    Hangar,
}

impl Section {
    const ALL: [Section; 3] = [Section::Redline, Section::RustDu, Section::Hangar];

    fn name(self) -> &'static str {
        match self {
            Section::Redline => "Redline",
            Section::RustDu => "RustDU",
            Section::Hangar => "Hangar",
        }
    }

    fn about(self) -> &'static str {
        match self {
            Section::Redline => "Processes: what is running and what it is doing",
            Section::RustDu => "Disk: where the space went",
            Section::Hangar => "Projects: every AI coding project on this machine",
        }
    }

    fn icon(self) -> usize {
        Section::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    fn parse(text: &str) -> Option<Section> {
        Section::ALL
            .into_iter()
            .find(|s| s.name().eq_ignore_ascii_case(text))
    }
}

/// A request to show a folder in another section, whichever app it came from.
#[derive(Debug, PartialEq)]
enum Jump {
    Disk(PathBuf),
    Processes(PathBuf),
    Project(PathBuf),
}

impl Jump {
    fn section(&self) -> Section {
        match self {
            Jump::Disk(_) => Section::RustDu,
            Jump::Processes(_) => Section::Redline,
            Jump::Project(_) => Section::Hangar,
        }
    }
}

impl From<redline::Link> for Jump {
    fn from(link: redline::Link) -> Self {
        match link {
            redline::Link::DiskUsage(folder) => Jump::Disk(folder),
            redline::Link::Project(folder) => Jump::Project(folder),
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

/// The three apps each describe their menus with a type of their own, alike field for
/// field; the menu bar takes Redline's.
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

/// One place in the rail: a built-in section, or an app added from GitHub by `owner/name`.
#[derive(Clone, Debug, PartialEq)]
enum Entry {
    Built(Section),
    Added(String),
}

/// The rail as it was saved: `redline, rustdu, github:owner/name`. A built-in section that
/// is not named is hidden; with none named at all, the three are back.
fn parse_rail(text: Option<&str>) -> Vec<Entry> {
    let mut rail: Vec<Entry> = Vec::new();
    for word in text.unwrap_or_default().split(',').map(str::trim) {
        let entry = match word.strip_prefix("github:") {
            Some(repo) => external::parse_repo(repo).map(|(o, n)| Entry::Added(format!("{o}/{n}"))),
            None => Section::parse(word).map(Entry::Built),
        };
        if let Some(entry) = entry.filter(|e| !rail.contains(e)) {
            rail.push(entry);
        }
    }
    if !rail.iter().any(|e| matches!(e, Entry::Built(_))) {
        rail.splice(0..0, Section::ALL.map(Entry::Built));
    }
    rail
}

fn format_rail(rail: &[Entry]) -> String {
    rail.iter()
        .map(|entry| match entry {
            Entry::Built(section) => section.name().to_lowercase(),
            Entry::Added(repo) => format!("github:{repo}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// An added app and its icon, if it has one.
struct Added {
    info: external::Installed,
    icon: Option<egui::TextureHandle>,
}

/// What a click in the rail or the Apps window asks for; applied after drawing.
enum Edit {
    Show(Section),
    Hide(Section),
    Move(usize, bool),
    Open(String),
    Reveal(String),
    Update(String),
    AskRemove(String),
    Remove(String),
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

struct Suite {
    section: Section,
    titled: Option<Section>,
    // Each app starts the first time its section is opened, so one that is never looked at
    // runs no threads and reads nothing.
    redline: Option<redline::App>,
    rustdu: Option<rustdu::App>,
    hangar: Option<hangar::App>,
    icons: [egui::TextureHandle; 3],
    themes: theme::Themes,
    theme_open: bool,
    settings: settings::Settings,
    rail: Vec<Entry>,
    added: Vec<Added>,
    apps_open: bool,
    add_text: String,
    /// The download under way: the repository, and where its result arrives.
    adding: Option<(String, Receiver<Result<external::Installed, String>>)>,
    add_status: Option<String>,
    confirm_remove: Option<String>,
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
        let settings = settings::Settings::load();
        let mut suite = Suite {
            section,
            titled: None,
            redline: None,
            rustdu: None,
            hangar: None,
            icons: [
                icon("redline", include_bytes!("../assets/redline.png")),
                icon("rustdu", include_bytes!("../assets/rustdu.png")),
                icon("hangar", include_bytes!("../assets/hangar.png")),
            ],
            themes: theme::Themes::load(settings.get("theme")),
            theme_open: false,
            rail: Vec::new(),
            added: Vec::new(),
            apps_open: false,
            add_text: String::new(),
            adding: None,
            add_status: None,
            confirm_remove: None,
            bar: redline::menu::Native::new(ctx),
            settings,
        };
        let dir = settings::dir();
        for entry in parse_rail(suite.settings.get("rail")) {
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
            };
            if found {
                suite.rail.push(entry);
            }
        }
        // The section asked for on the command line is shown even if it was hidden.
        if !suite.rail.contains(&Entry::Built(section)) {
            suite.rail.push(Entry::Built(section));
        }
        if let Some(folder) = folder {
            suite.go(
                ctx,
                match section {
                    Section::Redline => Jump::Processes(folder),
                    Section::RustDu => Jump::Disk(folder),
                    Section::Hangar => Jump::Project(folder),
                },
            );
        }
        suite
    }

    /// Open the section a jump belongs to and hand it the folder.
    fn go(&mut self, ctx: &egui::Context, jump: Jump) {
        self.section = jump.section();
        match jump {
            Jump::Disk(folder) => self
                .rustdu
                .get_or_insert_with(|| rustdu::App::embedded(ctx))
                .open_folder(folder),
            Jump::Processes(folder) => self
                .redline
                .get_or_insert_with(|| redline::App::embedded(ctx))
                .show_folder(folder),
            Jump::Project(folder) => self
                .hangar
                .get_or_insert_with(|| hangar::App::embedded(ctx))
                .open_project(&folder),
        }
    }

    fn rail(&mut self, ui: &mut egui::Ui, edits: &mut Vec<Edit>) {
        const WIDTH: f32 = 68.0;
        egui::Panel::left("patina-rail")
            .exact_size(WIDTH)
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(6.0);
                for entry in &self.rail {
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 62.0),
                        egui::Sense::click(),
                    );
                    let added = match entry {
                        Entry::Built(_) => None,
                        Entry::Added(repo) => self.added.iter().find(|a| &a.info.repo == repo),
                    };
                    let (name, icon, selected) = match (entry, added) {
                        (Entry::Built(s), _) => {
                            (s.name(), Some(&self.icons[s.icon()]), self.section == *s)
                        }
                        (_, Some(a)) => (a.info.name.as_str(), a.icon.as_ref(), false),
                        (_, None) => continue,
                    };
                    if selected || response.hovered() {
                        let fill = if selected {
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
                    match icon {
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
                    let color = if selected {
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

                    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                    match (entry, added) {
                        (Entry::Built(section), _) => {
                            let section = *section;
                            let response = response.on_hover_text(format!(
                                "{}  (⌘{})",
                                section.about(),
                                section.icon() + 1
                            ));
                            if response.clicked() {
                                self.section = section;
                            }
                            response.context_menu(|ui| {
                                if ui.button(format!("Hide {}", section.name())).clicked() {
                                    edits.push(Edit::Hide(section));
                                    ui.close();
                                }
                                if ui.button("Apps…").clicked() {
                                    self.apps_open = true;
                                    ui.close();
                                }
                            });
                        }
                        (_, Some(a)) => {
                            let repo = a.info.repo.clone();
                            let response = response.on_hover_text(format!(
                                "{} {}\ngithub.com/{repo}\nOpens in a window of its own",
                                a.info.name, a.info.tag
                            ));
                            if response.clicked() {
                                edits.push(Edit::Open(repo.clone()));
                            }
                            response.context_menu(|ui| {
                                for (label, edit) in [
                                    ("Open", Edit::Open(repo.clone())),
                                    ("Show in Finder", Edit::Reveal(repo.clone())),
                                    ("Update to the Latest Release", Edit::Update(repo.clone())),
                                    ("Remove…", Edit::AskRemove(repo.clone())),
                                ] {
                                    if ui.button(label).clicked() {
                                        edits.push(edit);
                                        ui.close();
                                    }
                                }
                            });
                        }
                        _ => {}
                    }
                    ui.add_space(2.0);
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                    if ui
                        .selectable_label(self.theme_open, egui::RichText::new("Theme").size(11.0))
                        .on_hover_text("Light, dark, or colors of your own")
                        .clicked()
                    {
                        self.theme_open = !self.theme_open;
                    }
                    if ui
                        .selectable_label(self.apps_open, egui::RichText::new("Apps").size(11.0))
                        .on_hover_text("Show, hide and order the apps here, or add one from GitHub")
                        .clicked()
                    {
                        self.apps_open = !self.apps_open;
                    }
                });
            });
    }

    /// The Apps window: what is in the rail and in which order, and adding from GitHub.
    fn apps_window(&mut self, ctx: &egui::Context, edits: &mut Vec<Edit>) {
        let mut open = self.apps_open;
        egui::Window::new("Apps")
            .id(egui::Id::unique("patina-apps"))
            .open(&mut open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                let built = self
                    .rail
                    .iter()
                    .filter(|e| matches!(e, Entry::Built(_)))
                    .count();
                egui::Grid::new("patina-apps-rail").num_columns(3).show(ui, |ui| {
                    for (i, entry) in self.rail.iter().enumerate() {
                        let repo = match entry {
                            Entry::Built(section) => {
                                ui.label(section.name());
                                None
                            }
                            Entry::Added(repo) => {
                                let name = self
                                    .added
                                    .iter()
                                    .find(|a| &a.info.repo == repo)
                                    .map(|a| format!("{} {}", a.info.name, a.info.tag));
                                ui.label(name.unwrap_or_else(|| repo.clone()))
                                    .on_hover_text(format!("github.com/{repo}"));
                                Some(repo)
                            }
                        };
                        ui.horizontal(|ui| {
                            if ui.add_enabled(i > 0, egui::Button::new("▲")).clicked() {
                                edits.push(Edit::Move(i, true));
                            }
                            let last = i + 1 == self.rail.len();
                            if ui.add_enabled(!last, egui::Button::new("▼")).clicked() {
                                edits.push(Edit::Move(i, false));
                            }
                        });
                        ui.horizontal(|ui| match (entry, repo) {
                            (Entry::Built(section), _) => {
                                // The window needs something to show.
                                let hide = ui
                                    .add_enabled(built > 1, egui::Button::new("Hide"))
                                    .on_disabled_hover_text("One built-in app stays");
                                if hide.clicked() {
                                    edits.push(Edit::Hide(*section));
                                }
                            }
                            (_, Some(repo)) if self.confirm_remove.as_ref() == Some(repo) => {
                                if ui.button("Remove and delete it").clicked() {
                                    edits.push(Edit::Remove(repo.clone()));
                                }
                                if ui.button("Keep").clicked() {
                                    self.confirm_remove = None;
                                }
                            }
                            (_, Some(repo)) => {
                                if ui.button("Update").clicked() {
                                    edits.push(Edit::Update(repo.clone()));
                                }
                                if ui.button("Remove…").clicked() {
                                    edits.push(Edit::AskRemove(repo.clone()));
                                }
                            }
                            _ => {}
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
                ui.strong("Add from GitHub");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.add_text)
                            .hint_text("owner/name or a github.com link")
                            .desired_width(230.0),
                    );
                    let repo = external::parse_repo(&self.add_text);
                    let busy = self.adding.is_some();
                    let add = ui
                        .add_enabled(repo.is_some() && !busy, egui::Button::new("Add"))
                        .on_hover_text("Downloads the latest macOS release of that repository");
                    if let Some((owner, name)) = repo.filter(|_| add.clicked()) {
                        edits.push(Edit::Update(format!("{owner}/{name}")));
                        self.add_text.clear();
                    }
                });
                if let Some((repo, _)) = &self.adding {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(format!("Downloading {repo}…"));
                    });
                } else if let Some(status) = &self.add_status {
                    ui.label(status);
                }
                ui.weak(
                    "An added app opens in a window of its own. macOS checks it the first time it opens, as for any download.",
                );
            });
        self.apps_open = open;
    }

    fn edit(&mut self, ctx: &egui::Context, edit: Edit) {
        let app_of = |added: &[Added], repo: &str| {
            added
                .iter()
                .find(|a| a.info.repo == repo)
                .map(|a| a.info.app.clone())
        };
        match edit {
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
                    let _ = std::process::Command::new("/usr/bin/open")
                        .arg("-R")
                        .arg(app)
                        .spawn();
                }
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
        }
    }

    /// The menu bar: Patina's own items, the menus of the app on screen, and the sections.
    fn menus(&self) -> Vec<redline::Menu> {
        use redline::MenuItem;
        let mut menus = vec![redline::Menu {
            title: "Patina".to_string(),
            items: vec![
                MenuItem::action("patina.apps", "Apps…"),
                MenuItem::action("patina.theme", "Theme…"),
            ],
        }];
        menus.extend(
            match self.section {
                Section::Redline => self.redline.as_ref().map(|a| a.menus()),
                Section::RustDu => self.rustdu.as_ref().map(|a| rustdu_menus(a.menus())),
                Section::Hangar => self.hangar.as_ref().map(|a| hangar_menus(a.menus())),
            }
            .unwrap_or_default(),
        );
        let go = Section::ALL
            .into_iter()
            .zip([egui::Key::Num1, egui::Key::Num2, egui::Key::Num3])
            .filter(|(section, _)| self.rail.contains(&Entry::Built(*section)))
            .map(|(section, key)| {
                MenuItem::action(&format!("patina.go.{}", section.name()), section.name())
                    .checked(self.section == section)
                    .shortcut(egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key))
            })
            .collect();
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
            Some("apps") => self.apps_open = true,
            Some("theme") => self.theme_open = true,
            Some(go) => {
                if let Some(section) = go.strip_prefix("go.").and_then(Section::parse) {
                    self.section = section;
                }
            }
            // Anything else belongs to the app whose menus are showing.
            None => match self.section {
                Section::Redline => {
                    if let Some(app) = &mut self.redline {
                        app.menu_action(ctx, id);
                    }
                }
                Section::RustDu => {
                    if let Some(app) = &mut self.rustdu {
                        app.menu_action(ctx, id);
                    }
                }
                Section::Hangar => {
                    if let Some(app) = &mut self.hangar {
                        app.menu_action(ctx, id);
                    }
                }
            },
        }
    }

    /// Takes in a finished download and keeps the saved rail and section in step.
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
        if !self.rail.contains(&Entry::Built(self.section))
            && let Some(Entry::Built(first)) =
                self.rail.iter().find(|e| matches!(e, Entry::Built(_)))
        {
            self.section = *first;
        }
        let rail = format_rail(&self.rail);
        self.settings.set("rail", &rail);
        let theme = self.themes.chosen().to_string();
        self.settings.set("theme", &theme);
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
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.themes.apply(ctx);
        self.housekeeping(ctx);
        for id in self.bar.clicked() {
            self.menu_action(ctx, &id);
        }
        for (key, section) in [egui::Key::Num1, egui::Key::Num2, egui::Key::Num3]
            .into_iter()
            .zip(Section::ALL)
        {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, key))
                && self.rail.contains(&Entry::Built(section))
            {
                self.section = section;
            }
        }
        match self.section {
            Section::Redline if self.redline.is_none() => {
                self.redline = Some(redline::App::embedded(ctx));
            }
            Section::RustDu if self.rustdu.is_none() => {
                self.rustdu = Some(rustdu::App::embedded(ctx));
            }
            Section::Hangar if self.hangar.is_none() => {
                self.hangar = Some(hangar::App::embedded(ctx));
            }
            _ => {}
        }

        // Every started app keeps receiving its background results, so a scan started in one
        // section finishes while another is on screen.
        let mut jumps: Vec<Jump> = Vec::new();
        if let Some(app) = &mut self.redline {
            app.logic(ctx, self.section == Section::Redline);
            jumps.extend(app.take_links().into_iter().map(Jump::from));
        }
        if let Some(app) = &mut self.rustdu {
            app.logic(ctx, self.section == Section::RustDu);
            jumps.extend(app.take_links().into_iter().map(Jump::from));
        }
        if let Some(app) = &mut self.hangar {
            app.logic(ctx, self.section == Section::Hangar);
            jumps.extend(app.take_links().into_iter().map(Jump::from));
        }
        for jump in jumps {
            self.go(ctx, jump);
        }

        let menus = self.menus();
        self.bar.set("Patina", &menus);

        if self.titled != Some(self.section) {
            self.titled = Some(self.section);
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
                "Patina · {}",
                self.section.name()
            )));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut edits: Vec<Edit> = Vec::new();
        self.rail(ui, &mut edits);
        if self.theme_open {
            self.themes.window(&ctx, &mut self.theme_open);
        }
        if self.apps_open {
            self.apps_window(&ctx, &mut edits);
        }
        for edit in edits {
            self.edit(&ctx, edit);
        }
        // The apps name their panels alike ("top", "inspector"); the section keeps the sizes
        // the user gave them apart.
        ui.push_id(self.section.name(), |ui| match self.section {
            Section::Redline => {
                if let Some(app) = &mut self.redline {
                    app.ui(ui);
                }
            }
            Section::RustDu => {
                if let Some(app) = &mut self.rustdu {
                    app.ui(ui);
                }
            }
            Section::Hangar => {
                if let Some(app) = &mut self.hangar {
                    app.ui(ui);
                }
            }
        });
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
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
        ];
        for (jump, section) in cases {
            assert_eq!(jump.section(), section, "{jump:?}");
        }
        assert_eq!(
            Jump::from(hangar::Link::DiskUsage(folder())),
            Jump::Disk(folder())
        );
    }

    #[test]
    fn the_rail_is_saved_and_read_back() {
        let rail = parse_rail(Some(
            "hangar, github:7ucardie/RustDU, redline, hangar, nonsense, github:bad",
        ));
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
        assert_eq!(parse_rail(Some(&format_rail(&rail))), rail);
        assert_eq!(parse_rail(None), Section::ALL.map(Entry::Built));
        // Only added apps: the built-in ones come back, the window needs something to show.
        assert_eq!(parse_rail(Some("github:a/b")).len(), 4);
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
