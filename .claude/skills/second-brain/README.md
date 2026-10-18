# second-brain

A Claude Code mod that watches how Claude works in a session, so you review the work instead of just accepting it.

## What it does

| Where | What you see |
| --- | --- |
| Status line | `🧠 12 calls · 2 flags` (and `· 1 blocked` when something was stopped) |
| Toast | One line whenever a risky call runs |
| Band above the prompt (terminal, desktop) | Last turn's counts plus one question to think about. `o` opens the pane, `h` hides it until the next turn |
| `/brain` pane | Session totals, the question, the last 5 flags, changed files, recent activity. `c` clears the log |

**Blocked** (the call never runs): reading or editing credential files (`.credentials.json`, `.ssh/`, `id_rsa`, `.env`, `.netrc`, `.npmrc`, `.aws/credentials`, `.git-credentials`), and `curl | sh`-style installs. `.env.example`, `.env.sample` and `.env.template` stay readable.

**Flagged** (the call runs, you get told): force pushes, pushes, `rm -rf` and `git reset --hard`, `sudo` and `chmod 777`, reading secret env vars, network commands, sandbox bypass, artifact publishes, and MCP calls that create, push, merge, delete, send or deploy.

**End-of-turn question**: one question per turn, picked by rules (no model call). The most serious event in the turn decides it: block, then push, then network, then something leaving the machine, then 3 or more changed files, then web use, then a long turn with no changes.

## Install

The mod sits under the project's `.claude/skills/`. To load it by hand:

```
claude --plugin-dir .claude/skills/second-brain
```

## Develop

```
claude plugin validate .claude/skills/second-brain
claude plugin test .claude/skills/second-brain
```

## Limits

- Pattern matching is best effort. A command written to dodge the patterns (for example `c""url`, or base64 tricks) gets through. Treat the mod as a seatbelt, not a sandbox.
- The log lives in the session's state only, so it starts empty each session.
- The band shows only on terminal and desktop. On mobile, use `/brain` or the status line.
