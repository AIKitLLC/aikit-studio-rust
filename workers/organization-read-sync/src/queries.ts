// The only SQL this Worker runs: fixed SELECTs with bound values, no SQL from the caller.
//
// Timestamps: Prisma writes "2026-12-19T13:04:56.843+00:00" on D1, raw SQL writes
// "2026-12-19 13:01:54" (both seen on local D1, lumilink-be 7732475). Text order between the two
// is wrong, so updatedAt is compared as epoch ms via julianday(), and every timestamp is sent as
// strftime ISO with a Z, which Postgres reads without a time zone guess.
//
// createdAtRaw: the org list sorts by createdAt DESC on the stored text (both forms side by
// side), so the copy keeps that text too (W1-c4). Prod holds only text there (read 2026-12-22).

const MS = (col: string) => `CAST(ROUND((julianday(${col}) - 2440587.5) * 86400000) AS INTEGER)`;
const ISO = (col: string) => `strftime('%Y-%m-%dT%H:%M:%fZ', ${col})`;

const ORG_COLS = `id, parentId, path, status, isDeleted, kind, ${MS("updatedAt")} AS updatedMs,
  publicId, name, slug, rootOwnerId, settings, ${ISO("deletedAt")} AS deletedAt,
  ${ISO("createdAt")} AS createdAt, ${ISO("updatedAt")} AS updatedAt, defaultLocale, defaultTimeZone,
  CAST(createdAt AS TEXT) AS createdAtRaw`;
const MEMBER_COLS = `id, organizationId, userId, role, isRootOwner, ${ISO("joinedAt")} AS joinedAt,
  ${ISO("deletedAt")} AS deletedAt, ${ISO("createdAt")} AS createdAt, ${ISO("updatedAt")} AS updatedAt,
  ${MS("updatedAt")} AS updatedMs`;

export const CHANGES = {
  organization: `SELECT * FROM (SELECT ${ORG_COLS} FROM "Organization")
    WHERE updatedMs > ?1 OR (updatedMs = ?1 AND id > ?2) ORDER BY updatedMs, id LIMIT ?3`,
  member: `SELECT * FROM (SELECT ${MEMBER_COLS} FROM "OrganizationMember")
    WHERE updatedMs > ?1 OR (updatedMs = ?1 AND id > ?2) ORDER BY updatedMs, id LIMIT ?3`,
} as const;

export const BY_IDS = {
  organization: `SELECT ${ORG_COLS} FROM "Organization" WHERE id IN (SELECT value FROM json_each(?1))`,
  member: `SELECT ${MEMBER_COLS} FROM "OrganizationMember" WHERE id IN (SELECT value FROM json_each(?1))`,
  user: `SELECT id, email, userName FROM "User" WHERE id IN (SELECT value FROM json_each(?1))`,
} as const;

export const IDS = {
  organization: `SELECT id FROM "Organization" WHERE id > ?1 ORDER BY id LIMIT ?2`,
  member: `SELECT id FROM "OrganizationMember" WHERE id > ?1 ORDER BY id LIMIT ?2`,
  user: `SELECT id FROM "User" WHERE id > ?1 ORDER BY id LIMIT ?2`,
} as const;

export type Table = keyof typeof IDS;
