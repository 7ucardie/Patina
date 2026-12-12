//! Connect: writes Patina into an AI tool's MCP settings, after the user said yes in the AI window.
//!
//! A tool that has its own `mcp add` command is asked through it, because each keeps its own format
//! and changes it between versions (opencode moved its servers under `mcp.servers`). Claude Desktop
//! has no such command, so its JSON file is edited: every other key kept, the old file kept next to
//! it as a backup, the new one swapped in by rename.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The name Patina's server gets in every tool.
pub const NAME: &str = "patina";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    ClaudeCode,
    ClaudeDesktop,
    Codex,
    Gemini,
    Opencode,
}

impl Tool {
    pub const ALL: [Tool; 5] = [
        Tool::ClaudeCode,
        Tool::ClaudeDesktop,
        Tool::Codex,
        Tool::Gemini,
        Tool::Opencode,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Tool::ClaudeCode => "Claude Code",
            Tool::ClaudeDesktop => "Claude Desktop",
            Tool::Codex => "Codex",
            Tool::Gemini => "Gemini CLI",
            Tool::Opencode => "opencode",
        }
    }

    /// The command-line program, for the tools that add servers themselves.
    pub fn program(self) -> Option<&'static str> {
        match self {
            Tool::ClaudeCode => Some("claude"),
            Tool::ClaudeDesktop => None,
            Tool::Codex => Some("codex"),
            Tool::Gemini => Some("gemini"),
            Tool::Opencode => Some("opencode"),
        }
    }
}

/// The arguments that make `tool` start `exe mcp` in every project, not only the folder it was
/// asked from: Patina asks from no project at all.
pub fn add_args(tool: Tool, exe: &Path) -> Option<Vec<String>> {
    let exe = exe.display().to_string();
    let args: &[&str] = match tool {
        Tool::ClaudeCode => &["mcp", "add", "--scope", "user", NAME, "--"],
        Tool::Codex => &["mcp", "add", NAME, "--"],
        Tool::Gemini => &["mcp", "add", "--scope", "user", NAME],
        Tool::Opencode => &["mcp", "add", NAME, "--global", "--"],
        Tool::ClaudeDesktop => return None,
    };
    let mut v: Vec<String> = args.iter().map(|s| s.to_string()).collect();
    v.push(exe);
    v.push("mcp".into());
    Some(v)
}

/// Where to look for the programs. An app opened from the Finder gets launchd's short PATH, not the
/// shell's, so the usual install places are added after it.
pub fn search_dirs(home: &Path, path: Option<&str>) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = path
        .unwrap_or("")
        .split(':')
        .filter(|d| !d.is_empty())
        .map(PathBuf::from)
        .collect();
    for d in ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"] {
        dirs.push(PathBuf::from(d));
    }
    for d in [
        ".local/bin",
        ".claude/local",
        ".npm-global/bin",
        ".bun/bin",
        ".opencode/bin",
        ".volta/bin",
        ".cargo/bin",
    ] {
        dirs.push(home.join(d));
    }
    let mut seen = Vec::new();
    dirs.retain(|d| {
        let new = !seen.contains(d);
        seen.push(d.clone());
        new
    });
    dirs
}

pub fn find(program: &str, dirs: &[PathBuf], is_file: impl Fn(&Path) -> bool) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(program)).find(|p| is_file(p))
}

pub fn desktop_config_path(home: &Path) -> PathBuf {
    home.join("Library/Application Support/Claude/claude_desktop_config.json")
}

/// Claude Desktop's settings with Patina's server in them. Refuses a file it cannot read as a JSON
/// object rather than replace what the user wrote.
pub fn desktop_config(existing: Option<&str>, exe: &Path) -> Result<String, String> {
    let mut root = match existing.map(str::trim) {
        None | Some("") => serde_json::Map::new(),
        Some(text) => match serde_json::from_str::<serde_json::Value>(text) {
            Ok(serde_json::Value::Object(map)) => map,
            Ok(_) => return Err("the file is not a JSON object".into()),
            Err(e) => return Err(format!("the file is not valid JSON ({e})")),
        },
    };
    let servers = root
        .entry("mcpServers")
        .or_insert_with(|| serde_json::Value::Object(Default::default()));
    let Some(servers) = servers.as_object_mut() else {
        return Err("mcpServers in the file is not an object".into());
    };
    servers.insert(
        NAME.into(),
        serde_json::json!({ "command": exe.display().to_string(), "args": ["mcp"] }),
    );
    let mut out = serde_json::to_string_pretty(&root).map_err(|e| e.to_string())?;
    out.push('\n');
    Ok(out)
}

/// What a tool's state is before connecting, as the window shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// The program, or Claude Desktop's settings folder.
    At(PathBuf),
    Missing,
}

/// Looks for every tool. Run on a thread: it touches the disk.
pub fn look(home: &Path, path: Option<&str>) -> Vec<(Tool, Found)> {
    let dirs = search_dirs(home, path);
    Tool::ALL
        .into_iter()
        .map(|tool| {
            let found = match tool.program() {
                Some(p) => find(p, &dirs, Path::is_file),
                None => {
                    let dir = desktop_config_path(home);
                    let dir = dir.parent().map(Path::to_path_buf).unwrap_or_default();
                    dir.is_dir().then_some(dir)
                }
            };
            (tool, found.map_or(Found::Missing, Found::At))
        })
        .collect()
}

/// The models of `ollama list`: the first column, without the header.
pub fn parse_ollama_list(text: &str) -> Vec<String> {
    text.lines()
        .skip_while(|l| !l.trim_start().starts_with("NAME"))
        .skip(1)
        .filter_map(|l| l.split_whitespace().next().map(String::from))
        .collect()
}

/// The models a local Ollama has, or None when Ollama is not installed. Run on a thread: it runs
/// `ollama list`, which only asks the local Ollama server and lists what is downloaded.
pub fn local_models(home: &Path, path: Option<&str>) -> Option<Result<Vec<String>, String>> {
    let dirs = search_dirs(home, path);
    let ollama = find("ollama", &dirs, Path::is_file).or_else(|| {
        Some(PathBuf::from(
            "/Applications/Ollama.app/Contents/Resources/ollama",
        ))
        .filter(|p| p.is_file())
    })?;
    Some(run(&ollama, &["list".to_string()], &dirs).map(|t| parse_ollama_list(&t)))
}

/// What connecting will do, in words for the dialog.
pub fn plan(tool: Tool, found: &Path, exe: &Path, home: &Path) -> String {
    match add_args(tool, exe) {
        Some(args) => format!(
            "Patina will run:\n{} {}",
            found.display(),
            args.iter().map(|a| quote(a)).collect::<Vec<_>>().join(" ")
        ),
        None => {
            let file = desktop_config_path(home);
            format!(
                "Patina will add a server named \"{NAME}\" to\n{}\nand keep the old file as {}. \
                 Restart Claude Desktop afterwards.",
                file.display(),
                backup_path(&file).display()
            )
        }
    }
}

fn quote(a: &str) -> String {
    if a.contains(' ') {
        format!("\"{a}\"")
    } else {
        a.to_string()
    }
}

pub fn backup_path(file: &Path) -> PathBuf {
    let mut name = file.file_name().unwrap_or_default().to_os_string();
    name.push(".patina-backup");
    file.with_file_name(name)
}

/// Connects one tool. Run on a thread: it runs a program or writes a file.
pub fn connect(
    tool: Tool,
    found: &Path,
    exe: &Path,
    home: &Path,
    path: Option<&str>,
) -> Result<String, String> {
    match add_args(tool, exe) {
        Some(args) => run(found, &args, &search_dirs(home, path)).map_err(|e| {
            if e.contains("already exists") {
                format!(
                    "{e} (remove it in {} to point it at this Patina)",
                    tool.name()
                )
            } else {
                e
            }
        }),
        None => write_desktop(&desktop_config_path(home), exe),
    }
}

fn run(program: &Path, args: &[String], dirs: &[PathBuf]) -> Result<String, String> {
    // The tools are often scripts that start with `#!/usr/bin/env node`; give them the same places to
    // look that Patina used to find them.
    let path = std::env::join_paths(dirs).map_err(|e| e.to_string())?;
    let mut child = Command::new(program)
        .args(args)
        .env("PATH", path)
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("could not start {}: {e}", program.display()))?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() > Duration::from_secs(30) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("it did not answer within 30 seconds".into());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(e.to_string()),
        }
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    let text = |b: &[u8]| String::from_utf8_lossy(b).trim().to_string();
    let said = [text(&out.stdout), text(&out.stderr)]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    if out.status.success() {
        Ok(if said.is_empty() {
            "Connected.".into()
        } else {
            said
        })
    } else {
        Err(if said.is_empty() {
            format!("it exited with {}", out.status)
        } else {
            said
        })
    }
}

fn write_desktop(file: &Path, exe: &Path) -> Result<String, String> {
    let existing = match std::fs::read_to_string(file) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("could not read {}: {e}", file.display())),
    };
    let new = desktop_config(existing.as_deref(), exe)?;
    if existing.as_deref().map(str::trim) == Some(new.trim()) {
        return Ok("Already connected.".into());
    }
    // The first backup is the file as it was before Patina ever touched it; a later connect keeps it.
    let backup = backup_path(file);
    if existing.is_some() && !backup.exists() {
        std::fs::copy(file, &backup).map_err(|e| format!("could not keep a backup: {e}"))?;
    }
    let tmp = file.with_extension("json.patina-new");
    std::fs::write(&tmp, new).map_err(|e| format!("could not write {}: {e}", tmp.display()))?;
    std::fs::rename(&tmp, file)
        .map_err(|e| format!("could not replace {}: {e}", file.display()))?;
    Ok("Connected. Restart Claude Desktop to use it.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &str = "/Applications/Patina.app/Contents/MacOS/patina";

    #[test]
    fn each_tool_adds_patina_for_every_project() {
        let exe = Path::new(EXE);
        let line = |t| add_args(t, exe).unwrap().join(" ");
        assert_eq!(
            line(Tool::ClaudeCode),
            format!("mcp add --scope user patina -- {EXE} mcp")
        );
        assert_eq!(line(Tool::Codex), format!("mcp add patina -- {EXE} mcp"));
        assert_eq!(
            line(Tool::Gemini),
            format!("mcp add --scope user patina {EXE} mcp")
        );
        assert_eq!(
            line(Tool::Opencode),
            format!("mcp add patina --global -- {EXE} mcp")
        );
        assert_eq!(add_args(Tool::ClaudeDesktop, exe), None);
        for t in Tool::ALL {
            assert_eq!(t.program().is_none(), add_args(t, exe).is_none(), "{t:?}");
        }
    }

    #[test]
    fn ollama_models_are_read() {
        let text = "NAME                ID              SIZE      MODIFIED\nqwen3:8b            500a1f067a9f    5.2 GB    2 weeks ago\nllama3.2:latest     a80c4f17acd5    2.0 GB    3 days ago\n";
        assert_eq!(parse_ollama_list(text), vec!["qwen3:8b", "llama3.2:latest"]);
        assert!(parse_ollama_list("NAME ID SIZE MODIFIED\n").is_empty());
        assert!(parse_ollama_list("could not connect to ollama app, is it running?").is_empty());
    }

    #[test]
    fn programs_are_found_beyond_launchds_path() {
        let home = Path::new("/Users/me");
        let dirs = search_dirs(home, Some("/usr/bin:/bin:/opt/homebrew/bin"));
        assert_eq!(dirs[0], PathBuf::from("/usr/bin"));
        assert_eq!(
            dirs.iter().filter(|d| d.ends_with("homebrew/bin")).count(),
            1
        );
        assert!(dirs.contains(&PathBuf::from("/Users/me/.local/bin")));
        let there = PathBuf::from("/Users/me/.bun/bin/opencode");
        assert_eq!(find("opencode", &dirs, |p| p == there), Some(there.clone()));
        assert_eq!(find("codex", &dirs, |_| false), None);
        assert!(search_dirs(home, None).len() > 4);
    }

    #[test]
    fn desktop_config_keeps_what_was_there() {
        let exe = Path::new(EXE);
        let fresh: serde_json::Value =
            serde_json::from_str(&desktop_config(None, exe).unwrap()).unwrap();
        assert_eq!(fresh["mcpServers"]["patina"]["command"], EXE);
        assert_eq!(
            fresh["mcpServers"]["patina"]["args"],
            serde_json::json!(["mcp"])
        );
        assert!(desktop_config(Some("  \n"), exe).is_ok());

        let before = r#"{"theme":"dark","mcpServers":{"other":{"command":"x","args":[]},"patina":{"command":"old"}},"zeta":1}"#;
        let after = desktop_config(Some(before), exe).unwrap();
        let v: serde_json::Value = serde_json::from_str(&after).unwrap();
        assert_eq!(v["theme"], "dark");
        assert_eq!(v["zeta"], 1);
        assert_eq!(v["mcpServers"]["other"]["command"], "x");
        assert_eq!(v["mcpServers"]["patina"]["command"], EXE);
        // The user's order stays: their file, not ours.
        assert!(after.find("theme").unwrap() < after.find("zeta").unwrap());
        assert!(after.find("\"other\"").unwrap() < after.find("\"patina\"").unwrap());
        assert!(after.ends_with("}\n"));

        assert!(desktop_config(Some("[1]"), exe).is_err());
        assert!(desktop_config(Some("{ not json"), exe).is_err());
        assert!(desktop_config(Some(r#"{"mcpServers":3}"#), exe).is_err());
    }

    #[test]
    fn the_dialog_says_what_happens() {
        let home = Path::new("/Users/me");
        let exe = Path::new("/Applications/My Patina.app/Contents/MacOS/patina");
        let p = plan(
            Tool::ClaudeCode,
            Path::new("/opt/homebrew/bin/claude"),
            exe,
            home,
        );
        assert!(p.contains("/opt/homebrew/bin/claude mcp add --scope user patina -- \"/Applications/My Patina.app/Contents/MacOS/patina\" mcp"), "{p}");
        let d = plan(Tool::ClaudeDesktop, Path::new("/x"), exe, home);
        assert!(
            d.contains("/Users/me/Library/Application Support/Claude/claude_desktop_config.json")
        );
        assert!(d.contains("claude_desktop_config.json.patina-backup"));
    }

    #[cfg(unix)]
    #[test]
    fn a_tool_is_run_with_its_arguments_and_its_answer_comes_back() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("patina-run-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("claude");
        std::fs::write(&fake, "#!/bin/sh\necho \"added: $*\"\n").unwrap();
        std::fs::set_permissions(&fake, std::fs::Permissions::from_mode(0o755)).unwrap();
        let said = connect(Tool::ClaudeCode, &fake, Path::new(EXE), &dir, None).unwrap();
        assert_eq!(
            said,
            format!("added: mcp add --scope user patina -- {EXE} mcp")
        );
        std::fs::write(&fake, "#!/bin/sh\necho 'already exists' >&2\nexit 1\n").unwrap();
        let err = connect(Tool::ClaudeCode, &fake, Path::new(EXE), &dir, None).unwrap_err();
        assert_eq!(
            err,
            "already exists (remove it in Claude Code to point it at this Patina)"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn desktop_file_is_backed_up_and_replaced() {
        let dir = std::env::temp_dir().join(format!("patina-connect-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("claude_desktop_config.json");
        std::fs::write(&file, r#"{"a":1}"#).unwrap();
        write_desktop(&file, Path::new(EXE)).unwrap();
        assert_eq!(
            std::fs::read_to_string(backup_path(&file)).unwrap(),
            r#"{"a":1}"#
        );
        let v: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(v["a"], 1);
        assert_eq!(v["mcpServers"]["patina"]["command"], EXE);
        assert_eq!(
            write_desktop(&file, Path::new(EXE)).unwrap(),
            "Already connected."
        );
        std::fs::write(&file, r#"{"b":2}"#).unwrap();
        write_desktop(&file, Path::new(EXE)).unwrap();
        assert_eq!(
            std::fs::read_to_string(backup_path(&file)).unwrap(),
            r#"{"a":1}"#
        );
        std::fs::write(&file, "nope").unwrap();
        assert!(write_desktop(&file, Path::new(EXE)).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "nope");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
