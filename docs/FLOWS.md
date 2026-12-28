# Patina: flows

How a question travels through the suite. Each app answers one question; Inspect in… carries what you are looking at to the next app, in the same window. The diagrams are [Mermaid](https://mermaid.js.org), which GitHub draws. Each app's own flows are in its repository: [Redline](https://github.com/7ucardie/Redline/blob/main/docs/FLOWS.md), [RustDU](https://github.com/7ucardie/RustDU/blob/main/docs/FLOWS.md), [Ignition](https://github.com/7ucardie/Ignition/blob/main/docs/FLOWS.md), [Spare](https://github.com/7ucardie/Spare/blob/main/docs/FLOWS.md), [Relay](https://github.com/7ucardie/Relay/blob/main/docs/FLOWS.md), [Scout](https://github.com/7ucardie/Scout/blob/main/docs/FLOWS.md), [Lookout](https://github.com/7ucardie/Lookout/blob/main/docs/FLOWS.md), [Contain](https://github.com/7ucardie/Contain/blob/main/docs/FLOWS.md).

## Every link between the apps

```mermaid
flowchart LR
    Redline -- "a process: Inspect in RustDU" --> RustDU
    Redline -- "a process: Inspect in Hangar" --> Hangar
    RustDU -- "a folder: Inspect in Redline" --> Redline
    RustDU -- "a repository: Inspect in Hangar" --> Hangar
    Hangar -- "a project: Inspect in RustDU" --> RustDU
    Hangar -- "a project: Inspect in Redline" --> Redline
    Ignition -- "a running item: Inspect in Redline" --> Redline
    Ignition -- "an item: Inspect in RustDU" --> RustDU
    Spare -- "a folder: Inspect in RustDU" --> RustDU
    Spare -- "a repository: Inspect in Hangar" --> Hangar
    Relay -- "a connection: Inspect in Redline" --> Redline
    Scout -- "a finding: Inspect in Redline" --> Redline
    Scout -- "a startup item: Show in Ignition" --> Ignition
    Scout -- "a process: Show in Relay" --> Relay
    Seatbelt -- "a way in that is on: Show in Relay" --> Relay
    Seatbelt -- "a remote-control app: Show in Ignition" --> Ignition
    Seatbelt -- "a remote-control app: Show in Relay" --> Relay
```

Lookout raises no links: what it shows lives on another machine. Contain is a module: it is in
the window once you install it from Apps, and Contain… on a process, file or address hands it that.

## My Mac is slow

```mermaid
flowchart TD
    A["Redline: sort by CPU %"] --> B["The busy process"]
    B --> C{"What is it?"}
    C -- "a build or a dev server" --> D["Inspect in Hangar:<br/>the project"]
    C -- "an app filling the disk" --> E["Inspect in RustDU:<br/>its folder"]
    C -- "unknown" --> F["Inspector: who started it,<br/>who signed it"]
    F --> G["Ignition: does it start by itself?"]
```

## My disk is full

```mermaid
flowchart TD
    A["RustDU: scan, sort by Size"] --> B["A big repository"]
    B --> C["Inspect in Hangar:<br/>is the work pushed?"]
    C --> D["Spare: is the folder<br/>in a backup or a copy?"]
    D -- "Safe" --> E["RustDU: Move to Trash…"]
    D -- "At risk" --> F["Push or back up first"]
    B --> G["Inspect in Redline:<br/>is something still using it?"]
```

## Something I do not trust

```mermaid
flowchart TD
    S["Scout: what stands out,<br/>and why"] --> A
    A["Ignition: an unsigned launch agent"] --> B["Inspect in Redline:<br/>is it running, what does it hold open?"]
    C["Relay: an unknown host"] --> B
    S -- "Follow" --> F2["Scout Follow: new connections,<br/>children, files"]
    B --> D["Inspect in RustDU:<br/>the folder of its program"]
    B --> E{"Stop it?"}
    E -- "now" --> F["Redline: Quit Process…"]
    E -- "pause, quarantine, block" --> K["Contain: behind a dialog,<br/>in the journal, with Undo"]
    E -- "for good" --> G["Ignition: Disable… (your own agent)<br/>or remove it with its app"]
```

## A server or a cluster

```mermaid
flowchart TD
    A["Lookout: add a computer (ssh)<br/>or a cluster (kubectl, ECS, a cloud CLI)"] --> B{"The tool there?"}
    B -- "no" --> C["Lookout: how to install it"]
    B -- "yes" --> D["Overview, processes, disk, findings<br/>or nodes, pods, services"]
    D --> E{"Refused?"}
    E -- "403" --> F["Which layer: your role, an SCP,<br/>Azure Policy, org policy or RBAC"]
    D --> G["Alerts: a crash loop, a full disk"]
    G --> H["Click the pod: logs and events"]
```

## Would I lose work?

```mermaid
flowchart TD
    A["Spare: At risk folders"] --> B{"A repository?"}
    B -- "yes" --> C["Inspect in Hangar:<br/>branch, unpushed commits, agent"]
    B -- "no" --> D["Time Machine Settings:<br/>include it"]
    C --> E["Push"]
    A --> F["Inspect in RustDU:<br/>how big it is"]
```

## An AI agent did something it should not

A coding agent (Claude Code, opencode, Codex) runs as you, with your rights. What it says it did is in
its transcript; what its processes did is on the Mac. The suite shows the second, and that is the one
to trust when the two differ.

```mermaid
flowchart TD
    A["Hangar: the project,<br/>its agent and its sessions"] -- "Inspect in Redline" --> B
    S["Scout: a process from a temporary folder,<br/>a listener on every interface"] --> B
    B["Redline: the agent's process, grouped:<br/>every child under it, who started what"]
    B --> C["A child you did not ask for:<br/>its command line, working folder, open files"]
    C --> T["Scout: the same child as a finding,<br/>when it stands out"]
    T -- "Show in Relay" --> D["Relay: the hosts it talks to,<br/>bytes in and out, the ports it opened"]
    T -- "Follow" --> F["Scout Follow: what is new from now on:<br/>connections, listeners, children, files,<br/>startup items"]
    F -- "Show in Ignition" --> G["Ignition: did it make itself<br/>start again? A new launch agent, cron"]
    C --> H{"Stop it?"}
    D --> H
    H -- "hold it still, look first" --> I["Contain: Pause.<br/>No CPU, no network, nothing lost"]
    H -- "a file it dropped" --> J["Contain: Quarantine"]
    H -- "a host it calls" --> K["Contain: Block the address"]
    I --> L["Look at it paused: Redline's files and sample,<br/>RustDU its folder, Hangar what changed in git"]
    L --> M{"Harmless?"}
    M -- "yes" --> N["Contain's journal: Undo.<br/>It resumes where it stopped"]
    M -- "no" --> O["Contain: End.<br/>Ignition: Disable what it installed"]
```

The order matters: Pause before End. A paused process keeps its open files, its sockets and its
children as they were, so there is something to look at; an ended one leaves only what it wrote.
Every Contain step asks first and is in the journal, and no AI tool can reach Contain, so the agent
cannot undo it.

What the suite does not show: which message or tool call made the agent start that child, and the
contents of traffic or files. The first is in the agent's own transcript (see
[planned](planned/README.md) on AgentsView); the second is never read.

To see it without waiting for an accident, stage it in a throwaway project: ask the agent to start a
web server in the background and to fetch a page every few seconds, then find both from Hangar.

## An AI agent on another machine

The same question for an agent on a devbox or a server, through Lookout, which asks that machine's own
command lines over your ssh when you look.

```mermaid
flowchart TD
    A["Lookout: the computer"] --> B["Processes: the agent and what runs under it<br/>(redline-cli)"]
    A --> C["Network: connections and listening ports,<br/>by process (relay-cli)"]
    A --> D["Startup: systemd units, cron, autostart<br/>(ignition-cli)"]
    A --> E["Findings: what stands out<br/>(scout-cli)"]
    A --> G["Alerts: a finding that stands out<br/>becomes a notification"]
    B --> F{"Stop it?"}
    C --> F
    E --> F
    F --> H["Your own ssh: Lookout only reads.<br/>Contain acts on this Mac alone"]
```

Less than on the Mac, on purpose and by limits: no Follow, no Contain, and on Linux no traffic per
connection for a program without root. Lookout leaves nothing running there, so it sees the machine
when asked, not what happened in between.

## AI mode

```mermaid
flowchart TD
    A["Your AI tool<br/>(Claude Code, opencode…)"] -- "starts" --> B["patina mcp"]
    B --> C{"ai = on?"}
    C -- "no" --> D["No tools offered"]
    C -- "yes" --> E["Only the kinds in ai.share:<br/>processes, disk, projects, startup,<br/>backups, network, findings, remote"]
    E --> F["The app's own command line,<br/>read-only"]
    F --> G["Answer to the AI tool"]
    H["Settings change"] -. "read again for every message" .-> C
    I["AI Mode window: Connect…"] -- "after you confirm" --> A
```
