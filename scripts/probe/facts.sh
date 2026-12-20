#!/bin/sh
# What a Mac says about the AI coding agents and about AgentsView. Every step may fail; the next
# one still runs, and what was seen is written to the folder given.
set -u
out="$1"; mkdir -p "$out"; out="$(cd "$out" && pwd)"
here="$(cd "$(dirname "$0")" && pwd)"
say() { printf '\n## %s\n' "$*"; }

{
  say "the machine"; sw_vers; uname -m; node --version; npm --version

  say "install the agents from npm"
  for pkg in @anthropic-ai/claude-code @openai/codex opencode-ai @google/gemini-cli; do
    npm install -g "$pkg" >/dev/null 2>&1 && echo "installed $pkg" || echo "FAILED $pkg"
  done
  say "install Claude Code's own binary"
  curl -fsSL https://claude.ai/install.sh -o /tmp/claude-install.sh && bash /tmp/claude-install.sh >/dev/null 2>&1 && echo ok || echo FAILED
  ls -la "$HOME/.local/bin" 2>/dev/null; ls -la "$HOME/.local/share/claude" "$HOME/.local/share/claude/versions" 2>/dev/null

  say "where each one lives"
  for bin in claude codex opencode gemini; do
    for p in $(which -a "$bin" 2>/dev/null); do
      echo "$bin: $p"; ls -l "$p"
      python3 -c 'import os,sys; print("  real:", os.path.realpath(sys.argv[1]))' "$p"
      file "$(python3 -c 'import os,sys; print(os.path.realpath(sys.argv[1]))' "$p")" | cut -c1-200
      head -c 120 "$p" | head -1 | cut -c1-120
    done
  done
  for bin in claude codex opencode gemini; do echo "$bin --version: $("$bin" --version 2>&1 | head -1)"; done
} > "$out/agents-install.txt" 2>&1

# Each agent on a terminal of its own, as a user would start it; none is signed in, so they wait.
proj="$(sh "$here/seed.sh")"
{
  for bin in claude codex opencode gemini; do
    for p in $(which -a "$bin" 2>/dev/null); do
      say "$p, running"
      ( cd "$proj" && script -q /dev/null "$p" >/dev/null 2>&1 & )
      sleep 12
      ps -axo pid=,ppid=,comm= | grep -v grep | grep -iE 'claude|codex|opencode|gemini|node|bun' | grep -v 'script -q' || echo "(nothing running)"
      echo "-- with arguments"
      ps -axo pid=,ppid=,args= | grep -v grep | grep -iE 'claude|codex|opencode|gemini' | grep -v probe | cut -c1-260
      pkill -f "script -q /dev/null $p" 2>/dev/null; pkill -f "$p" 2>/dev/null; sleep 2
    done
  done
} > "$out/agents-running.txt" 2>&1

{
  say "redline-cli on a running agent"
  # Cargo cannot clone a SHA-256 repository itself.
  git clone --quiet --depth 1 https://github.com/7ucardie/Redline /tmp/redline-src && cargo install --quiet --path /tmp/redline-src --bin redline-cli 2>&1 | tail -3
  for bin in claude opencode; do
    p="$(which "$bin")"
    ( cd "$proj" && script -q /dev/null "$p" >/dev/null 2>&1 & )
  done
  sleep 12
  redline-cli --help 2>&1 | head -30
  redline-cli --json --args -n 400 > /tmp/redline.json 2>/tmp/redline.err; head -c 300 /tmp/redline.err; head -c 400 /tmp/redline.json; echo
  python3 - <<'PY'
import json
try:
    d=json.load(open("/tmp/redline.json"))
except Exception as e:
    print("not JSON:", e); raise SystemExit
def walk(x):
    if isinstance(x,dict):
        t=json.dumps(x)
        if "pid" in x and any(w in t.lower() for w in ("claude","opencode")) and "probe" not in t and "script -q" not in t:
            print(t[:700])
        else:
            for v in x.values(): walk(v)
    elif isinstance(x,list):
        for v in x: walk(v)
walk(d)
PY
  pkill -f "script -q /dev/null" 2>/dev/null; pkill -x claude 2>/dev/null; pkill -f opencode 2>/dev/null
} > "$out/redline-view.txt" 2>&1

{
  say "install AgentsView"
  brew install --cask agentsview 2>&1 | tail -5
  curl -fsSL https://raw.githubusercontent.com/wesm/agentsview/main/install.sh -o /tmp/av-install.sh && bash /tmp/av-install.sh 2>&1 | tail -8
  say "where it lives"
  ls -d /Applications/*gents* 2>/dev/null; which -a agentsview; ls -la "$HOME/.agentsview" 2>/dev/null || echo "no ~/.agentsview before the first run"
  find /Applications -maxdepth 4 -iname '*agentsview*' 2>/dev/null | head -20
  av="$(which agentsview 2>/dev/null || find /Applications -path '*gents*' -type f -name 'agentsview*' 2>/dev/null | head -1)"
  echo "binary: $av"
  say "its command line"
  "$av" --version 2>&1 | head -3
  "$av" --help 2>&1 | head -60
  for sub in serve session "session list" "session get" open daemon sync; do say "help: $sub"; "$av" $sub --help 2>&1 | head -40; done
  say "serve"
  ( "$av" serve --no-browser > "$out/agentsview-serve.log" 2>&1 & )
  sleep 25
  ls -la "$HOME/.agentsview" 2>/dev/null; cat "$HOME/.agentsview/config.toml" 2>/dev/null | grep -viE 'secret|token|key' | head -40
  lsof -nP -iTCP -sTCP:LISTEN 2>/dev/null | grep -i agents
  say "where it says it is"
  for f in "$HOME"/.agentsview/daemon.*.json; do echo "$f"; sed -E 's/("[a-z_]*(token|secret|key)[a-z_]*" *: *")[^"]*/\1…/Ig' "$f"; echo; done
  "$av" serve status 2>&1 | head -20
  "$av" serve status --json 2>&1 | head -c 800; echo
  "$av" daemon status --json 2>&1 | head -c 800; echo
  say "sessions, with the address of each"
  sleep 15
  "$av" session list --include-one-shot --include-automated --json 2>/dev/null | python3 -c 'import sys,json
d=json.load(sys.stdin)
for s in d.get("sessions",[]): print({k:s.get(k) for k in ("id","agent","project","web_url","cwd")})' 2>&1
  "$av" session list --project billing_api --json 2>&1 | head -c 300; echo
  grep -oE 'navigateToSession\(e,t,n=\[\]\)\{[^}]{0,300}' /tmp/av.js 2>/dev/null | head -3
  say "its page"
  curl -s -m 10 -o "$out/agentsview-index.html" -w 'GET / -> %{http_code}\n' http://127.0.0.1:8080/
  grep -oE '(src|href)="[^"]+\.(js|css)"' "$out/agentsview-index.html" | head
  for js in $(grep -oE 'src="[^"]+\.js"' "$out/agentsview-index.html" | cut -d'"' -f2); do
    curl -s -m 20 "http://127.0.0.1:8080$js" -o /tmp/av.js
    echo "$js: $(wc -c < /tmp/av.js) bytes"
    say "routes and query parameters the page knows"
    grep -oE '"/(sessions?|projects?|s|p)(/[^" ]{0,40})?"' /tmp/av.js | sort -u | head -40
    grep -oE '(searchParams|URLSearchParams|location\.hash|pushState|replaceState)[^;]{0,120}' /tmp/av.js | sort -u | head -40
    grep -oE '[?&](session|project|id|q|agent)=' /tmp/av.js | sort -u | head
  done
  say "its API"
  curl -s -m 10 'http://127.0.0.1:8080/api/v1/sessions?limit=3' | head -c 1500; echo
  curl -s -m 10 -o /dev/null -w 'openapi -> %{http_code}\n' http://127.0.0.1:8080/api/v1/openapi.yaml
  "$av" session list 2>&1 | head -10
  "$av" session list --json 2>&1 | head -c 1200; echo
  say "does a session open by address"
  for path in "/sessions/3f2a9c1e-7b4d-4e8a-9c61-0d5e2f7a1b34" "/session/3f2a9c1e-7b4d-4e8a-9c61-0d5e2f7a1b34" "/#/sessions/3f2a9c1e-7b4d-4e8a-9c61-0d5e2f7a1b34"; do
    curl -s -m 10 -o /dev/null -w "$path -> %{http_code}\n" "http://127.0.0.1:8080$path"
  done
  pkill -f "agentsview serve" 2>/dev/null
} > "$out/agentsview.txt" 2>&1
# The log can be read where an artifact cannot be fetched.
for f in redline-view.txt agentsview.txt; do
  printf '\n======== %s ========\n' "$f"; cut -c1-400 "$out/$f" 2>/dev/null
done
exit 0
