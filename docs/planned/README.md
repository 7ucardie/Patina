# Planned apps

Placeholders for apps that have no repository yet, and the state of the ones that just got one. Each file is a design, not a promise: nothing here is
built, in the catalog or in the window. When an app gets its repository, its design moves there and its
file here is deleted.

| Working name | Question it answers | State |
|---|---|---|
| [Pitstop](https://github.com/7ucardie/Pitstop) | What on this Mac is out of date? | its own repository: a command line, not in Patina yet |
| [Convoy](convoy.md) | What is running in containers on this Mac? | design |
| [Gauge](gauge.md) | Is the hardware healthy? | sketch |

The names are working names. All of them follow the suite's rules: they look and never act, they start
when opened and leave no daemon behind, and they come as modules (`<app> --patina-module`) installed
from the catalog, not as compiled-in sections. Seatbelt became a section all the same: it only reads, asks
once when opened, and needs no signed app of its own that way.

## Not an app: DNS in Relay

Which domains a process looks up belongs with its connections, so it is a view in
[Relay](https://github.com/7ucardie/Relay), not an app of its own. It is noted here only so the idea
is not lost; its design belongs in Relay's repository.

## Not an app: hygiene

What is left behind and no longer used: a `node_modules`, a Python environment or a `target` whose
project is gone or untouched for months, a Node or Python version no project asks for, an image no
container uses. Many tools clean these (kondo, npkill, Mole, devclean, `docker system prune`); they
look per folder and they delete. The suite's part is to show them where the question is already asked,
with the links, and to delete nothing:

- **[RustDU](https://github.com/7ucardie/RustDU)**: a folder is named for what it is (dependencies, an
  environment, build output), with whether its project still exists and when it was last touched.
- **[Hangar](https://github.com/7ucardie/hangar)**: it knows the projects, so it can say which installed
  Node and Python versions (nvm, pyenv, uv) no project asks for any more.
- **[Convoy](convoy.md)**: images and volumes no container or compose file uses.

"Orphan" is a plain function with tests in each: an environment is an orphan when the project file that
made it is gone, not when it is old. Old is shown as an age, never as a verdict. Removing stays out of
the apps that look: a command to copy, or Contain. Each design belongs in that app's repository.

## A decision, not an app: what the agent said (AgentsView)

The suite shows what an agent's processes did. What the agent said and which tool call ran which
command is in its transcript, and [AgentsView](https://github.com/wesm/agentsview) already reads those:
search, tool calls, costs, live sessions, for many agents, local and MIT. Hangar's README already
points to it and lists transcripts under Not planned.

Three ways to lean on it, from light to heavy:

1. **Point to it.** Documentation only, as today.
2. **Link to it.** When AgentsView is installed, a project in Hangar and an agent's process in Redline
   offer "Open in AgentsView". No data crosses; one more link.
3. **Ask it.** Read its command line's JSON to say, next to a child process, which session and tool
   call started it (matched by folder and time). This is the missing step in
   [the agent flow](../FLOWS.md#an-ai-agent-did-something-it-should-not).

Done: 2, in Hangar (a project, and each session by its own address) and in Redline (a process that is an
agent). AgentsView 0.52 turned out to give every session an address (`web_url`) and to name its own page
in `~/.agentsview/daemon.*.json`; both were read off a Mac, not guessed.
Open: 3, as an experiment in Scout only. Never required: without AgentsView the suite shows
what it shows today. Against leaning harder: it is another project's format, before 1.0 and moving
fast, and matching by time can name the wrong tool call, which is worse than naming none.

## Priorities (MoSCoW)

As of 28 December 2026. Privacy weighs in: what shows more about a person waits for a reason.

| | What | Why |
| --- | --- | --- |
| **Must** | Patina 1.0.0: what is left is in [Stability](../STABILITY.md#before-100). Until then only repairs, no new section | People have to be able to rely on what is there before there is more of it |
| **Should** | [Pitstop](https://github.com/7ucardie/Pitstop): the command line is in its repository, next are its Check, the links and a window. Seatbelt has its window and its place in Patina. [Privacy and the GDPR](../PRIVACY.md) | They carry the case for a Mac with no security product. The privacy page is what an organisation asks first |
| **Could** | [Convoy](convoy.md). [Watch](watch.md): told when something new stands out, and the news with what it means here. The hygiene views. DNS in Relay. Pitstop's inventory for a vulnerability manager, and its findings back | Useful, each on its own; none blocks another |
| **Won't, for now** | [Gauge](gauge.md). A Windows version. A CVE database of Pitstop's own. Reading AgentsView's transcripts | Thin on Apple silicon; Sysinternals is there already; others keep that database, so Pitstop hands them its inventory instead; the step from what runs to what someone said |

## From a threat bulletin to the suite

A bulletin about an exploit asks three questions, and only two are the suite's:

| Question | How | Whose |
| --- | --- | --- |
| Am I vulnerable? | Compare versions | Pitstop: it lists Node.js and Python versions, `--ranges` compares with an advisory's versions, and `--kev` says which of those are being exploited |
| Is it being used against me? | Behaviour: who starts what | Redline and Scout, which has a finding for a runtime such as node or python that starts a shell |
| Is the exploit on my disk? | Hashes and patterns over the disk | Not the suite's: XProtect, Defender, ClamAV, YARA have the database |

One narrow part of the third is the suite's, because it knows what runs: `scout-cli --hashes` takes a list of
hashes from a bulletin and says whether one of those files is running or starts by itself. No scan of the
disk. The bulletins themselves come from others: CISA's KEV list and OSV, or a paid service.

What is missing between a bulletin and an answer, and being told when something new stands out:
[Watch](watch.md).

## Not an app: how it looks, for 1.1

Nothing here changes before 1.0. After a look at other apps for the Mac, in this order:

1. **The icon of an app** in front of its processes in Redline and Relay: recognized before it is read.
2. **A first page**: one line per app with what it found ("13 folders have no copy", "the firewall is
   off"), and a click to go there. It starts no app that was not opened before.
3. **Color where it says something**, the same in every app: a dot for a state, a bar for a share, a small
   line for the last minute. Always next to the word, as not everyone sees the difference.
4. **RustDU**: a map of the folder next to the tree, for the one question where a picture is faster.

Not a health score, and not a gauge for its own sake: a number nobody can explain is no fact.
