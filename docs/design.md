# Design — C0008 r2: `adoq`, an open-source merge queue + stack keeper for Azure DevOps

## Summary
`adoq` is a headless, always-on service and CLI that watches an Azure DevOps (ADO) repo. It (1) retargets and rebases child PRs when their parent PR merges and (2) runs a merge queue that tests PRs on a synthetic `queue/<n>` branch and completes them in order, batching builds when nothing goes wrong. ADO has no queue or retarget call [M-005]; Pro-Sharp's extension needs a click and "nothing runs in the background" [M-001][C-001]; wshm's queue scores and ranks PRs and its merge step is not implemented (code read in F1, docs/compare.md) [M-003][C-002].

Migration state: the POC already exists at `projects/ado-stack-queue` (about 2,400 lines of Rust, all tests green [A-007]). The MVP is that core plus what is missing to run it on a real org: git over HTTPS with the PAT, a configurable build definition, retrying failed rebases, and polling only active PRs [A-008]. No new stack.

## Users & core loop
Users: ADO developers who stack PRs, and the maintainer who wants a queue. Per tick: `poll PRs → reconcile stacks → advance queue → post status`.
- Stack: child PR targets parent's source branch. Parent completes → PATCH child `targetRefName` to the parent's target, `git rebase --onto`, force-push-with-lease, status `adoq/stack`.
- Queue: PR labelled `queue` enters FIFO. Bot builds `queue/<n>` (target tip plus a batch of PRs), runs the configured pipeline; green completes each PR; red bisects, evicts the culprit with a failed status, rebuilds the rest.

## MVP scope
P1 = what exists plus F1, F2, F13-F16 (see roadmap). Built: stack keeper (F8), queue with batching and bisection (F9), restart-safe state (F10), CLI/telemetry/bench (F11), ADO twin (F12), README/MIT (F5). F1 done: code read, decision is build (docs/compare.md). To build: smoke script usable on a real org (F2), PAT git auth (F13), build definition config (F14), rebase retry (F15), active-PR polling (F16). Not built because it exists only against the twin: any behaviour of real ADO.

## Phases
- **P1 MVP**: the above. Done when the smoke script passes on the twin through the real-org code path and runs unchanged on a real org once env vars exist.
- **P2 Real-org hardening**: speculative builds with serial fallback (F3), service hooks (F4), policy-aware `doctor` (F6), release tarball (F17), TOML config (F18).
- **P3 Scale and control**: priority and solo labels (F7), several repos per process (F19), eviction comment (F20).
Manu never has to act for P1 to be built; the real-org run waits on `needs_from_manu` and does not block anything.

## Architecture
```
 adoq CLI ──► core::Engine ◄── Clock port
              │  (sync state machine: Action -> State, plans effects)
   ┌──────────┼───────────┬──────────────┐
   ▼          ▼           ▼              ▼
 AdoApi     Git port    Builds port    Store port
 (ureq)    (system git) (ADO builds)   (SQLite)
   │          │ (HTTPS + PAT header)
   └──► twin-ado (axum, 127.0.0.1): REST 7.1 subset + smart-HTTP git over bare repos  [tests, smoke]
```
Crates: `core` (engine, queue, stack, ports; no HTTP imports), `adoq` (CLI, ureq client, git CLI, SQLite, bench), `twin-ado`.

## Stack
Unchanged from the build: Rust workspace; ureq 3.5.2 blocking client [A-003]; rusqlite 0.43.0 bundled [A-002]; axum 0.8.9 for the twin only [A-001]; system git 2.43 including `merge-tree --write-tree` [A-004]. Why it stays: fast single binary, tests are green, and no MVP gap needs a different stack (AD8). Git auth uses `http.extraHeader` set through `GIT_CONFIG_COUNT/KEY/VALUE` env vars on each child process, so the PAT is not in argv, the URL or `.git/config` [A-009].

## Data model
SQLite `$DATA_DIR/adoq.db` (as built): queue entries, one active batch, posted statuses, stack failures keyed to the child's tip sha, a sequence table for `queue/<n>`, a paused flag, and an `event` audit table. A PR is in at most one batch; cached parent ids are never trusted: the stack graph is derived each tick. F15 adds a failure kind (conflict vs transient) so only transient failures retry.

## Interfaces
CLI: `adoq run [--once] [--interval-secs]`, `adoq ls` (JSON stacks/queue/batches), `adoq do <Action> [json]` (Tick, Enqueue, Dequeue, Pause, Resume; unknown action exits non-zero listing valid ones), `adoq bench`. Config by flag or env; token only from `ADOQ_PAT`. New: `ADOQ_BUILD_DEFINITION`. ADO REST 7.1 calls: list/get/update PR, PR labels, PR statuses, create/get build. Twin control endpoints under `/_twin/*` (create PR, complete as human, set build outcome, flags `retargeting`, `rate_limit`, new `drop_next_push`).

## External services
- Azure DevOps REST + git over HTTPS: real client behind `AdoApi`/`Git`/`Builds`, credential from `ADOQ_PAT`. Twin: `twins/ado/` follows Microsoft Learn Update-a-pull-request and PR-Statuses pages [A-005][X-001][X-002]: Basic PAT (401), `api-version` required (400), 404, `$top/$skip`, `targetRefName` ignored when retargeting is off, 409 on stale source commit, 429 with `Retry-After`, scripted build outcomes, real bare repos. P1 adds smart-HTTP git with Basic auth to the twin. Not faithful: policies, permissions, vote reset, builds on non-PR refs [A-006]; these are recorded under 'Known fidelity gaps' by F2.
- Needs from Manu (non-blocking): personal ADO org, test repo, pipeline id, PAT in `ADOQ_PAT`.

## Performance targets
Idle tick on 3 active PRs in a repo of 500 completed: at most 10 read requests (F16). Tick p50 on 50 PRs under 50 ms excluding git and twin cost (built bench shows about 70-145 ms with the twin spawning git per PR, so this target is measured on adoq's side only; unknown until separated). Idle RSS under 30 MB (built: 8.7 MB in bench). Builds per merged PR on 4 green PRs at most 0.3 (built: 0.25).

## Security & data
PAT from env only; never in argv, URLs, `.git/config`, logs, telemetry or db (AC14 greps all of them). `ADOQ_LOOPBACK_ONLY=1` refuses non-loopback ADO addresses; tests set it. Bot pushes only `queue/*` and branches of PRs it is stacking, force-push with lease only. This box holds no work repos or corporate credentials: fixture repos only. The real-org smoke uses a personal org and branches prefixed `adoq-smoke/`.

## Risks
Retargeting disabled in an org → stacking infeasible [X-001][A-006]. Bypass-policies permission leaks the queue gate [X-004]. Force-push may reset votes [X-003]. Builds on a `queue/<n>` branch may not trigger the pipeline (F3 falls back to serial). Twin-vs-ADO drift: the green suite shows internal consistency only [X-001][X-004]. wshm does not cover the queue: F1 read its code and its merge step is not implemented (docs/compare.md). Demand is unmeasured. Optimistic assumption: the PAT over `http.extraHeader` is accepted by ADO git; if wrong, F13's header changes to a credential helper and nothing else moves.

## Success metrics
1. Telemetry `$DATA_DIR/telemetry.jsonl` (as built, `docs/telemetry.md`): `tick{ms,prs}`, `retarget{pr,ok}`, `rebase{pr,conflict,ms}`, `batch{size,result,builds}`, `merge{pr,wait_s}`; no personal data. The one number: median seconds from parent merge to child retargeted and rebased (target under one tick interval).
2. Bench: deploy.json `bench` = `cargo run -q --release -p adoq -- bench`; last stdout line `{"builds_per_merged_pr":..,"rss_mb":..,"tick_p50_ms":..}` (AC12).
3. The factory's per-delivery ledger (PRs, LOC, comments, tests, review defects, tokens and $ per task) applies via `ilf metrics`.

## Patterns
- reflex: applied in part. No screens, but the engine is a UI-free Action/State core with ports for ADO, git, builds, store and time; `adoq ls` / `adoq do` drive it; behaviour tests go through the CLI with twin fixtures only (AC9). No ViewModel tree.
- bombadil: not applied: no browser UI, so spec.json has no UI invariants.
- ios-github-runners: not applied: no iOS or watchOS code; Rust service for Linux.
- codex-cross-review: rejected pattern, not applied.

## Changes in this revision
- Migrate mode: the POC repo is read as built; its 13 criteria pass (A-007). Features F5, F8-F12 are marked `built`; roadmap moves from v1 to the phased v2 schema with no POC phase.
- New P1 features F13-F16 come from real gaps in the code and progress log [A-008]: no git credential, hard-coded build definition, no rebase retry, full PR listing each tick.
- Old F1/F2 stay in P1 (decision and real-org smoke); F2 now has a twin-runnable smoke script so it never waits on Manu.
- Old F3, F4, F6 move to P2; F7 to P3; F5 split: README/MIT is built, the release tarball is F17.
- Spec adds AC14-AC20; holdout adds long-history, flaky-push and smoke journeys. No proposal notes file exists for this case.
