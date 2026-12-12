//! AI mode: the switch, the sheet that asks what to share when it is turned on, and the window that
//! changes it later. The choices are lines in the settings file (`ai`, `ai.share`, `ai.start_on`),
//! which `patina mcp` reads again for every message.

use crate::mcp::Kind;
use crate::settings::Settings;
use eframe::egui;
use std::path::Path;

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
    }
}

pub fn shares(kind: Kind) -> &'static str {
    match kind {
        Kind::Processes => {
            "Redline: names, paths, CPU, memory, open files, sockets. Never command lines or environments."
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

/// How Claude Code adds Patina, with this copy of Patina's own path.
pub fn connect_command(exe: &Path) -> String {
    format!("claude mcp add patina -- \"{}\" mcp", exe.display())
}

pub struct Ai {
    pub open: bool,
    /// The sheet that asks what to share before AI mode goes on.
    sheet: Option<Sheet>,
}

struct Sheet {
    kinds: Vec<Kind>,
    start_on: bool,
}

impl Ai {
    /// Applies the start rule to the settings, so `patina mcp` serves nothing until asked again.
    pub fn new(settings: &mut Settings) -> Ai {
        if off_at_start(settings.get("ai"), settings.get("ai.start_on")) {
            settings.set("ai", "off");
        }
        Ai {
            open: false,
            sheet: None,
        }
    }

    pub fn on(settings: &Settings) -> bool {
        settings.get("ai") == Some("on")
    }

    pub fn window(&mut self, ctx: &egui::Context, settings: &mut Settings) {
        if self.sheet.is_some() {
            self.sheet(ctx, settings);
        }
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
            settings.set("ai.share", &share_text(&kinds));
        }
        ui.add_space(4.0);
        let mut start_on = settings.get("ai.start_on") == Some("true");
        if ui
            .checkbox(&mut start_on, "Start with AI mode on next time")
            .changed()
        {
            settings.set("ai.start_on", if start_on { "true" } else { "false" });
        }
        ui.add_space(6.0);
        warning(ui);
        ui.separator();
        ui.strong("Connect an AI tool");
        let exe = std::env::current_exe().unwrap_or_default();
        let command = connect_command(&exe);
        ui.label("For Claude Code, in a terminal:");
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
            settings.set("ai", "off");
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
            settings.set("ai.share", &share_text(&sheet.kinds));
            settings.set("ai.start_on", if sheet.start_on { "true" } else { "false" });
            settings.set("ai", "on");
            self.open = true;
        }
        if decided.is_some() {
            self.sheet = None;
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
            "claude mcp add patina -- \"/Applications/Patina.app/Contents/MacOS/patina\" mcp"
        );
    }
}
