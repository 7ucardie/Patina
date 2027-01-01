//! Themes: the built-in ones, the ones that ship with Patina, and the user's own, each a small
//! text file. Patina owns the look of the window; the three apps draw with what is set here.

use eframe::egui::{self, Color32};
use std::path::{Path, PathBuf};

/// Follows the light or dark setting of macOS.
const SYSTEM: &str = "Auto";
const LIGHT: &str = "Light";
const DARK: &str = "Dark";

/// Themes that ship with Patina. They cannot be edited, only copied.
const BUNDLED: [(&str, &str); 3] = [
    ("Mint", include_str!("../themes/mint.theme")),
    ("Paper", include_str!("../themes/paper.theme")),
    ("Contrast", include_str!("../themes/contrast.theme")),
];

/// Put in an empty themes folder when it is shown, so there is a file to start from that explains
/// every key.
const EXAMPLE: (&str, &str) = ("Example", include_str!("../themes/example.theme"));

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub name: String,
    /// Which of egui's two looks the colors are laid over: it decides shadows and the shades
    /// that are not named in the file.
    pub dark: bool,
    pub background: Color32,
    /// Text fields and the stripes of tables.
    pub surface: Color32,
    pub text: Color32,
    /// Selection and links.
    pub accent: Color32,
    /// Lines between panels and around widgets; derived from background and text when absent.
    pub border: Option<Color32>,
}

fn hex(text: &str) -> Option<Color32> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 || !digits.is_ascii() {
        return None;
    }
    let part = |i: usize| u8::from_str_radix(&digits[i..i + 2], 16).ok();
    Some(Color32::from_rgb(part(0)?, part(2)?, part(4)?))
}

fn to_hex(c: Color32) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r(), c.g(), c.b())
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let ch = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    Color32::from_rgb(ch(a.r(), b.r()), ch(a.g(), b.g()), ch(a.b(), b.b()))
}

/// How far two colors are apart, as WCAG counts it: 1 is the same, 21 is black on white.
fn contrast(a: Color32, b: Color32) -> f32 {
    let light = |c: Color32| {
        let c = egui::Rgba::from(c);
        0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b() + 0.05
    };
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}

/// What WCAG asks for text of this size.
const READABLE: f32 = 4.5;

/// egui's own look, with text that can be read: its dark one has text at 4.8 and the quiet text, which
/// the apps use for most of a table, at 2.6.
fn stock_visuals(dark: bool) -> egui::Visuals {
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    if dark {
        v.widgets.noninteractive.fg_stroke.color = Color32::from_gray(190);
    }
    readable(&mut v);
    v
}

/// Quiet text as quiet as it can be and still be read, also on the stripe of a table.
fn readable(v: &mut egui::Visuals) {
    let text = v.text_color();
    let stripe = mix(v.panel_fill, text, 0.04);
    v.weak_text_color = (12..20)
        .map(|step| mix(stripe, text, step as f32 / 20.0))
        .find(|weak| contrast(*weak, stripe) >= READABLE)
        .or(Some(text));
}

impl Theme {
    /// The colors egui itself uses for its dark or light look.
    fn stock(name: &str, dark: bool) -> Theme {
        let v = stock_visuals(dark);
        Theme {
            name: name.to_string(),
            dark,
            background: v.panel_fill,
            surface: v.extreme_bg_color,
            text: v.widgets.noninteractive.fg_stroke.color,
            accent: v.selection.bg_fill,
            border: None,
        }
    }

    /// A theme file: `key = value` lines, `#` starts a comment line. `base` is `dark` or
    /// `light`; `background`, `surface`, `text`, `accent` and `border` are `#rrggbb`. A color
    /// that is left out keeps the one of the base.
    pub fn parse(name: &str, text: &str) -> Result<Theme, String> {
        let mut base = None;
        let mut colors: Vec<(&str, Color32)> = Vec::new();
        for (n, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let at = |what: String| format!("line {}: {what}", n + 1);
            let (key, value) = line
                .split_once('=')
                .map(|(k, v)| (k.trim(), v.trim()))
                .ok_or_else(|| at("expected key = value".to_string()))?;
            match key {
                "base" => {
                    base = Some(match value {
                        "dark" => true,
                        "light" => false,
                        _ => return Err(at(format!("base is dark or light, not {value}"))),
                    })
                }
                "background" | "surface" | "text" | "accent" | "border" => {
                    let color = hex(value).ok_or_else(|| {
                        at(format!("{key} needs a color like #1a2b3c, not {value}"))
                    })?;
                    colors.push((key, color));
                }
                _ => return Err(at(format!("unknown key {key}"))),
            }
        }
        let mut theme = Theme::stock(name, base.unwrap_or(true));
        for (key, color) in colors {
            match key {
                "background" => theme.background = color,
                "surface" => theme.surface = color,
                "text" => theme.text = color,
                "accent" => theme.accent = color,
                _ => theme.border = Some(color),
            }
        }
        Ok(theme)
    }

    pub fn format(&self) -> String {
        let mut out = format!(
            "base       = {}\nbackground = {}\nsurface    = {}\ntext       = {}\naccent     = {}\n",
            if self.dark { "dark" } else { "light" },
            to_hex(self.background),
            to_hex(self.surface),
            to_hex(self.text),
            to_hex(self.accent),
        );
        if let Some(border) = self.border {
            out.push_str(&format!("border     = {}\n", to_hex(border)));
        }
        out
    }

    fn visuals(&self) -> egui::Visuals {
        let mut v = stock_visuals(self.dark);
        let (bg, text) = (self.background, self.text);
        let border = self.border.unwrap_or(mix(bg, text, 0.16));
        v.panel_fill = bg;
        v.window_fill = bg;
        v.window_stroke.color = border;
        v.extreme_bg_color = self.surface;
        v.faint_bg_color = mix(bg, text, 0.04);
        v.hyperlink_color = self.accent;
        // Text stays readable on the selection whatever the accent is.
        v.selection.bg_fill = mix(bg, self.accent, 0.45);
        v.selection.stroke.color = self.accent;
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = bg;
        w.noninteractive.weak_bg_fill = bg;
        w.noninteractive.bg_stroke.color = border;
        w.noninteractive.fg_stroke.color = mix(bg, text, 0.82);
        for (state, shade) in [
            (&mut w.inactive, 0.10),
            (&mut w.hovered, 0.18),
            (&mut w.active, 0.26),
            (&mut w.open, 0.14),
        ] {
            state.bg_fill = mix(bg, text, shade);
            state.weak_bg_fill = mix(bg, text, shade);
            state.fg_stroke.color = text;
        }
        w.inactive.bg_stroke.color = border;
        w.hovered.bg_stroke.color = mix(bg, text, 0.4);
        w.active.bg_stroke.color = self.accent;
        readable(&mut v);
        v
    }
}

/// A name is also a file name, so it is kept to what is safe as one.
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 40
        && name == name.trim()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
}

pub struct Themes {
    /// Where the user's themes and the choice are kept; None when there is no home folder.
    dir: Option<PathBuf>,
    selected: String,
    bundled: Vec<Theme>,
    user: Vec<Theme>,
    /// Theme files that could not be read, with the reason.
    problems: Vec<String>,
    new_name: String,
    applied: bool,
}

impl Themes {
    /// `chosen` is the theme that was in use last time.
    pub fn load(chosen: Option<&str>) -> Themes {
        let mut themes = Themes {
            dir: crate::settings::dir(),
            selected: SYSTEM.to_string(),
            bundled: BUNDLED
                .iter()
                .map(|(name, text)| Theme::parse(name, text).expect("bundled theme is valid"))
                .collect(),
            user: Vec::new(),
            problems: Vec::new(),
            new_name: String::new(),
            applied: false,
        };
        themes.read_files();
        if let Some(name) = chosen.filter(|name| themes.names().iter().any(|n| n == name)) {
            themes.selected = name.to_string();
        }
        themes
    }

    /// The theme in use, to remember for next time.
    pub fn chosen(&self) -> &str {
        &self.selected
    }

    fn folder(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|dir| dir.join("themes"))
    }

    fn read_files(&mut self) {
        self.user.clear();
        self.problems.clear();
        let Some(entries) = self.folder().and_then(|f| std::fs::read_dir(f).ok()) else {
            return;
        };
        for path in entries.flatten().map(|e| e.path()) {
            let name = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();
            if path.extension().and_then(|e| e.to_str()) != Some("theme") {
                continue;
            }
            if !valid_name(name) || self.is_built_in(name) {
                self.problems
                    .push(format!("{name}.theme: not a name a theme can have"));
                continue;
            }
            match std::fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|text| Theme::parse(name, &text))
            {
                Ok(theme) => self.user.push(theme),
                Err(why) => self.problems.push(format!("{name}.theme: {why}")),
            }
        }
        self.user.sort_by_key(|t| t.name.to_lowercase());
    }

    fn is_built_in(&self, name: &str) -> bool {
        [SYSTEM, LIGHT, DARK]
            .iter()
            .any(|n| n.eq_ignore_ascii_case(name))
            || self
                .bundled
                .iter()
                .any(|t| t.name.eq_ignore_ascii_case(name))
    }

    fn names(&self) -> Vec<String> {
        [SYSTEM, LIGHT, DARK]
            .into_iter()
            .map(str::to_string)
            .chain(
                self.bundled
                    .iter()
                    .chain(&self.user)
                    .map(|t| t.name.clone()),
            )
            .collect()
    }

    /// Writes the example into `folder` when it holds no theme yet; a folder with themes of the
    /// user's own is left as it is. True when the example was written.
    fn example_if_empty(folder: &Path) -> Result<bool, String> {
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let has_theme = std::fs::read_dir(folder)
            .map_err(|e| e.to_string())?
            .flatten()
            .any(|e| e.path().extension().and_then(|x| x.to_str()) == Some("theme"));
        if has_theme {
            return Ok(false);
        }
        write(&folder.join(format!("{}.theme", EXAMPLE.0)), EXAMPLE.1)?;
        Ok(true)
    }

    fn save_theme(&self, theme: &Theme) -> Result<(), String> {
        let folder = self.folder().ok_or("there is no home folder")?;
        std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        write(
            &folder.join(format!("{}.theme", theme.name)),
            &theme.format(),
        )
    }

    /// Sets the look of the whole window, once at start and after every change.
    pub fn apply(&mut self, ctx: &egui::Context) {
        if std::mem::replace(&mut self.applied, true) {
            return;
        }
        // Back to the stock colors first: a custom theme overwrites one of the two.
        ctx.set_visuals_of(egui::Theme::Dark, stock_visuals(true));
        ctx.set_visuals_of(egui::Theme::Light, stock_visuals(false));
        match self.selected.as_str() {
            SYSTEM => ctx.set_theme(egui::ThemePreference::System),
            LIGHT => ctx.set_theme(egui::ThemePreference::Light),
            DARK => ctx.set_theme(egui::ThemePreference::Dark),
            name => {
                let Some(theme) = self
                    .bundled
                    .iter()
                    .chain(&self.user)
                    .find(|t| t.name == name)
                else {
                    return;
                };
                let side = if theme.dark {
                    egui::Theme::Dark
                } else {
                    egui::Theme::Light
                };
                ctx.set_visuals_of(side, theme.visuals());
                ctx.set_theme(side);
            }
        }
    }

    fn select(&mut self, name: String) {
        self.selected = name;
        self.applied = false;
    }

    /// The colors on screen now, as the start of a new theme.
    fn current(&self, ctx: &egui::Context, name: &str) -> Theme {
        let mut theme = match self
            .bundled
            .iter()
            .chain(&self.user)
            .find(|t| t.name == self.selected)
        {
            Some(theme) => theme.clone(),
            None => Theme::stock(name, ctx.global_style().visuals.dark_mode),
        };
        theme.name = name.to_string();
        theme
    }

    /// The theme window: choose one, change your own, make a new one.
    pub fn window(&mut self, ctx: &egui::Context, open: &mut bool) {
        egui::Window::new("Theme")
            .id(egui::Id::unique("patina-theme"))
            .open(open)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                let system = 3 + self.bundled.len();
                for (i, name) in self.names().into_iter().enumerate() {
                    if i == 0 {
                        ui.strong("System");
                    } else if i == system {
                        ui.separator();
                        ui.strong("User");
                    }
                    if ui.radio(self.selected == name, &name).clicked() {
                        self.select(name);
                    }
                }
                if self.user.is_empty() {
                    ui.separator();
                    ui.strong("User");
                    ui.weak("None yet. Name one below to add it.");
                }
                ui.separator();
                let own = self.user.iter().position(|t| t.name == self.selected);
                if let Some(i) = own {
                    let mut theme = self.user[i].clone();
                    egui::Grid::new("patina-theme-colors")
                        .num_columns(2)
                        .show(ui, |ui| {
                            ui.label("Base");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut theme.dark, true, "Dark");
                                ui.radio_value(&mut theme.dark, false, "Light");
                            });
                            ui.end_row();
                            for (label, color) in [
                                ("Background", &mut theme.background),
                                ("Surface", &mut theme.surface),
                                ("Text", &mut theme.text),
                                ("Accent", &mut theme.accent),
                            ] {
                                ui.label(label);
                                ui.color_edit_button_srgba(color);
                                ui.end_row();
                            }
                            ui.label("Border");
                            ui.horizontal(|ui| {
                                let mut own = theme.border.is_some();
                                ui.checkbox(&mut own, "");
                                match (own, &mut theme.border) {
                                    (true, Some(color)) => {
                                        ui.color_edit_button_srgba(color);
                                    }
                                    (true, border) => {
                                        *border = Some(mix(theme.background, theme.text, 0.16));
                                    }
                                    (false, border) => {
                                        *border = None;
                                        ui.weak("from background and text");
                                    }
                                }
                            });
                            ui.end_row();
                        });
                    if theme != self.user[i] {
                        // The picker can give a transparent color; a theme file has none.
                        for c in [
                            &mut theme.background,
                            &mut theme.surface,
                            &mut theme.text,
                            &mut theme.accent,
                        ] {
                            *c = Color32::from_rgb(c.r(), c.g(), c.b());
                        }
                        if let Err(why) = self.save_theme(&theme) {
                            self.problems = vec![format!("{}: {why}", theme.name)];
                        }
                        self.user[i] = theme;
                        self.applied = false;
                    }
                    if ui.button("Delete this theme").clicked() {
                        let name = self.user.remove(i).name;
                        if let Some(folder) = self.folder() {
                            let _ = std::fs::remove_file(folder.join(format!("{name}.theme")));
                        }
                        self.select(SYSTEM.to_string());
                    }
                } else {
                    ui.weak("System themes cannot be changed. Add one of your own below.");
                }
                ui.separator();
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.new_name)
                            .hint_text("Name of your theme")
                            .desired_width(170.0),
                    );
                    let name = self.new_name.trim().to_string();
                    let free = valid_name(&name)
                        && !self.is_built_in(&name)
                        && !self.user.iter().any(|t| t.name.eq_ignore_ascii_case(&name));
                    let add = ui
                        .add_enabled(free, egui::Button::new("Add from current"))
                        .on_disabled_hover_text(
                            "A new name of letters, digits, spaces, - and _, at most 40 long",
                        );
                    if add.clicked() {
                        let theme = self.current(ctx, &name);
                        match self.save_theme(&theme) {
                            Ok(()) => {
                                self.user.push(theme);
                                self.user.sort_by_key(|t| t.name.to_lowercase());
                                self.new_name.clear();
                                self.select(name);
                            }
                            Err(why) => self.problems = vec![format!("{name}: {why}")],
                        }
                    }
                });
                if let Some(folder) = self.folder() {
                    ui.horizontal(|ui| {
                        if ui
                            .button("Show theme files")
                            .on_hover_text(folder.display().to_string())
                            .clicked()
                        {
                            match Themes::example_if_empty(&folder) {
                                Ok(true) => self.read_files(),
                                Ok(false) => {}
                                Err(why) => self.problems = vec![format!("{}: {why}", EXAMPLE.0)],
                            }
                            let _ = std::process::Command::new("/usr/bin/open")
                                .arg(&folder)
                                .spawn();
                        }
                        if ui
                            .button("Reload")
                            .on_hover_text("Read the theme files again after editing them")
                            .clicked()
                        {
                            self.read_files();
                            if !self.names().contains(&self.selected) {
                                self.select(SYSTEM.to_string());
                            }
                            self.applied = false;
                        }
                    });
                }
                for problem in &self.problems {
                    ui.colored_label(ui.visuals().error_fg_color, problem);
                }
            });
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    std::fs::write(path, text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_theme_file_is_read_and_written_back_the_same() {
        let text = "# mine\nbase = light\nbackground = #FAFAF7\n\nsurface=#ffffff\ntext = #202124\naccent = #0b57d0\nborder = #d0d0d0\n";
        let theme = Theme::parse("Paper", text).unwrap();
        assert!(!theme.dark);
        assert_eq!(theme.background, Color32::from_rgb(0xfa, 0xfa, 0xf7));
        assert_eq!(theme.border, Some(Color32::from_rgb(0xd0, 0xd0, 0xd0)));
        assert_eq!(Theme::parse("Paper", &theme.format()).unwrap(), theme);
    }

    #[test]
    fn what_a_file_leaves_out_comes_from_its_base() {
        let theme = Theme::parse("Mint", "accent = #4aeabc").unwrap();
        assert!(theme.dark);
        assert_eq!(theme.background, egui::Visuals::dark().panel_fill);
        assert_eq!(theme.accent, Color32::from_rgb(0x4a, 0xea, 0xbc));
        assert_eq!(theme.border, None);
    }

    #[test]
    fn text_can_be_read_in_every_theme_that_ships() {
        let mut looks = vec![
            (DARK.to_string(), stock_visuals(true)),
            (LIGHT.to_string(), stock_visuals(false)),
        ];
        for (name, text) in BUNDLED {
            looks.push((name.into(), Theme::parse(name, text).unwrap().visuals()));
        }
        for (name, v) in looks {
            let stripe = mix(v.panel_fill, v.text_color(), 0.04);
            for bg in [v.panel_fill, stripe] {
                let (text, weak) = (
                    contrast(v.text_color(), bg),
                    contrast(v.weak_text_color(), bg),
                );
                assert!(weak >= READABLE, "{name}: quiet text at {weak}");
                assert!(text > weak, "{name}: quiet text is as loud as the rest");
            }
        }
    }

    #[test]
    fn mistakes_are_reported_with_their_line() {
        let err = |text| Theme::parse("x", text).unwrap_err();
        assert!(err("base = dark\ntext = red").starts_with("line 2: text needs a color"));
        assert!(err("base = dim").starts_with("line 1: base is dark or light"));
        assert!(err("colour = #000000").starts_with("line 1: unknown key"));
        assert!(err("just words").starts_with("line 1: expected key = value"));
        assert!(err("text = #12345").contains("needs a color"));
        assert!(err("text = #12345é").contains("needs a color"));
    }

    #[test]
    fn the_bundled_themes_are_valid() {
        for (name, text) in BUNDLED {
            let theme = Theme::parse(name, text).unwrap();
            assert!(valid_name(&theme.name));
            assert_eq!(theme.visuals().panel_fill, theme.background);
        }
    }

    #[test]
    fn the_example_explains_every_key_and_is_a_theme_of_its_own() {
        let theme = Theme::parse(EXAMPLE.0, EXAMPLE.1).unwrap();
        assert!(valid_name(&theme.name));
        assert!(theme.border.is_some());
        for key in ["base", "background", "surface", "text", "accent", "border"] {
            let line = EXAMPLE
                .1
                .lines()
                .position(|l| l.starts_with(key))
                .unwrap_or_else(|| panic!("{key} is set"));
            let above = EXAMPLE.1.lines().nth(line - 1).unwrap_or_default();
            assert!(above.starts_with('#'), "{key} has a comment above it");
        }
        // Not a name a bundled theme has, so it is read as the user's own.
        assert!(
            !BUNDLED
                .iter()
                .any(|(n, _)| n.eq_ignore_ascii_case(EXAMPLE.0))
        );
    }

    #[test]
    fn the_example_goes_only_into_a_folder_without_themes() {
        let dir = std::env::temp_dir().join(format!("patina-themes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Themes::example_if_empty(&dir), Ok(true));
        let example = dir.join("Example.theme");
        assert_eq!(std::fs::read_to_string(&example).unwrap(), EXAMPLE.1);
        // Changed or not, once there is a theme the folder is left alone.
        std::fs::write(&example, "base = light\n").unwrap();
        assert_eq!(Themes::example_if_empty(&dir), Ok(false));
        assert_eq!(std::fs::read_to_string(&example).unwrap(), "base = light\n");
        std::fs::remove_file(&example).unwrap();
        std::fs::write(dir.join("Night.theme"), "base = dark\n").unwrap();
        std::fs::write(dir.join("notes.txt"), "").unwrap();
        assert_eq!(Themes::example_if_empty(&dir), Ok(false));
        assert!(!example.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn names_that_are_safe_as_file_names() {
        assert!(valid_name("Night shift-2_b"));
        for bad in ["", " x", "a/b", "../x", "dot.theme", &"x".repeat(41)] {
            assert!(!valid_name(bad), "{bad}");
        }
    }
}
