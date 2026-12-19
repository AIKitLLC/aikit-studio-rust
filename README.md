# aikit-studio-rust

> **Public research snapshot, 2026-12-19.** The repo is public as requested. The production P1 service is
> still the Rust-on-Laravel implementation described below; it has not been deployed. A small, separately
> built Rattle experiment lives in [`rattle/organization-core`](rattle/organization-core/README.md).
> Upstream Rattle is a research preview and is not a production replacement: read
> [`docs/adr/ADR-005-rattle.md`](docs/adr/ADR-005-rattle.md) before using it. Code is `UNLICENSED`
> (all rights reserved); being publicly readable is not an open-source licence.

## WHY
AI Kit Studio is being rewritten on Laravel for Rust, one module at a time (strangler pattern):
the old Hono Worker keeps serving everything until a module here proves, with black-box contract
tests, that it answers the same. Organization goes first because every other module keys on orgId.

## What is here (P1, organization member reads)
- `modules/organization`: the rules, no web framework (roles, org lineage, ORG-HR-04 404s).
- `apps/studio-api`: Laravel for Rust 0.4.0 app: `GET /api/v1/organizations/{orgId}/members` and
  `.../members/{memberId}` on a Postgres read model.
- `contract-tests`: the same cases for the old Worker (`BACKEND=old`) and this app (`BACKEND=new`),
  plus `load`, a fixed-rate load tool.
- `rattle/organization-core`: research-only Rattle port of the pure role, lineage, error, page and
  sync-helper rules. It does not replace the app and is not wired to HTTP, Postgres or D1.
- `docs/`: ADR-001 (data in P1), ADR-003 (build choices), the vendored old spec, operations.json,
  measurements.

## Run locally (no CI, by rule for AI Kit LLC repos)
```bash
cp apps/studio-api/.env.example apps/studio-api/.env   # fill APP_KEY and a local JWT_SECRET
createdb -h 127.0.0.1 -U postgres studio_api
cargo run -p studio-api -- migrate
cargo run -p studio-api                                 # serves http://127.0.0.1:8000
cargo test -p organization -p studio-api                # rules and parsing
BACKEND=new BASE_URL=http://127.0.0.1:8000 DATABASE_URL=postgres://postgres@127.0.0.1/studio_api \
  JWT_SECRET=<same as .env> cargo test -p contract-tests --test ct_members
```
Old Worker (parity): in a lumilink-be checkout run `pnpm install`, `pnpm exec prisma generate`, then
`LUMILINK_BE=$PWD pnpm exec tsx <this repo>/contract-tests/tools/boot-old-worker.ts`, and run the suite
with `BACKEND=old BASE_URL=http://127.0.0.1:8787 JWT_SECRET=contract-test-secret
WORKER_SERVICE_TOKEN=contract-test-worker-service-token`.

Build `contract-tests` in its own cargo command (`cargo build -p contract-tests`), not together
with the app: in one command, cargo unifies features, laravel-rust-client turns on reqwest's
`rustls-no-provider`, and the load tool panics at start with "No rustls crypto provider". A shared
target dir is fine. Upstream draft: docs/roadmap/L1-huong/oss-drafts.md.

## Copier (ADR-001, ADR-004)
`workers/organization-read-sync` is a read-only Worker on the old D1 (signed requests).
`studio-api org-sync:watch` pulls every 15 s, `org-sync:reconcile` runs nightly, both from
`apps/studio-api` (they read its `.env`: ORG_SYNC_URL, ORG_SYNC_HMAC_KEY).
`contract-tests/tools/diff_old_new.py` compares old and new answers on the same rows.

## Status vs target
See docs/STATUS.md (Vietnamese) for where each part stands, and docs/roadmap/ for the checklist and
timeline by level: L0 overview, L1 tracks, L2 modules, L3 operations.

## Not done yet
Nothing runs outside a dev machine. On Dec 19 Tony asked to make the repo public and to try Rattle
instead of Rust; ADR-005 records what was feasible on that date. The sync Worker and the app are not
deployed. Prod D1 row counts and the copier cost are in ADR-004 (+$0). Measurements:
docs/p1-measurements.md.
