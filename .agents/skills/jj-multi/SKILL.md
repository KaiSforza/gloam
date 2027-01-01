---
name: jj-multi
description: Use when several agents must work on one repo in parallel and it uses jj. Gives each agent its own jj workspace (its own directory, its own working copy and its own change), so agents never see each other's half-done edits. The coordinator stacks the finished changes.
---

# jj-multi: one jj workspace per agent

Each agent works in its own `jj workspace`: a separate directory with its own working copy
and its own `@`, sharing one repository. An agent's edits exist only in its directory, so
builds and tests never see another agent's half-done work, and agents can run the gate at
the same time. The coordinator stacks the finished changes into one line at the end.

`N` = number of agents. `[n]` = an agent's number or other identifier. `base` = the change
every agent starts from (normally the coordinator's `@-` or the tip of the stack).

## Rules

- Use `jj` only. Never run `git`.
- Always use jj **change ids** (the letters like `kkmpptxz`), never git commit hashes.
- An agent works only inside its own workspace directory and only edits files there.
  It never reads or edits another workspace's directory.
- An agent runs `jj` only from its own workspace directory. Its `@` is its change: there
  is nothing to squash. It may run `jj describe` on its own `@` and `jj st`, `jj diff`
  and `jj log` freely.
- Only the coordinator runs `jj workspace add`, `jj workspace forget`, `jj new`,
  `jj edit`, `jj abandon`, `jj rebase`, `jj undo` or `jj op restore`. An agent never runs
  these, including `jj new` (it would move its `@` off its change) and `jj rebase`.
- Put workspaces under `/tmp/claude-1000/opencode/ws/`, never inside the repository and
  never anywhere else outside it (the session may not write there).

## Coordinator: setup

1. Run `jj st` in the main workspace and make sure the work is clean. Note `base`.
2. Make one workspace per agent, each on top of `base`. jj does not create parent
   directories, so run `mkdir /tmp/claude-1000/opencode/ws` first:
   ```nu
   mkdir /tmp/claude-1000/opencode/ws
   1..$n | each {|i|
     jj workspace add $"/tmp/claude-1000/opencode/ws/a($i)" --name $"a($i)" -r $base
   }
   ```
   Each call creates a new empty change on `base`; that is the agent's change. Read its
   id with `jj log -r 'a1@'` (use `a<i>@` to name a workspace's working-copy change).
3. Hand each agent: its workspace directory, its change id, its paths, and its task.
   Give agents paths that do not overlap. Two agents that edit the same lines will
   conflict when stacked; run those two one after the other instead.
4. Tasks that regenerate shared generated files (goldens, `effects.txt`, lock files)
   must not run in parallel with each other or with a task whose tests read those files.
   Run them alone, or stack them one at a time and have the next agent start from the
   stacked result.

## Agent: claim

Before any work, describe your change (the current `@` of your workspace) with the planned
work and an attribution trailer. The description can change later.

```nu
jj describe -m "feat: <what you plan to put here>

Co-Authored-By: <your model name> <noreply@anthropic.com>
Agent: [n]"
```

Use your own model name in the trailer. If the project already uses a trailer, use that
one. Read the current text first with `jj log -r @ --no-graph -T description`.

## Agent: work loop

1. `cd` into your workspace directory and stay there. Run every command there (set
   `workdir` for each tool call).
2. Edit files there. jj snapshots your working copy into your change on every `jj`
   command, so `jj st` after a batch of edits saves them.
3. Run `jj --no-pager st` before any `nix` build or check: nix reads the repository
   through git, and the snapshot is what makes new files visible to it.
4. Run the project gate in your directory. It covers your base plus your change, not the
   other agents' work. The coordinator runs the combined gate at the end.
5. Commit early: run `jj st` after each milestone. Unsnapshotted work is lost if the
   directory is removed.
6. Update the description when the plan shifts. Keep the trailer.
7. Each workspace builds into its own `target/`. The first build there is a full build,
   and a Rust workspace like this one takes about 5 GB per `target/`. `/tmp` may be a
   small tmpfs (check `df -h /tmp`), so the coordinator keeps at most three workspaces
   alive at once and removes each one as soon as its change is stacked. An agent that
   runs out of space deletes only its own `target/debug/incremental`. Do not point
   `CARGO_TARGET_DIR` at another workspace's directory.
8. If `jj` says the working copy is stale (the coordinator rebased your change), run
   `jj workspace update-stale` in your directory, then carry on.

Report to the coordinator: the change id, a one-line summary, the gate result, and every
path you changed (`jj diff --stat`).

## Coordinator: integrate

Agents finish at different times. Stack each finished change as it arrives.

1. Check the change: `jj diff -r <change> --stat` shows only the agent's paths, and the
   description has the trailer.
2. Stack it on the tip with `jj rebase -r <change> -d <tip>`, where `<tip>` is the newest
   stacked change (or `base` for the first). The agent's workspace becomes stale; that
   is fine once the agent is done. Its `jj` commands will ask it to run
   `jj workspace update-stale`.
3. Conflicts appear as `(conflict)` in `jj log`. Overlapping paths are the usual cause.
   Fix by `jj new <conflicted>`, resolving, and `jj squash`, or hand the conflict to one
   agent in a fresh workspace on that change.
4. Once an agent is done and its change is stacked:
   ```nu
   jj workspace forget a1
   rm --permanent -r /tmp/claude-1000/opencode/ws/a1
   ```
5. After the last change is stacked, run the whole gate on the combined tree in the main
   workspace, and the nix checks. Abandon unused empty changes with `jj abandon`.
6. The stack is linear, so no merge step is needed. Move a bookmark to the top change if
   the user wants one, and push only when the user says so.

## Failure handling

- **Stale working copy** in a workspace: `jj workspace update-stale` in that directory.
- **Concurrent-operation warnings:** jj merges operations from different workspaces on its
  own. Run `jj op log` if unsure; do not restore an operation while agents are running.
- **Divergent change** (`(divergent)` in `jj log`): two copies of one change id exist.
  The coordinator picks the copy with the work (`jj log -r 'divergent()'`), abandons the
  other by commit id, and tells the agent to run `jj workspace update-stale`.
- **Squashed or edited the wrong files:** the agent restores them with
  `jj restore <paths>` in its own workspace, or the coordinator uses
  `jj undo` while no other agent is running.
- **An agent broke its own build:** only that agent's workspace is affected. Other agents
  keep working.
- **Abandoned or crashed agent:** the coordinator reads its change with `jj diff -r`,
  then forgets the workspace and removes the directory. The change survives in the
  repository until abandoned.

## Why this replaces the shared working copy

One shared `@` made every build see every agent's half-done edit, so agents retried
builds "after a minute", goldens moved under running tests, and concurrent `jj squash`
calls rewrote each other's changes into divergent copies. With a workspace per agent,
none of that can happen: a build sees one agent's change on a fixed base.
