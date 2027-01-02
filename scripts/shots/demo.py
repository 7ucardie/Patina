# Made-up projects for a picture of Hangar: repositories, worktrees and sessions of AI tools.
import json, os, subprocess, datetime as D, uuid
home = os.path.expanduser("~"); P = home + "/Projects"; T = "/private/tmp"; now = D.datetime.now(D.timezone.utc)
env = dict(os.environ, GIT_AUTHOR_NAME="demo", GIT_AUTHOR_EMAIL="demo@example.com", GIT_COMMITTER_NAME="demo", GIT_COMMITTER_EMAIL="demo@example.com")
def git(d, *a): subprocess.run(["git", "-C", d, *a], check=True, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
def write(f, t): os.makedirs(os.path.dirname(f), exist_ok=True); open(f, "w").write(t)
FILES = {"rust": ("Cargo.toml", '[package]\nname="x"\n'), "node": ("package.json", "{}"), "typescript": ("tsconfig.json", "{}"), "python": ("pyproject.toml", ""), "go": ("go.mod", "module x\n"), "docker": ("Dockerfile", "FROM scratch\n"), "terraform": ("main.tf", "")}
def sessions(path, tools, hours, days):
    for n, tool in enumerate(tools):
        for s in range(max(1, int(hours / 1.5))):
            sid = str(uuid.uuid4()); start = now - D.timedelta(days=days + s * 1.3, hours=1 + n * 2)
            stamps = [(start + D.timedelta(minutes=4 * i)).strftime("%Y-%m-%dT%H:%M:%S.000Z") for i in range(int(hours * 15 / max(1, int(hours / 1.5)) / len(tools)) + 2)]
            if tool == "claude":
                write(f"{home}/.claude/projects/{path.replace('/', '-')}/{sid}.jsonl", "".join(json.dumps({"type": "user", "cwd": path, "sessionId": sid, "timestamp": t}) + "\n" for t in stamps))
            else:
                day = start.strftime("%Y/%m/%d")
                write(f"{home}/.codex/sessions/{day}/rollout-{sid}.jsonl", json.dumps({"timestamp": stamps[0], "type": "session_meta", "payload": {"id": sid, "cwd": path}}) + "\n" + "".join(json.dumps({"timestamp": t, "type": "event_msg", "payload": {}}) + "\n" for t in stamps))
def project(path, text, stack, state, tools, hours, days):
    name = os.path.basename(path); write(f"{path}/README.md", f"# {name}\n\n{text}\n")
    for s in stack: write(f"{path}/{FILES[s][0]}", FILES[s][1])
    if state != "nogit":
        git(path, "init", "-q", "-b", "main"); git(path, "add", "-A"); git(path, "commit", "-qm", "start")
        if state != "local":
            bare = f"{home}/.demo-remotes/{name}.git"; subprocess.run(["git", "init", "-q", "--bare", bare], check=True); git(path, "remote", "add", "origin", bare); git(path, "push", "-qu", "origin", "main")
        if state.startswith("unpushed"):
            for i in range(int(state[8:])): write(f"{path}/n{i}", "x"); git(path, "add", "-A"); git(path, "commit", "-qm", "more")
        if state.startswith("changed"):
            for i in range(int(state[7:])): write(f"{path}/c{i}", "x")
    sessions(path, tools, hours, days)
def worktree(of, path, state, tools, hours, days):
    os.makedirs(os.path.dirname(path), exist_ok=True); b = os.path.basename(path); git(of, "worktree", "add", "-q", "-b", b, path)
    if state.startswith("changed"):
        for i in range(int(state[7:])): write(f"{path}/c{i}", "x")
    elif state == "pushed": git(path, "push", "-qu", "origin", b)
    sessions(path, tools, hours, days)
c, x = "claude", "codex"
project(P + "/pixel-forge", "A browser-based sprite editor with layers and GIF export.", ["node", "typescript"], "changed3", [c, x], 6, 0)
project(P + "/aurora-api", "REST API for a room-booking platform: reservations and availability.", ["rust", "docker"], "clean", [c, x], 9, 0)
project(P + "/weather-bot", "Posts the daily forecast and warns before rain.", ["python"], "unpushed2", [c], 3, 1)
project(P + "/invoice-parser", "Extracts line items, VAT and totals from PDF invoices.", ["go"], "clean", [c, x], 4, 4)
project(P + "/home-lab", "Playbooks for the home server: backups, DNS and media.", ["docker", "terraform"], "local", [c], 2, 9)
project(P + "/ml-playground", "Notebooks for small classification models.", ["python"], "nogit", [x], 2, 12)
for n, (w, st, t, h, d) in enumerate([("aurora-api-fix-timezones", "changed5", [c], 1.5, 0), ("aurora-api-bulk-import", "pushed", [x], 2, 1), ("aurora-api-review-214", "changed1", [c], .8, 2)]): worktree(P + "/aurora-api", P + "/worktrees/" + w, st, t, h, d)
for w, st, t, h, d in [("pixel-forge-onion-skin", "changed2", [c], 2, 1), ("pixel-forge-try-webgpu", "pushed", [x], 1.2, 6)]: worktree(P + "/pixel-forge", P + "/worktrees/" + w, st, t, h, d)
worktree(P + "/aurora-api", T + "/agent-7f3a/aurora-api-perf", "changed4", [c], 1, 0)
worktree(P + "/weather-bot", T + "/agent-c21e/weather-bot-retry", "changed1", [c], .6, 3)
project(T + "/scratch/csv-dedupe", "A quick script an agent made to merge two exports.", ["python"], "nogit", [c], .5, 2)
project(home + "/Downloads/demo-landing", "A landing page, tried out once.", ["node"], "local", [x], .7, 8)
