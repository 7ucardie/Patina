<p align="center"><img src="assets/patina.png" width="160" alt="Patina logo"></p>

<h1 align="center">Patina</h1>

<p align="center">
  <a href="https://github.com/7ucardie/Patina/actions/workflows/ci.yml">
    <img alt="CI" src="https://img.shields.io/github/actions/workflow/status/7ucardie/Patina/ci.yml?branch=main&label=CI&style=for-the-badge">
  </a>
  <a href="LICENSE">
    <img alt="License: MIT" src="https://img.shields.io/badge/license-MIT-009688.svg?style=for-the-badge">
  </a>
  <a href="https://github.com/7ucardie/Patina/issues">
    <img alt="GitHub Issues" src="https://img.shields.io/github/issues/7ucardie/Patina?color=F44336&style=for-the-badge">
  </a>
  <a href="https://github.com/7ucardie/Patina/stargazers">
    <img alt="GitHub Stars" src="https://img.shields.io/github/stars/7ucardie/Patina?color=FFEB3B&style=for-the-badge">
  </a>
</p>
<p align="center">
  <img alt="Rust edition 2024" src="https://img.shields.io/badge/Rust-edition%202024-DEA584.svg?logo=rust&logoColor=white&style=for-the-badge">
  <img alt="egui 0.38" src="https://img.shields.io/badge/egui-0.38-FF5722.svg?style=for-the-badge">
  <img alt="macOS arm64 and x64" src="https://img.shields.io/badge/macOS-arm64%20%7C%20x64-000000.svg?logo=apple&logoColor=white&style=for-the-badge">
</p>

Six tools for your Mac in one window: what is running, where the disk space went, which
projects live on it, what starts by itself, what would be lost if the disk died, and who it talks
to. Each is an app of its own; Patina puts them side by side and carries the folder
you are looking at from one to the next. Rust and egui, for macOS.

## Install

Download `patina-<version>-darwin-arm64.tar.gz` (Apple silicon) or `-darwin-amd64.tar.gz` (Intel) from
the [latest release](https://github.com/7ucardie/Patina/releases/latest), unpack it and move `Patina.app`
to Applications. `SHA256SUMS` in the release lists the checksum of each file. The app is not signed with
a Developer ID yet: the first time, macOS refuses to open it; allow it under System Settings › Privacy &
Security › Open Anyway.

Or [build it yourself](#build-and-run). A tag `vX.Y.Z` that matches the version in Cargo.toml makes a
release: the Release workflow builds both archives and publishes them.

## What it shows

| Section | App | Shows |
| --- | --- | --- |
| Redline (⌘1) | [Redline](https://github.com/7ucardie/Redline) | Every process with CPU, memory, disk and network, and for the selected one what it is, who started and signed it, its open files, sockets, threads and a stack sample |
| RustDU (⌘2) | [RustDU](https://github.com/7ucardie/RustDU) | Disk usage of a folder as a sortable tree, the git repositories in it, and the volumes |
| Hangar (⌘3) | [Hangar](https://github.com/evandervecht/hangar) | Every AI coding project on the machine: its agent, sessions, git state and plugins |
| Ignition (⌘4) | [Ignition](https://github.com/7ucardie/Ignition) | Everything that starts by itself: launch agents and daemons, login items, cron jobs and extensions, with their state, what starts them and who signed them |
| Spare (⌘5) | [Spare](https://github.com/7ucardie/Spare) | Whether Time Machine is set up and recent, and for each folder and git repository whether the work in it exists anywhere else: a backup, a cloud-synced folder, a git remote |
| Relay (⌘6) | [Relay](https://github.com/7ucardie/Relay) | Every network connection and listening port, per process, with the remote host's name from reverse DNS and the traffic on each |

The rail on the left switches between them. An app starts the first time you open its section, and
keeps working while you look at another: a scan started in RustDU finishes while you are in Redline.
Redline stops sampling while it is off screen.

**The menu bar** at the top of the screen shows the menus of the section on screen: View and Process
for Redline, File, Edit, View and Help for RustDU, Hangar for Hangar, File, View and Item for Ignition, File, View, Backup and Folder for Spare, View and Connection for Relay. Patina adds Apps… and Theme… to
its own menu, and Go, with the sections.

**Inspect in …**: right-click a row, or use the buttons in an app's inspector, to open what you are
looking at in another section of the same window.

| In | On | Action | Opens |
| --- | --- | --- | --- |
| Redline | a process | Inspect in RustDU | RustDU, scanning the app itself or, for a process that is not an app, its working folder |
| Redline | a process | Inspect in Hangar | Hangar, on the project its working folder belongs to |
| RustDU | a folder, or a file's folder | Inspect in Redline | Redline, listing only the processes that run from it, work in it or have a file in it open, each with the reason |
| RustDU | a git repository | Inspect in Hangar | Hangar, on that project |
| Hangar | a project | Inspect in RustDU | RustDU, scanning the project folder |
| Hangar | a project | Inspect in Redline | Redline, listing the processes using the project folder |
| Ignition | a running item | Inspect in Redline | Redline, on that process |
| Ignition | an item | Inspect in RustDU | RustDU, scanning the folder of its program |
| Spare | a folder | Inspect in RustDU | RustDU, scanning that folder |
| Spare | a git repository | Inspect in Hangar | Hangar, on that project |
| Relay | a connection or port | Inspect in Redline | Redline, on the process that owns it |

In Redline the folder shows as a chip next to the search field; click it to list everything again.
When Hangar does not know a project for a folder, it searches for the folder's name instead.

**Apps** (Apps, at the bottom of the rail, or right-click an icon): hide a built-in section, show it
again (a section that comes with a newer Patina shows up at the end of the rail), and put the icons in the order you want. **Add from GitHub** takes `owner/name` or a github.com
link, downloads the latest release of that repository for macOS (a `.tar.gz`, `.zip` or `.dmg` holding
an `.app`, for this Mac's processor when there is a choice) and adds its icon to the rail. Update
fetches the latest release again; Remove deletes the app.

An added app opens in a window of its own: only the built-in apps are part of the Patina window
and take part in Inspect in …. It is kept in `~/Library/Application Support/Patina/apps/` and marked as
a download, so macOS checks it the first time it opens, exactly as if you had downloaded it yourself.
Patina only fetches from github.com, and only when you choose Add or Update.

**Themes** (Theme, at the bottom of the rail), in two groups. **System**: Auto (light or dark as macOS
is set), Light, Dark and Mint. **User**: your own. Type a name and choose Add from current to start one
from the colors on screen, then change its colors there; every change is saved and shown at once.
System themes cannot be changed.

A user theme is a text file in `~/Library/Application Support/Patina/themes/`, named `<name>.theme`:

```
# Near-black blue, light grey text, mint accent.
base       = dark
background = #0e1117
surface    = #0a0b10
text       = #ededed
accent     = #4aeabc
border     = #253040
```

| Key | Sets |
| --- | --- |
| `base` | `dark` or `light`: the look the colors are laid over. Default `dark` |
| `background` | Panels and windows |
| `surface` | Text fields |
| `text` | Text. Buttons and table stripes are shades between background and text |
| `accent` | Selection and links |
| `border` | Lines between panels and around widgets. Left out: a shade between background and text |

Every key is optional; a color that is left out keeps the one of the base. Lines starting with `#` are
comments. Edit a file by hand and choose Reload; a file with a mistake is listed with the line it is on.
The theme applies to every section. Colors that carry meaning (the CPU bars, Hangar's git state)
stay as the apps draw them.

**Each app keeps its own settings and data** in the place it uses when run alone: RustDU's last scan,
Hangar's database and configuration. Patina itself stores the chosen theme, your themes, the order of
the rail and the apps you added. Their menu-bar icons, start at
login and theme choices belong to the standalone apps and are left out here.

**Other users' processes** show CPU and memory only, as in Redline: run `sudo patina` to see their
files, sockets and threads.

## Build and run

The six apps are fetched next to this crate, then it builds like any other:

```sh
sh scripts/fetch-apps.sh
cargo run --release                        # opens on Redline
cargo run --release -- hangar              # opens on that section
cargo run --release -- rustdu ~/code       # a section and the folder to open it with
cargo run --release -- ~/code              # a folder alone: disk usage
```

The script leaves a folder that is already in `apps/` alone, so you can put your own checkout or a
symlink there to work on an app and Patina together.

Checks, as CI runs them on macOS:

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

Successful CI runs also store an ad-hoc signed Apple Silicon app under the workflow run's Artifacts.
That build is not notarized.

## Package and sign

`packaging/macos-app.sh` wraps the binary in `Patina.app` with the icon and signs it ad hoc, or with
`SIGN_IDENTITY` set, with your Developer ID and the hardened runtime:

```sh
cargo build --release
sh packaging/macos-app.sh target/release/patina 0.1.0 out
SIGN_IDENTITY="Developer ID Application: Your Name (TEAMID)" sh packaging/macos-app.sh target/release/patina 0.1.0 out
```

## Layout

```
src/main.rs             the window: rail, sections, menu bar, and which app answers which link
src/parts.rs            each app behind one adapter: start it, draw it, its menus and its links
src/external.rs         apps added from GitHub: choosing the download, unpacking, removing
src/settings.rs         what Patina remembers between runs
src/theme.rs            themes: the file format, the colors they set, the Theme window
themes/                 the system themes that ship with Patina
scripts/fetch-apps.sh   clones Redline, RustDU, Hangar, Ignition, Spare and Relay into apps/
apps/                   the six apps, each a library with `App::embedded`; not in this repository
assets/                 icons
packaging/              macOS .app script
```
