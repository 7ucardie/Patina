# Watch: tell me when something new stands out

**Not an app: a part of [Scout](https://github.com/7ucardie/Scout), for 1.1.** Scout says what stands out when
you look. Two questions are left: did something new turn up while I was not looking, and what does the threat
in the news mean for this Mac?

## 1. Let me know

Off until you turn it on.

- While Patina is open, in the background too, Scout looks again every few minutes.
- The first look is what was there. After that only what is **new**, or stands out more than before, counts.
- Only the level "stands out" becomes a notification of macOS, sent the way Lookout does for other computers.
- A click opens Scout on that finding. **Contain…** is there, and asks first as always.

**Nothing is contained by itself.** A coding agent starts shells from Node.js and Python all day, which is
also what an attack looks like. Acting on a guess stops your own work, and breaks the promise that Contain
asks. Pause can be the step that is offered first, since it can be undone.

**It is no guard, and says so.** What starts and ends between two looks is missed, and with Patina closed
nobody looks. Seeing everything as it happens takes Apple's Endpoint Security, an entitlement Apple hands
out, and something that always runs: a [background daemon](../../README.md#not-now-on-purpose).

**First measure, then build.** More than a few notifications a week and people turn it off. A week of
`scout-cli --unusual --json`, every quarter of an hour on a Mac that is worked on, says how many there would
have been. If it is too many, the rules get better first, or this is not built.

## 2. What does this threat mean for my Mac?

A bulletin names versions, hashes, addresses and domains. What the suite can say about each today:

| In the bulletin | Answer | Today |
| --- | --- | --- |
| Versions | Is what I have in range, and is it being exploited? | Pitstop: `--ranges`, `--kev` |
| SHA-256 hashes | Does one of these run, or start by itself? | Scout: `--hashes` |
| IP addresses | Does a program talk to one of these now? | missing: the list next to Relay's connections |
| Domains | Did a program look one of these up? | missing: needs the DNS view in Relay |

The next step is small: the list `--hashes` reads may hold addresses as well, also as bulletins write them
(`192.0.2[.]1`), and each is compared with what Relay lists. Domains are counted and named as **not looked
at**. Looking one up to compare it would tell a DNS server about it, and can warn whoever owns it.

The answer has three words, never one: **found**, **not found in what was looked at**, **not looked at**.
"Not affected" is a promise nobody here can make.

## 3. The news, from a feed you choose

Off until you turn it on. A list of feeds, each an https address of Atom or RSS: add, remove, turn off.

- **The first one offered is [isitdeadyet.dev](https://isitdeadyet.dev)**: packages whose maintenance fades,
  and supply-chain news. It is made by the maker of Patina, and the window says so next to its name. Any
  other feed works the same, and none is favored in the order or the looks.
- **Patina fetches, as it does its catalog**: over https, in src/external.rs, at most once an hour and only
  while a feed is on. The request is the same for everyone: no id, no version, no name of anything on this
  Mac. The host is shown before the first one.
- **Scout shows**, next to its findings: date, headline, source, and what it means here. It stays without a
  network of its own.
- **A feed is text by strangers.** It is shown as plain text, a link opens in the browser only on a click,
  there is a limit on its size, and nothing in it ever becomes a command, a path or a dialog of Contain.
- **An address can be a key.** A personal feed has its secret in the address: it is kept in the Keychain,
  never in the settings file, a log or AI mode.

**What it means here** is the reason to have it in the suite and not in a feed reader:

| The item names | Compared with | Today |
| --- | --- | --- |
| A package (npm, PyPI, crates.io, Go) | the lock files of your projects, in Hangar: "in 3 of your projects" | missing: Hangar reads no lock file |
| A program and its versions | what is installed, in Pitstop | there, from a file |
| Hashes, addresses | what runs and talks, in Scout | hashes there, addresses missing |
| None of these | nothing: it is news, and says no more | |

The comparing happens on this Mac, and which items matched goes nowhere. A name in a headline is no match:
only a package with its ecosystem, or a program with versions, is compared. The rest is **not looked at**.

What a feed has to say for that, as categories or fields of an item: the ecosystem and the package, the
versions, CVE ids, and whether a person checked it or it is a lead. As of 2 January 2027 the Atom feed of
isitdeadyet.dev has the package and its ecosystem in the title and the link, and only verdicts about
maintenance; its news has a feed for people with an account.

**In this order:** Hangar's lock files first, since that is useful without any feed; then one feed; then more.

## Open

1. A bulletin often comes weeks after the attack, and Scout only knows now. Keeping which programs ran and
   whom they talked to would answer "was it ever here". It is also a diary of a person: only if asked for,
   with an end date, and weighed in [Privacy](../PRIVACY.md) first.
2. Whether a list may stay in place, so that Let me know compares with it at every look.
3. Whether Scout on its own, outside Patina, gets the news too. It has no network today, and that is a promise.
