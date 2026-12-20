//! Fixtures are what macOS 26.7.3 answered on a GitHub runner on 20 December 2026, word for word.

use super::*;

/// The runner: FileVault off, firewall off, SIP disabled, ssh on, logs in by itself.
fn runner(tool: &str, args: &[&str]) -> Option<String> {
    let said = match (tool, args) {
        ("fdesetup", ["status"]) => "FileVault is Off.\n",
        (FIREWALL, ["--getglobalstate"]) => "Firewall is disabled. (State = 0)\n",
        (FIREWALL, ["--getstealthmode"]) => "Firewall stealth mode is off\n",
        ("spctl", ["--status"]) => "assessments enabled\n",
        ("csrutil", ["status"]) => "System Integrity Protection status: disabled.\n",
        ("defaults", ["read", UPDATES, "AutomaticallyInstallMacOSUpdates"]) => "0\n",
        ("defaults", ["read", UPDATES, "CriticalUpdateInstall"]) => "0\n",
        ("defaults", ["read", LOGIN, "GuestEnabled"]) => "0\n",
        ("defaults", ["read", LOGIN, "autoLoginUser"]) => "runner\n",
        ("launchctl", ["print-disabled", "system"]) => DISABLED,
        ("dscl", [".", "-read", "/Groups/admin", "GroupMembership"]) => {
            "GroupMembership: root runner\n"
        }
        _ => return None,
    };
    Some(said.to_string())
}

const DISABLED: &str = "\tdisabled services = {\n\t\t\"com.veertu.anka.addons\" => enabled\n\t\t\"com.apple.CSCSupportd\" => disabled\n\t\t\"com.apple.ftpd\" => disabled\n\t\t\"com.openssh.sshd\" => enabled\n\t\t\"com.apple.backupd\" => disabled\n\t}\n";

fn state(facts: &[Fact], id: &str) -> State {
    facts.iter().find(|f| f.id == id).unwrap().state
}

#[test]
fn the_runner_as_macos_described_it() {
    let apps = ["Safari.app", "Firefox.app", "Xcode_26.2.app"].map(String::from);
    let facts = facts(&runner, &apps);
    for (id, want) in [
        ("filevault", State::Off),
        ("firewall", State::Off),
        ("stealth", State::Off),
        ("gatekeeper", State::On),
        ("sip", State::Off),
        ("auto_updates", State::Off),
        ("security_responses", State::Off),
        ("remote_login", State::On),
        // Not in launchctl's table: never switched on.
        ("screen_sharing", State::Off),
        ("file_sharing", State::Off),
        ("remote_events", State::Off),
        ("guest", State::Off),
        ("auto_login", State::On),
        ("remote_tools", State::Off),
    ] {
        assert_eq!(state(&facts, id), want, "{id}");
    }
    let says = |id: &str| facts.iter().find(|f| f.id == id).unwrap().says.clone();
    assert!(says("auto_login").contains("logged in as runner"));
    assert_eq!(
        says("admins"),
        "One account can change anything on this Mac: runner."
    );
    assert!(says("filevault").contains("not encrypted"));
}

#[test]
fn what_cannot_be_asked_is_unknown_never_safe() {
    // Not a Mac, or the tools are gone: nothing is called on or off.
    let none = |_: &str, _: &[&str]| None;
    let facts = facts(&none, &[]);
    for f in &facts {
        if f.id != "remote_tools" {
            assert_eq!(f.state, State::Unknown, "{}", f.id);
        }
    }
    // An answer this version does not know.
    assert_eq!(
        filevault("FileVault status is being determined"),
        State::Unknown
    );
    assert_eq!(firewall(""), State::Unknown);
    assert_eq!(gatekeeper("spctl: unexpected"), State::Unknown);
    assert_eq!(
        sip(
            "System Integrity Protection status: unknown (Custom Configuration).\n\nConfiguration:\n\tKext Signing: disabled\n"
        ),
        State::Unknown
    );
    // A key nobody set: macOS's default is not Seatbelt's to guess.
    let unset = "2026-12-20 20:09:22.253 defaults[1332:6903] \nThe domain/default pair of (com.apple.sharingd, DiscoverableMode) does not exist\n";
    assert_eq!(flag(unset), State::Unknown);
    // The same error for automatic login means nobody is logged in automatically.
    assert_eq!(auto_login(unset), Some(None));
    assert_eq!(auto_login("runner\n"), Some(Some("runner".to_string())));
    assert_eq!(auto_login("something went wrong here"), None);
}

#[test]
fn each_tools_other_answer() {
    assert_eq!(filevault("FileVault is On.\n"), State::On);
    assert_eq!(firewall("Firewall is enabled. (State = 1)\n"), State::On);
    assert_eq!(firewall("Firewall is enabled. (State = 2)\n"), State::On);
    assert_eq!(stealth("Firewall stealth mode is on\n"), State::On);
    assert_eq!(stealth("Stealth mode enabled\n"), State::On);
    assert_eq!(gatekeeper("assessments disabled\n"), State::Off);
    assert_eq!(
        sip("System Integrity Protection status: enabled.\n"),
        State::On
    );
    assert_eq!(flag("1\n"), State::On);
}

#[test]
fn services_are_read_in_both_spellings() {
    let table = disabled_services(DISABLED);
    assert_eq!(table.get("com.openssh.sshd"), Some(&true));
    assert_eq!(table.get("com.apple.ftpd"), Some(&false));
    assert_eq!(table.get("com.apple.screensharing"), None);
    // Older systems: `=> true` means disabled.
    let old = disabled_services("\t\"com.openssh.sshd\" => false\n\t\"com.apple.smbd\" => true\n");
    assert_eq!(old.get("com.openssh.sshd"), Some(&true));
    assert_eq!(old.get("com.apple.smbd"), Some(&false));
}

#[test]
fn accounts_and_apps() {
    assert_eq!(
        admins("GroupMembership: root alice bob\n"),
        ["alice", "bob"]
    );
    assert!(admins("No such key: GroupMembership\n").is_empty());
    let apps = [
        "TeamViewer.app",
        "Safari.app",
        "RustDesk.app",
        "Tailscale.app",
    ]
    .map(String::from);
    assert_eq!(remote_tools(&apps), ["TeamViewer", "RustDesk", "Tailscale"]);
}

#[test]
fn the_table_and_the_json_say_the_same() {
    let facts = facts(&runner, &[]);
    let text = table(&facts);
    assert!(text.contains("on   Remote Login (ssh)"));
    assert!(text.contains("off  Disk encryption (FileVault)"));
    let json = serde_json::to_value(&facts).unwrap();
    assert_eq!(json[0]["id"], "filevault");
    assert_eq!(json[0]["state"], "off");
    assert_eq!(json[0]["settings"], "Privacy & Security › FileVault");
}
