# organization-core (Rattle P1 product slice)

This crate is the Rattle implementation of the P1 organization member-read slice: domain rules,
use cases, sync flow, HTTP input/query validation, JSON wire, JWT auth and an experimental
HTTP/1.1 server. ADR-006 records the product decision; upstream Rattle is still a research
preview without a security audit. The deployed-path implementation remains Rust/Laravel; this
crate is a product slice, not a proven production replacement.

- Upstream Rattle: <https://github.com/anthropics/rattle> (research preview, commit `3237c1496`).
- Target: x86-64 Linux with AVX2 only. `rattle` has no macOS target.
- Builds are checked with the community prebuilt toolchain `mikamika06/rattleup`
  release `rattle-3237c1496` (not an official Anthropic artifact; archive SHA-256
  `71fce15c5c67b74e81a5236d9e5d1a3018adb6ad7244cd82bafa6cd810b3d78f` for the `.tar.zst`).
- The crate uses Rattle's Rust dialect (`#![dialect(Rust)]`): Rattle lowers it
  and checks memory safety, but integer overflow, indexing and casts are checked
  at run time. A verdict here is not a functional-correctness proof.

## Coverage

- Domain: `MemberRole`, org lineage/effective role, path ids, watermark/lag, errors, pagination.
- Use cases: access/list/get with `OrgReadStore`; in-memory adapter.
- Sync: `pull_once` / `reconcile_once` with in-memory `SyncSource`/`SyncSink` doubles
  (`tests/use_cases.rs` and `tests/sync.rs` scenarios).
- HTTP input: `js_number`, `positive_int`, `path_id`, `list_query` with form-urlencoded decoder.
- Product: JSON wire serializers, SHA-256/HMAC-SHA256, base64url, HS256 JWT auth,
  HTTP request/route parsing, TSV snapshot loader, request handler and TCP server.

## Run the test harness

```sh
rattle-run --unproved path/to/rattle/organization-core
rattle-run --proved path/to/rattle/organization-core
```

Without `--serve`, the executable runs the Rattle unit/integration tests (3,002 `.rt` lines,
12 test groups, 167 assertion sites). Exit status 0 means all assertions passed.

## Run the product server (phase 1, experimental)

```sh
rattle-run --unproved path/to/rattle/organization-core -- --serve
```

Required environment: `JWT_SECRET` (non-empty session secret) and `RATTLE_SNAPSHOT` (path to a
TSV snapshot; see `snapshot.rt` and the synthetic `snapshot.example.tsv`). Optional:
`LISTEN_ADDR` (default `127.0.0.1:8000`) and `ORG_READ_MAX_LAG_SECONDS` (default 60).

Routes:

- `GET /up` -> `{"status":"ok"}`
- `GET /api/v1/organizations/{orgId}/members` (query `role`, `search`, `page`, `limit`)
- `GET /api/v1/organizations/{orgId}/members/{memberId}`

Auth accepts **HS256** JWTs only: `Authorization: Bearer <jwt>` first, then the `studio_session`
cookie (or `__Host-studio_session` when `X-Forwarded-Proto: https`). `exp`/`nbf` are checked and
`aud` is refused. HS384/HS512 are not ported yet.

## Phase 1 limits

- Data comes from a TSV snapshot loaded once at startup; there is no Postgres/D1 adapter and no
  snapshot reload. The freshness clock starts at server start, so the service gets 503 stale
  after `ORG_READ_MAX_LAG_SECONDS` unless restarted or used with a larger value.
- No TLS termination in the binary, no HS384/HS512, and no parity run against the Rust
  `contract-tests` yet.
- Upstream Rattle is unmaintained research software; do not deploy this as production without
  independent security review. No production deployment is configured.
