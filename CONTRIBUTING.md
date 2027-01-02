# Helping with Patina

Thank you for looking. Patina is made by one person in their own time, so small and clear helps most.

## Without writing code

Use it, and [say what is wrong, confusing or slow](https://github.com/7ucardie/Patina/issues/new/choose). An
Intel Mac, a screen reader or a Mac that is set up unlike most is worth a lot.

A screenshot can show names, folders, servers and addresses. Look before you post it: issues are public.

## Where a change goes

Patina is the window around the apps. What an app shows or does is changed in the repository of that app:
[Redline](https://github.com/7ucardie/Redline), [RustDU](https://github.com/7ucardie/RustDU),
[Hangar](https://github.com/7ucardie/Hangar), [Ignition](https://github.com/7ucardie/Ignition),
[Spare](https://github.com/7ucardie/Spare), [Relay](https://github.com/7ucardie/Relay),
[Scout](https://github.com/7ucardie/Scout), [Lookout](https://github.com/7ucardie/Lookout),
[Seatbelt](https://github.com/7ucardie/Seatbelt), [Contain](https://github.com/7ucardie/Contain) and
[Pitstop](https://github.com/7ucardie/Pitstop). In doubt, open the issue here.

## A change

- **Open an issue first** for anything larger than a repair. Until 1.0.0 only repairs go in; ideas are welcome
  and wait in [docs/planned](docs/planned/README.md).
- **One change per pull request**, as small as it can be. A repair comes with a test that failed before it.
- **Read [CLAUDE.md](CLAUDE.md)**: it has the rules for people and AI tools alike. The ones that matter most:
  the apps only look, acting is left to Contain and always asks first, and nothing leaves the Mac unasked.
- **Run the checks**, on a Mac:

  ```sh
  sh scripts/fetch-apps.sh
  cargo fmt --check
  cargo clippy --all-targets --locked -- -D warnings
  cargo test --locked
  ```

- **An AI tool may help you write it.** You have read it, you can explain it, and you ran it.

A first pull request waits until its checks are started by hand. They run on GitHub's own Macs.

## License

Patina is under the [MIT license](LICENSE). What you contribute is under the same license, and it stays yours:
there is nothing to sign. Only send what you may give away; if you made it at work, ask there first.
