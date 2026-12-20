# Seatbelt (working name)

**Is this Mac's own protection on, and what is open?** Most Macs run no security product, but macOS
brings its own protections and its own ways in. Nobody sees in one place which are on. Seatbelt is one
page of settings as they are, each with what it means.

Repository, when there is one: `7ucardie/Seatbelt`. Crate: `patina-seatbelt`. Program: `seatbelt`.

## What it reads

| What | From |
|---|---|
| Disk encryption (FileVault) | `fdesetup status` |
| Firewall, and stealth mode | `socketfilterfw --getglobalstate`, `--getstealthmode` |
| Gatekeeper | `spctl --status` |
| System Integrity Protection | `csrutil status` |
| Automatic updates and security responses | the software update preferences |
| Ways in that are switched on: Remote Login (ssh), Screen Sharing, File Sharing, Remote Management, AirDrop to everyone | `launchctl`, the sharing preferences |
| Remote-control and tunnel tools that are installed or running (RustDesk, TeamViewer, AnyDesk, VPN clients) | /Applications, Ignition, Redline |
| Accounts: administrators, the guest account, automatic login | `dscl` |

Each row is a fact and a sentence, never a score: "Remote Login is on: anyone who can reach this Mac
and knows a password can log in."

## Where it is now

`incubator/seatbelt`: `seatbelt-cli`, a table or `--json`, sixteen facts. Each parser is tested on what
macOS 26.7.3 answered on a Mac. Read as an ordinary user: FileVault, the firewall and its stealth mode,
Gatekeeper, System Integrity Protection, automatic updates and security responses, Remote Login,
Screen Sharing, File Sharing and Remote Apple Events (from `launchctl print-disabled system`, which
needs no administrator where `systemsetup` does), the guest account, automatic login, the
administrators, and the remote-control apps in Applications. Not yet: Remote Management, AirDrop, the
links, a window.

## Rules

- **It looks, it never changes a setting.** A row names the place in System Settings and can open it.
- No judgment by color alone, and no total. A list of facts ages better than a grade.
- A setting it could not read says so; it is never shown as safe.
- No network. No daemon. `seatbelt --json` answers and exits, which makes it useful over Lookout's ssh.

## Links

Out: a way in that is on → Show in Relay (who is connected to that port); a remote-control tool →
Inspect in Redline, Show in Ignition. In: Scout can list "Remote Login is on" next to its findings.

## Open questions

1. Is this an app or a tab in Scout? Scout shows what stands out in what runs; this is how the Mac is
   set. Different question, same reader.
2. Some answers need an administrator (`fdesetup`, parts of `socketfilterfw`): say "ask as administrator
   to see this" or leave them out?
3. The name: Seatbelt is also the name of macOS's sandbox and of a Windows tool.
