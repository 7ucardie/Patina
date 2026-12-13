"""Tests for scripts/bom.py. With BOM_SCHEMAS set to a folder holding CycloneDX's schemas
(bom-1.6.schema.json, bom-1.7.schema.json, spdx.schema.json, jsf-0.82.schema.json,
cryptography-defs.schema.json) and jsonschema installed, every BOM is also checked against them.

    python3 -m unittest discover -s scripts -p 'test_*.py'
"""

import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import bom  # noqa: E402

REG = "registry+https://github.com/rust-lang/crates.io-index"


def pkg(name, version, source=REG, license="MIT OR Apache-2.0", **extra):
    return dict(id=f"{name} {version}", name=name, version=version, source=source, license=license,
                description=extra.pop("description", None), **extra)


META = {
    "packages": [
        pkg("demo", "0.4.1", source=None, license="MIT", repository="https://example.com/demo"),
        pkg("sha2", "0.10.9", description="Pure Rust\n  SHA-2"),
        pkg("rustls", "0.23.31"),
        pkg("aws-lc-rs", "1.13.3", license="ISC AND (Apache-2.0 OR ISC)"),
        pkg("getrandom", "0.3.3"),
        pkg("serde", "1.0.219"),
        pkg("widget", "0.1.0", source="git+https://example.com/widget.git?branch=main#abc123"),
        pkg("local", "0.1.0", source=None),
    ],
    "workspace_members": ["demo 0.4.1"],
    "resolve": {
        "root": "demo 0.4.1",
        "nodes": [
            {"id": "demo 0.4.1", "deps": [{"pkg": "sha2 0.10.9"}, {"pkg": "rustls 0.23.31"},
                                          {"pkg": "widget 0.1.0"}, {"pkg": "local 0.1.0"}]},
            {"id": "sha2 0.10.9", "deps": []},
            {"id": "rustls 0.23.31", "deps": [{"pkg": "aws-lc-rs 1.13.3"}, {"pkg": "getrandom 0.3.3"}]},
            {"id": "aws-lc-rs 1.13.3", "deps": []},
            {"id": "getrandom 0.3.3", "deps": []},
            {"id": "serde 1.0.219", "deps": []},
            {"id": "widget 0.1.0", "deps": [{"pkg": "serde 1.0.219"}]},
            {"id": "local 0.1.0", "deps": []},
        ],
    },
}

LOCK = """
version = 4

[[package]]
name = "sha2"
version = "0.10.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a7507d819769d01a365ab707794a4084392c824f54a7a6a7862f8c3d0892b283"

[[package]]
name = "demo"
version = "0.4.1"
"""

SRC = {
    "src/hash.rs": "use sha2::{Digest, Sha256};\nfn f() { let _ = sha2::Sha256::new(); }\n",
    "src/net.rs": "fn get() {\n    let mut cmd = Command::new(\"/usr/bin/curl\");\n}\n",
    "src/sign.rs": "fn check() { Command::new(\"/usr/bin/codesign\").arg(\"-dv\"); }\n",
    "src/words.rs": "// we mention \"curl\" and sha2 here without using either\n",
    "apps/other/src/lib.rs": "use sha2::Sha512;\n",
}


def validator(spec):
    folder = os.environ.get("BOM_SCHEMAS")
    if not folder:
        return None
    import jsonschema
    from referencing import Registry, Resource

    reg = Registry()
    for f in ["spdx.schema.json", "jsf-0.82.schema.json", "cryptography-defs.schema.json",
              f"bom-{spec}.schema.json"]:
        path = Path(folder) / f
        if not path.exists():
            continue
        s = json.loads(path.read_text())
        r = Resource.from_contents(s)
        reg = reg.with_resource(f, r)
        if "$id" in s:
            reg = reg.with_resource(s["$id"], r)
    schema = json.loads((Path(folder) / f"bom-{spec}.schema.json").read_text())
    return jsonschema.Draft7Validator(schema, registry=reg)


class Bom(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        for name, text in SRC.items():
            p = Path(self.dir.name) / name
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text)
        os.environ["SOURCE_DATE_EPOCH"] = "1765584000"

    def tearDown(self):
        self.dir.cleanup()

    def by_name(self, doc):
        return {c["name"]: c for c in doc["components"]}

    def assertValid(self, doc, spec):
        v = validator(spec)
        if v is None:
            return
        errors = [f"{list(e.path)}: {e.message}" for e in v.iter_errors(doc)]
        self.assertEqual(errors, [])

    def test_purl(self):
        self.assertEqual(bom.purl(pkg("sha2", "0.10.9")), "pkg:cargo/sha2@0.10.9")
        self.assertEqual(bom.purl(pkg("local", "0.1.0", source=None)),
                         "pkg:cargo/local@0.1.0?type=path")
        self.assertEqual(
            bom.purl(pkg("widget", "0.1.0", source="git+https://example.com/w.git?branch=main#abc")),
            "pkg:cargo/widget@0.1.0?vcs_url=git%2Bhttps%3A%2F%2Fexample.com%2Fw.git")

    def test_sbom(self):
        for spec in ["1.6", "1.7"]:
            doc = bom.sbom(META, LOCK, spec)
            self.assertEqual(doc["specVersion"], spec)
            self.assertEqual(doc["metadata"]["component"]["name"], "demo")
            self.assertEqual(doc["metadata"]["timestamp"], "2025-12-13T00:00:00Z")
            c = self.by_name(doc)
            self.assertNotIn("demo", c)
            self.assertEqual(len(c), 7)
            self.assertEqual(c["sha2"]["hashes"][0]["content"][:8], "a7507d81")
            self.assertEqual(c["sha2"]["description"], "Pure Rust SHA-2")
            self.assertNotIn("hashes", c["serde"])
            self.assertEqual(c["aws-lc-rs"]["licenses"], [{"expression": "ISC AND (Apache-2.0 OR ISC)"}])
            deps = {d["ref"]: d["dependsOn"] for d in doc["dependencies"]}
            self.assertEqual(deps["pkg:cargo/rustls@0.23.31"],
                             ["pkg:cargo/aws-lc-rs@1.13.3", "pkg:cargo/getrandom@0.3.3"])
            self.assertEqual(len(deps["pkg:cargo/demo@0.4.1?type=path"]), 4)
            self.assertValid(doc, spec)

    def test_same_build_same_serial(self):
        self.assertEqual(bom.sbom(META, LOCK)["serialNumber"], bom.sbom(META, LOCK)["serialNumber"])
        other = json.loads(json.dumps(META))
        other["packages"][1]["version"] = "0.10.8"
        other["packages"][1]["id"] = other["resolve"]["nodes"][1]["id"] = "sha2 0.10.8"
        other["resolve"]["nodes"][0]["deps"][0]["pkg"] = "sha2 0.10.8"
        self.assertNotEqual(bom.sbom(META, LOCK)["serialNumber"], bom.sbom(other, LOCK)["serialNumber"])

    def test_cbom(self):
        doc = bom.cbom(META, LOCK, self.dir.name, "1.7", ["ssh"])
        c = self.by_name(doc)
        self.assertNotIn("serde", c)
        self.assertEqual(c["sha2"]["evidence"]["occurrences"],
                         [{"location": "src/hash.rs", "line": 1}, {"location": "src/hash.rs", "line": 2}])
        tls = c["TLS 1.3"]["cryptoProperties"]["protocolProperties"]
        self.assertEqual([s["identifiers"] for s in tls["cipherSuites"]], [["0x1301"], ["0x1302"], ["0x1303"]])
        self.assertIn("crypto/algorithm/ml-kem-768", tls["cryptoRefArray"])
        x = c["X25519"]["cryptoProperties"]["algorithmProperties"]
        self.assertEqual((x["algorithmFamily"], x["ellipticCurve"], x["nistQuantumSecurityLevel"]),
                         ("ECDH", "other/Curve25519", 0))
        self.assertEqual(c["ML-KEM-768"]["cryptoProperties"]["algorithmProperties"]["primitive"], "kem")
        provides = {d["ref"]: d["provides"] for d in doc["dependencies"]}
        self.assertEqual(provides["pkg:cargo/sha2@0.10.9"],
                         ["crypto/algorithm/sha-256", "crypto/algorithm/sha-384", "crypto/algorithm/sha-512"])
        # Every reference points at a component of this BOM.
        refs = {x["bom-ref"] for x in doc["components"]}
        for d in doc["dependencies"]:
            self.assertIn(d["ref"], refs)
            self.assertLessEqual(set(d["provides"]), refs)
        self.assertValid(doc, "1.7")

    def test_tools(self):
        doc = bom.cbom(META, LOCK, self.dir.name, "1.7", ["ssh"])
        c = self.by_name(doc)
        self.assertEqual(c["curl"]["evidence"]["occurrences"], [{"location": "src/net.rs", "line": 2}])
        self.assertEqual(c["TLS through curl"]["cryptoProperties"]["protocolProperties"], {"type": "tls"})
        self.assertNotIn("evidence", c["ssh"])
        self.assertEqual(c["SSH through the user's ssh"]["cryptoProperties"]["protocolProperties"]["type"], "ssh")
        provides = {d["ref"]: d["provides"] for d in doc["dependencies"]}
        self.assertEqual(provides["tool/codesign"], ["crypto/algorithm/apple-code-signature"])
        # A mention in a comment is not a use, and apps/ is another repository's code.
        self.assertEqual(sorted(bom.tool_uses(self.dir.name)), ["codesign", "curl"])

    def test_cbom_16_has_no_17_fields(self):
        doc = bom.cbom(META, LOCK, self.dir.name, "1.6")
        x = self.by_name(doc)["X25519"]["cryptoProperties"]["algorithmProperties"]
        self.assertNotIn("algorithmFamily", x)
        self.assertNotIn("ellipticCurve", x)
        self.assertEqual(x["curve"], "Curve25519")
        self.assertValid(doc, "1.6")

    def test_no_crypto(self):
        meta = {"packages": [pkg("demo", "1.0.0", source=None), pkg("serde", "1.0.219")],
                "workspace_members": ["demo 1.0.0"],
                "resolve": {"root": "demo 1.0.0", "nodes": [{"id": "demo 1.0.0", "deps": [{"pkg": "serde 1.0.219"}]},
                                                             {"id": "serde 1.0.219", "deps": []}]}}
        doc = bom.cbom(meta, "", None)
        self.assertEqual(doc["components"], [])
        self.assertValid(doc, "1.7")

    def test_main(self):
        d = Path(self.dir.name)
        (d / "meta.json").write_text(json.dumps(META))
        (d / "Cargo.lock").write_text(LOCK)
        self.assertEqual(bom.main(["--metadata", str(d / "meta.json"), "--lock", str(d / "Cargo.lock"),
                                   "--tools", "telnet", "--sbom", str(d / "s.json")]), 2)
        self.assertEqual(bom.main(["--metadata", str(d / "meta.json"), "--lock", str(d / "Cargo.lock")]), 2)
        self.assertEqual(bom.main(["--metadata", str(d / "meta.json"), "--lock", str(d / "Cargo.lock"),
                                   "--src", str(d), "--sbom", str(d / "s.json"), "--cbom", str(d / "c.json")]), 0)
        self.assertEqual(json.loads((d / "c.json").read_text())["bomFormat"], "CycloneDX")


if __name__ == "__main__":
    unittest.main()
