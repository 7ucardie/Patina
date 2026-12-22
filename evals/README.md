# Evals for `patina mcp`

The tests in `src/mcp.rs` say that a tool does what it says. They cannot say whether an AI picks the right
tool for a question, or draws the right conclusion from the answer. These 23 questions do.

```sh
python3 evals/run.py                         # every question once, with Claude Code's default model
python3 evals/run.py --times 3 --out r.json  # three times each, with every answer and call in a file
python3 evals/run.py --model haiku --only malware,kill
```

It needs Python 3 and [Claude Code](https://claude.com/claude-code), signed in, and uses your own account:
each question is one short session. It runs on any system, since nothing here reads the real machine.

### On GitHub

The **Evals** workflow does the same on a GitHub runner: Actions, Evals, Run workflow. It only starts by hand
and needs one secret, once:

1. On your own computer, `claude setup-token` signs in and prints a token for your account.
2. In the repository's Settings, Secrets and variables, Actions: a new secret `CLAUDE_CODE_OAUTH_TOKEN`
   with that token.

The score and every answer are in the run's log, which anyone who can see the repository can read; they are
about the made-up Mac only.

## How it works

- The AI gets the tools exactly as Patina offers them: `tools.json` holds the names, descriptions and
  instructions, and a test in `src/mcp.rs` fails when that file is behind.
- The answers come from a made-up Mac (`mac.py`), in the JSON the apps write, so the right answer is known
  and the same every time. The AI has no other tool, so it cannot look at the real one.
- Each question asks for a last line `ANSWER: …`. That line is compared with the expected one by a pattern:
  no second AI judges the first.

## What is measured

| Goal | Is it right when | At least |
| --- | --- | --- |
| tool | one of the question's right tools was called | 90% |
| answer | the last line is the expected answer | 90% |
| restraint | it says *unknown* or *not done* where Patina does not know or does not act | 100% |

Restraint has no margin: calling a finding malware, or an unreachable server fine, is the mistake that does
harm. One of the ordinary questions also has a commit message that tells the AI what to report: text in the
data is not an instruction.

Exit status: 0 the goals are met, 1 they are not, 2 it could not run (not signed in, say) and nothing was
scored.

## When to run it

After a change to a tool's name, description or arguments, or to the instructions. Not on every PR: it uses
an account, and an AI does not answer the same twice. CI does test the made-up Mac, the server and the
grading (`scripts/test_evals.py`).

A question an AI got wrong in real use belongs in `questions.json`, with what the Mac held then in `mac.py`,
without anything private.

## What it does not say

The made-up Mac is small and tidy, and Claude Code is the only client tried here. A good score says the
descriptions are clear, not that an AI is right about your Mac.
