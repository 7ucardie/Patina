#!/usr/bin/env python3
"""Whether the crates the suite uses directly are still maintained, asked of isitdeadyet.dev.

Reads an SBOM from scripts/bom.py, takes the crates.io dependencies of the root and of every path
package (the apps), and looks each one up. It reports and never decides: a verdict says nothing about
vulnerabilities, and a crate isitdeadyet has not assessed is listed as unknown, never as fine.

    IIDY_TOKEN=... python3 iidy.py sbom.cdx.json --json iidy.json --markdown iidy.md
"""

import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

API = "https://isitdeadyet.dev/api/packages/lookup"
# isitdeadyet names its ecosystems itself; the first one it accepts for a known crate is used.
ECOSYSTEMS = ["cargo", "crates.io", "crates"]
# Fields a verdict may come in, in order of preference; the raw answer is kept in the JSON either way.
VERDICT_KEYS = ["verdict", "status", "maintenance", "state", "label"]
REASON_KEYS = ["reason", "summary", "explanation", "message"]


def direct_crates(sbom):
    """Registry crates the root or a path package depends on: name -> version."""
    root = sbom["metadata"]["component"]["bom-ref"]
    owners = {root} | {c["bom-ref"] for c in sbom["components"] if c["purl"].endswith("?type=path")}
    out = {}
    for d in sbom.get("dependencies", []):
        if d["ref"] not in owners:
            continue
        for ref in d.get("dependsOn", []):
            if not ref.startswith("pkg:cargo/") or "?" in ref:
                continue
            name, version = ref[len("pkg:cargo/"):].rsplit("@", 1)
            out[name] = version
    return dict(sorted(out.items()))


def fetch(token, ecosystem, name):
    """(HTTP status, parsed JSON or text) for one lookup."""
    q = urllib.parse.urlencode({"ecosystem": ecosystem, "name": name})
    req = urllib.request.Request(f"{API}?{q}", headers={"Authorization": f"Bearer {token}",
                                                         "Accept": "application/json",
                                                         "User-Agent": "patina-iidy"})
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            status, body = r.status, r.read().decode("utf-8", "replace")
    except urllib.error.HTTPError as e:
        status, body = e.code, e.read().decode("utf-8", "replace")
    try:
        return status, json.loads(body)
    except ValueError:
        return status, body[:500]


def first(d, keys):
    if not isinstance(d, dict):
        return None
    for k in keys:
        v = d.get(k)
        if isinstance(v, (str, int, float, bool)) and v != "":
            return v
    for v in d.values():
        if isinstance(v, dict):
            found = first(v, keys)
            if found is not None:
                return found
    return None


def judge(status, answer):
    """One row: what the answer says, in words that never read missing data as approval."""
    if status != 200:
        return "error", f"HTTP {status}: {answer if isinstance(answer, str) else first(answer, REASON_KEYS) or ''}".strip()
    if isinstance(answer, dict) and answer.get("assessed") is False:
        return "unknown", "not assessed by isitdeadyet"
    verdict = first(answer, VERDICT_KEYS)
    if verdict is None:
        return "unknown", "no verdict in the answer"
    return str(verdict), str(first(answer, REASON_KEYS) or "")


def pick_ecosystem(token, get, probe="serde"):
    for eco in ECOSYSTEMS:
        status, _ = get(token, eco, probe)
        if status == 200:
            return eco
        if status in (401, 403):
            raise PermissionError(f"isitdeadyet refused the token (HTTP {status})")
    return None


def run(sbom, token, get=fetch, pause=0.2):
    crates = direct_crates(sbom)
    eco = pick_ecosystem(token, get)
    if eco is None:
        return {"ecosystem": None, "error": "isitdeadyet accepted none of " + ", ".join(ECOSYSTEMS),
                "crates": {}}
    rows = {}
    for name, version in crates.items():
        status, answer = get(token, eco, name)
        verdict, reason = judge(status, answer)
        rows[name] = {"version": version, "verdict": verdict, "reason": reason, "http": status,
                      "answer": answer}
        time.sleep(pause)
    return {"ecosystem": eco, "crates": rows}


def markdown(result):
    lines = ["## Maintenance of direct dependencies (isitdeadyet.dev)", ""]
    if result.get("error"):
        return "\n".join(lines + [result["error"], ""])
    rows = result["crates"]
    counts = {}
    for r in rows.values():
        counts[r["verdict"]] = counts.get(r["verdict"], 0) + 1
    lines.append(", ".join(f"{v}: {n}" for v, n in sorted(counts.items())) or "no crates")
    lines += ["", "A maintenance verdict is not a vulnerability status; unknown is not approval.", "",
              "| crate | version | verdict | why |", "|---|---|---|---|"]
    for name, r in rows.items():
        why = r["reason"].replace("|", "\\|").replace("\n", " ")[:160]
        lines.append(f"| {name} | {r['version']} | {r['verdict']} | {why} |")
    return "\n".join(lines) + "\n"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("sbom")
    ap.add_argument("--json")
    ap.add_argument("--markdown")
    a = ap.parse_args(argv)
    token = os.environ.get("IIDY_TOKEN", "")
    if not token:
        print("IIDY_TOKEN is not set: nothing asked", file=sys.stderr)
        return 0
    try:
        result = run(json.loads(Path(a.sbom).read_text()), token)
    except PermissionError as e:
        result = {"ecosystem": None, "error": str(e), "crates": {}}
    text = markdown(result)
    print(text)
    if a.json:
        Path(a.json).write_text(json.dumps(result, indent=2) + "\n")
    if a.markdown:
        Path(a.markdown).write_text(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
