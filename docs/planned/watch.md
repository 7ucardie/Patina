# Watch: tell me when something new stands out

**Not an app: a switch in [Scout](https://github.com/7ucardie/Scout), for 1.1.** Scout says what stands out
when you look. Two questions are left: did something new turn up while I was not looking, and what does the
threat in the news mean for this Mac?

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

**Who reads the news is not the suite.** It fetches no feed: that would be a server it asks every day and a
list somebody has to keep good. A person, a paid service or an AI tool reads the bulletin and writes the
file; the Mac compares, and nothing about it leaves.

## Open

1. A bulletin often comes weeks after the attack, and Scout only knows now. Keeping which programs ran and
   whom they talked to would answer "was it ever here". It is also a diary of a person: only if asked for,
   with an end date, and weighed in [Privacy](../PRIVACY.md) first.
2. Whether a list may stay in place, so that Let me know compares with it at every look.
