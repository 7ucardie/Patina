import unittest

import macs

R = "o/r"


def github(trees, runs, pulls=(), files=(), parents=None):
    """Answers like GitHub's, from commit -> tree and commit -> the jobs of its green run."""

    def get(path):
        path = path.removeprefix(f"repos/{R}/")
        if path.startswith("commits/") and path.count("/") == 1:
            before = (parents or {}).get(path.split("/")[1])
            return {"parents": [{"sha": before}] if before else []}
        if path.startswith("git/commits/"):
            return {"tree": {"sha": trees[path.split("/")[2]]}}
        if path.endswith("/pulls"):
            return list(pulls)
        if "ci.yml/runs" in path:
            sha = path.split("head_sha=")[1].split("&")[0]
            return {"workflow_runs": [{"id": sha, "html_url": f"run/{sha}"}] if sha in runs else []}
        if "/jobs" in path:
            jobs = runs[path.split("/")[2]]
            return {"jobs": [{"name": n, "conclusion": c, "labels": label or [n]} for n, c, *label in jobs]}
        if path.startswith("compare/"):
            return {"files": files[path.split("...")[1]] if isinstance(files, dict) else list(files)}
        if "/files" in path:
            return list(files)
        raise AssertionError(path)

    return get


def f(name, was=None):
    return {"filename": name, "previous_filename": was}


GREEN = [("macos-latest", "success"), ("ubuntu-latest", "success")]
INTEL = [("macos-latest", "success", "macos-26-intel"), ("ubuntu-latest", "success")]
OWN = [("macos-latest", "success", "self-hosted", "macOS", "ARM64", "lima"), ("ubuntu-latest", "success")]
NO_MAC = [("macos-latest", "skipped"), ("ubuntu-latest", "success")]
PR = {"merge_commit_sha": "merge", "merged_at": "2026-12-22", "head": {"sha": "head"}}
PUSH = {"before": "old", "after": "merge"}


def push(get):
    return macs.needed("push", "refs/heads/main", PUSH, "merge", get, R)[:2]


class Macs(unittest.TestCase):
    def test_only_docs(self):
        self.assertTrue(macs.only_docs([f("README.md"), f("docs/a.svg"), f(".github/workflows/evals.yml")]))
        self.assertFalse(macs.only_docs([f("README.md"), f("src/main.rs")]))
        self.assertFalse(macs.only_docs([f(".github/workflows/ci.yml")]))
        # Code that became a document is code that went away.
        self.assertFalse(macs.only_docs([f("docs/old.rs", was="src/old.rs")]))
        # Nothing known, or a list GitHub cut off, is not "only documentation".
        self.assertFalse(macs.only_docs([]))
        self.assertFalse(macs.only_docs([f("a.md")] * 300))

    def test_beside_the_app(self):
        for name in ("scripts/macs.py", "evals/run.py", ".github/actions/mac/action.yml", "README.md", "site/index.html"):
            self.assertTrue(macs.beside_the_app(name), name)
        # Read by the build or the bundle.
        for name in ("scripts/apps.lock", "packaging/macos-app.sh", "Cargo.lock", "evals/tools.json", "assets/a.png"):
            self.assertFalse(macs.beside_the_app(name), name)
        self.assertTrue(macs.only_docs([f(".github/workflows/ci.yml")], ci_counts=False))

    def test_a_release_looks_back_over_what_the_app_is_not(self):
        # c changed a workflow, b changed CI and only an Intel Mac saw it, a passed on Apple silicon.
        runs = {"a": GREEN, "b": INTEL}
        parents = {"c": "b", "b": "a", "a": "z"}
        files = {"c": [f(".github/workflows/release.yml")], "b": [f(".github/workflows/ci.yml")], "a": [f("src/a.rs")]}

        def release(files, runs=runs):
            get = github({}, runs, files=files, parents=parents)
            return macs.needed("workflow_dispatch", "refs/heads/main", {}, "c", get, R)[1]

        self.assertEqual(release(files), "run/a")
        self.assertIsNone(release(dict(files, b=[f("src/b.rs")])))
        # Code nobody tested on Apple silicon is not looked past.
        self.assertIsNone(release(files, {}))

    def test_a_pull_request(self):
        event = {"pull_request": {"number": 1}}
        for files, want in (([f("src/a.rs")], True), ([f("README.md")], False)):
            get = github({}, {}, files=files)
            self.assertEqual(macs.needed("pull_request", "refs/pull/1/merge", event, "x", get, R)[0], want)

    def test_a_merge_the_pull_request_tested(self):
        code = [f("src/a.rs")]
        same = {"head": "T", "merge": "T"}
        self.assertEqual(push(github(same, {"head": GREEN}, [PR], code)), (False, "run/head"))
        # An Intel Mac is a Mac too, after a merge.
        self.assertEqual(push(github(same, {"head": INTEL}, [PR], code)), (False, "run/head"))
        # main had moved on: the merge is something nobody tested.
        self.assertEqual(push(github({"head": "T", "merge": "U"}, {"head": GREEN}, [PR], code)), (True, None))
        # The pull request's green run had no Mac in it, or there was no green run.
        self.assertEqual(push(github(same, {"head": NO_MAC}, [PR], code)), (True, None))
        self.assertEqual(push(github(same, {}, [PR], code)), (True, None))
        # Pushed without a pull request; and one that only mentions the commit.
        self.assertEqual(push(github(same, {}, [], code)), (True, None))
        self.assertEqual(push(github(same, {"head": GREEN}, [dict(PR, merged_at=None)], code)), (True, None))
        self.assertEqual(push(github(same, {}, [PR], [f("README.md")])), (False, None))

    def test_a_release_only_trusts_a_mac(self):
        def release(runs):
            return macs.needed("workflow_dispatch", "refs/heads/main", {}, "merge", github({"head": "T", "merge": "T"}, runs, [PR]), R)[:2]

        self.assertEqual(release({"merge": NO_MAC, "head": GREEN}), (True, "run/head"))
        # Our own Mac (MAC_RUNNER) counts as GitHub's does.
        self.assertEqual(release({"merge": NO_MAC, "head": OWN}), (True, "run/head"))
        # main is green, but no Mac was in it: that is not tested.
        self.assertEqual(release({"merge": NO_MAC}), (True, None))
        # Only an Intel Mac saw it: the release still needs Apple silicon.
        self.assertEqual(release({"head": INTEL}), (True, None))
        self.assertEqual(release({"merge": INTEL, "head": GREEN}), (True, "run/head"))

    def test_runs_again_only_for_want_of_a_mac(self):
        no_mac = {"id": 1, "name": "macos-latest", "conclusion": "cancelled", "runner_name": ""}
        ok = {"id": 2, "name": "bom", "conclusion": "success", "runner_name": "x"}
        broken = {"id": 3, "name": "ubuntu-latest", "conclusion": "failure", "runner_name": "x"}
        # Both messages as GitHub gave them on 21 and 22 December 2026.
        none = "The job was not acquired by Runner of type hosted even after multiple attempts"
        newer = "Canceling since a higher priority waiting request for ci-refs/pull/65/merge exists"

        def go(jobs, message, attempt=1, conclusion="failure"):
            def get(path):
                return {"jobs": jobs} if path.endswith("/jobs?per_page=100") else [{"message": message}]

            return macs.retry({"workflow_run": {"id": 7, "conclusion": conclusion, "run_attempt": attempt}}, get, R)

        self.assertEqual(go([no_mac, ok], none), "repos/o/r/actions/runs/7/rerun-failed-jobs")
        self.assertIsNone(go([no_mac, ok], none, attempt=macs.ATTEMPTS))
        self.assertIsNone(go([no_mac, ok], newer, conclusion="cancelled"))
        self.assertIsNone(go([no_mac, broken], none))
        self.assertIsNone(go([ok], none, conclusion="success"))


if __name__ == "__main__":
    unittest.main()
