#!/bin/bash
# The lock on our own Mac: the runner calls this before a job starts (ACTIONS_RUNNER_HOOK_JOB_STARTED), and a
# job it refuses never runs. It lives on the Mac, so a pull request that edits the workflows cannot change it.
# Only what this user started runs, and a pull request only if it is theirs and from the repository itself.
# What cannot be read is refused.
owner=7ucardie
refuse() { echo "::error::$1 This Mac only runs what $owner started."; exit 1; }

[ "$GITHUB_ACTOR" = "$owner" ] || refuse "Started by '$GITHUB_ACTOR'."
[ "$GITHUB_REPOSITORY_OWNER" = "$owner" ] || refuse "Repository '$GITHUB_REPOSITORY'."
from=$(jq -r 'if .pull_request then "\(.pull_request.user.login) \(.pull_request.head.repo.full_name)" else "no pull request" end' "$GITHUB_EVENT_PATH")
case "$from" in
  "no pull request" | "$owner $GITHUB_REPOSITORY") exit 0 ;;
  *) refuse "Pull request by '$from'." ;;
esac
