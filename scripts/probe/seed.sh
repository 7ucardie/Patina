#!/bin/sh
# A project with a Claude Code session log, so Hangar and AgentsView have something to show.
# Made-up data on a throwaway machine: never run this on a Mac that is in use.
set -u
proj="$HOME/Projects/billing-api"
mkdir -p "$proj" && cd "$proj"
if [ ! -d .git ]; then
  git init -q .
  printf '# billing-api\n\nInvoices and payments for the shop.\n' > README.md
  git add README.md
  git -c user.name=probe -c user.email=probe@example.com commit -q -m "first"
fi
id="3f2a9c1e-7b4d-4e8a-9c61-0d5e2f7a1b34"
log="$HOME/.claude/projects/$(printf '%s' "$proj" | tr '/' '-')"
mkdir -p "$log"
now="$(date -u +%s)"
: > "$log/$id.jsonl"
for ago in 720 600 420 240 60; do
  t="$(date -u -r $((now - ago)) +%Y-%m-%dT%H:%M:%S.000Z)"
  printf '{"type":"user","cwd":"%s","sessionId":"%s","timestamp":"%s","message":{"role":"user","content":"add a health check"}}\n' "$proj" "$id" "$t" >> "$log/$id.jsonl"
done
# And a Codex session in the same project.
cid="0199a1b2-c3d4-7e5f-8a9b-0c1d2e3f4a5b"
cdir="$HOME/.codex/sessions/$(date -u +%Y/%m/%d)"
mkdir -p "$cdir"
t="$(date -u -r $((now - 300)) +%Y-%m-%dT%H:%M:%S.000Z)"
{
  printf '{"timestamp":"%s","type":"session_meta","payload":{"id":"%s","timestamp":"%s","cwd":"%s","originator":"codex_cli_rs","cli_version":"0.179.0"}}\n' "$t" "$cid" "$t" "$proj"
  printf '{"timestamp":"%s","type":"response_item","payload":{"type":"message","role":"user","content":[{"type":"input_text","text":"add a health check"}]}}\n' "$t"
} > "$cdir/rollout-$(date -u -r $((now - 300)) +%Y-%m-%dT%H-%M-%S)-$cid.jsonl"
echo "$proj"
