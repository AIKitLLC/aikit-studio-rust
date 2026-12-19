# Contract changelog: organization v1.0-p1

Each line: what changed, then why.

- 2026-12-19: Vendored the spec at lumilink-be 7732475. WHY: v1.1 was drafted on e66c926 (Dec 1);
  the member paths changed since (ORG-HR-04, ORG-HR-06).
- 2026-12-19: Member list envelope is `{data:{data,total,page,limit,totalPages}}`, not the flat page
  v1.1 wrote. WHY: the old handler returns `c.json({ data: result })` and the spec says the same.
- 2026-12-19: Caller with no role in the org gets 404 ORG_NOT_FOUND (was 403 in v1.1). WHY: ORG-HR-04
  (#7482, #8771) is now in ListOrganizationMembers and GetMemberById. v1.1's "target" CT-02 is parity now.
- 2026-12-19: Access is the effective role: direct role, or OWNER/ADMIN inherited from an Active,
  not deleted ancestor; inactive or SYSTEM orgs cut the chain. WHY: getEffectiveRoleInOrganization.
- 2026-12-19: Member body keeps isActive, deletedAt, createdAt, updatedAt. WHY: the old route sends
  them (no response stripping); a client may read them. v1.1 said to drop isActive.
- 2026-12-19: getOrganization stays `old`. WHY: its handler writes recent-org preferences (ADR-003 #3).
- 2026-12-19: Read model copies User(id, email, userName). WHY: the member list returns them
  (ADR-003 #4). Adds user email (PII) to the Postgres copy: security review before prod.
- 2026-12-19: `search` keeps `%` and `_` as wildcards. WHY: found by running ct_m14 on the old
  Worker: Prisma `contains` on D1 does not escape them. Matching is case-insensitive for ASCII on
  both (ct_m13). Not a leak: the caller may list every member anyway.
- 2026-12-19: Parity run: 14/14 cases green on the old Worker (lumilink-be 7732475, local D1) and
  on the new module, three runs each.
- 2026-12-19: Reads answer 503 `{success:false, message, code:"READ_MODEL_STALE"}` with Retry-After 15
  when the last pull is older than ORG_READ_MAX_LAG_SECONDS (60). WHY: ADR-001 lag rule; new
  behavior, the old backend reads D1 directly.
