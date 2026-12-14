#!/usr/bin/env python3
"""Keep the version of each app in Cargo.toml equal to the app fetched in apps/.

crates.io needs a version next to every path dependency; Patina asks for exactly the version it was
built and tested with. Run after scripts/fetch-apps.sh; --check only says whether they match (CI).

    python3 scripts/app_versions.py          # rewrite Cargo.toml
    python3 scripts/app_versions.py --check  # exit 1 when one differs
"""

import re
import sys
from pathlib import Path

DEP = re.compile(r'^(?P<key>[a-z]+) = \{ package = "(?P<package>patina-[a-z]+)", path = "(?P<path>apps/[a-z]+)"(?:, version = "=[^"]*")? \}$', re.M)


def package_version(cargo_toml):
    """The version in an app's own Cargo.toml: the first one, under [package]."""
    m = re.search(r'^\[package\]\n(?:(?!\[)[^\n]*\n)*?version = "([^"]+)"', cargo_toml, re.M)
    return m.group(1) if m else None


def pin(patina_toml, versions):
    """Cargo.toml with every app dependency asking for =its version; and the apps whose version is unknown."""
    missing = []

    def line(m):
        v = versions.get(m.group("path"))
        if v is None:
            missing.append(m.group("path"))
            return m.group(0)
        return f'{m.group("key")} = {{ package = "{m.group("package")}", path = "{m.group("path")}", version = "={v}" }}'

    return DEP.sub(line, patina_toml), missing


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    root = Path(__file__).resolve().parent.parent
    toml = (root / "Cargo.toml").read_text()
    versions = {}
    for m in DEP.finditer(toml):
        f = root / m.group("path") / "Cargo.toml"
        if f.exists():
            versions[m.group("path")] = package_version(f.read_text())
    new, missing = pin(toml, versions)
    if missing:
        print(f"not fetched: {', '.join(missing)}; run sh scripts/fetch-apps.sh first", file=sys.stderr)
        return 1
    if "--check" in argv:
        if new != toml:
            print("Cargo.toml's app versions differ from apps/: run python3 scripts/app_versions.py", file=sys.stderr)
            return 1
        return 0
    (root / "Cargo.toml").write_text(new)
    return 0


if __name__ == "__main__":
    sys.exit(main())
