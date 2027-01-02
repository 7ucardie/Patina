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

The tools of the Patina suite in one window: what is running, where the disk space went, which
projects live on it, what starts by itself, what would be lost if the disk died, who it talks
to, what stands out that you may not trust, how your other computers and clusters are doing, and whether
this Mac's own protection is on. Each is an app of its own; Patina puts them side by side and carries the folder
you are looking at from one to the next. Rust and egui, for macOS.

![Patina with Redline open: every process with its CPU, memory, disk and network, and Safari picked, with who started and signed it](site/screens/redline.png)

RustDU, Relay, Spare and Seatbelt are on [the website](https://patinasuite.app/#screens). The pictures are
of a build machine at GitHub, not of anyone's own Mac.

## Install

Patina needs macOS 26 or newer, on Apple silicon or Intel. On an older macOS, stay on Patina 0.6.0 and do not
update it.

Download `patina-<version>-darwin-arm64.tar.gz` (Apple silicon) or `-darwin-amd64.tar.gz` (Intel) from
the [latest release](https://github.com/7ucardie/Patina/releases/latest), unpack it and move `Patina.app`
to Applications. `SHA256SUMS` in the release lists the checksum of each file. The app is signed with a Developer ID and notarized by Apple, so macOS opens it
without asking.

**Where a download comes from.** Every file of a release, `SHA256SUMS` included, has a build attestation from GitHub: proof that this repository's Release workflow made it from the tagged commit. Check one with `gh attestation verify <file> -R 7ucardie/Patina`. It does not replace Apple's signature: the release signs the app with a Developer ID and has Apple notarize it, with the six signing secrets named at the top of .github/workflows/release.yml; a release made without them would be signed ad hoc, and macOS would ask once before opening it. With the repository variable `MAC_RUNNER` set to a self-hosted Mac's labels, every Mac job (CI, the release, publishing) runs there instead of on GitHub's Mac, so the app is also built and signed there. That Mac only takes what the owner of the repository started: a pull request by anyone else, or from a fork, goes to GitHub's Mac. As a pull request can edit the workflows, the Mac has a lock of its own: `scripts/job-started.sh`, put in the image the runner starts from and named in `ACTIONS_RUNNER_HOOK_JOB_STARTED` in the runner's `.env`.

Or [build it yourself](#build-and-run). A tag `vX.Y.Z` that matches the version in Cargo.toml makes a
release: the Release workflow builds both archives and publishes them. The same workflow can be started
from the Actions tab (Release › Run workflow; leave the tag empty for the version in Cargo.toml), which creates the tag on main when the
release is published.

## What it shows

| Section | App | Shows |
| --- | --- | --- |
| Redline (⌘1) | [Redline](https://github.com/7ucardie/Redline) | Every process with CPU, memory, disk and network, and for the selected one what it is, who started and signed it, its open files, sockets, threads and a stack sample |
| RustDU (⌘2) | [RustDU](https://github.com/7ucardie/RustDU) | Disk usage of a folder as a sortable tree, the git repositories in it, and the volumes |
| Hangar (⌘3) | [Hangar](https://github.com/7ucardie/hangar) | Every AI coding project on the machine: its agent, sessions, git state and plugins |
| Ignition (⌘4) | [Ignition](https://github.com/7ucardie/Ignition) | Everything that starts by itself: launch agents and daemons, login items, cron jobs and extensions, with their state, what starts them and who signed them |
| Spare (⌘5) | [Spare](https://github.com/7ucardie/Spare) | Whether Time Machine is set up and recent, and for each folder and git repository whether the work in it exists anywhere else: a backup, a cloud-synced folder, a git remote |
| Relay (⌘6) | [Relay](https://github.com/7ucardie/Relay) | Every network connection and listening port, per process, with the remote host's name from reverse DNS and the traffic on each |
| Scout (⌘7) | [Scout](https://github.com/7ucardie/Scout) | What stands out across the other apps (unsigned startup items, programs running from temporary or hidden places, listeners on every interface), each with why, and Follow for a process you do not trust. It asks the apps Patina links, and only reads |
| Lookout (⌘8) | [Lookout](https://github.com/7ucardie/Lookout) | Your other computers and clusters, many at once: processes, disks and findings of a computer over your own ssh (also through a jump host), nodes, pods, deployments and events of any kubectl context (EKS, AKS, GKE), services and tasks of an ECS cluster, Container Apps, Cloud Run and STACKIT servers, with alerts and when a disk will be full. When a cloud refuses, it says which layer refused: your role, an organization rule (AWS SCP, Azure Policy, Google Cloud org policy) or the cluster's RBAC. Only reads |
| Seatbelt (⌘9) | [Seatbelt](https://github.com/7ucardie/Seatbelt) | Whether this Mac's own protection is on and what is open: FileVault, the firewall, Gatekeeper, updates, sharing, remote login, accounts and remote-control apps, each with what it means and where it is changed. Facts, never a score; what could not be read is unknown, and it changes nothing |

The rail on the left switches between them. An app starts the first time you open its section, and
keeps working while you look at another: a scan started in RustDU finishes while you are in Redline.
Redline stops sampling while it is off screen.

**The menu bar** at the top of the screen shows the menus of the section on screen: View and Process
for Redline, File, Edit, View and Help for RustDU, Hangar for Hangar, File, View and Item for Ignition, File, View, Backup and Folder for Spare, View and Connection for Relay, File, View and Finding for Scout, File, View and Target for Lookout, File and Fact for Seatbelt. Patina adds Apps…, Theme…, Check for
Updates (and "Patina x.y.z is available…" when it is) to its own menu, and Go, with the sections and
modules.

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
| Scout | a finding with a process | Inspect in Redline | Redline, on that process |
| Scout | a startup item | Show in Ignition | Ignition, searching for it |
| Scout | a finding with a process | Show in Relay | Relay, searching for its connections |
| Seatbelt | Remote Login, Screen Sharing or File Sharing that is on | Show in Relay | Relay, searching for connections on its port |
| Seatbelt | a remote-control app that is installed | Show … in Ignition, Show … in Relay | Ignition or Relay, searching for it |
| Redline | a live process | Contain… | Contain, filled in with that process |
| Relay | a connection | Contain… | Contain, filled in with its process and the remote address |
| Scout | a finding | Contain… | Contain, filled in with its process, its file and the remote addresses its process talks to |

In Redline the folder shows as a chip next to the search field; click it to list everything again.
When Hangar does not know a project for a folder, it searches for the folder's name instead.

**Contain…** goes to [Contain](https://github.com/7ucardie/Contain), the one app of the suite that
acts: it pauses or ends a process, quarantines a file or blocks an address, each only after its own
dialog. The links only fill it in: a process as `Request::Pid`, a file as `Request::Folder`, an address
as `Request::Search`, all of one action in the order raised. Contain is a module and nothing else:
Patina selects it in the rail (adding it there if it is not), starts it if it is not running and hands it
the targets once it has said hello. When it is not installed, the Apps window opens on Contain with
"Contain acts on processes, files and addresses after asking you. Install it to contain …" and its
Install button; Patina never installs it by itself. Installed from that line, Contain gets what was
asked; closing the window drops it.

**Apps** (Apps, at the bottom of the rail, or right-click an icon): hide a built-in section, show it
again (a section that comes with a newer Patina shows up at the end of the rail), and put the icons in
the order you want. The window also lists the modules, the updates, and Patina's own version.

**Themes** (Theme, at the bottom of the rail), in two groups. **System**: Auto (light or dark as macOS
is set), Light, Dark, Mint, Paper (light) and Contrast (black and white, yellow accent). **User**: your own. Type a name and choose Add from current to start one
from the colors on screen, then change its colors there; every change is saved and shown at once.
System themes cannot be changed.

A user theme is a text file in `~/Library/Application Support/Patina/themes/`, named `<name>.theme`.
**Show theme files** opens that folder; when it has no theme yet, Patina first puts
[`Example.theme`](themes/example.theme) in it, which explains every key in comments and shows up as a
theme of your own: copy it under a new name, or change it. A short one:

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
the rail, the modules and the apps you added. Their menu-bar icons, start at
login and theme choices belong to the standalone apps and are left out here.

**Other users' processes** show CPU and memory only, as in Redline: run `sudo patina` to see their
files, sockets and threads.

## The whole suite

The suite has eleven apps. Nine are sections of the window, and two are not:

| App | How it comes | What it does |
| --- | --- | --- |
| [Contain](https://github.com/7ucardie/Contain) | A module, installed from the Apps window | The one that acts: pause or end a process, quarantine a file, block an address, each after asking. Redline, Relay and Scout hand it what you are looking at |
| [Pitstop](https://github.com/7ucardie/Pitstop) | A command line of its own, not in the window yet | What is out of date: the updates macOS has found, Homebrew, and every app's version |

[docs/FLOWS.md](docs/FLOWS.md) draws every link between them.

## How is this Mac set, and what is behind?

<p align="center">
  <img src="assets/seatbelt-demo.svg" width="420" alt="Seatbelt lists what protects this Mac and what is open. Remote Login is on; Show in Relay opens Relay on the ssh port, where someone is connected from 192.0.2.44">
  <img src="assets/pitstop-demo.svg" width="420" alt="In a terminal, pitstop-cli lists macOS, a Homebrew formula and a cask that are out of date, and with an advisory file it marks the Node.js version that is in range">
</p>
<p align="center"><sub>Simulations with made-up data, not recordings.</sub></p>

**Seatbelt** (⌘9) shows what protects this Mac and what is open. Here Remote Login is on; Show in Relay
opens Relay on its port, so you see whether somebody is using it. Where to turn it off is in the inspector.

**Pitstop** (`pitstop-cli`, not in the window yet) shows what is out of date: what macOS and Homebrew
already know, and each app and runtime with its version. What nobody was asked about is "not checked", never
"up to date". With an advisory in the OSV format it marks what is in range:

```sh
cargo install --git https://github.com/7ucardie/Pitstop
pitstop-cli
pitstop-cli --ranges advisory.json
```

Both only look. Changing a setting or installing an update stays with you.

## When an AI agent does something it should not

<p align="center"><img src="assets/agent-flow.svg" width="760" alt="Five steps through Patina: Hangar shows the project and its agent, Redline the child processes the agent started, Relay the host one of them talks to, Scout Follow what happens next, and Contain pauses the process after asking"></p>
<p align="center"><sub>An illustration with made-up data, not a recording.</sub></p>

A coding agent (Claude Code, opencode, Codex) runs as you, with your rights. What it says it did is in
its transcript; what its processes did is on the Mac, and Patina shows that:

1. **Hangar**: the project, its agent and its session. Inspect in Redline.
2. **Redline**: every child under the agent's process, with its command line, working folder, open
   files and who started it.
3. **Relay**: the hosts such a child talks to and the ports it opened.
4. **Scout**: Follow says what it does from now on: connections, children, files, startup items.
5. **Contain**: Pause holds it still with its files and sockets as they were, so there is something to
   look at; then Undo resumes it, or End stops it. Every step asks first, and no AI tool reaches Contain.

[docs/FLOWS.md](docs/FLOWS.md#an-ai-agent-did-something-it-should-not) has the whole path, and the same
for an agent on another machine, through Lookout.

### Works with AgentsView

Patina shows what the agent's processes did. [AgentsView](https://github.com/wesm/agentsview) shows what
the agent said and which commands it ran, from its transcripts. Where AgentsView has run on this Mac
(`~/.agentsview` exists), the two meet:

| In | On | Offers |
| --- | --- | --- |
| Hangar | a project | **Open in AgentsView** |
| Hangar | one of its Claude Code or Codex sessions | **In AgentsView**: that session there |
| Redline | a process that is an AI coding agent | **Open in AgentsView** |

AgentsView has to be running. Its page is opened at the address AgentsView itself names in
`~/.agentsview/daemon.*.json`, else at its default, `http://127.0.0.1:8080`. That address is all Patina
reads from AgentsView, and it sends it nothing; without AgentsView, nothing changes. In Hangar and
Redline from 0.8.6 and 0.5.1.

## Integrations

The suite asks what another tool already knows, and leaves to others what they do better. Nothing here
sends anything by itself: a file you give, a command line you run, a page you open.

**Works now**

| Goal | With | How |
| --- | --- | --- |
| What did the agent say and run? | [AgentsView](https://github.com/wesm/agentsview) | Hangar and Redline open it (above) |
| Let an AI tool look along | Claude Code, opencode and others, over MCP | AI mode, read-only, off at every start; never Contain ([below](#ai-mode-mcp)) |
| Servers and clusters | your own `ssh`, `kubectl` and cloud command lines | Lookout uses your keys and configuration, also when they come from an ssh agent such as 1Password's |
| What is out of date? | Homebrew, macOS's own update search | Pitstop asks both |
| Is my work somewhere else too? | Time Machine, git remotes, cloud-synced folders | Spare looks whether they hold it; it makes no backup |
| Am I in range of this advisory? | Anything that gives the [OSV](https://ossf.github.io/osv-schema/) format | `pitstop-cli --ranges FILE` (on Pitstop's main) |
| Is it being exploited? | CISA's [KEV](https://www.cisa.gov/known-exploited-vulnerabilities-catalog) list, which you download | `pitstop-cli --ranges FILE --kev FILE`: those come first (on Pitstop's main) |
| Does something on this list run here? | A threat bulletin or feed with SHA-256 hashes | `scout-cli --hashes FILE` |

**By hand**: the command line of every app but Contain has `--json`. A fleet tool (osquery with Fleet, an MDM) or a SIEM
(Splunk, Elastic, Microsoft Sentinel) can run it and take in the answer; the suite has no connector for them.

**Planned**

| Goal | With | How |
| --- | --- | --- |
| Known vulnerabilities in what is installed | Microsoft Defender Vulnerability Management, Dependency-Track, Grype | Pitstop gives its inventory as CycloneDX and reads their findings back |
| Containers | Docker Desktop, OrbStack, Colima, Podman | [Convoy](docs/planned/convoy.md) asks their command line |

**Left to others**: finding and stopping malware (XProtect, an EDR such as Microsoft Defender for Endpoint,
ClamAV, YARA), the contents of traffic (Wireshark), filtering DNS (AdGuard Home, Pi-hole), cleaning up
(kondo, npkill, Mole), making backups (restic, Arq). The suite shows; those act.

## Modules

A module is one of the apps running as a process of its own and drawing inside the Patina window:
Patina sends it the mouse and keyboard and the theme, and shows what it draws, its menus in the menu bar
and its Inspect in … links, which work across modules and built-in sections alike. When a module stops
(it crashed, or was stopped), its section says how and offers **Restart**; one that has not answered
for 5 seconds is shown as not responding, with Restart. Patina itself keeps running either way. A
module named like a built-in section takes its place (its icon, ⌘ number and links); the built-in one
is not started.

**File panels**: a module has no window to hang a save, open or folder panel on, so it asks Patina
(`FromModule::Dialog`: an id, the kind with its suggested name and file types, a title and the folder
to open in). Patina shows the system's panel as a sheet on its window while the module is on screen,
one at a time, and sends the path chosen, or none when cancelled, back with the same id
(`ToModule::DialogResult`). An app asks through `module::ask` and picks the answer up with
`module::answer`, the same code in its own window, where rfd shows the panel at once.

**Protocol and revisions**: the hello on both sides starts with the protocol, 1, and the two only talk
when theirs are equal. Messages added since are a revision, which each side names after its hello and
uses only when the other side named it too: revision 1 adds the file panels, revision 2 the links to
Contain (`Link::ContainProcess`, `ContainFile`, `ContainAddress`), which a module only raises when the
Patina serving it named revision 2 (Patina 0.4.0 does). Patina 0.2.0 and Spare
0.2.0 name none, and keep working with a newer side: Patina 0.3.0 runs Spare 0.2.0 as before, and a
module of revision 1 in Patina 0.2.0 never asks for a panel, and says "Update Patina to choose files
here" instead.

**Catalog**: the Apps window lists the modules Patina knows, from `catalog.json` in this repository
(Patina has a copy built in and fetches the published one at most once a day, when the Apps window
opens or the update check runs). Each shows its description and Install, or the version installed with
Update and Remove. An app compiled into Patina shows the version that came with it ("Built in 0.4.0"; the
list of apps at the top shows it too), and, where it speaks the module protocol (Redline, Spare, Ignition,
Relay), Install as Module, which runs the latest release in a process of its own in place of the built-in
one. RustDU and Hangar are built in only, until a release of theirs speaks the protocol. Contain (needs Patina 0.4.0) installs
only from the catalog: it is never compiled into Patina, and AI mode never reaches it, since `patina mcp`
only serves reads. Any `owner/name` or github.com link can be installed by hand below the list.

**Install** fetches the latest release for this Mac's processor (`<app>-<version>-darwin-<arm64|amd64>.tar.gz`)
and its `SHA256SUMS`, and refuses when the checksum does not match or the file is not listed. An update signed by another developer than the app it replaces is refused too. It unpacks
the app marked as a download (quarantine) and asks macOS whether it would run it (`spctl --assess`):

| macOS says | What happens |
| --- | --- |
| accepted (signed with a Developer ID and notarized) | Installed without a question; the quarantine stays and macOS checks the app as usual |
| rejected (signed ad hoc, not notarized) | Patina asks once, naming the repository and saying the app is not notarized by Apple: **Install and allow** removes the quarantine from that app and installs it; Cancel deletes the download |

macOS kills a quarantined, un-notarized program that Patina starts as a module, so without that step it
could not run. Modules are kept in `~/Library/Application Support/Patina/modules/<owner>__<name>/`, the
`.app` and an `info` file with the repository, the release and when it was installed.

To work on a module, name its app (or its program) in Patina's settings file,
`~/Library/Application Support/Patina/settings`:

```
module = /path/to/Spare.app, /path/to/Redline.app
```

Several are separated by commas. Set `PATINA_MODULE_STATS=1` when starting Patina to print the size and
round trip of every frame on stderr.

**Updates**: Patina looks up the latest release of every installed module and of itself at start and
every 6 hours (Check for Updates in the Patina menu does it now; "Check for updates automatically" in
the Apps window turns the automatic checks off). A newer one shows as a dot on the module's icon and a
line in the Apps window, "Spare 0.2.0 is available — you have 0.1.0", with Update: the same checked
install, then the module is asked to quit and started again. A pre-release is only offered to someone
who runs a pre-release. "Patina 0.2.0 is available" shows in the Patina menu and the Apps window; Install
puts the new `Patina.app` next to the running one, swaps the two and offers Restart, which starts the new
one and keeps the old one until it has started (and puts it back if it does not). Unlike a module, the
new Patina is put in place without its quarantine once its checksum and macOS's verdict are checked: macOS
would otherwise run it from a temporary read-only copy (App Translocation), from which it can neither
remove the old one nor update again. A Patina macOS runs from such a copy says so and asks to be moved
out of Applications and back in the Finder. A Patina run from `target/` only shows that an update exists.

**Apps added from GitHub before modules** (`github:` entries in the rail) still open in a window of
their own, from `~/Library/Application Support/Patina/apps/`, marked as a download so macOS checks them.

**The network**: Patina reaches GitHub's release API and downloads (when you install or update, and for
the update check), and `https://raw.githubusercontent.com/7ucardie/Patina/main/catalog.json`, nothing
else. With automatic checks off it only goes online when you open the Apps window (the catalog, once a
day) or choose Install, Update or Check for Updates.

**Flows:** [docs/FLOWS.md](docs/FLOWS.md) walks through the common questions step by step, alone and together with the other apps in Patina.

## AI mode (MCP)

**Experimental**: every tool only reads, and that is tested. How well an AI answers with them has not been
measured yet ([evals/](evals/README.md)), so check what it concludes.

`patina mcp` answers an AI tool you already use (Claude Code, Claude Desktop, opencode, …) over the
[Model Context Protocol](https://modelcontextprotocol.io), on stdin and stdout: no port, no network. It is
**off by default** and serves nothing until you turn it on, and then only the kinds of data you allow. Every
tool only reads.

**Turning it on**: Patina › AI Mode…, or **AI** at the bottom of the rail. Turn On… opens a sheet with one
switch per kind of data, all off until you tick them, and "Start with AI mode on next time"; without that,
every start of Patina begins with AI mode off. The same window changes the choices later, connects an AI
tool (below) and turns AI mode off. The rail shows **AI •** while it is on.

| Setting | Values | Default |
| --- | --- | --- |
| `ai` | `on` or `off`: whether `patina mcp` serves anything | `off` |
| `ai.share` | Any of `processes`, `disk`, `projects`, `startup`, `backups`, `network`, `network.addresses`, `findings`, `remote` | nothing |
| `ai.start_on` | `true`: keep AI mode on when Patina starts; otherwise each start sets `ai = off` | `false` |

`patina mcp` reads the settings again for every message, so turning AI mode or a kind of data off takes
effect at once, and the AI tool is told its tool list changed.

| Tool | Kind | From |
| --- | --- | --- |
| `processes`, `process`, `processes_using_folder` | `processes` | Redline: names, paths, rates, open files, sockets, threads; never command lines or environments, and the addresses of sockets only with `network.addresses` too |
| `disk_usage`, `largest_files`, `git_repositories`, `volumes` | `disk` | RustDU: sizes, items, git state; remotes without user names or passwords |
| `ai_projects` | `projects` | Hangar's list as its last scan left it |
| `startup_items` | `startup` | Ignition: what starts by itself, its state and signer; never program arguments or environment variables |
| `backups` | `backups` | Spare: Time Machine, and per folder whether the work exists anywhere else |
| `network_connections` | `network` | Relay: connections and ports per process with their traffic; addresses and host names only with `network.addresses` too, and host names (reverse DNS) only when asked |
| `findings` | `findings` | Scout: what stands out, with the names and paths involved |
| `remote_targets`, `remote_view` | `remote` | Lookout: one view of one of your other computers or clusters, asked at that moment through your own ssh, kubectl or cloud CLI; never pod logs |

What a tool returns goes to the AI tool, which often sends it to a cloud model.

**Connecting an AI tool**: the AI Mode window lists the tools it finds, each with Connect…. A dialog shows
exactly what will happen, and only after Connect does Patina add itself as a server named `patina`, for
every project:

| Tool | How Patina adds itself |
| --- | --- |
| Claude Code | runs `claude mcp add --scope user patina -- <patina> mcp` |
| Codex | runs `codex mcp add patina -- <patina> mcp` |
| Gemini CLI | runs `gemini mcp add --scope user patina <patina> mcp` |
| opencode | runs `opencode mcp add patina --global -- <patina> mcp` |
| Claude Desktop | adds `patina` under `mcpServers` in `~/Library/Application Support/Claude/claude_desktop_config.json`, keeping every other key and the file as it was before as `claude_desktop_config.json.patina-backup` |

A tool with its own `mcp add` is always asked through it, since each keeps its own format. Programs are
looked for on the PATH and in the usual install folders (Homebrew, `~/.local/bin`, `~/.bun/bin`, …). Patina
never removes a server; if a tool already has one named `patina`, remove it there to connect again.

**Fully local**: when [Ollama](https://ollama.com) is installed, the AI Mode window lists its models
(`ollama list`, which only asks the local Ollama). Connect opencode and choose one of them in it, and
both the AI tool and the model run on this Mac: nothing you share leaves it.

By hand, for Claude Code:

```sh
claude mcp add --scope user patina -- /Applications/Patina.app/Contents/MacOS/patina mcp
```

Other tools take the same command, `/Applications/Patina.app/Contents/MacOS/patina mcp`, in their MCP
settings.

Whether an AI picks the right tool and draws the right conclusion can be measured with 23 questions about a
made-up Mac: [evals/](evals/README.md).

## Build and run

The apps are fetched next to this crate, then it builds like any other:

```sh
sh scripts/fetch-apps.sh
cargo run --release                        # opens on Redline
cargo run --release -- hangar              # opens on that section
cargo run --release -- rustdu ~/code       # a section and the folder to open it with
cargo run --release -- ~/code              # a folder alone: disk usage
```

The script checks out each app at the commit `scripts/apps.lock` pins, so a change in an app's repository
cannot break Patina by itself; `PATINA_APPS=tips sh scripts/fetch-apps.sh` takes the branches' newest
commits instead. It leaves a folder that is already in `apps/` alone, so you can put your own checkout or a
symlink there to work on an app and Patina together.

To move the pins to the apps' newest commits:

```sh
sh scripts/update-apps.sh
rm -rf apps && sh scripts/fetch-apps.sh && python3 scripts/app_versions.py && cargo update -w
```

and commit `scripts/apps.lock` and `Cargo.lock` together. A pin may also name a commit on an app's PR branch
while the two are worked on together. CI builds the pins; a second job, *apps at their tips (advisory)*, builds
the newest commits once a day and by hand: it says early that the next update needs work.

GitHub has few Macs free, so the suite asks for one only when it tells something new (`scripts/macs.py`, for
every repository of the suite): not for a PR that only changes documentation, and not after a merge whose
content a Mac already passed on in the PR. When main had moved on, the merge does get its own Mac. A CI run
that only failed because no Mac was free runs again by itself, up to ten attempts: the second on an Intel
Mac, which GitHub keeps apart, the others on Apple silicon. A release counts as
tested only when a Mac with Apple silicon passed on the same app: it looks back over commits that only changed
documentation, workflows or scripts cargo never reads. Its build may use an Intel Mac, its tests never do.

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

## Bills of materials

Every CI run and every release carries what the build is made of, as [CycloneDX](https://cyclonedx.org):

- `sbom.cdx.json`: every crate a build can use (normal, build and dev dependencies, every platform),
  with its purl, license, the checksum from `Cargo.lock` and what depends on what. CycloneDX 1.7.
- `cbom.cdx.json`: the cryptography that comes with it, also 1.7. Each crypto crate (sha2, ring,
  aws-lc-rs, rustls, getrandom, …) with the algorithms it provides (family, curve, primitive,
  functions, classical and post-quantum security level, OID), TLS 1.3 with its cipher suites when
  rustls is there (and ML-KEM-768 for the hybrid key exchange when aws-lc-rs backs it), and the
  system's programs an app runs for its cryptography (curl, shasum, codesign, spctl, ssh, kubectl).
  Where the app's own sources use one, the file and line are the evidence.
- `sbom-1.6.cdx.json`: the SBOM again in 1.6, for tools that read no newer, such as
  [isitdeadyet](https://isitdeadyet.dev)'s upload.

`scripts/bom.py` makes them from `cargo metadata` and `Cargo.lock`, with Python's standard library
only; `.github/actions/bom` runs it and checks each file against CycloneDX's own schema, and the apps'
repositories call that action pinned to a commit of this repository. Releases attach them as
`<app>-<version>.sbom.cdx.json` and so on, listed in `SHA256SUMS`.

```sh
cargo metadata --format-version 1 --locked > /tmp/metadata.json
python3 scripts/bom.py --metadata /tmp/metadata.json --lock Cargo.lock --src . --sbom sbom.json --cbom cbom.json
python3 -m unittest discover -s scripts -p 'test_*.py'
```

The CBOM says what the code can do, not what a run does: a crate that offers SHA-1 is listed with
SHA-1 even when nothing calls it. CycloneDX 2.0, still being written, adds claims that carry their
own evidence and confidence; when it is out, the evidence above becomes such a claim.

### Liveness

`.github/workflows/liveness.yml` asks [isitdeadyet](https://isitdeadyet.dev) on Monday, Wednesday and
Friday, and on demand, whether the crates Patina and the apps use directly are still maintained
(`scripts/iidy.py`, tested by `scripts/test_iidy.py` against a fake). It needs the repository secret
`IIDY_TOKEN` (a personal token from isitdeadyet, Pro; `IIDY_UPLOAD_TOKEN` is read too) and only sends the
crate names. The table is in the run's summary and `iidy.json` in its Artifacts. It never fails the
run: a maintenance verdict is not a vulnerability status, and a crate isitdeadyet has not assessed is
listed as unknown, never as fine. Contain is not in Patina's build, so it is not asked.

## Privacy

What the suite reads, what it keeps, what leaves the Mac, and what an organisation that looks at an
employee's machine has to assess first: [docs/PRIVACY.md](docs/PRIVACY.md).

## Stability

What will not break from 1.0.0 on, what may, and what has to be done first:
[docs/STABILITY.md](docs/STABILITY.md).

## Roadmap

What comes next, in which order, and what is not planned: [ROADMAP.md](ROADMAP.md).

## Not now, on purpose

- **No central management node** that collects from many machines: it would need agents that always run,
  logins, encryption and one database with sensitive data from all of them, the opposite of "nothing leaves
  your Mac". Fleet tools (osquery, an MDM) do that, and the apps' `--json` output works with them.
- **No background daemon.** The apps start when opened; the command lines answer and exit. Remote means
  asking on demand: Lookout runs the command lines over your own ssh, and kubectl and the cloud CLIs,
  when you look, and leaves nothing behind on the server.
- **No acting from the apps that look.** Pausing, ending or quarantining what you do not trust, and
  blocking an address, live in [Contain](https://github.com/7ucardie/Contain), a separate and optional
  app: each action behind a dialog, in a journal with Undo, never started by AI.

## Help

Try it and say what is wrong, or send a repair: [CONTRIBUTING.md](CONTRIBUTING.md). A vulnerability goes through
[SECURITY.md](SECURITY.md), not a public issue.

## Support

Patina and its apps are free and MIT-licensed. If they save you time, you can
[sponsor the work on GitHub](https://github.com/sponsors/evandervecht?metadata_project=patina): the same
profile as [Hangar](https://github.com/7ucardie/hangar).

On [crates.io](https://crates.io) the apps are `patina-redline`, `patina-rustdu`, `patina-ignition`,
`patina-spare`, `patina-relay`, `patina-scout`, `patina-lookout`, `patina-contain` and `patina-hangar` (from
[7ucardie/Hangar](https://github.com/7ucardie/Hangar)); after trying their
releases, one tap publishes them all: Patina's Actions › Publish apps › Run workflow publishes every app whose
latest release is not on crates.io yet, from that release's tag (Dry run checks without uploading). It
needs the `CARGO_REGISTRY_TOKEN` secret in Patina. The same run
then publishes Patina itself as `patina-suite` (the name `patina` there is another project; the program
stays `patina`), once every app at the version its latest release asks for is there: `cargo install
patina-suite` on a Mac.

## Layout

```
src/main.rs             the window: rail, sections, menu bar, and which app answers which link
src/parts.rs            each app behind one adapter: start it, draw it, its menus and its links
src/module.rs           the module protocol, the same file in every module
src/host.rs             a module in a section: its process, its pipes, painting what it drew
src/modules.rs          modules on disk, installing and checking them, the catalog, versions, self-update
src/external.rs         everything that reaches the network, and apps added from GitHub before modules
catalog.json            the modules Patina knows, fetched from this repository
src/settings.rs         what Patina remembers between runs
src/theme.rs            themes: the file format, the colors they set, the Theme window
themes/                 the system themes that ship with Patina, and the example for a folder of your own
scripts/fetch-apps.sh   clones Redline, RustDU, Hangar, Ignition, Spare, Relay, Scout, Lookout and Seatbelt into apps/, at the pins
scripts/apps.lock       the commit of each app Patina is built and tested against
scripts/update-apps.sh  moves the pins to the apps' newest commits
scripts/app_versions.py sets each app's version in Cargo.toml to the one fetched (--check in CI)
scripts/shots/          the pictures in site/screens/, made by the Screenshots workflow (start it by hand)
scripts/iidy.py         asks isitdeadyet.dev whether the direct dependencies are maintained
scripts/bom.py          the SBOM and CBOM of a build, CycloneDX; tested by scripts/test_bom.py
.github/actions/bom     makes and checks them, for this repository's CI and the apps'
apps/                   the apps, each a library with `App::embedded`; not in this repository
assets/                 icons
packaging/              macOS .app script
site/                   the website at patinasuite.app, published with the icons in assets/ by .github/workflows/pages.yml
src/mcp.rs              `patina mcp`: the apps' command-line answers for an AI tool, gated by AI mode
src/ai.rs               AI mode: the sheet that asks what to share, the window, and the start rule
src/connect.rs          Connect: adds `patina mcp` to an AI tool's settings, after the user confirms
src/source.rs           what Scout asks, answered by the apps Patina links
```
