# How `adoq` compares with wshm and Pro-Sharp, from their code

Read on 2026-12-02. Each repository was cloned shallow (read-only, nothing installed or run) and searched for retarget, rebase, queue and batching code. Paths below are relative to that tool's repository root.

**Decision: build.** The rule was to contribute only if wshm's Azure DevOps queue already runs batched builds, or Pro-Sharp already rebases without a click. Neither does, so `adoq` stays a separate tool.

## wshm

- Repository: https://github.com/wshm-dev/wshm
- Commit read: `3c8a7ad36473b3ec9ef98d21567cefd122b73327`
- Licence: Apache-2.0 (`LICENSE`)

| Topic | What the code does |
|---|---|
| Retarget | No code found that changes a PR's target branch. The Azure DevOps client reads `targetRefName` into a `base_ref` field and never writes it back (`src/git_provider/azure_devops.rs`). |
| Rebase | None. `src/pipelines/conflict_resolution.rs` only lists PRs with conflicts and says "wshm does not rebase or resolve conflicts". `strategy = "rebase"` in `src/config.rs` is a default merge-strategy name, used by no code that merges. |
| Queue | `src/pipelines/merge_queue.rs` scores open PRs (`score_pr`, weights in `src/config.rs`), sorts them, and prints the ranking. It makes no build and no ordering guarantee. Azure DevOps is one of several forges in `src/git_provider/`. |
| Batching | No code found. No temporary branch, no grouped build, no bisection. The only "batch" hits are database and AI-request batching. |

On `--apply`, the queue picks the top-scored PR above a threshold of 15 and then prints "Merge not yet implemented" (`src/pipelines/merge_queue.rs`, a `TODO` in the apply branch). It does not complete a PR on any forge at that commit.

**Gap vs `adoq`:** wshm ranks PRs but does not merge, retarget, rebase or build. `adoq` does all four against Azure DevOps. The assumption "wshm's queue does not already do batched ADO builds" holds.

## Pro-Sharp Azure DevOps Stacked Pull Requests

- Repository: https://github.com/Pro-Sharp/ado-stacked-pull-requests-extension
- Commit read: `74a8d61ffc306c83aa72586fb8b9e54e76240174`
- Licence: MIT (`LICENSE`)

| Topic | What the code does |
|---|---|
| Retarget | `retarget()` in `src/core/api/services.ts` sends one pull request update with a new `targetRefName`. It runs from a button in the PR page UI (`src/ui/pr/StackMap.tsx`), not on a schedule. |
| Rebase | No code found that rebases or pushes. `src/core/stack/detect.ts` marks a child `parent-ahead` or `parent-merged` (health values in `src/core/stack/types.ts`) so a person can act. The only rebase hits are the merge-strategy choices offered on completion (`src/ui/pr/Actions.tsx`). |
| Queue | No merge queue. `postGateStatus()` in `src/core/api/services.ts` posts a "parent merged" PR status that a branch policy can require, which blocks a child until its parent completes. It does not order or build anything. |
| Batching | No code found. |

It is a browser extension: its entry points are under `src/entries/`, and it runs only while someone has a PR page open. It has no background process.

**Gap vs `adoq`:** Pro-Sharp shows the stack and does the retarget on a click. It never rebases, never runs without a person, and has no queue or batching. `adoq` does the retarget and rebase headless and adds the queue.

## What this settles, and what it does not

- Settled: neither tool covers the queue or the unattended rebase, so there is no code to contribute to for those parts.
- Reusable idea: the status gate in Pro-Sharp (`postGateStatus`) shows a branch policy can hold a child until its parent completes. `adoq` already posts an `adoq/stack` status.
- Not settled: this reads one commit of each repository. A branch or fork not read may differ. Neither tool was run against a real organization.
