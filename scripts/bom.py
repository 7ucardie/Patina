#!/usr/bin/env python3
"""The Patina suite's bills of materials: an SBOM of every crate a build can use, and a CBOM of the
cryptography those crates bring, both CycloneDX (1.7 by default, 1.6 for tools that read no newer).

Reads `cargo metadata --format-version 1 --locked` and Cargo.lock; scans the project's own sources only
to record where a crypto crate is used (evidence), never their contents beyond that line. Standard
library only, so a runner needs nothing but Python 3.11.

    cargo metadata --format-version 1 --locked > metadata.json
    python3 bom.py --metadata metadata.json --lock Cargo.lock --src . --sbom sbom.cdx.json --cbom cbom.cdx.json
"""

import argparse
import hashlib
import json
import os
import re
import sys
import tomllib
import uuid
from datetime import datetime, timezone
from pathlib import Path

TOOL_VERSION = "1.0.0"

# The algorithms the suite's crypto crates implement, in CycloneDX 1.7's words. Security levels are
# the usual estimates: classical bits, and NIST's post-quantum categories (0 for what a quantum
# computer breaks).
ALGORITHMS = {
    "sha-256": dict(name="SHA-256", family="SHA-2", primitive="hash", param="256",
                    functions=["digest"], classical=128, nist=1, oid="2.16.840.1.101.3.4.2.1"),
    "sha-384": dict(name="SHA-384", family="SHA-2", primitive="hash", param="384",
                    functions=["digest"], classical=192, nist=3, oid="2.16.840.1.101.3.4.2.2"),
    "sha-512": dict(name="SHA-512", family="SHA-2", primitive="hash", param="512",
                    functions=["digest"], classical=256, nist=5, oid="2.16.840.1.101.3.4.2.3"),
    "sha-1": dict(name="SHA-1", family="SHA-1", primitive="hash", param="160",
                  functions=["digest"], classical=0, nist=0, oid="1.3.14.3.2.26"),
    "md5": dict(name="MD5", family="MD5", primitive="hash", param="128",
                functions=["digest"], classical=0, nist=0, oid="1.2.840.113549.2.5"),
    "sha3-256": dict(name="SHA3-256", family="SHA-3", primitive="hash", param="256",
                     functions=["digest"], classical=128, nist=1, oid="2.16.840.1.101.3.4.2.8"),
    "blake2b": dict(name="BLAKE2b-512", family="BLAKE2", primitive="hash", param="512",
                    functions=["digest"], classical=256, nist=5),
    "blake3": dict(name="BLAKE3", family="BLAKE3", primitive="hash", param="256",
                   functions=["digest"], classical=128, nist=1),
    "hmac-sha256": dict(name="HMAC-SHA-256", family="HMAC", primitive="mac", param="256",
                        functions=["tag"], classical=256, nist=5, oid="1.2.840.113549.2.9"),
    "hkdf-sha256": dict(name="HKDF-SHA-256", family="HKDF", primitive="kdf", param="256",
                        functions=["keyderive"], classical=256, nist=5),
    "aes-128-gcm": dict(name="AES-128-GCM", family="AES", primitive="ae", param="128", mode="gcm",
                        functions=["encrypt", "decrypt"], classical=128, nist=1,
                        oid="2.16.840.1.101.3.4.1.6"),
    "aes-256-gcm": dict(name="AES-256-GCM", family="AES", primitive="ae", param="256", mode="gcm",
                        functions=["encrypt", "decrypt"], classical=256, nist=5,
                        oid="2.16.840.1.101.3.4.1.46"),
    "chacha20-poly1305": dict(name="ChaCha20-Poly1305", family="ChaCha20", primitive="ae",
                              param="256", functions=["encrypt", "decrypt"], classical=256, nist=5,
                              oid="1.2.840.113549.1.9.16.3.18"),
    "ecdsa-p256": dict(name="ECDSA-P256-SHA256", family="ECDSA", primitive="signature",
                       curve="nist/P-256", functions=["sign", "verify"], classical=128, nist=0,
                       oid="1.2.840.10045.4.3.2"),
    "ecdsa-p384": dict(name="ECDSA-P384-SHA384", family="ECDSA", primitive="signature",
                       curve="nist/P-384", functions=["sign", "verify"], classical=192, nist=0,
                       oid="1.2.840.10045.4.3.3"),
    "ed25519": dict(name="Ed25519", family="EdDSA", primitive="signature", curve="other/Ed25519",
                    functions=["sign", "verify"], classical=128, nist=0, oid="1.3.101.112"),
    "x25519": dict(name="X25519", family="ECDH", primitive="key-agree", curve="other/Curve25519",
                   functions=["keygen", "keyderive"], classical=128, nist=0, oid="1.3.101.110"),
    "rsa-pss": dict(name="RSASSA-PSS-2048", family="RSASSA-PSS", primitive="signature",
                    param="2048", functions=["sign", "verify"], classical=112, nist=0,
                    oid="1.2.840.113549.1.1.10"),
    "rsa-pkcs1": dict(name="RSASSA-PKCS1-v1_5-2048", family="RSASSA-PKCS1", primitive="signature",
                      param="2048", functions=["sign", "verify"], classical=112, nist=0,
                      oid="1.2.840.113549.1.1.11"),
    "ml-kem-768": dict(name="ML-KEM-768", family="ML-KEM", primitive="kem", param="768",
                       functions=["keygen", "encapsulate", "decapsulate"], classical=192, nist=3,
                       oid="2.16.840.1.101.3.4.4.2"),
    "os-rng": dict(name="Operating system CSPRNG", primitive="drbg", functions=["generate"]),
    "apple-code-signature": dict(name="Apple code signature (checked by macOS)", primitive="signature",
                                 functions=["verify"]),
}

RING_LIKE = ["sha-256", "sha-384", "sha-512", "hmac-sha256", "hkdf-sha256", "aes-128-gcm",
             "aes-256-gcm", "chacha20-poly1305", "ecdsa-p256", "ecdsa-p384", "ed25519", "x25519",
             "rsa-pss", "rsa-pkcs1"]

# Which crate implements what. A crate not here brings no cryptography the CBOM knows of.
CRATES = {
    "sha2": ["sha-256", "sha-384", "sha-512"],
    "sha1": ["sha-1"],
    "sha1_smol": ["sha-1"],
    "md-5": ["md5"],
    "md5": ["md5"],
    "sha3": ["sha3-256"],
    "blake2": ["blake2b"],
    "blake3": ["blake3"],
    "hmac": ["hmac-sha256"],
    "hkdf": ["hkdf-sha256"],
    "aes-gcm": ["aes-128-gcm", "aes-256-gcm"],
    "chacha20poly1305": ["chacha20-poly1305"],
    "p256": ["ecdsa-p256"],
    "p384": ["ecdsa-p384"],
    "ed25519-dalek": ["ed25519"],
    "x25519-dalek": ["x25519"],
    "rsa": ["rsa-pss", "rsa-pkcs1"],
    "ring": RING_LIKE,
    "aws-lc-rs": RING_LIKE + ["ml-kem-768"],
    "getrandom": ["os-rng"],
}

# TLS through rustls: its TLS 1.3 suites; with aws-lc-rs it also offers the hybrid X25519MLKEM768.
TLS13_SUITES = [
    ("TLS13_AES_128_GCM_SHA256", "0x1301", ["aes-128-gcm", "sha-256"]),
    ("TLS13_AES_256_GCM_SHA384", "0x1302", ["aes-256-gcm", "sha-384"]),
    ("TLS13_CHACHA20_POLY1305_SHA256", "0x1303", ["chacha20-poly1305", "sha-256"]),
]
TLS_THROUGH_OS = {"native-tls", "security-framework", "openssl", "schannel"}

# Programs of the system the apps run for their cryptography: the crate list never sees these. Found
# where the sources start one by name (`Command::new("/usr/bin/curl")`), or named with --tools when an
# app builds the command line elsewhere (Lookout's ssh and kubectl).
TOOLS = {
    "curl": ("protocol", "tls", "TLS through curl"),
    "kubectl": ("protocol", "tls", "TLS through kubectl"),
    "ssh": ("protocol", "ssh", "SSH through the user's ssh"),
    "shasum": ("algorithm", "sha-256", None),
    "sha256sum": ("algorithm", "sha-256", None),
    "codesign": ("algorithm", "apple-code-signature", None),
    "spctl": ("algorithm", "apple-code-signature", None),
}


def purl(pkg):
    src = pkg.get("source") or ""
    name, version = pkg["name"], pkg["version"]
    if src.startswith("registry+"):
        return f"pkg:cargo/{name}@{version}"
    if src.startswith("git+"):
        url = src[4:].split("#")[0].split("?")[0]
        return f"pkg:cargo/{name}@{version}?vcs_url=git%2B{url.replace(':', '%3A').replace('/', '%2F')}"
    return f"pkg:cargo/{name}@{version}?type=path"


def checksums(lock_text):
    lock = tomllib.loads(lock_text)
    return {(p["name"], p["version"]): p["checksum"] for p in lock.get("package", []) if p.get("checksum")}


def component(pkg, sums):
    c = {"type": "library", "bom-ref": purl(pkg), "name": pkg["name"], "version": pkg["version"],
         "purl": purl(pkg)}
    if pkg.get("description"):
        c["description"] = " ".join(pkg["description"].split())
    if pkg.get("license"):
        c["licenses"] = [{"expression": pkg["license"]}]
    s = sums.get((pkg["name"], pkg["version"]))
    if s:
        c["hashes"] = [{"alg": "SHA-256", "content": s}]
    refs = []
    if pkg.get("repository"):
        refs.append({"type": "vcs", "url": pkg["repository"]})
    if pkg.get("homepage"):
        refs.append({"type": "website", "url": pkg["homepage"]})
    if refs:
        c["externalReferences"] = refs
    return c


def stamp():
    epoch = os.environ.get("SOURCE_DATE_EPOCH")
    t = datetime.fromtimestamp(int(epoch), timezone.utc) if epoch else datetime.now(timezone.utc)
    return t.strftime("%Y-%m-%dT%H:%M:%SZ")


def envelope(spec, root_pkg, body):
    # The serial number follows the content, so the same build gives the same BOM.
    digest = hashlib.sha256(json.dumps(body, sort_keys=True).encode()).hexdigest()
    root = {"type": "application", "bom-ref": purl(root_pkg), "name": root_pkg["name"],
            "version": root_pkg["version"], "purl": purl(root_pkg)}
    if root_pkg.get("license"):
        root["licenses"] = [{"expression": root_pkg["license"]}]
    bom = {
        "$schema": f"http://cyclonedx.org/schema/bom-{spec}.schema.json",
        "bomFormat": "CycloneDX",
        "specVersion": spec,
        "serialNumber": f"urn:uuid:{uuid.uuid5(uuid.NAMESPACE_URL, digest)}",
        "version": 1,
        "metadata": {
            "timestamp": stamp(),
            "tools": {"components": [{"type": "application", "name": "patina-bom",
                                      "version": TOOL_VERSION}]},
            "component": root,
        },
    }
    bom.update(body)
    return bom


def resolve(meta):
    pkgs = {p["id"]: p for p in meta["packages"]}
    root_id = (meta.get("resolve") or {}).get("root") or meta["workspace_members"][0]
    nodes = {n["id"]: n for n in (meta.get("resolve") or {}).get("nodes", [])}
    return pkgs, root_id, nodes


def sbom(meta, lock_text, spec="1.7"):
    pkgs, root_id, nodes = resolve(meta)
    sums = checksums(lock_text)
    comps = [component(p, sums) for i, p in sorted(pkgs.items(), key=lambda kv: (kv[1]["name"], kv[1]["version"]))
             if i != root_id]
    deps = []
    for i, n in sorted(nodes.items(), key=lambda kv: purl(pkgs[kv[0]])):
        deps.append({"ref": purl(pkgs[i]),
                     "dependsOn": sorted({purl(pkgs[d["pkg"]]) for d in n.get("deps", [])})})
    return envelope(spec, pkgs[root_id], {"components": comps, "dependencies": deps})


def evidence(src, crate):
    """Lines of the project's own Rust sources that use the crate: `use x::` or `x::`."""
    if not src:
        return []
    ident = crate.replace("-", "_")
    pat = re.compile(rf"(^|[^A-Za-z0-9_]){re.escape(ident)}::")
    out = []
    for path in sorted(Path(src).rglob("*.rs")):
        if any(part in ("target", "apps", ".git") for part in path.parts):
            continue
        try:
            lines = path.read_text(errors="replace").splitlines()
        except OSError:
            continue
        for n, line in enumerate(lines, 1):
            if pat.search(line):
                out.append({"location": str(path.relative_to(src)), "line": n})
    return out[:50]


def tool_uses(src):
    """Where the project's own sources start one of TOOLS by name."""
    found = {}
    if not src:
        return found
    pat = re.compile(r'Command::new\(\s*"(?:/usr/s?bin/)?(' + "|".join(TOOLS) + r')"')
    for path in sorted(Path(src).rglob("*.rs")):
        if any(part in ("target", "apps", ".git") for part in path.parts):
            continue
        try:
            lines = path.read_text(errors="replace").splitlines()
        except OSError:
            continue
        for n, line in enumerate(lines, 1):
            for m in pat.finditer(line):
                found.setdefault(m.group(1), []).append(
                    {"location": str(path.relative_to(src)), "line": n})
    return found


def algorithm(key, spec):
    a = ALGORITHMS[key]
    props = {"primitive": a["primitive"], "cryptoFunctions": a["functions"]}
    if "param" in a:
        props["parameterSetIdentifier"] = a["param"]
    if "mode" in a:
        props["mode"] = a["mode"]
    if "classical" in a:
        props["classicalSecurityLevel"] = a["classical"]
    if "nist" in a:
        props["nistQuantumSecurityLevel"] = a["nist"]
    props["executionEnvironment"] = "software-plain-ram"
    props["implementationPlatform"] = "generic"
    # 1.7 names the family and the curve from its own lists; 1.6 has only the curve as text.
    if spec == "1.7":
        if "family" in a:
            props["algorithmFamily"] = a["family"]
        if "curve" in a:
            props["ellipticCurve"] = a["curve"]
    elif "curve" in a:
        props["curve"] = a["curve"].split("/")[-1]
    crypto = {"assetType": "algorithm", "algorithmProperties": props}
    if "oid" in a:
        crypto["oid"] = a["oid"]
    return {"type": "cryptographic-asset", "bom-ref": f"crypto/algorithm/{key}", "name": a["name"],
            "cryptoProperties": crypto}


def cbom(meta, lock_text, src=None, spec="1.7", tools=()):
    pkgs, root_id, nodes = resolve(meta)
    sums = checksums(lock_text)
    present = {p["name"]: p for i, p in pkgs.items() if i != root_id}
    comps, deps, used = [], [], set()
    for name in sorted(present):
        keys = CRATES.get(name)
        if keys is None:
            continue
        p = present[name]
        c = component(p, sums)
        occ = evidence(src, name)
        if occ:
            c["evidence"] = {"occurrences": occ}
        comps.append(c)
        deps.append({"ref": purl(p), "provides": [f"crypto/algorithm/{k}" for k in keys]})
        used.update(keys)
    if "rustls" in present:
        hybrid = "aws-lc-rs" in present
        r = present["rustls"]
        c = component(r, sums)
        occ = evidence(src, "rustls")
        if occ:
            c["evidence"] = {"occurrences": occ}
        comps.append(c)
        suites = [{"name": n, "algorithms": [f"crypto/algorithm/{k}" for k in ks], "identifiers": [i]}
                  for n, i, ks in TLS13_SUITES]
        for _, _, ks in TLS13_SUITES:
            used.update(ks)
        used.add("x25519")
        refs = ["crypto/algorithm/x25519"]
        if hybrid:
            used.add("ml-kem-768")
            refs.append("crypto/algorithm/ml-kem-768")
        proto = {"type": "cryptographic-asset", "bom-ref": "crypto/protocol/tls-1.3", "name": "TLS 1.3",
                 "cryptoProperties": {"assetType": "protocol", "oid": "1.3.18.0.2.32.104",
                                      "protocolProperties": {"type": "tls", "version": "1.3",
                                                             "cipherSuites": suites,
                                                             "cryptoRefArray": refs}}}
        comps.append(proto)
        deps.append({"ref": purl(r), "provides": ["crypto/protocol/tls-1.3"]})
    for name in sorted(TLS_THROUGH_OS & present.keys()):
        p = present[name]
        comps.append(component(p, sums))
        comps.append({"type": "cryptographic-asset", "bom-ref": f"crypto/protocol/tls-os-{name}",
                      "name": f"TLS through the operating system ({name})",
                      "cryptoProperties": {"assetType": "protocol",
                                           "protocolProperties": {"type": "tls"}}})
        deps.append({"ref": purl(p), "provides": [f"crypto/protocol/tls-os-{name}"]})
    uses = tool_uses(src)
    for t in tools:
        uses.setdefault(t, [])
    for t in sorted(uses):
        kind, what, label = TOOLS[t]
        ref = f"tool/{t}"
        c = {"type": "application", "bom-ref": ref, "name": t,
             "description": "A program of the system or the user's own, not shipped with this app."}
        if uses[t]:
            c["evidence"] = {"occurrences": uses[t][:50]}
        comps.append(c)
        if kind == "algorithm":
            used.add(what)
            deps.append({"ref": ref, "provides": [f"crypto/algorithm/{what}"]})
        else:
            pref = f"crypto/protocol/{what}-{t}"
            comps.append({"type": "cryptographic-asset", "bom-ref": pref, "name": label,
                          "cryptoProperties": {"assetType": "protocol",
                                               "protocolProperties": {"type": what}}})
            deps.append({"ref": ref, "provides": [pref]})
    comps.extend(algorithm(k, spec) for k in sorted(used))
    return envelope(spec, pkgs[root_id], {"components": comps, "dependencies": deps})


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--metadata", required=True, help="cargo metadata --format-version 1 output")
    ap.add_argument("--lock", required=True, help="Cargo.lock")
    ap.add_argument("--src", help="the project's folder, for where crypto crates are used")
    ap.add_argument("--spec", default="1.7", choices=["1.6", "1.7"])
    ap.add_argument("--tools", default="", help="comma-separated programs the app runs, see TOOLS")
    ap.add_argument("--sbom")
    ap.add_argument("--cbom")
    a = ap.parse_args(argv)
    tools = [t for t in a.tools.split(",") if t]
    unknown = [t for t in tools if t not in TOOLS]
    if unknown:
        print(f"unknown tools: {', '.join(unknown)}; known: {', '.join(sorted(TOOLS))}", file=sys.stderr)
        return 2
    meta = json.loads(Path(a.metadata).read_text())
    lock_text = Path(a.lock).read_text()
    if a.sbom:
        Path(a.sbom).write_text(json.dumps(sbom(meta, lock_text, a.spec), indent=2) + "\n")
    if a.cbom:
        Path(a.cbom).write_text(json.dumps(cbom(meta, lock_text, a.src, a.spec, tools), indent=2) + "\n")
    if not a.sbom and not a.cbom:
        print("nothing asked: give --sbom, --cbom or both", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
