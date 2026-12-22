# P1 measurements

WHY this file: the P1 targets were set before any code; each line here says what was measured,
where, and how, so a later run can repeat it and compare.

Measured 2026-12-19 on the work machine (4 cores, 15 GB RAM, Postgres 16.15 on the same host).
NOT Laravel Cloud: network to Postgres is local, so latency here is a floor, not the real number.

| Target (v1.1) | Result | How |
|---|---|---|
| Cold build <= 6 min | 141 s, release, empty target dir | `cargo build --release -p studio-api` |
| RSS <= 32 MB idle | 22.6 MB | /proc/<pid>/status VmRSS after start + 5 requests |
| RSS <= 64 MB at 50 RPS | 24.7 MB (VmHWM) | same, after the 50 RPS run |
| p95 <= 80 ms (reads) | 1.73 ms at 50 RPS, 1.10 ms at 200 RPS, 0 errors | `contract-tests/src/bin/load.rs`, list of 20 members, 30 s / 15 s |
| <= 5 compile-fix loops | 4 (2 in the app, 2 in test tools) | counted by hand |
| Contract tests 100% parity on both backends | 14/14 on both, three runs each (2026-12-19 ~13:10 UTC) | `cargo test -p contract-tests --test ct_members`, old = lumilink-be 7732475 on `wrangler dev --local` |
| App cache hit >= 70% | not built (ADR-003 #5) | - |
| Copy lag p99 < 60 s | one removal seen by the new module 4.1 s after the old API deleted it (pull every 5 s in this run; 15 s planned) | contract-tests/tools/st_copy.py |
| Reconcile diff = 0 | after a hard delete and a rename, old and new answered the same (ADR-004) | same |
| Old vs new on real D1 rows | 372/372 identical bodies (62 orgs; list, get, role filter, outsider) | contract-tests/tools/diff_old_new.py |
| First pull | 62 orgs, 113 members, 113 users in 113 ms | `studio-api org-sync:pull` |

Binary: 39 MB release, not stripped.

Old Worker under the load tool (50 RPS, `wrangler dev --local`): 1,457 of 1,500 requests failed,
workerd RSS 384 MB. Not comparable: wrangler's local dev server is not a performance runtime
(lumilink-be tests/contract/README.md says one local worker degrades under a long run). Do not
quote it as old-vs-new; compare on real Cloudflare vs real Laravel Cloud instead.

## W1-a: org hierarchy reads (2026-12-22, same machine)

WHY measured again: the four reads return whole org rows and build a tree, so they cost more
than the member list. Same caveat: local Postgres, so latency is a floor.

| What | Result | How |
|---|---|---|
| Contract tests, both backends | 24/24 (14 member + 10 hierarchy), three runs each, ~12:00 UTC | `cargo test -p contract-tests --test ct_hierarchy --test ct_members` |
| Old vs new on every D1 org | 1992/2072 identical bytes (key order kept); 80 same status and code, message differs only in V8's JSON.parse text; 0 other diffs; 235 orgs x 4 reads x owner, first member, outsider | contract-tests/tools/diff_hierarchy.py, copier on `org-sync:watch` |
| Copier after migration 3 | watermark reset, 235 orgs with every new column in 299 ms | `studio-api org-sync:pull` |
| p95, GET tree of 21 orgs | 3.17 ms at 50 RPS (750 req), 1.95 ms at 200 RPS (3000 req), 0 errors | `READ=tree` load tool, release build |
| RSS | 22.9 MB at start, 25.3 MB peak (VmHWM) after both runs | /proc/<pid>/status |

Old-Worker behavior measured the same day (it decides the new code, not a guess): ids pass
`z.coerce.number()` in zod v4, so NaN and both infinities are 400 with the issues as JSON
text in `error.message`; a fraction is cut toward zero ("1.9" reads org 1); ids up to
9007199254740991 read normally, larger ones answer 500.

## W1-b: member 400 bodies (2026-12-22, same machine)

WHY: the measuring for W1-a showed the old Worker now answers zod v4's body, and the member
slice still sent the older shape. Fixed and pinned word for word.

| What | Result | How |
|---|---|---|
| Contract tests, both backends | 28/28 (14 member, 4 member-validation, 10 hierarchy), three runs each | `--test ct_members --test ct_member_validation --test ct_hierarchy` |
| Member answers on every D1 org | 1404/1404 identical on 234 orgs | contract-tests/tools/diff_old_new.py |

Old-Worker rules copied (measured): the query is checked before the path; every failing field
is reported in schema order; a fraction stops that field's checks, while the safe-integer,
positive and max checks all report; a repeated query key reaches zod as an array.

## W1-c: slug and locale reads (2026-12-22, same machine)

| What | Result | How |
|---|---|---|
| Contract tests, both backends | 35/35 (adds 4 slug, 3 locale), three runs each | five suites: ct_members, ct_member_validation, ct_hierarchy, ct_slug, ct_locale |
| Time zone check vs Intl | 1813/1813 names answered the same (599 host tzdata zones in three casings, plus 16 odd shapes) | contract-tests/tools/diff_time_zones.py |

The first sweep found one difference: ICU still accepts the 13 old SystemV names, which the
tz database dropped. Probed all 13 on the old Worker, added them, swept again.

## W1-c3 and W1-c4: management-permissions and the org list (2026-12-22, same machine)

WHY measured on every row: the list decides which orgs a user sees, and D1 holds many orgs
created in the same second, so the tie order is checked on real rows, not only in a test.

| What | Result | How |
|---|---|---|
| Contract tests, both backends | 42/42 (adds 2 management-permissions, 5 org list), three runs each | seven suites, ct_members to ct_org_list |
| management-permissions and locale-defaults on every D1 org | 5734/5892 identical; 158 same status and code, message differs only in V8's JSON.parse text; 0 other diffs; 1318 orgs x owner, first member, outsider | diff_hierarchy.py in slices of 100 ids |
| Org list for every D1 user | 5894/6078 identical; 184 V8 text only; 0 other diffs; 1013 users x 6 queries (default, limit 3, page 2, includeDeleted, rootOnly, search with limit -1) | diff_org_list.py in slices of 80 users |
| p95, GET /organizations?limit=20, owner of 21 reachable orgs | 8.30 ms at 50 RPS (750 req), 5.89 ms at 200 RPS (3000 req), 0 errors | `READ=list` load tool, release build |
| RSS | 25.9 MB peak (VmHWM) after both runs | /proc/<pid>/status |

Old-Worker behavior measured the same day: page and limit are JS doubles with no range check;
a LIMIT or OFFSET that is not a whole i64 answers 500 (limit 2.5, 9.3e18, page 1.5 with limit
3), a negative LIMIT returns every row and totalPages turns negative, a negative OFFSET reads
from the start. rootOnly "false" and includeDeleted "0" are true (`Boolean("false")`). Ties in
`createdAt` come back in id order. Prod D1 (read-only query, 7:14 am CST) keeps org createdAt
in two text forms, 53 "YYYY-MM-DD HH:MM:SS" and 59 ISO with T, so the copy keeps the raw text
(migration 5) and sorts it byte by byte.

Known gap, not fixed (scored): a userId claim that is not a whole number. The old Worker reads
"1.5" as user 1 and answers 500 from 2^53 up; the new side reads no user (404, empty list).
Impact 1 (only the old backend's own signer mints session tokens, and it writes integer ids),
so an exact port (score 0.8) and a truncation-only port (3) lost to documenting it (5).

Local tooling note: the old Worker under `wrangler dev` stalls after about 1000 error
responses. Each 404 is logged with a stack that wrangler source-maps, and workerd's outbound
calls time out behind the proxy; its node process grew to about 3 GB. The diff tools therefore
take a slice (ID_FROM/ID_TO, FROM/TO) and the Worker is restarted between slices.
