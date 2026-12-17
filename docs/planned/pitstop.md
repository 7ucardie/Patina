# Pitstop (working name)

**What on this Mac is out of date?** Outdated software is the most common way in, and seeing it
usually takes a paid tool. Pitstop lists what is installed, what version it is, and what the newest
version is, in one table.

Repository, when there is one: `7ucardie/Pitstop`. Crate: `patina-pitstop`. Program: `pitstop`.

## What it reads

| Source | Installed version from | Newest version from | Network |
|---|---|---|---|
| Homebrew formulae and casks | `brew outdated --json=v2` | Homebrew's own local index | none: Pitstop never runs `brew update`, and shows how old the index is |
| Apps in /Applications and ~/Applications | `Info.plist` (`CFBundleShortVersionString`) | the app's own update feed (`SUFeedURL`) | one https request to that app's vendor |
| App Store apps | `Info.plist`, known by their receipt | Apple's lookup by bundle id | one https request to Apple |
| macOS itself | `sw_vers` | `softwareupdate --list` | Apple, through macOS |

An app with no feed and no receipt is listed as "unknown", never as "up to date".

Later, not in the first version: developer tools (`rustup`, `cargo install`, `npm -g`, `pipx`), and
the dependencies of a project Hangar knows.

## Rules

- **It looks, it never updates.** A row shows the command that would update it (`brew upgrade <name>`)
  to copy. Whether updating ever becomes a Contain action is an open question below.
- **Nothing leaves the Mac until asked.** Opening Pitstop shows the inventory and what Homebrew already
  knows, offline. The feeds are asked only after the user presses Check, and the sheet lists the hosts
  first: asking a vendor's feed tells that vendor the app is installed here.
- **No daemon, no schedule.** It answers when opened; `pitstop --json` answers and exits.
- A version comparison is a plain function with tests: `1.10` is newer than `1.9`, a build number is
  not a version, and a feed that cannot be parsed is "unknown".

## Links

Out, from a row:

- Inspect in Redline: is it running now.
- Show in Relay: what it connects to.
- Show in Ignition: does it start by itself.
- Inspect in RustDU: its folder.

In:

- Redline, a process: "Is it up to date?"
- Scout, a finding about an app: the same.

In Patina this is one new `Jump` variant (an app's path) with its line in the test. Raised only to a
side that named the protocol revision it arrives with.

## AI mode

One read-only tool, `pitstop --json`, behind its own kind in `ai.share`, off until ticked. It never
triggers the Check: an AI tool sees what the last Check found, with its time.

## Not planned

- Updating by itself, or in the background.
- A vulnerability lookup (matching versions to CVEs). Useful, but it is a second product: a database,
  its freshness, and false alarms.
- Windows. Patch tools exist there; the suite is for the Mac.

## Open questions

1. Is updating an action for Contain? Contain pauses, quarantines and blocks: it contains. Updating is
   repair. It may fit better as a copied command forever.
2. Does `brew outdated` without `brew update` mislead more than it helps when the index is weeks old?
3. Other apps already do this alone (Latest, Updatest). Pitstop's reason to exist is the links: from an
   outdated app to its processes, connections and startup items. Is that enough?
4. The name.
