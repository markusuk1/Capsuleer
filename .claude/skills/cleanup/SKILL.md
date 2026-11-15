---
name: cleanup
description: Use after merging a branch, when sub-agents, background tasks or loaded models finish, before handing work back, when you create scratch files, captures, builds, backups or test scenes, when a disk is filling up, and before deleting anything. Gives what to remove (merged branches and worktrees, finished agents and tasks, models you loaded, your own scratch, captures and builds, experiment leftovers), where files belong, and the limits (only what you started, nothing unasked, check the deletion is complete), with real incidents of each mistake. Not for servers and VMs, which fleet-server and fleet-vm stop and remove.
---

# Cleanup

Clean up what you start, when you finish with it. The owner's corrections here were nearly all one thing: the
agent's own leftovers (worktrees, captures, builds, running tasks) piling up until a disk filled or a list showed
dozens of them.

## After each merge

Remove the merged branch and its worktree. Remove only your own: check the branch is fully merged and the worktree
has no uncommitted changes first. `python scripts/housekeeping.py` reports what is left, and `--apply git` removes
clean merged worktrees and merged branches.

## When something finishes

- Close finished sub-agents and background tasks as soon as they are done.
- Unload models you loaded on a GPU once nothing is using them.

## Your own files

- Delete scratch, captures, builds, old backups and debug recordings once the work no longer needs them, on every
  machine you used, not only this one.
- Keep a short report as evidence, not bulky artefacts. Keep the few files the result needs and say what you kept.
- Put project files, build output and caches in the folder the owner set up for them; never duplicate them across
  drives.
- Remove test scenes and objects from earlier experiments before you move on, so they don't stay in the product.

## Limits

- Delete nothing you did not create unless the owner asks, least of all history such as transcripts.
- Before a deletion the owner asked for, say what will go; afterwards, list the folder again and confirm what
  remains.

## Correct and incorrect

Counts are incidents mined from agent session history; the ids name them in that record. All of them hold whenever you remove worktrees, branches or files, and the commands for that (git worktree remove, git branch, rm, Remove-Item) name this skill directly.

**Left merged branches and worktrees** (4 bad, 2 good)
- Incorrect: "wait what 79 worktrees?" (t3gh-122); left worktrees all over D:\Projects and did not clean merged
  branches while merging (windows-290).
- Correct: checked each finished sub-agent worktree had no changes, removed them, then deleted a leftover reviewer
  branch (ubuntu-86); at hand-off removed only its own worktrees whose branches were fully merged and had no
  uncommitted work (t3gh-123).

**Left agents, tasks and models running** (3 bad)
- Incorrect: left about half of finished agents and background tasks running (windows-342); left 17 of its own
  background tasks showing as running (windows-280); left models loaded on GPUs with nothing using them (windows-58).
- Correct: close each one when it finishes.

**Left scratch, captures and builds** (5 bad, 2 good)
- Incorrect: filled drive D with its own captures (windows-322); left builds and backups until the disk filled again
  (windows-428); left files on the Ubuntu PC until 3 GB was free (windows-168); kept huge artefacts as evidence where
  a report would do (windows-435).
- Correct: deleted 32.3 GB of benchmark captures and kept 109 MB of evidence (ubuntu-31); deleted the debug voice
  recordings once hands-free worked, as promised (ubuntu-7).

**Spread files outside the agreed place** (2 bad)
- Incorrect: left Cargo target and home folders duplicated across drives, over 100 GB (windows-410); spread Fork
  folders across the drives instead of the folder the owner made (windows-423).
- Correct: one agreed place, no copies.

**Left experiment scaffolding in the product** (1 bad)
- Incorrect: left objects from an earlier comparison scene in the playable room (windows-4).
- Correct: remove them when the experiment ends.

**Cleaned up unasked, or without checking** (1 bad, 1 good)
- Incorrect: proposed an `rm -rf` loop over 116 transcript folders the owner had not asked to delete (ubuntu-85).
- Correct: asked first, removed only the dead project folders, then listed the folder again to show 13 remained
  (ubuntu-87). Always-on: check a deletion is complete before saying so.

## Children

None. The proposed child `cleanup-step` (removing worktrees, branches or files) held every cleanup lesson but one and
fired on the same commands as this skill, so it is merged into this skill rather than kept as a duplicate. Its
commands are this skill's triggers.
