---
name: jj-multi
description: Use when several agents must work on one repo in parallel and it uses jj. Gives each agent its own jj change to squash into, with one shared working copy, instead of git worktrees.
---

# jj-multi: multi-agent work without worktrees

All agents edit one working copy (`@`). Each agent owns one pre-made change and moves
only its own files into it with `jj squash`. No worktrees, no workspaces, no branches.

`N` = number of agents. `[n]` = an agent's number or other identifier.

## Rules

- Use `jj` only. Never run `git`.
- Always use jj **change ids** (the letters like `kkmpptxz`), never git commit hashes.
- Only the coordinator runs `jj new`, `jj edit`, `jj abandon`, `jj rebase`, `jj undo`
  or `jj op restore`. They move `@` or rewrite other agents' changes.
- Agents never run `jj squash` without explicit paths. A bare squash moves everyone's
  work.
- `@` is never assigned to an agent. It is the shared scratch area.

## Coordinator: setup

1. Run `jj st`. Note the starting revision and make sure the work is clean.
2. Create the changes. Do `jj new` N + 1 times: the first N are the agents' changes,
   the last one is `@`. The result is a linear stack with the empty `@` on top.
   ```nu
   1..($n + 1) | each {|_| jj new }
   ```
3. Read the ids with `jj log -r 'ancestors(@, N + 2)'`. Hand agent `[n]` the n-th
   change id from the bottom of the stack. Check that `@` is not on the list.
4. Give each agent: its change id, the files or directories it owns, and its task.
   Give agents **disjoint paths**. Two agents editing one file cannot be separated by
   path, so avoid that or run those agents one after the other.

## Agent: claim

Before any work, write a description of the planned work and an attribution trailer.
The description can change later.

```nu
jj describe <change-id> -m "feat: <what you plan to put here>

Co-Authored-By: <your model name> <noreply@anthropic.com>
Agent: [n]"
```

- Use your own model name in the trailer. If the project already uses a trailer, use
  that one.
- Read the current text first with
  `jj log -r <change-id> --no-graph -T description` before you rewrite it.
- Only describe your own change id.

## Agent: work loop

1. Edit files in `@`, the shared working copy. Only touch your own paths.
2. Run `jj st` to see what changed. Other agents' edits show up too. Leave them alone.
3. Move only your files into your change:
   ```nu
   jj squash --into <change-id> -u path/one path/two
   ```
   `-u` keeps your change's description, so no editor opens. Use paths or filesets
   such as `crates/core/src/enemy`. Do not use `-i`, because it is interactive.
4. Check with `jj diff -r <change-id> --stat` that the change holds only your files.
5. Update the description if the plan shifted. Keep the trailer.
6. Squash early and often. Work that sits only in `@` can be swept by a mistake.

If tests or builds need the combined tree, run them in `@`. It contains all the changes.

## Failure handling

- **Squashed too much:** `jj undo` (coordinator only if others have run commands since),
  or move the files back with
  `jj squash --from <change-id> --into @ -u path/...`.
- **Conflict after a squash:** the change shows `(conflict)` in `jj log`. Fix it by
  squashing the resolution into that change. Do not edit another agent's change.
- **Unsure what happened:** `jj op log`. Do not restore an operation while other
  agents are running.
- **Stale or empty change:** the coordinator abandons it at the end.

## Coordinator: finish

1. `jj log -r 'ancestors(@, N + 2)'`. Every agent's change should have its work and its
   trailer.
2. Check that `@` is empty (`jj st`). If it still holds files, ask who owns them and
   have that agent squash them.
3. Run the project checks on the combined tree.
4. Abandon unused empty changes: `jj abandon <change-id>`.
5. The stack is linear, so no merge step is needed. Move a bookmark to the top change
   if the user wants one, and push only when the user says so.
