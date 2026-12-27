"""Asks GitHub for a Mac only when one tells something new, and again when GitHub had none.

GitHub has few Macs free: a job that gets none within 15 minutes is cancelled. CI asks for Apple silicon
first; its second attempt asks for an Intel Mac, which GitHub has apart, and the ones after it for Apple silicon
again. The suite's repositories use this through .github/actions/mac and .github/actions/retry.

    macs.py needed    # writes needed= and tested= to $GITHUB_OUTPUT
    macs.py retry     # runs the jobs again of a CI run that only lacked a Mac
"""

import json
import os
import subprocess
import sys

JOB = "macos-latest"
# The labels a job asked for: GitHub's Mac, or our own (MAC_RUNNER). On an Intel Mac the job keeps its name.
APPLE_SILICON = {"macos-latest", "ARM64"}
NO_RUNNER = "was not acquired by Runner"
# Each waits up to 15 minutes, so this sits out a busy evening.
ATTEMPTS = 10
# GitHub lists at most this many files of a comparison.
MOST_FILES = 300
# How many commits of main a release looks back for the one a Mac tested.
STEPS_BACK = 15


def gh(path, *options):
    out = subprocess.run(["gh", "api", path, *options], capture_output=True, text=True)
    if out.returncode:
        raise OSError(out.stderr.strip() or f"gh api {path} failed")
    return json.loads(out.stdout) if out.stdout.strip() else {}


def beside_the_app(name):
    """Whether cargo never reads this file, so that no build or test can differ by it."""
    folders = (".github/", "docs/", "site/")
    script = name.endswith(".py") and name.startswith(("scripts/", "evals/"))
    return name.endswith(".md") or name.startswith(folders) or script


def only_docs(files, ci_counts=True):
    """Whether no Mac could tell anything about these files. A changed ci.yml has to show itself on a
    Mac once, but it does not change the app a release is made of (ci_counts=False)."""
    names = [n for f in files for n in (f["filename"], f.get("previous_filename")) if n]
    known = bool(names) and len(files) < MOST_FILES
    return known and all(beside_the_app(n) and not (ci_counts and n == ".github/workflows/ci.yml") for n in names)


def changed(event, get, repo):
    """The files a pull request or a push changes; none when that is not known."""
    if "pull_request" in event:
        files, page = [], 1
        while page <= 3:
            some = get(f"repos/{repo}/pulls/{event['pull_request']['number']}/files?per_page=100&page={page}")
            files += some
            if len(some) < 100:
                break
            page += 1
        return files
    before = event.get("before") or ""
    if not before.strip("0"):
        return []
    return get(f"repos/{repo}/compare/{before}...{event['after']}").get("files", [])


def tested(sha, get, repo, apple_silicon=False):
    """The CI run in which a Mac, or one with Apple silicon, passed on exactly this content, or None.

    After a merge that is the pull request's own run, as long as main had not moved on: then the merge
    has the same tree as the pull request's last commit.
    """

    def tree(commit):
        return get(f"repos/{repo}/git/commits/{commit}")["tree"]["sha"]

    commits = [sha]
    for pr in get(f"repos/{repo}/commits/{sha}/pulls"):
        if pr.get("merge_commit_sha") == sha and pr.get("merged_at") and tree(pr["head"]["sha"]) == tree(sha):
            commits.append(pr["head"]["sha"])
    for commit in commits:
        runs = get(f"repos/{repo}/actions/workflows/ci.yml/runs?head_sha={commit}&status=success")
        for run in runs["workflow_runs"]:
            jobs = get(f"repos/{repo}/actions/runs/{run['id']}/jobs?per_page=100")["jobs"]
            passed = [j for j in jobs if j["name"] == JOB and j["conclusion"] == "success"]
            if any(not apple_silicon or APPLE_SILICON & set(j["labels"]) for j in passed):
                return run["html_url"]
    return None


def tested_app(sha, get, repo):
    """The run in which a Mac with Apple silicon passed on this app, or None.

    Walks back over commits that changed nothing cargo reads, since a release would otherwise wait for a
    Mac to test the same code again after every change to a workflow or a document.
    """
    for _ in range(STEPS_BACK):
        run = tested(sha, get, repo, apple_silicon=True)
        if run:
            return run
        parents = get(f"repos/{repo}/commits/{sha}")["parents"]
        if not parents:
            return None
        before = parents[0]["sha"]
        if not only_docs(get(f"repos/{repo}/compare/{before}...{sha}").get("files", []), ci_counts=False):
            return None
        sha = before
    return None


def needed(name, ref, event, sha, get, repo):
    """(whether CI needs a Mac now, the run that tested this content, why)."""
    if name == "pull_request":
        if only_docs(changed(event, get, repo)):
            return False, None, "only documentation changed"
        return True, None, "a pull request"
    if name == "push" and ref == "refs/heads/main":
        run = tested(sha, get, repo)
        if run:
            return False, run, f"a Mac already passed on this content: {run}"
        if only_docs(changed(event, get, repo)):
            return False, None, "only documentation changed"
        return True, None, "no Mac saw this content yet"
    # A tag, a schedule or by hand: someone asked for the whole check. A release asks here whether it may
    # skip its own, and most people run it on Apple silicon.
    return True, tested_app(sha, get, repo), f"started by {name}"


def lacked_a_mac(jobs, messages):
    """Whether a run went wrong only because GitHub gave a job no machine.

    A job cancelled for a newer push has no machine either, but another message; and after a real
    failure the author has to look first.
    """
    bad = [j for j in jobs if j["conclusion"] not in ("success", "skipped", "neutral")]
    return bool(bad) and all(
        j["conclusion"] == "cancelled" and not j.get("runner_name") and any(NO_RUNNER in m for m in messages(j)) for j in bad
    )


def retry(event, get, repo):
    """The path that runs a CI run's failed jobs again, or None."""
    run = event["workflow_run"]
    if run["conclusion"] not in ("failure", "cancelled") or run["run_attempt"] >= ATTEMPTS:
        return None
    jobs = get(f"repos/{repo}/actions/runs/{run['id']}/jobs?per_page=100")["jobs"]

    def messages(job):
        return [a.get("message") or "" for a in get(f"repos/{repo}/check-runs/{job['id']}/annotations")]

    return f"repos/{repo}/actions/runs/{run['id']}/rerun-failed-jobs" if lacked_a_mac(jobs, messages) else None


def main():
    env = os.environ
    repo = env["GITHUB_REPOSITORY"]
    with open(env["GITHUB_EVENT_PATH"]) as f:
        event = json.load(f)
    if sys.argv[1:] == ["retry"]:
        path = retry(event, gh, repo)
        if path:
            gh(path, "-X", "POST")
        print("GitHub had no Mac: the jobs run again" if path else "Nothing to run again")
        return
    try:
        need, run, why = needed(env["GITHUB_EVENT_NAME"], env["GITHUB_REF"], event, env["GITHUB_SHA"], gh, repo)
    except (OSError, KeyError, TypeError, ValueError) as e:
        # Not knowing costs a Mac, never a check.
        need, run, why = True, None, f"could not find out: {e}"
        print(f"::warning::{why}")
    print(f"A Mac is {'needed' if need else 'not needed'}: {why}")
    with open(env["GITHUB_OUTPUT"], "a") as f:
        f.write(f"needed={str(need).lower()}\ntested={str(run is not None).lower()}\n")


if __name__ == "__main__":
    main()
