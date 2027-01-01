# Patina

Redline, RustDU, Hangar, Ignition, Spare, Relay, Scout, Lookout and Seatbelt in one window: Rust (edition 2024), egui/eframe. macOS only, because
Redline is. Patina is a shell: the apps are compiled-in sections today, and become modules (processes
of their own that draw in the window) one by one: Redline, Spare, Ignition and Relay are.

## Checks

Run all three before saying a change works, and quote their result:

```sh
sh scripts/fetch-apps.sh    # once: puts the apps in apps/, at the commits scripts/apps.lock pins
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## Rules

- Code by [ponytail](https://github.com/DietrichGebert/ponytail): the smallest change that fully solves the task.
  In this order: leave it out, reuse what is here, std or macOS itself, a crate already in Cargo.toml, and only
  then new code. No new dependency for a few lines, no option or abstraction nobody asked for; deleting beats
  adding. Never cut checks on input from outside, errors that would lose data, security, accessibility or tests.
- A new dependency is named in the pull request, with what it saves and when it was last worked on. An old crate is not
  a dead one: what counts is whether its repository still answers, and RustSec's word on it.
- Patina holds no feature of its own. It owns the window, the rail and the way from one app to
  another; anything an app shows or does is changed in that app's repository.
- The apps do not know each other. Each raises a `Link`; `Jump` in src/main.rs decides which app
  answers it. A new link is a variant there, with a line in the test.
- Patina reaches an app only through `Part` in src/parts.rs. A new compiled-in app is a `Section`, an
  impl of `Part`, a line in `parts::start`, an icon in assets/ and a line in scripts/apps.lock.
- A module is an app run as a process of its own (`<app> --patina-module`) that draws inside the
  window: src/module.rs is the protocol and is copied verbatim into every module, so change it in all of
  them at once (keep `Hello` variant 0 with `protocol` first). A change an older side could not read
  bumps `PROTOCOL`; a message appended at the end of `ToModule` or `FromModule` bumps `REVISION`
  instead and is only sent to a side that named that revision after its hello (`encode_hello`,
  `hello_revision`), so Patina 0.2.0 and the modules of protocol 1 keep working both ways. The protocol
  is at revision 2: 1 added file panels, 2 the Contain links. Postcard
  names a variant by its index: never insert or reorder one. src/host.rs runs one behind `Part`: all
  pipe I/O on its own threads, the window shows the last frame and never waits, except for a file
  panel a module asked for (`FromModule::Dialog`), shown as a sheet on the window from `Suite::logic`
  while the module is on screen, as a compiled-in app's is; a module that exits, crashes or stops
  answering for 5 s shows its reason and Restart, and never takes Patina down. A module named like a section stands in for it.
- Contain, the one app of the suite that acts, is only a module installed from the catalog: never a
  compiled-in section, never reached by `patina mcp`. Its links are `Jump::Contain`; `Suite::contain`
  hands them to the Contain module or opens the Apps window on it, and never installs it.
- Modules live in `~/Library/Application Support/Patina/modules/<owner>__<name>/` (the `.app` and an
  `info` file); `module = /path/App.app` in the settings runs a local build as one. src/modules.rs
  installs, finds and removes them, parses catalog.json, compares versions and swaps Patina's bundle;
  each of those is a plain function with a test.
- An app starts the first time its section is opened and is paused or idle while off screen.
- All the apps are on the same eframe version as Patina: two versions of egui cannot share
  a window.
- Patina owns the look: an embedded app never sets visuals. Theme files are parsed by
  `Theme::parse`, a plain function with fixture tests; a new key gets a row in the README table.
- The menu bar is built from each app's `menus()`; Patina's own ids start with `patina.`, every
  other id goes to the app on screen.
- Patina reaches the network only in src/external.rs, over https, at three places: GitHub's release
  API (api.github.com), the downloads a release lists (github.com), and the catalog at
  `external::CATALOG_URL` (that host and path only). It does so when the user installs or updates, when
  the Apps window opens (the catalog, at most once a day), and for the update check at start and every 6
  hours, which a setting turns off.
- An install checks the archive against the release's `SHA256SUMS` and refuses on a mismatch or a
  missing entry, unpacks it marked as a download (quarantine), and asks macOS (`spctl`). An app macOS
  accepts is installed with its quarantine left alone; only for one it rejects, after the user chose
  "Install and allow", is the quarantine removed from that bundle. Never remove it otherwise. An app
  added from GitHub before modules (`github:` in the rail) stays marked.
- Patina replaces its own bundle only when it runs from one: unpacked next to it, swapped by rename,
  the old one kept until the new one has started, and put back if it does not.
- `patina mcp` (src/mcp.rs) serves the apps to an AI tool over stdio, never a port. It serves nothing
  unless the setting `ai` is `on`, and only the kinds in `ai.share`, read again for every message. A tool
  is an app's own command-line output (`<app>::cli::output`) or a read of its data, never an action; it
  never passes `--args`. A new tool is a line in `tools()` with its `Kind`, and `cli_args` has a test.
  `handle` and `cli_args` are plain functions with tests.
- evals/ asks an AI questions about a made-up Mac through the tools as Patina offers them. A changed tool or
  instruction: `UPDATE_EVALS=1 cargo test --locked evals`, then `python3 evals/run.py` (needs a signed-in
  Claude Code) or the Evals workflow, which only starts by hand and never on a PR. A new tool gets a question and answers in evals/mac.py. Never loosen a goal or an
  expected answer to make a run pass; say it when the evals were not run.
- AI mode is turned on only in src/ai.rs: a sheet with every kind off until ticked, then `ai = on`. Every
  start sets `ai = off` unless `ai.start_on = true` (`off_at_start`). `share_text` writes what
  `Share::from_settings` reads, and both have tests.
- Connect (src/connect.rs) writes outside Patina only after the user confirms its dialog, which shows the
  exact command or file. A tool with its own `mcp add` is asked through it (`add_args`); only Claude
  Desktop's file is edited, keeping every other key, with a backup made first and a rename to swap it in.
  It never removes a server. It runs on a thread, and tests use fake tools and temp files, never a real
  tool's settings. `add_args`, `search_dirs`, `find`, `desktop_config` and `plan` have tests.
- Keep docs/STABILITY.md: settings keys, theme keys, the module protocol and the arguments are added to, never
  renamed or dropped. Until 1.0.0 no new section goes in, only repairs; its list says what is left.
- apps/ is not part of this repository. Never commit it.
- Patina builds against the commits in scripts/apps.lock, never an app's moving branch: moving a pin is a
  change of its own (scripts/update-apps.sh, a fresh fetch, `python3 scripts/app_versions.py`, `cargo update -w`),
  committed with Cargo.toml and Cargo.lock. Cargo.toml asks for each app's fetched version exactly, as
  crates.io needs a version next to a path; CI checks they match.
  A change that needs a new app commit pins it, even on that app's PR branch, until the app PR is merged.
- scripts/macs.py decides when CI gets a Mac and when a run is tried again, for every repository of the suite:
  they use .github/actions/mac and .github/actions/retry pinned by commit. When it cannot find out, a Mac is
  needed. A skipped `macos-latest` never counts as tested, and for a release an Intel Mac (`macos-26-intel`,
  only CI's second attempt) does not either. Plain functions with tests.
- site/index.html is the website, written by hand: a new app, integration or way to install goes there too, and
  it names no number of apps, versions or anything else that is out of date at the next release.
- Comment only the why. Update README.md when a section, link, script, module, catalog entry or
  network use changes. A module's whole pipeline (hello, a first frame, Quit) is tested in that app's
  repository against its own binary.
