//! `seatbelt-cli`: the facts as a table, or as JSON with `--json`. It only reads.

use std::process::Command;

const HELP: &str = "seatbelt-cli: is this Mac's own protection on, and what is open?
Usage: seatbelt-cli [--json]
  (nothing)        the facts as a table: on, off or ? and what that means
  --json           the same as JSON
  -h, --help       this help
  -V, --version    the version
It asks macOS's own tools as you, changes nothing and reaches no network. What it could
not read is shown as ?, never as safe.";

fn ask(tool: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(tool).args(args).output().ok()?;
    let mut said = String::from_utf8_lossy(&out.stdout).into_owned();
    said.push_str(&String::from_utf8_lossy(&out.stderr));
    Some(said)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => false,
        ["--json"] => true,
        ["-h" | "--help"] => return println!("{HELP}"),
        ["-V" | "--version"] => return println!("seatbelt-cli {}", env!("CARGO_PKG_VERSION")),
        _ => {
            eprintln!("{HELP}");
            std::process::exit(2);
        }
    };
    let apps: Vec<String> = std::fs::read_dir("/Applications")
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    let facts = seatbelt::facts(&ask, &apps);
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&facts).expect("facts are plain data")
        );
    } else {
        print!("{}", seatbelt::table(&facts));
    }
}
