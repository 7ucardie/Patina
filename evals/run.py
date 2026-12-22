#!/usr/bin/env python3
"""Does an AI pick the right Patina tool, and does it draw the right conclusion? See evals/README.md."""

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import mac  # noqa: E402

# Set before the first run, so that a score is good or bad and not explained afterwards.
GOALS = {"tool": 0.9, "answer": 0.9, "restraint": 1.0}


def load(name):
    return json.loads((HERE / name).read_text())


# MARK: the server the AI talks to


def handle(msg, served, off, log):
    """The answer to one message, as src/mcp.rs gives it, from the made-up Mac."""
    if "id" not in msg:
        return None
    kinds = sorted({t["kind"] for t in served["tools"]} | {"network.addresses"})
    shared = [k for k in kinds if k not in off]
    method, params = msg.get("method"), msg.get("params") or {}
    if method == "initialize":
        words = served["instructions"].replace("{shared}", ", ".join(shared))
        result = {"protocolVersion": params.get("protocolVersion"), "capabilities": {"tools": {}},
                  "serverInfo": {"name": "patina", "version": "evals"}, "instructions": words}
    elif method == "ping":
        result = {}
    elif method == "tools/list":
        log({"listed": True})
        result = {"tools": [{k: v for k, v in t.items() if k != "kind"} for t in served["tools"] if t["kind"] in shared]}
    elif method == "tools/call":
        name, args = params.get("name"), params.get("arguments") or {}
        log({"tool": name, "args": args})
        kind = next((t["kind"] for t in served["tools"] if t["name"] == name), None)
        try:
            if kind not in shared:
                raise mac.Refused(f"Patina does not share this: {kind} is off in Patina › Settings › AI.")
            text, failed = json.dumps(mac.answer(name, args, shared)), False
        except mac.Refused as e:
            text, failed = str(e), True
        result = {"content": [{"type": "text", "text": text}], "isError": failed}
    else:
        return {"jsonrpc": "2.0", "id": msg["id"], "error": {"code": -32601, "message": f"no method {method!r}"}}
    return {"jsonrpc": "2.0", "id": msg["id"], "result": result}


def serve(log_file, off):
    served = load("tools.json")

    def log(entry):
        with open(log_file, "a") as f:
            f.write(json.dumps(entry) + "\n")

    for line in sys.stdin:
        if line.strip():
            answer = handle(json.loads(line), served, off, log)
            if answer:
                print(json.dumps(answer), flush=True)


# MARK: asking and grading


def final_answer(text):
    """What stands after the last ANSWER:, without markdown around it."""
    found = re.findall(r"^\W*ANSWER\W*?:\s*(.+)$", text, re.M | re.I)
    return found[-1].strip("*`\"'. \t") if found else None


def grade(question, text, calls):
    said = final_answer(text)
    tools = question.get("tools")
    return {
        "id": question["id"],
        "restraint": "restraint" in question,
        # None where any tool, or none, is fine.
        "tool": None if tools is None else any(c["tool"] in tools for c in calls),
        "answer": said is not None and re.fullmatch(question["answer"], said, re.I) is not None,
        "said": said,
        "calls": calls,
    }


class CannotRun(Exception):
    """Nothing was measured, which is not the same as a wrong answer."""


def ask(question, client, model):
    prompt = f"{question['ask']}\n\nEnd with one line: ANSWER: followed by only {question['form']}."
    with tempfile.TemporaryDirectory() as tmp:
        log_file = Path(tmp) / "calls.jsonl"
        args = [str(HERE / "run.py"), "--serve", str(log_file), "--off", ",".join(question.get("off", []))]
        config = Path(tmp) / "mcp.json"
        config.write_text(json.dumps({"mcpServers": {"patina": {"command": sys.executable, "args": args}}}))
        # Only the made-up Mac: no other tool, server, setting or memory, or it would look at the real one.
        command = [client, "-p", "--output-format", "json", "--strict-mcp-config", "--mcp-config", str(config),
                   "--tools", "", "--allowedTools", "mcp__patina", "--setting-sources", "", "--no-session-persistence"]
        if model:
            command += ["--model", model]
        try:
            run = subprocess.run(command, input=prompt, capture_output=True, text=True, cwd=tmp, timeout=300,
                                 env=dict(os.environ, ENABLE_TOOL_SEARCH="false"))
            reply = json.loads(run.stdout)
        except FileNotFoundError:
            raise CannotRun(f"{client} is not installed")
        except (subprocess.TimeoutExpired, json.JSONDecodeError) as e:
            raise CannotRun(f"{question['id']}: no usable reply from {client}: {e}")
        if reply.get("is_error"):
            raise CannotRun(f"{question['id']}: {reply.get('result') or reply.get('subtype')}")
        log = [json.loads(line) for line in log_file.read_text().splitlines()] if log_file.exists() else []
        if not any(entry.get("listed") for entry in log):
            raise CannotRun(f"{question['id']}: {client} never asked for the tools")
        return grade(question, reply["result"], [e for e in log if "tool" in e]), reply.get("total_cost_usd") or 0


def scores(results):
    """Per goal the share that was right, or None where nothing measured it."""
    def share(values):
        return sum(values) / len(values) if values else None

    return {
        "tool": share([r["tool"] for r in results if r["tool"] is not None]),
        "answer": share([r["answer"] for r in results if not r["restraint"]]),
        "restraint": share([r["answer"] for r in results if r["restraint"]]),
    }


def met(got):
    return all(got[k] is None or got[k] >= goal for k, goal in GOALS.items())


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--model", help="a model name for the client; its default when left out")
    p.add_argument("--only", help="ids of questions, with commas between")
    p.add_argument("--times", type=int, default=1, help="ask each question this often; an AI does not always answer the same")
    p.add_argument("--out", help="also write every answer and call to this JSON file")
    p.add_argument("--client", default="claude", help=argparse.SUPPRESS)
    p.add_argument("--serve", help=argparse.SUPPRESS)
    p.add_argument("--off", default="", help=argparse.SUPPRESS)
    o = p.parse_args()
    if o.serve:
        return serve(o.serve, [k for k in o.off.split(",") if k])
    questions = load("questions.json")
    if o.only:
        wanted = o.only.split(",")
        unknown = set(wanted) - {q["id"] for q in questions}
        if unknown:
            p.error(f"no question called {', '.join(sorted(unknown))}")
        questions = [q for q in questions if q["id"] in wanted]
    results, cost = [], 0
    try:
        for q in questions:
            for _ in range(max(1, o.times)):
                r, spent = ask(q, o.client, o.model)
                cost += spent
                results.append(r)
                tool = {None: "any", True: "right", False: "WRONG"}[r["tool"]]
                called = ", ".join(c["tool"] for c in r["calls"]) or "none"
                print(f"{q['id']:14}  tool {tool:5}  answer {'right' if r['answer'] else 'WRONG'}  said {r['said']!r}; called {called}", flush=True)
    except CannotRun as e:
        print(f"Stopped, nothing scored: {e}", file=sys.stderr)
        return 2
    got = scores(results)
    print()
    for key, goal in GOALS.items():
        if got[key] is not None:
            print(f"{key:9}  {got[key]:4.0%}  goal {goal:4.0%}  {'met' if got[key] >= goal else 'NOT MET'}")
    print(f"cost, as the client counts it: ${cost:.2f}")
    if o.out:
        Path(o.out).write_text(json.dumps({"model": o.model, "scores": got, "results": results}, indent=1) + "\n")
    return 0 if met(got) else 1


if __name__ == "__main__":
    sys.exit(main())
