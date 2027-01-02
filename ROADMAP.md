# Roadmap

What comes next for Patina and its apps, in this order. It is a direction, not a promise: dates are left out on
purpose, and what testers report goes first. As of 2 January 2027.

Missing something, or is the order wrong for you? [Tell us](https://github.com/7ucardie/Patina/issues/new/choose).

## Now: 1.0

**You can rely on what is there.** Only repairs until then, nothing new. What is left is the list in
[Stability](docs/STABILITY.md#before-100): used for some weeks by other people, and tried by hand on Apple silicon
and Intel.

## Next: 1.1

| What | For whom | Design |
| --- | --- | --- |
| **Hangar**: which of your projects use a package | You read that a package was attacked, and want to know if you have it | [Watch](docs/planned/watch.md) |
| **Seatbelt**: the number of the CIS Benchmark and the Dutch BIO next to each fact, and more facts. Advice from NIST's open mSCP, never a score | You harden Macs by a list, or have to show how one is set | [Seatbelt](https://github.com/7ucardie/Seatbelt/blob/main/docs/DESIGN.md#advice-from-mscp-for-11) |
| **Scout**: a notification when something new stands out | You do not want to look every day | [Watch](docs/planned/watch.md) |
| **Scout**: the addresses of a threat bulletin next to what your Mac talks to | You get bulletins, and want an answer | [Watch](docs/planned/watch.md) |
| **News** from feeds you choose, with what it means for this Mac | You follow security news | [Watch](docs/planned/watch.md) |
| **Pitstop** with a window, in Patina | You want to see what is out of date without a terminal | [Pitstop](https://github.com/7ucardie/Pitstop/blob/main/docs/DESIGN.md) |
| **The look**: icons of apps, a first page, color where it says something, a map in RustDU | Everyone | [Planned](docs/planned/README.md#not-an-app-how-it-looks-for-11) |

Not all of it has to be in 1.1: each stands on its own, and what is ready goes out.

## Later

- **DNS in Relay**: which names a program looks up. It also completes the answer to a bulletin.
- **[Convoy](docs/planned/convoy.md)**: what runs in containers on this Mac.
- **[Hygiene](docs/planned/README.md#not-an-app-hygiene)**: what is left behind and no longer used. Shown, not deleted.
- **Pitstop** hands its inventory to a vulnerability manager, and shows what that found.

## Not planned

- A score for your Mac, or a claim that it is compliant.
- Contain acting by itself, or an AI that can make it act.
- A central server, an agent that always runs, or an account. [Why not](README.md#not-now-on-purpose).
- A Windows version: [Sysinternals](https://learn.microsoft.com/sysinternals/) is there already.
- A virus scanner or a vulnerability database of our own. Others keep those, and Patina asks them.
- [Gauge](docs/planned/gauge.md), the health of the hardware, for now: too little to read on Apple silicon.
