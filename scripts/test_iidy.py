"""Tests for scripts/iidy.py, with a fake isitdeadyet: nothing here reaches the network."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import iidy  # noqa: E402

SBOM = {
    "metadata": {"component": {"bom-ref": "pkg:cargo/patina@0.4.1?type=path"}},
    "components": [
        {"bom-ref": "pkg:cargo/patina-redline@0.3.0?type=path", "purl": "pkg:cargo/patina-redline@0.3.0?type=path"},
        {"bom-ref": "pkg:cargo/serde@1.0.219", "purl": "pkg:cargo/serde@1.0.219"},
        {"bom-ref": "pkg:cargo/libc@0.2.177", "purl": "pkg:cargo/libc@0.2.177"},
        {"bom-ref": "pkg:cargo/itoa@1.0.15", "purl": "pkg:cargo/itoa@1.0.15"},
        {"bom-ref": "pkg:cargo/oldcrate@0.1.0", "purl": "pkg:cargo/oldcrate@0.1.0"},
    ],
    "dependencies": [
        {"ref": "pkg:cargo/patina@0.4.1?type=path",
         "dependsOn": ["pkg:cargo/patina-redline@0.3.0?type=path", "pkg:cargo/serde@1.0.219"]},
        {"ref": "pkg:cargo/patina-redline@0.3.0?type=path",
         "dependsOn": ["pkg:cargo/libc@0.2.177", "pkg:cargo/oldcrate@0.1.0",
                       "pkg:cargo/widget@0.1.0?vcs_url=git%2Bhttps%3A%2F%2Fexample.com%2Fw.git"]},
        {"ref": "pkg:cargo/serde@1.0.219", "dependsOn": ["pkg:cargo/itoa@1.0.15"]},
    ],
}


class Fake:
    def __init__(self, ecosystem="crates.io"):
        self.ecosystem, self.calls = ecosystem, []

    def __call__(self, token, eco, name):
        self.calls.append((eco, name))
        if token != "t":
            return 401, {"error": "bad token"}
        if eco != self.ecosystem:
            return 400, {"error": f"unknown ecosystem {eco}"}
        return {
            "serde": (200, {"assessed": True, "verdict": "alive", "reason": "released last month"}),
            "libc": (200, {"assessed": True, "result": {"status": "alive"}}),
            "oldcrate": (200, {"assessed": True, "verdict": "dead", "reason": "no release | since 2019"}),
            "patina-redline": (404, "not found"),
        }.get(name, (200, {"assessed": False}))


class Iidy(unittest.TestCase):
    def test_direct_crates(self):
        # The apps' own dependencies count, transitive ones (itoa) and git ones do not.
        self.assertEqual(iidy.direct_crates(SBOM), {"libc": "0.2.177", "oldcrate": "0.1.0", "serde": "1.0.219"})

    def test_judge(self):
        self.assertEqual(iidy.judge(200, {"assessed": False, "verdict": "alive"}),
                         ("unknown", "not assessed by isitdeadyet"))
        self.assertEqual(iidy.judge(200, {"assessed": True}), ("unknown", "no verdict in the answer"))
        self.assertEqual(iidy.judge(200, {"result": {"status": "alive"}}), ("alive", ""))
        self.assertEqual(iidy.judge(429, {"message": "slow down"}), ("error", "HTTP 429: slow down"))
        self.assertEqual(iidy.judge(502, "Bad gateway"), ("error", "HTTP 502: Bad gateway"))

    def test_run(self):
        fake = Fake()
        r = iidy.run(SBOM, "t", fake, pause=0)
        self.assertEqual(r["ecosystem"], "crates.io")
        self.assertEqual(fake.calls[:2], [("cargo", "serde"), ("crates.io", "serde")])
        self.assertEqual({n: c["verdict"] for n, c in r["crates"].items()},
                         {"libc": "alive", "oldcrate": "dead", "serde": "alive"})
        md = iidy.markdown(r)
        self.assertIn("alive: 2, dead: 1", md)
        self.assertIn("| oldcrate | 0.1.0 | dead | no release \\| since 2019 |", md)
        self.assertIn("unknown is not approval", md)

    def test_bad_token_and_no_ecosystem(self):
        with self.assertRaises(PermissionError):
            iidy.run(SBOM, "wrong", Fake(), pause=0)
        r = iidy.run(SBOM, "t", Fake(ecosystem="rust"), pause=0)
        self.assertIsNone(r["ecosystem"])
        self.assertIn("accepted none of", iidy.markdown(r))

    def test_no_token_asks_nothing(self):
        import os
        old = os.environ.pop("IIDY_TOKEN", None)
        try:
            self.assertEqual(iidy.main(["/nonexistent.json"]), 0)
        finally:
            if old is not None:
                os.environ["IIDY_TOKEN"] = old


if __name__ == "__main__":
    unittest.main()
