//! Seatbelt: is this Mac's own protection on, and what is open? It asks macOS's own tools, as
//! the user, and says what they answered: a list of facts, never a score. It only reads.

use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    On,
    Off,
    /// The tool could not be asked, or said something this version does not know. Never shown
    /// as safe.
    Unknown,
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Fact {
    pub id: &'static str,
    pub name: &'static str,
    pub state: State,
    /// What that means, in a sentence.
    pub says: String,
    /// Where in System Settings it is changed. Seatbelt changes nothing.
    pub settings: &'static str,
}

/// Runs a tool and gives what it printed, whatever its exit code; None when it could not be
/// started. A function so the whole list can be tested on what a Mac really answered.
pub type Ask<'a> = &'a dyn Fn(&str, &[&str]) -> Option<String>;

const FIREWALL: &str = "/usr/libexec/ApplicationFirewall/socketfilterfw";
const UPDATES: &str = "/Library/Preferences/com.apple.SoftwareUpdate";
const LOGIN: &str = "/Library/Preferences/com.apple.loginwindow";

/// Every fact, in the order the page shows them. `apps` are the names in /Applications.
pub fn facts(ask: Ask, apps: &[String]) -> Vec<Fact> {
    let said = |tool: &str, args: &[&str]| ask(tool, args).unwrap_or_default();
    let mut out = Vec::new();
    let mut fact = |id, name, state: State, on: &str, off: &str, settings| {
        let says = match state {
            State::On => on.to_string(),
            State::Off => off.to_string(),
            State::Unknown => "Could not be read on this Mac.".to_string(),
        };
        out.push(Fact {
            id,
            name,
            state,
            says,
            settings,
        });
    };

    fact(
        "filevault",
        "Disk encryption (FileVault)",
        filevault(&said("fdesetup", &["status"])),
        "The disk is encrypted: without a password its files cannot be read.",
        "The disk is not encrypted: whoever holds this Mac can read its files.",
        "Privacy & Security › FileVault",
    );
    let wall = firewall(&said(FIREWALL, &["--getglobalstate"]));
    fact(
        "firewall",
        "Firewall",
        wall,
        "Incoming connections are filtered per app.",
        "Any app that listens can be reached from the network this Mac is on.",
        "Network › Firewall",
    );
    fact(
        "stealth",
        "Firewall stealth mode",
        stealth(&said(FIREWALL, &["--getstealthmode"])),
        "This Mac does not answer probes such as ping.",
        "This Mac answers probes such as ping, so it can be found on a network.",
        "Network › Firewall › Options",
    );
    fact(
        "gatekeeper",
        "Gatekeeper",
        gatekeeper(&said("spctl", &["--status"])),
        "Apps are checked for a known developer and for notarization before they first open.",
        "Apps open without that check: an unsigned download runs like any other.",
        "Privacy & Security › Allow applications from",
    );
    fact(
        "sip",
        "System Integrity Protection",
        sip(&said("csrutil", &["status"])),
        "The system's own files and processes cannot be changed, not even by root.",
        "The system's own files and processes can be changed by anything running as root.",
        "Recovery › Terminal › csrutil",
    );
    fact(
        "auto_updates",
        "Automatic macOS updates",
        flag(&said(
            "defaults",
            &["read", UPDATES, "AutomaticallyInstallMacOSUpdates"],
        )),
        "macOS updates install by themselves.",
        "macOS updates wait until someone installs them.",
        "General › Software Update › Automatic Updates",
    );
    fact(
        "security_responses",
        "Security responses and system files",
        flag(&said(
            "defaults",
            &["read", UPDATES, "CriticalUpdateInstall"],
        )),
        "Urgent security fixes install by themselves, between updates.",
        "Urgent security fixes wait for the next update someone installs.",
        "General › Software Update › Automatic Updates",
    );

    // Ways in: services macOS brings itself and that are off until someone turns them on.
    let services = said("launchctl", &["print-disabled", "system"]);
    let known = services.contains("=>");
    let table = disabled_services(&services);
    let service = |label: &str| match table.get(label) {
        _ if !known => State::Unknown,
        Some(true) => State::On,
        // Not in the table: never switched on.
        Some(false) | None => State::Off,
    };
    fact(
        "remote_login",
        "Remote Login (ssh)",
        service("com.openssh.sshd"),
        "Anyone who can reach this Mac and has an account's password or key can log in.",
        "Nobody can log in over ssh.",
        "General › Sharing › Remote Login",
    );
    fact(
        "screen_sharing",
        "Screen Sharing",
        service("com.apple.screensharing"),
        "The screen can be seen and controlled from another computer, with an account's password.",
        "The screen cannot be reached from another computer through macOS.",
        "General › Sharing › Screen Sharing",
    );
    fact(
        "file_sharing",
        "File Sharing",
        service("com.apple.smbd"),
        "Shared folders can be reached from the network this Mac is on.",
        "No folder is shared through macOS.",
        "General › Sharing › File Sharing",
    );
    fact(
        "remote_events",
        "Remote Apple Events",
        service("com.apple.AEServer"),
        "Apps on other computers can send commands to apps on this Mac.",
        "Apps on other computers cannot send commands to apps here.",
        "General › Sharing › Remote Application Scripting",
    );

    fact(
        "guest",
        "Guest account",
        flag(&said("defaults", &["read", LOGIN, "GuestEnabled"])),
        "Anyone can use this Mac without a password, as a guest.",
        "Nobody can log in without an account.",
        "Users & Groups › Guest User",
    );
    let auto = auto_login(&said("defaults", &["read", LOGIN, "autoLoginUser"]));
    let (state, who) = match &auto {
        Some(Some(user)) => (State::On, user.as_str()),
        Some(None) => (State::Off, ""),
        None => (State::Unknown, ""),
    };
    fact(
        "auto_login",
        "Automatic login",
        state,
        &format!("This Mac starts up logged in as {who}, without asking for a password."),
        "Starting up ends at the login window.",
        "Users & Groups › Automatically log in as",
    );

    let admins = admins(&said(
        "dscl",
        &[".", "-read", "/Groups/admin", "GroupMembership"],
    ));
    out.push(Fact {
        id: "admins",
        name: "Administrators",
        state: if admins.is_empty() {
            State::Unknown
        } else {
            State::On
        },
        says: match admins.len() {
            0 => "Could not be read on this Mac.".to_string(),
            1 => format!(
                "One account can change anything on this Mac: {}.",
                admins[0]
            ),
            n => format!(
                "{n} accounts can change anything on this Mac: {}.",
                admins.join(", ")
            ),
        },
        settings: "Users & Groups",
    });
    let tools = remote_tools(apps);
    out.push(Fact {
        id: "remote_tools",
        name: "Remote-control and tunnel apps",
        state: if tools.is_empty() {
            State::Off
        } else {
            State::On
        },
        says: if tools.is_empty() {
            "None of the ones Seatbelt knows is in Applications.".to_string()
        } else {
            format!(
                "Installed: {}. Each is a way in of its own, with its own account.",
                tools.join(", ")
            )
        },
        settings: "Applications",
    });
    out
}

/// `fdesetup status`: "FileVault is On." or "FileVault is Off.".
pub fn filevault(text: &str) -> State {
    words(text, "FileVault is On", "FileVault is Off")
}

/// `socketfilterfw --getglobalstate`: "Firewall is enabled. (State = 1)", "… disabled. (State = 0)";
/// state 2 is on and blocking every incoming connection.
pub fn firewall(text: &str) -> State {
    match text
        .split_once("State = ")
        .map(|(_, rest)| rest.trim_start().chars().next())
    {
        Some(Some('0')) => State::Off,
        Some(Some('1' | '2')) => State::On,
        _ => words(text, "Firewall is enabled", "Firewall is disabled"),
    }
}

/// `socketfilterfw --getstealthmode`: "Firewall stealth mode is on" or "… is off"; older systems
/// said "Stealth mode enabled" and "Stealth mode disabled".
pub fn stealth(text: &str) -> State {
    match words(text, "stealth mode is on", "stealth mode is off") {
        State::Unknown => words(text, "Stealth mode enabled", "Stealth mode disabled"),
        known => known,
    }
}

/// `spctl --status`: "assessments enabled" or "assessments disabled".
pub fn gatekeeper(text: &str) -> State {
    words(text, "assessments enabled", "assessments disabled")
}

/// `csrutil status`: "System Integrity Protection status: enabled." or "… disabled.". A custom
/// configuration is neither, and is not called on.
pub fn sip(text: &str) -> State {
    if text.contains("Custom Configuration") {
        return State::Unknown;
    }
    words(text, "status: enabled", "status: disabled")
}

/// `defaults read <domain> <key>` of a yes-or-no key: "1" or "0". A key that is not set prints
/// an error instead, and what macOS does then differs per key and version: unknown.
pub fn flag(text: &str) -> State {
    match text.trim() {
        "1" | "true" | "YES" => State::On,
        "0" | "false" | "NO" => State::Off,
        _ => State::Unknown,
    }
}

/// `defaults read … autoLoginUser`: the user's name, or an error when nobody is logged in
/// automatically. None when the answer is neither.
pub fn auto_login(text: &str) -> Option<Option<String>> {
    let text = text.trim();
    if text.contains("does not exist") {
        return Some(None);
    }
    let name = |c: char| c.is_ascii_alphanumeric() || "._-".contains(c);
    (!text.is_empty() && text.chars().all(name)).then(|| Some(text.to_string()))
}

/// `launchctl print-disabled system`: which services someone switched on (true) or off (false).
/// Lines read `"label" => enabled` or `=> disabled`; older systems wrote `=> false` for a
/// service that is not disabled, so on, and `=> true` for off.
pub fn disabled_services(text: &str) -> BTreeMap<String, bool> {
    text.lines()
        .filter_map(|line| {
            let (label, state) = line.split_once("=>")?;
            let label = label.trim().trim_matches('"');
            let on = match state.trim() {
                "enabled" | "false" => true,
                "disabled" | "true" => false,
                _ => return None,
            };
            (!label.is_empty()).then(|| (label.to_string(), on))
        })
        .collect()
}

/// `dscl . -read /Groups/admin GroupMembership`: "GroupMembership: root alice". root is always
/// there and is no account someone logs in with.
pub fn admins(text: &str) -> Vec<String> {
    text.lines()
        .find_map(|line| line.strip_prefix("GroupMembership:"))
        .map(|names| {
            names
                .split_whitespace()
                .filter(|name| *name != "root")
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The remote-control and tunnel apps among these names from /Applications.
pub fn remote_tools(apps: &[String]) -> Vec<&'static str> {
    const KNOWN: [(&str, &str); 14] = [
        ("teamviewer", "TeamViewer"),
        ("anydesk", "AnyDesk"),
        ("rustdesk", "RustDesk"),
        ("splashtop", "Splashtop"),
        ("logmein", "LogMeIn"),
        ("chrome remote desktop", "Chrome Remote Desktop"),
        ("screenconnect", "ScreenConnect"),
        ("connectwise", "ConnectWise Control"),
        ("jump desktop", "Jump Desktop"),
        ("parsec", "Parsec"),
        ("tailscale", "Tailscale"),
        ("zerotier", "ZeroTier"),
        ("ngrok", "ngrok"),
        ("cisco secure client", "Cisco Secure Client"),
    ];
    let mut found: Vec<&'static str> = KNOWN
        .iter()
        .filter(|(part, _)| apps.iter().any(|app| app.to_lowercase().contains(part)))
        .map(|(_, name)| *name)
        .collect();
    found.dedup();
    found
}

fn words(text: &str, on: &str, off: &str) -> State {
    if text.contains(on) {
        State::On
    } else if text.contains(off) {
        State::Off
    } else {
        State::Unknown
    }
}

/// The facts as a table for a terminal.
pub fn table(facts: &[Fact]) -> String {
    let wide = facts
        .iter()
        .map(|f| f.name.chars().count())
        .max()
        .unwrap_or(0);
    facts
        .iter()
        .map(|f| {
            let state = match f.state {
                State::On => "on ",
                State::Off => "off",
                State::Unknown => "?  ",
            };
            format!("{state}  {:wide$}  {}\n", f.name, f.says)
        })
        .collect()
}

#[cfg(test)]
mod tests;
