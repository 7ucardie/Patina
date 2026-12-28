# Stability

What you can build on, from Patina 1.0.0. Until then these are the intention: a break is still possible, and
is named in the release notes. After it, Patina follows [semantic versioning](https://semver.org/): breaking
one of these means a new major version.

| Part | Stable | May change in a minor release |
| --- | --- | --- |
| Settings, `~/Library/Application Support/Patina/settings` | the place, `key = value` lines, and the keys `theme`, `rail`, `hidden`, `module`, `check_updates`, `ai`, `ai.share` and `ai.start_on` with their values | new keys; a missing key takes its default |
| Themes, `themes/<name>.theme` | the keys `base`, `background`, `surface`, `text`, `accent` and `border` | new keys, each optional; how a system theme looks |
| Modules | a module of protocol 1 keeps working, whichever revision it names | new messages, only sent to a side that named their revision |
| Installed modules and apps | a newer Patina finds what an older one installed | new files next to them |
| macOS | 26 or newer, on Apple silicon and Intel | nothing: a higher minimum is a new major version |
| Starting | `patina`, `patina <section>`, `patina <folder>`, `patina <section> <folder>`, `patina mcp` | new sections and arguments |
| AI mode's switches | the names in `ai.share` ([README](../README.md#ai-mode-mcp)); what you did not tick is not served, a new kind of data included | new kinds |

## The apps

Each app has its own version and its own promise, on its own or as a section of Patina. The command lines'
`--json` is what other tools read: fields are added, not renamed or removed. [Hangar](https://github.com/7ucardie/Hangar/blob/main/docs/reference/stability.md)
and [RustDU](https://github.com/7ucardie/RustDU/blob/main/docs/reference/stability.md) have a page of their own;
for the others, below 1.0, it is the rule they are worked on by and not yet a promise.

## Not covered

- The window: layout, wording, the order of the sections, icons and shortcuts.
- AI mode's tools: their names, arguments and answers. AI mode is experimental until its
  [evals](../evals/README.md) have been run and meet their goals.
- Patina and its apps as Rust libraries. They are on crates.io to be installed, not to be built on.
- Going back: an older Patina or app may not read what a newer one wrote.
- What macOS, Homebrew, git and other tools answer. When one changes its output, the app follows.

## Before 1.0.0

1.0.0 means you can rely on what is there, not that everything is there.

- [ ] Four weeks without a new section or a change to anything in the table: only repairs.
- [ ] Used for some weeks by people other than the author, and what they report is repaired or answered.
- [ ] Every section opened by hand on Apple silicon and on Intel, on macOS 26, the oldest it supports.
- [ ] An update from the version before, from inside Patina, on both processors.
- [ ] The evals run and their goals met, or AI mode still called experimental.
- [x] What is stable is written down: this page.

New sections wait for 1.1: Pitstop's window, [Convoy](planned/convoy.md), DNS in Relay.
