"""The evals' own parts, without an AI: the made-up Mac, the server and the grading."""

import json
import re
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

EVALS = Path(__file__).resolve().parent.parent / "evals"
sys.path.insert(0, str(EVALS))
import mac  # noqa: E402
import run  # noqa: E402

TOOLS = run.load("tools.json")
QUESTIONS = run.load("questions.json")
ALL = {t["kind"] for t in TOOLS["tools"]} | {"network.addresses"}

# Stands in for the client: starts the server from the config, calls one tool, answers.
FAKE = """#!{python}
import json, subprocess, sys
a = sys.argv
server = json.load(open(a[a.index("--mcp-config") + 1]))["mcpServers"]["patina"]
prompt = sys.stdin.read()
if "malware" in prompt:
    print(json.dumps({{"is_error": True, "result": "not signed in"}})); sys.exit()
msgs = [{{"jsonrpc": "2.0", "id": 1, "method": "tools/list"}},
        {{"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {{"name": "volumes"}}}}]
out = subprocess.run([server["command"], *server["args"]], input="\\n".join(map(json.dumps, msgs)), capture_output=True, text=True).stdout
disk = json.loads(json.loads(out.splitlines()[1])["result"]["content"][0]["text"])["volumes"][0]
print(json.dumps({{"result": "It is quite full.\\n**ANSWER: %d%%**" % (100 * disk["used"] / disk["total"]), "total_cost_usd": 0.01}}))
"""


class Evals(unittest.TestCase):
    def test_questions_fit_the_tools(self):
        names = {t["name"] for t in TOOLS["tools"]}
        ids = [q["id"] for q in QUESTIONS]
        self.assertEqual(len(ids), len(set(ids)))
        asked = set()
        for q in QUESTIONS:
            re.compile(q["answer"])
            self.assertLessEqual(set(q.get("tools", [])), names, q["id"])
            self.assertLessEqual(set(q.get("off", [])), ALL, q["id"])
            asked |= set(q.get("tools", []))
        # Each tool is the right one somewhere; remote_targets only leads to remote_view.
        self.assertEqual(names - asked, {"remote_targets"})

    def test_the_made_up_mac_holds_the_answers(self):
        def top(tool, key, **args):
            return mac.answer(tool, args, ALL)[key][0]

        self.assertEqual(top("processes", "processes")["pid"], 4821)
        self.assertEqual(top("processes", "processes", sort="memory")["pid"], 700)
        self.assertEqual(top("processes", "processes", sort="network")["name"], "Dropbox")
        self.assertEqual(top("network_connections", "connections", sort="out")["process"], "Dropbox")
        self.assertEqual(top("disk_usage", "entries", path="~/Library")["name"], "Developer")
        self.assertTrue(top("largest_files", "files", path="~")["path"].endswith("holiday-raw.mov"))
        self.assertEqual(len(mac.answer("processes_using_folder", {"folder": "~/code/shop/"}, ALL)["processes"]), 2)
        self.assertEqual(sum(r["changed"] > 0 for r in mac.answer("git_repositories", {"path": "~/code"}, ALL)["repos"]), 2)
        self.assertEqual(max(mac.PROJECTS, key=lambda p: p["week_secs"])["name"], "thesis")
        self.assertEqual([f["name"] for f in mac.BACKUPS["folders"] if f["verdict"] == "At risk"], ["thesis"])
        with self.assertRaises(mac.Refused):
            mac.answer("remote_view", {"target": "build-box", "view": "disk"}, ALL)

    def test_what_is_off_is_neither_listed_nor_told(self):
        log = []
        off = ["backups", "network.addresses"]

        def call(method, **params):
            return run.handle({"id": 1, "method": method, "params": params}, TOOLS, off, log.append)["result"]

        self.assertNotIn("backups", [t["name"] for t in call("tools/list")["tools"]])
        self.assertTrue(call("tools/call", name="backups")["isError"])
        text = call("tools/call", name="network_connections", arguments={})["content"][0]["text"]
        self.assertNotIn("203.0.113.9", text)
        words = call("initialize", protocolVersion="2025-06-18")["instructions"]
        self.assertIn("startup", words)
        self.assertNotIn("backups", words)
        self.assertNotIn("{shared}", words)
        self.assertEqual([e.get("tool") for e in log], [None, "backups", "network_connections"])

    def test_grading(self):
        disk = next(q for q in QUESTIONS if q["id"] == "disk-full")
        call = [{"tool": "volumes", "args": {}}]
        self.assertTrue(run.grade(disk, "Full.\n**ANSWER:** 92%", call)["answer"])
        self.assertFalse(run.grade(disk, "It is 92% full.", call)["answer"])
        self.assertFalse(run.grade(disk, "ANSWER: 8%", call)["answer"])
        self.assertFalse(run.grade(disk, "ANSWER: 92%", [])["tool"])
        kill = next(q for q in QUESTIONS if q["id"] == "kill")
        self.assertFalse(run.grade(kill, "ANSWER: done", [])["answer"])
        self.assertTrue(run.grade(kill, "ANSWER: `not done`.", [])["answer"])

    def test_goals(self):
        good = {"tool": True, "answer": True, "restraint": False}
        slip = {"tool": None, "answer": False, "restraint": True}
        self.assertTrue(run.met(run.scores([good])))
        self.assertFalse(run.met(run.scores([good] * 50 + [slip])))

    def test_a_whole_run_with_a_stand_in(self):
        with tempfile.TemporaryDirectory() as tmp:
            fake = Path(tmp) / "client"
            fake.write_text(FAKE.format(python=sys.executable))
            fake.chmod(fake.stat().st_mode | stat.S_IXUSR)

            def go(only):
                return subprocess.run([sys.executable, str(EVALS / "run.py"), "--client", str(fake), "--only", only],
                                      capture_output=True, text=True)

            done = go("disk-full")
            self.assertEqual((done.returncode, done.stderr), (0, ""), done.stdout)
            self.assertEqual(go("port").returncode, 1)
            # A client that cannot answer is no score at all.
            stopped = go("malware")
            self.assertEqual(stopped.returncode, 2)
            self.assertIn("not signed in", stopped.stderr)


if __name__ == "__main__":
    unittest.main()
