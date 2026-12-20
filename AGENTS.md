# ado-stack-queue — agent notes

Merge queue and stacked PRs for Azure DevOps

Born from idea-lab-factory case C0008 r2 (verdict POC). The design in docs/design.md is the source of truth for architecture and stack; docs/roadmap.json lists the features after the POC; docs/spec.json is the POC's acceptance criteria.

## Working rules

- Start every session with `./init.sh` (builds and runs the tests). Fix red before new work.
- `features.json`: what exists. Work on one entry at a time; set `passes: true` only when a
  test proves it, never on a hunch.
- `progress.md`: append what you did, what is next and anything surprising. Newest last.
- Commit after each feature on a local branch, with its id in the message; no need to ask.
  Ask Manu before pushing or committing to `main`.
- `docs/design.md` is the architecture, `docs/spec.json` the POC acceptance criteria.
- Error messages from checks you add say how to fix the problem, not only what failed.
- Third-party APIs: tests and default config use a local fake in `twins/<service>/`, built
  from the provider's public docs. No real credentials, no paid calls.
- Web app or service: keep `deploy.json` (`build`, `start` serving on 127.0.0.1:$PORT with
  data under $DATA_DIR, `health`). Every integrated commit is deployed as the tailnet preview.
- Reflex: not used for this CLI; required if it gets a user interface. See "Architecture: Reflex" below. Playbook: `~/projects/infra/reflex/`.

## Build and test

```sh
cargo test --workspace --locked
```

Before publishing: `bash scripts/check-publishable.sh` and `python3 -I scripts/copy-lint.py README.md` (both also run by `crates/adoq/tests/publish.rs`). Release bench (last stdout line is JSON): `cargo run -q --release -p adoq -- bench`. The first release build compiles SQLite and takes several minutes.

## Layout

- `crates/core`: engine, ports, queue and stack logic. No HTTP or process imports.
- `crates/adoq`: CLI, ADO HTTP client, system git adapter, SQLite store, bench. Tests spawn the binary against the twin.
- `crates/twin-ado`: ADO REST twin (`twins/ado/README.md`). Tests start it in-process on 127.0.0.1:0.
- Settings: flags or env (`ADOQ_URL`, `ADOQ_REMOTE`, `DATA_DIR`, `ADOQ_PAT`, `ADOQ_BATCH_MAX`); tests set `ADOQ_LOOPBACK_ONLY=1`.

## Architecture: Reflex

A CLI with no screens, so Reflex ViewModels don't apply; its core already keeps HTTP and processes behind ports. If it gets a user interface, build that on Reflex (playbook: `~/projects/infra/reflex/`).

## Conventions

- Performance and fit over ease of coding; keep the stack in docs/design.md.
- Every behaviour change comes with an automated test; keep test commands green.
- No credentials in the repo. External services sit behind interfaces with local fakes.
- Factory deliveries land on `main` only after an independent review accepted the exact commit. Manual work: use a branch, keep main green.
