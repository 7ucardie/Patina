# Patina

Redline, RustDU, Hangar, Ignition, Spare and Relay in one window: Rust (edition 2024), egui/eframe. macOS only, because
Redline is.

## Checks

Run all three before saying a change works, and quote their result:

```sh
sh scripts/fetch-apps.sh    # once: puts the apps in apps/
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## Rules

- Patina holds no feature of its own. It owns the window, the rail and the way from one app to
  another; anything an app shows or does is changed in that app's repository.
- The apps do not know each other. Each raises a `Link`; `Jump` in src/main.rs decides which app
  answers it. A new link is a variant there, with a line in the test.
- Patina reaches an app only through `Part` in src/parts.rs. A new app is a `Section`, an impl of
  `Part`, a line in `parts::start`, an icon in assets/ and a line in scripts/fetch-apps.sh.
- An app starts the first time its section is opened and is paused or idle while off screen.
- All the apps are on the same eframe version as Patina: two versions of egui cannot share
  a window.
- Patina owns the look: an embedded app never sets visuals. Theme files are parsed by
  `Theme::parse`, a plain function with fixture tests; a new key gets a row in the README table.
- The menu bar is built from each app's `menus()`; Patina's own ids start with `patina.`, every
  other id goes to the app on screen.
- Patina reaches the network only in src/external.rs, only github.com over https, and only when
  the user chooses Add or Update. An added app is always marked as a download (quarantine), so
  macOS checks it; never remove that.
- apps/ is not part of this repository. Never commit it.
- Comment only the why. Update README.md when a section, link or script changes.
