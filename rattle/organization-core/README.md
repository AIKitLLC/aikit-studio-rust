# organization-core (Rattle experiment)

This is a research-only Rattle port of the P1 organization domain rules,
application use cases, sync helpers and pull/reconcile algorithms (from `modules/organization/src`). It exists to test
Rattle against real AI Kit Studio logic; it is **not** the production API and
does not replace the Rust P1 service. See `docs/adr/ADR-005-rattle.md` for the
assessment and the reason the production stack stays on Laravel for Rust.

- Upstream Rattle: <https://github.com/anthropics/rattle> (research preview, commit `3237c1496`).
- Target: x86-64 Linux with AVX2 only. `rattle` has no macOS target.
- Builds are checked with the community prebuilt toolchain `mikamika06/rattleup`
  release `rattle-3237c1496` (not an official Anthropic artifact; archive SHA-256
  `71fce15c5c67b74e81a5236d9e5d1a3018adb6ad7244cd82bafa6cd810b3d78f` for the `.tar.zst`).
Coverage: `MemberRole`, org lineage and effective role, path ids, watermark/lag,
wire errors, pagination, the access/list/get use cases against an in-memory
`OrgReadStore` (`tests/use_cases.rs`), pull/reconcile with in-memory
`SyncSource`/`SyncSink` doubles (`tests/sync.rs`: paging, lookback, soft/hard delete,
user refresh, safety stop), and HTTP input coercion (`js_number`, `positive_int`,
`path_id`) and list-query parsing (`list_query`, form-urlencoded decoder) from the Rust route code.
- The crate uses Rattle's Rust dialect (`#![dialect(Rust)]`): Rattle lowers it
  and checks memory safety, but integer overflow, indexing and casts are checked
  at run time. A verdict here is not a functional-correctness proof.

Run from the upstream Rattle checkout with a prebuilt `rattle` on `PATH`:

```sh
rattle-run --unproved path/to/rattle/organization-core
rattle-run --proved path/to/rattle/organization-core
```

The executable runs the Rust domain unit-test cases, use-case cases, sync-flow cases,
HTTP-input/query cases and a few additional edge cases (float path segments, role ties,
page edges, watermark clamp). Exit status 0 means every assertion passed.
