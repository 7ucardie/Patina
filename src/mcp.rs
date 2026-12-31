//! `patina mcp`: the suite's answers for an AI tool (Claude Code, Claude Desktop, opencode, …) over
//! the Model Context Protocol, on stdin and stdout. It serves nothing unless AI mode is on, and then
//! only the kinds of data the user allowed. Every tool only reads: it is the apps' own command-line
//! output, run in this process, never an action.

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;

/// The newest protocol version this server speaks; an older one a client asks for is kept.
pub const PROTOCOL: &str = "2025-06-18";
const KNOWN: [&str; 3] = ["2024-11-05", "2025-03-26", "2025-06-18"];

/// A kind of data the user lets AI mode share, one switch each in Settings › AI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Processes,
    Disk,
    Projects,
    Startup,
    Backups,
    Network,
    /// Remote addresses and host names in Network: the most telling, so a switch of their own.
    NetworkAddresses,
    /// Scout's findings: what stands out, with the names and paths involved.
    Findings,
    /// Lookout's other computers and clusters: asking runs ssh, kubectl or a cloud CLI to them.
    Remote,
}

impl Kind {
    pub const ALL: [Kind; 9] = [
        Kind::Processes,
        Kind::Disk,
        Kind::Projects,
        Kind::Startup,
        Kind::Backups,
        Kind::Network,
        Kind::NetworkAddresses,
        Kind::Findings,
        Kind::Remote,
    ];

    /// Its name in the `ai.share` setting.
    pub fn key(self) -> &'static str {
        match self {
            Kind::Processes => "processes",
            Kind::Disk => "disk",
            Kind::Projects => "projects",
            Kind::Startup => "startup",
            Kind::Backups => "backups",
            Kind::Network => "network",
            Kind::NetworkAddresses => "network.addresses",
            Kind::Findings => "findings",
            Kind::Remote => "remote",
        }
    }

    pub fn from_key(key: &str) -> Option<Kind> {
        Kind::ALL.into_iter().find(|k| k.key() == key)
    }
}

/// What AI mode allows right now, read from the settings file.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Share {
    pub on: bool,
    pub kinds: Vec<Kind>,
}

impl Share {
    pub fn from_settings(values: &BTreeMap<String, String>) -> Share {
        let on = values.get("ai").is_some_and(|v| v == "on");
        let kinds = values
            .get("ai.share")
            .map(|v| {
                v.split(',')
                    .filter_map(|k| Kind::from_key(k.trim()))
                    .collect()
            })
            .unwrap_or_default();
        Share { on, kinds }
    }

    pub fn allows(&self, kind: Kind) -> bool {
        self.on && self.kinds.contains(&kind)
    }
}

pub struct Tool {
    pub name: &'static str,
    pub kind: Kind,
    pub description: &'static str,
    pub schema: fn() -> Value,
}

/// Every tool the suite can serve; `tools/list` shows those AI mode allows.
pub fn tools() -> Vec<Tool> {
    vec![
        Tool {
            name: "processes",
            kind: Kind::Processes,
            description: "The processes on this Mac, the busiest first: CPU, memory, threads, disk and network rates, user, name and path. Never command lines or environments.",
            schema: || {
                json!({"type": "object", "properties": {
                    "sort": {"type": "string", "enum": ["cpu", "memory", "disk", "network", "threads", "pid", "name"], "description": "What to sort by; cpu by default."},
                    "top": {"type": "integer", "minimum": 1, "maximum": 200, "description": "How many processes; 20 by default."},
                    "search": {"type": "string", "description": "Only processes whose name or path contains this."}
                }})
            },
        },
        Tool {
            name: "process",
            kind: Kind::Processes,
            description: "One process in detail: path, parent, start time, rates, working folder, open files, sockets and threads.",
            schema: || {
                json!({"type": "object", "properties": {
                    "pid": {"type": "integer", "description": "The process id."}
                }, "required": ["pid"]})
            },
        },
        Tool {
            name: "processes_using_folder",
            kind: Kind::Processes,
            description: "The processes that run from a folder, work in it or hold a file in it open, each with how it uses the folder.",
            schema: || {
                json!({"type": "object", "properties": {
                    "folder": {"type": "string", "description": "An absolute path, or one starting with ~/."}
                }, "required": ["folder"]})
            },
        },
        Tool {
            name: "disk_usage",
            kind: Kind::Disk,
            description: "What is in a folder, biggest first: size on disk, share, number of items, last change, and whether it is a git repository. Scans the folder, which can take a while for a big one.",
            schema: || {
                json!({"type": "object", "properties": {
                    "path": {"type": "string", "description": "An absolute path, or one starting with ~/."},
                    "top": {"type": "integer", "minimum": 1, "maximum": 200, "description": "How many entries; 20 by default."},
                    "logical": {"type": "boolean", "description": "Sizes as file length instead of space on disk."}
                }, "required": ["path"]})
            },
        },
        Tool {
            name: "largest_files",
            kind: Kind::Disk,
            description: "The biggest files anywhere under a folder.",
            schema: || {
                json!({"type": "object", "properties": {
                    "path": {"type": "string", "description": "An absolute path, or one starting with ~/."},
                    "top": {"type": "integer", "minimum": 1, "maximum": 200, "description": "How many files; 20 by default."}
                }, "required": ["path"]})
            },
        },
        Tool {
            name: "git_repositories",
            kind: Kind::Disk,
            description: "The git repositories under a folder, biggest first: branch, number of changed files, last commit. Remote addresses come without user names or passwords.",
            schema: || {
                json!({"type": "object", "properties": {
                    "path": {"type": "string", "description": "An absolute path, or one starting with ~/."},
                    "top": {"type": "integer", "minimum": 1, "maximum": 200, "description": "How many repositories; 20 by default."}
                }, "required": ["path"]})
            },
        },
        Tool {
            name: "volumes",
            kind: Kind::Disk,
            description: "The volumes and how full they are.",
            schema: || json!({"type": "object", "properties": {}}),
        },
        Tool {
            name: "startup_items",
            kind: Kind::Startup,
            description: "Everything that starts by itself: launch agents and daemons, login items, cron jobs, login hooks and extensions, with state, trigger and who signed them. Apple's own are left out unless all is true. Never program arguments or environment variables.",
            schema: || {
                json!({"type": "object", "properties": {
                    "all": {"type": "boolean", "description": "Include Apple's own items."},
                    "kind": {"type": "string", "enum": ["agent", "daemon", "login", "cron", "hook", "sysext", "kext"]},
                    "unsigned": {"type": "boolean", "description": "Only items not signed by Apple, the App Store or an identified developer."},
                    "search": {"type": "string", "description": "Only items whose name, label, program or app contains this."}
                }})
            },
        },
        Tool {
            name: "backups",
            kind: Kind::Backups,
            description: "The state of Time Machine, and per work folder and git repository whether the work exists anywhere else (a backup, a synced cloud folder, a git remote): Safe, Partly or At risk, with the reason.",
            schema: || {
                json!({"type": "object", "properties": {
                    "at_risk": {"type": "boolean", "description": "Only folders that are not safe."},
                    "search": {"type": "string", "description": "Only folders whose path contains this."}
                }})
            },
        },
        Tool {
            name: "network_connections",
            kind: Kind::Network,
            description: "Every network connection and listening port per process, measured over one second: protocol, ports, state, traffic per second. Remote addresses and host names only if the user shares network addresses too.",
            schema: || {
                json!({"type": "object", "properties": {
                    "listening": {"type": "boolean", "description": "Only listening ports."},
                    "sort": {"type": "string", "enum": ["total", "in", "out", "process", "pid", "remote"]},
                    "top": {"type": "integer", "minimum": 1, "maximum": 200, "description": "How many rows; 20 by default."},
                    "search": {"type": "string", "description": "Only rows whose process or path (or, when shared, address or host name) contains this."},
                    "names": {"type": "boolean", "description": "Look up host names with reverse DNS; asks the configured DNS server. Only when network addresses are shared."}
                }})
            },
        },
        Tool {
            name: "findings",
            kind: Kind::Findings,
            description: "What stands out on this Mac, from Scout: unsigned startup items, programs running from temporary, downloaded or hidden places, listeners on every interface, each with why and which app shows it. Something to look at, not a verdict.",
            schema: || {
                json!({"type": "object", "properties": {
                    "unusual": {"type": "boolean", "description": "Only what is unusual or stands out."}
                }})
            },
        },
        Tool {
            name: "remote_targets",
            kind: Kind::Remote,
            description: "The other computers and clusters in Lookout's list: each name, how it is reached (ssh, kubectl, aws ecs, az, gcloud, stackit) and the views it has.",
            schema: || json!({"type": "object", "properties": {}}),
        },
        Tool {
            name: "remote_view",
            kind: Kind::Remote,
            description: "one view of one computer or cluster from Lookout's list, asked now through the user's own ssh, kubectl or cloud CLI, read only: overview, processes, disk, network, startup, findings (computers); nodes, pods, deployments, events (Kubernetes); services, tasks (ECS); containerapps, cloudrun, servers (clouds). A refusal says which layer refused.",
            schema: || {
                json!({"type": "object", "required": ["target"], "properties": {
                    "target": {"type": "string", "description": "A name from remote_targets."},
                    "view": {"type": "string", "description": "A view of that target; its first view when left out."}
                }})
            },
        },
        Tool {
            name: "ai_projects",
            kind: Kind::Projects,
            description: "The AI coding projects Hangar knows: path, agent, sessions, time spent, git state and work at risk (uncommitted, unpushed, no remote), as Hangar's last scan left it: after a change, the user has Hangar Rescan first.",
            schema: || json!({"type": "object", "properties": {}}),
        },
    ]
}

/// Runs a tool by name with its arguments: the real apps in Patina, a stand-in in tests.
pub type Runner<'a> = &'a dyn Fn(&str, &Value, &Share) -> Result<String, String>;

/// The answer to one message, or None for a notification. Pure, so that the protocol is tested
/// without the apps.
pub fn handle(msg: &Value, share: &Share, run: Runner) -> Option<Value> {
    let Some(obj) = msg.as_object() else {
        return Some(error(
            Value::Null,
            -32600,
            "a message must be a JSON object",
        ));
    };
    let method = obj.get("method").and_then(Value::as_str);
    let Some(id) = obj.get("id").cloned() else {
        // Notifications (initialized, cancelled) need no answer.
        return None;
    };
    let Some(method) = method else {
        return Some(error(id, -32600, "no method"));
    };
    let params = obj.get("params").cloned().unwrap_or(Value::Null);
    Some(match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(Value::as_str);
            let version = asked.filter(|v| KNOWN.contains(v)).unwrap_or(PROTOCOL);
            result(
                id,
                json!({
                    "protocolVersion": version,
                    "capabilities": {"tools": {"listChanged": true}},
                    "serverInfo": {"name": "patina", "title": "Patina", "version": env!("CARGO_PKG_VERSION")},
                    "instructions": instructions(share)
                }),
            )
        }
        "ping" => result(id, json!({})),
        "tools/list" => {
            let list: Vec<Value> = tools()
                .into_iter()
                .filter(|t| share.allows(t.kind))
                .map(|t| {
                    json!({"name": t.name, "description": t.description, "inputSchema": (t.schema)(),
                           "annotations": {"readOnlyHint": true, "openWorldHint": false}})
                })
                .collect();
            result(id, json!({"tools": list}))
        }
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match tools().into_iter().find(|t| t.name == name) {
                None => error(id, -32602, &format!("no tool called {name:?}")),
                Some(t) if !share.allows(t.kind) => result(
                    id,
                    tool_text(
                        &format!(
                            "Patina does not share this: {} is off in Patina › Settings › AI.",
                            t.kind.key()
                        ),
                        true,
                    ),
                ),
                Some(t) => match run(t.name, &args, share) {
                    Ok(text) => result(id, tool_text(&text, false)),
                    Err(e) => result(id, tool_text(&e, true)),
                },
            }
        }
        _ => error(id, -32601, &format!("no method {method:?}")),
    })
}

fn instructions(share: &Share) -> String {
    if !share.on {
        return "AI mode is off in Patina, so it offers no tools. The user can turn it on in Patina › Settings › AI.".into();
    }
    let kinds: Vec<&str> = share.kinds.iter().map(|k| k.key()).collect();
    format!(
        "Read-only answers about this Mac from the Patina suite (Redline, RustDU, Hangar, Ignition, Spare, Relay, Scout). The user shares: {}. The tools never change anything and never return command lines, program arguments, environments or passwords. To act, the user does it in the apps: Contain pauses or ends a process, quarantines a file or blocks an address; Ignition turns off a launch agent; RustDU moves to the Trash. Each asks first.",
        if kinds.is_empty() {
            "nothing yet".into()
        } else {
            kinds.join(", ")
        }
    )
}

fn result(id: Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

fn tool_text(text: &str, is_error: bool) -> Value {
    json!({"content": [{"type": "text", "text": text}], "isError": is_error})
}

/// The command-line arguments a tool call becomes. Plain, so it is tested: no `--args`, ever.
pub fn cli_args(tool: &str, args: &Value, share: &Share) -> Result<Vec<String>, String> {
    let top = || {
        args.get("top")
            .and_then(Value::as_u64)
            .unwrap_or(20)
            .clamp(1, 200)
            .to_string()
    };
    let path = |key: &str| -> Result<String, String> {
        let p = args
            .get(key)
            .and_then(Value::as_str)
            .filter(|p| !p.trim().is_empty())
            .ok_or(format!("{key} is required"))?;
        let p = expand_home(p);
        // Relative paths would depend on where the client started Patina, and could pass for options.
        if !p.is_absolute() {
            return Err(format!("{key} must be an absolute path or start with ~/"));
        }
        if !p.is_dir() {
            return Err(format!("{} is not a folder", p.display()));
        }
        Ok(p.to_string_lossy().into_owned())
    };
    let flag = |key: &str| args.get(key).and_then(Value::as_bool) == Some(true);
    let text = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .filter(|v| !v.is_empty())
    };
    let mut out = vec!["--json".to_string()];
    match tool {
        "processes" => {
            if let Some(sort) = args.get("sort").and_then(Value::as_str) {
                out.extend(["--sort".into(), sort.into()]);
            }
            out.extend(["-n".into(), top()]);
            if let Some(search) = args.get("search").and_then(Value::as_str) {
                out.extend(["--".into(), search.into()]);
            }
        }
        "process" => {
            let pid = args
                .get("pid")
                .and_then(Value::as_i64)
                .filter(|p| *p >= 0)
                .ok_or("pid is required")?;
            if !share.allows(Kind::NetworkAddresses) {
                out.push("--no-addresses".into());
            }
            out.push(pid.to_string());
        }
        "processes_using_folder" => out.extend(["-n".into(), "0".into(), path("folder")?]),
        "disk_usage" => {
            out.extend(["-n".into(), top()]);
            if args.get("logical").and_then(Value::as_bool) == Some(true) {
                out.push("--logical".into());
            }
            out.push(path("path")?);
        }
        "largest_files" => out.extend(["--files".into(), "-n".into(), top(), path("path")?]),
        "git_repositories" => out.extend(["--git".into(), "-n".into(), top(), path("path")?]),
        "volumes" => out.push("--volumes".into()),
        "startup_items" => {
            if flag("all") {
                out.push("--all".into());
            }
            if flag("unsigned") {
                out.push("--unsigned".into());
            }
            if let Some(kind) = text("kind") {
                out.extend(["--kind".into(), kind.into()]);
            }
            if let Some(search) = text("search") {
                out.extend(["--".into(), search.into()]);
            }
        }
        "backups" => {
            if flag("at_risk") {
                out.push("--at-risk".into());
            }
            if let Some(search) = text("search") {
                out.extend(["--".into(), search.into()]);
            }
        }
        "network_connections" => {
            if !share.allows(Kind::NetworkAddresses) {
                out.push("--no-addresses".into());
            } else if flag("names") {
                out.push("--names".into());
            }
            if flag("listening") {
                out.push("--listening".into());
            }
            if let Some(sort) = text("sort") {
                out.extend(["--sort".into(), sort.into()]);
            }
            out.extend(["-n".into(), top()]);
            if let Some(search) = text("search") {
                out.extend(["--".into(), search.into()]);
            }
        }
        "findings" => {
            if flag("unusual") {
                out.push("--unusual".into());
            }
        }
        "remote_targets" => {}
        "remote_view" => {
            let target = text("target").ok_or("target is required")?;
            // A word that starts with - would be read as an option by lookout-cli.
            if target.starts_with('-') {
                return Err("target must be a name from remote_targets".into());
            }
            out.push(target.into());
            if let Some(view) = text("view") {
                if !view.chars().all(|c| c.is_ascii_lowercase()) {
                    return Err("view must be one of the target's views".into());
                }
                out.push(view.into());
            }
        }
        _ => return Err(format!("{tool} is not a command-line tool")),
    }
    Ok(out)
}

fn expand_home(p: &str) -> PathBuf {
    match (p.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ if p == "~" => std::env::var_os("HOME").map_or(PathBuf::from(p), PathBuf::from),
        _ => PathBuf::from(p),
    }
}

/// The real tools: the apps' own command lines, run in this process.
fn run_tool(tool: &str, args: &Value, share: &Share) -> Result<String, String> {
    match tool {
        "processes" | "process" | "processes_using_folder" => {
            redline::cli::output(&cli_args(tool, args, share)?)
        }
        "disk_usage" | "largest_files" | "git_repositories" | "volumes" => {
            rustdu::cli::output(&cli_args(tool, args, share)?)
        }
        "startup_items" => ignition::cli::output(&cli_args(tool, args, share)?),
        "backups" => spare::cli::output(&cli_args(tool, args, share)?),
        "network_connections" => relay::cli::output(&cli_args(tool, args, share)?),
        "findings" => scout::cli::output(&crate::source::Apps, &cli_args(tool, args, share)?),
        "remote_targets" | "remote_view" => lookout::cli::output(&cli_args(tool, args, share)?),
        "ai_projects" => ai_projects(),
        _ => Err(format!("no tool called {tool:?}")),
    }
}

/// Hangar's list, from its database as the last scan left it: no scan is started here.
fn ai_projects() -> Result<String, String> {
    let home = std::env::home_dir().ok_or("no home folder")?;
    let dir = hangar::data_dir(&home);
    let db_path = dir.join("hangar.db");
    if !db_path.exists() {
        return Err("Hangar has not scanned yet: open Hangar in Patina once.".into());
    }
    let cfg = hangar::load_config(&dir.join("config.toml")).map_err(|e| e.to_string())?;
    let db = hangar::scan::open(&db_path).map_err(|e| e.to_string())?;
    let rows = hangar::scan::list(&db, &cfg.excludes).map_err(|e| e.to_string())?;
    serde_json::to_string(&rows).map_err(|e| e.to_string())
}

/// Serves until stdin closes. The settings are read again for every message, so turning AI mode
/// off, or a kind of data, takes effect at once; a changed tool list is announced to the client.
pub fn serve() -> std::io::Result<()> {
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout().lock();
    let mut last: Option<Share> = None;
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let share = Share::from_settings(&crate::settings::read());
        if last.as_ref().is_some_and(|l| *l != share) {
            let note = json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"});
            writeln!(stdout, "{note}")?;
        }
        last = Some(share.clone());
        let answer = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&msg, &share, &run_tool),
            Err(_) => Some(error(Value::Null, -32700, "not JSON")),
        };
        if let Some(answer) = answer {
            writeln!(stdout, "{answer}")?;
            stdout.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn share(on: bool, kinds: &[Kind]) -> Share {
        Share {
            on,
            kinds: kinds.to_vec(),
        }
    }

    fn call(msg: Value, share: &Share) -> Value {
        let run = |tool: &str, args: &Value, _: &Share| -> Result<String, String> {
            if tool == "volumes" {
                Err("nothing mounted".into())
            } else {
                Ok(format!("ran {tool} with {args}"))
            }
        };
        handle(&msg, share, &run).expect("an answer")
    }

    #[test]
    fn reads_ai_mode_from_the_settings() {
        let mut v = BTreeMap::new();
        assert_eq!(Share::from_settings(&v), share(false, &[]));
        v.insert("ai".into(), "on".into());
        v.insert(
            "ai.share".into(),
            "processes, disk ,network.addresses, bogus".into(),
        );
        let s = Share::from_settings(&v);
        assert_eq!(
            s,
            share(true, &[Kind::Processes, Kind::Disk, Kind::NetworkAddresses])
        );
        assert!(s.allows(Kind::Disk) && !s.allows(Kind::Projects));
        v.insert("ai".into(), "off".into());
        assert!(!Share::from_settings(&v).allows(Kind::Disk));
        for k in Kind::ALL {
            assert_eq!(Kind::from_key(k.key()), Some(k));
        }
    }

    #[test]
    fn initialize_names_the_server_and_what_is_shared() {
        let on = share(true, &[Kind::Disk]);
        let r = call(
            json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}),
            &on,
        );
        assert_eq!(r["id"], 1);
        assert_eq!(r["result"]["protocolVersion"], "2025-03-26");
        assert_eq!(r["result"]["serverInfo"]["name"], "patina");
        assert!(
            r["result"]["instructions"]
                .as_str()
                .unwrap()
                .contains("shares: disk")
        );
        let r = call(
            json!({"jsonrpc":"2.0","id":2,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}),
            &share(false, &[]),
        );
        assert_eq!(r["result"]["protocolVersion"], PROTOCOL);
        assert!(
            r["result"]["instructions"]
                .as_str()
                .unwrap()
                .contains("AI mode is off")
        );
    }

    #[test]
    fn lists_only_what_ai_mode_allows() {
        let names = |s: &Share| -> Vec<String> {
            call(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}), s)["result"]["tools"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t["name"].as_str().unwrap().to_string())
                .collect()
        };
        assert!(names(&share(false, &Kind::ALL)).is_empty());
        assert!(names(&share(true, &[])).is_empty());
        assert_eq!(
            names(&share(true, &[Kind::Processes])),
            ["processes", "process", "processes_using_folder"]
        );
        assert_eq!(
            names(&share(true, &[Kind::Disk, Kind::Projects])),
            [
                "disk_usage",
                "largest_files",
                "git_repositories",
                "volumes",
                "ai_projects"
            ]
        );
        assert_eq!(
            names(&share(true, &[Kind::Startup, Kind::Backups, Kind::Network])),
            ["startup_items", "backups", "network_connections"]
        );
        assert_eq!(names(&share(true, &[Kind::Findings])), ["findings"]);
        assert_eq!(
            names(&share(true, &[Kind::Remote])),
            ["remote_targets", "remote_view"]
        );
        // Addresses alone offer nothing: they refine the network tool.
        assert!(names(&share(true, &[Kind::NetworkAddresses])).is_empty());
        let t = &call(
            json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}),
            &share(true, &[Kind::Disk]),
        )["result"]["tools"][0];
        assert_eq!(t["annotations"]["readOnlyHint"], true);
        assert_eq!(t["inputSchema"]["required"][0], "path");
    }

    #[test]
    fn calls_run_only_when_allowed() {
        let s = share(true, &[Kind::Disk]);
        let r = call(
            json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"disk_usage","arguments":{"path":"/tmp"}}}),
            &s,
        );
        assert_eq!(r["result"]["isError"], false);
        assert!(
            r["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .starts_with("ran disk_usage")
        );
        let r = call(
            json!({"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"processes"}}),
            &s,
        );
        assert_eq!(r["result"]["isError"], true);
        assert!(
            r["result"]["content"][0]["text"]
                .as_str()
                .unwrap()
                .contains("processes is off")
        );
        let r = call(
            json!({"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"volumes"}}),
            &s,
        );
        assert_eq!(r["result"]["isError"], true);
        let r = call(
            json!({"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"rm"}}),
            &s,
        );
        assert_eq!(r["error"]["code"], -32602);
    }

    /// The evals ask an AI with these words, so a changed description must reach them. After a
    /// change: `UPDATE_EVALS=1 cargo test --locked evals`, and run the evals again.
    #[test]
    fn evals_offer_the_tools_as_they_are() {
        let all = share(true, &Kind::ALL);
        let mut list =
            call(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"}), &all)["result"].clone();
        for (shown, tool) in list["tools"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .zip(tools())
        {
            shown["kind"] = tool.kind.key().into();
        }
        let kinds: Vec<&str> = Kind::ALL.iter().map(|k| k.key()).collect();
        list["instructions"] = instructions(&all)
            .replace(&kinds.join(", "), "{shared}")
            .into();
        let file = concat!(env!("CARGO_MANIFEST_DIR"), "/evals/tools.json");
        if std::env::var_os("UPDATE_EVALS").is_some() {
            let text = serde_json::to_string_pretty(&list).unwrap();
            std::fs::write(file, text + "\n").unwrap();
        }
        let kept: Value = serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap();
        assert_eq!(kept, list, "evals/tools.json is behind");
    }

    #[test]
    fn protocol_edges() {
        let s = share(true, &Kind::ALL);
        let run = |_: &str, _: &Value, _: &Share| -> Result<String, String> { Ok(String::new()) };
        assert_eq!(
            handle(
                &json!({"jsonrpc":"2.0","method":"notifications/initialized"}),
                &s,
                &run
            ),
            None
        );
        assert_eq!(
            call(json!({"jsonrpc":"2.0","id":"a","method":"ping"}), &s)["result"],
            json!({})
        );
        assert_eq!(
            call(
                json!({"jsonrpc":"2.0","id":3,"method":"resources/list"}),
                &s
            )["error"]["code"],
            -32601
        );
        assert_eq!(call(json!([1, 2]), &s)["error"]["code"], -32600);
    }

    #[test]
    fn ai_mode_never_reaches_contain() {
        // Contain is the app that acts; a tool only reads, so none leads to it, and Patina does
        // not even link it: it is only ever a module the user installs.
        let all = share(true, &Kind::ALL);
        for t in tools() {
            assert!(!t.name.contains("contain"), "{}", t.name);
        }
        for name in ["contain", "contain_process", "block_address", "quarantine"] {
            assert!(run_tool(name, &json!({"pid": 1}), &all).is_err(), "{name}");
        }
        assert!(!include_str!("../Cargo.toml").contains("contain"));
    }

    #[test]
    fn tool_calls_become_command_lines_without_args() {
        let dir = std::env::temp_dir();
        let d = dir.to_string_lossy().into_owned();
        let all = share(true, &Kind::ALL);
        let a = |tool: &str, args: Value| cli_args(tool, &args, &all);
        assert_eq!(
            a(
                "processes",
                json!({"sort":"memory","top":500,"search":"--args"})
            )
            .unwrap(),
            ["--json", "--sort", "memory", "-n", "200", "--", "--args"]
        );
        assert_eq!(a("process", json!({"pid": 42})).unwrap(), ["--json", "42"]);
        assert!(a("process", json!({"pid": -1})).is_err());
        // The addresses have a switch of their own, also in a process's sockets.
        assert_eq!(
            cli_args(
                "process",
                &json!({"pid": 42}),
                &share(true, &[Kind::Processes])
            )
            .unwrap(),
            ["--json", "--no-addresses", "42"]
        );
        assert_eq!(
            a("disk_usage", json!({"path": d, "logical": true})).unwrap(),
            ["--json", "-n", "20", "--logical", d.as_str()]
        );
        assert_eq!(
            a("git_repositories", json!({"path": d, "top": 0})).unwrap(),
            ["--json", "--git", "-n", "1", d.as_str()]
        );
        assert_eq!(a("volumes", json!({})).unwrap(), ["--json", "--volumes"]);
        assert_eq!(
            a("findings", json!({"unusual": true})).unwrap(),
            ["--json", "--unusual"]
        );
        assert_eq!(a("remote_targets", json!({})).unwrap(), ["--json"]);
        assert_eq!(
            a(
                "remote_view",
                json!({"target": "devbox", "view": "processes"})
            )
            .unwrap(),
            ["--json", "devbox", "processes"]
        );
        assert!(a("remote_view", json!({})).is_err());
        assert!(a("remote_view", json!({"target": "--help"})).is_err());
        assert!(a("remote_view", json!({"target": "devbox", "view": "--json"})).is_err());
        assert!(a("disk_usage", json!({"path": "/no/such/folder"})).is_err());
        assert!(a("largest_files", json!({})).is_err());
        assert!(a("disk_usage", json!({"path": "--logical"})).is_err());
        assert!(a("processes_using_folder", json!({"folder": ""})).is_err());
        assert_eq!(
            a(
                "startup_items",
                json!({"unsigned": true, "kind": "agent", "search": "-x"})
            )
            .unwrap(),
            ["--json", "--unsigned", "--kind", "agent", "--", "-x"]
        );
        assert_eq!(
            a("backups", json!({"at_risk": true})).unwrap(),
            ["--json", "--at-risk"]
        );
        assert_eq!(
            a(
                "network_connections",
                json!({"names": true, "listening": true})
            )
            .unwrap(),
            ["--json", "--names", "--listening", "-n", "20"]
        );
        // Without network addresses shared, none goes out and nothing is looked up.
        let no_addr = share(true, &[Kind::Network]);
        assert_eq!(
            cli_args("network_connections", &json!({"names": true}), &no_addr).unwrap(),
            ["--json", "--no-addresses", "-n", "20"]
        );
        for t in tools() {
            if let Ok(v) = cli_args(t.name, &json!({"path": d, "folder": d, "pid": 1}), &all) {
                assert!(!v.iter().any(|x| x == "--args"), "{}", t.name);
            }
        }
    }

    #[test]
    fn the_readme_names_every_kind() {
        let readme = include_str!("../README.md");
        for kind in Kind::ALL {
            assert!(
                readme.contains(&format!("`{}`", kind.key())),
                "{}",
                kind.key()
            );
        }
    }
}
