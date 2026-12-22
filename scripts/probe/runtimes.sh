#!/bin/sh
# Where Node and Python versions live on a Mac, per tool that installs them, word for word: the
# fixtures for Pitstop's runtimes. Throwaway machine: it installs a few old versions.
say() { printf '\n#### %s\n' "$*"; }
export HOMEBREW_NO_AUTO_UPDATE=1
brew install nvm pyenv uv fnm 2>&1 | tail -3
export NVM_DIR="$HOME/.nvm"; mkdir -p "$NVM_DIR"
bash -c '. "$(brew --prefix nvm)/nvm.sh" && nvm install 26.15.0 && nvm install 24' 2>&1 | tail -4
uv python install 3.12.1 3.13 2>&1 | tail -3
fnm install 24 2>&1 | tail -2
pyenv install --list 2>/dev/null | grep -E '^ *3\.13\.' | tail -1
say "nvm: ls ~/.nvm/versions/node"; ls -1 "$HOME/.nvm/versions/node"; cat "$HOME/.nvm/alias/default" 2>/dev/null
say "nvm: a version's folder"; ls -1 "$HOME/.nvm/versions/node/v26.15.0" "$HOME/.nvm/versions/node/v26.15.0/bin"
say "pyenv root"; pyenv root; ls -la "$HOME/.pyenv" "$HOME/.pyenv/versions" 2>&1
v="$(pyenv install --list 2>/dev/null | grep -E '^ *3\.13\.[0-9]+$' | tail -1 | tr -d ' ')"; echo "installing $v"; pyenv install "$v" 2>&1 | tail -2; ls -1 "$HOME/.pyenv/versions"
say "uv"; uv python dir; ls -la "$(uv python dir)"
say "fnm"; fnm env 2>&1 | grep -i dir; ls -1 "$HOME/.local/share/fnm/node-versions" "$HOME/Library/Application Support/fnm/node-versions" 2>&1
say "Homebrew Cellar"; ls -1 "$(brew --cellar)" | grep -iE '^(node|python|deno|bun)'; for f in "$(brew --cellar)"/node* "$(brew --cellar)"/python*; do echo "$f: $(ls "$f" | tr '\n' ' ')"; done
say "python.org framework"; ls -la /Library/Frameworks/Python.framework/Versions 2>&1
say "redline-cli: a runtime that starts a shell"
git clone --quiet --depth 1 https://github.com/7ucardie/Redline /tmp/rl && cargo install --quiet --path /tmp/rl --bin redline-cli 2>&1 | tail -2
( node -e 'require("child_process").spawn("/bin/sh",["-c","sleep 60; true"]);setTimeout(()=>{},60000)' & )
( python3 -c 'import subprocess,time;subprocess.Popen("sleep 60; true",shell=True);time.sleep(60)' & )
sleep 4; redline-cli --json -n 0 | python3 -c '
import sys,json
ps=json.load(sys.stdin)["processes"]; by={p["pid"]:p for p in ps}
for p in ps:
    q=by.get(p["ppid"])
    if q and any(w in (q["name"]+q["path"]).lower() for w in ("node","python")): print(json.dumps({k:q[k] for k in ("pid","ppid","name","path")}),"->",json.dumps({k:p[k] for k in ("pid","ppid","name","path")}))'
exit 0
