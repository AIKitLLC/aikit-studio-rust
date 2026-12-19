// organization-read-sync: three read endpoints for the copier (ADR-001 M1, ADR-004).
//   GET /v1/changes?table=organization|member&after_ms=&after_id=&limit=   rows past a watermark
//   GET /v1/rows?table=organization|member|user&ids=1,2,3                    rows by id (<= 500)
//   GET /v1/ids?table=organization|member|user&after_id=&limit=              ids, for reconcile
// Every request must be signed (auth.ts). Anything else is a 404.

import { verifySignature } from "./auth";
import { BY_IDS, CHANGES, IDS, type Table } from "./queries";

interface Env {
  DB: D1Database;
  SYNC_HMAC_KEY?: string;
}

const MAX_LIMIT = 500;

function json(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}

function int(value: string | null, fallback: number): number | null {
  if (value === null) return fallback;
  return /^\d{1,16}$/.test(value) ? Number(value) : null;
}

function table(value: string | null, allowed: readonly string[]): Table | null {
  return value !== null && allowed.includes(value) ? (value as Table) : null;
}

async function handle(url: URL, env: Env): Promise<Response> {
  const q = url.searchParams;
  if (url.pathname === "/v1/changes") {
    const t = table(q.get("table"), ["organization", "member"]);
    const afterMs = int(q.get("after_ms"), 0);
    const afterId = int(q.get("after_id"), 0);
    const limit = int(q.get("limit"), 200);
    if (!t || afterMs === null || afterId === null || limit === null || limit < 1 || limit > MAX_LIMIT) {
      return json({ error: "bad request" }, 400);
    }
    const sql = CHANGES[t as "organization" | "member"];
    const { results } = await env.DB.prepare(sql).bind(afterMs, afterId, limit).all();
    return json({ rows: results });
  }
  if (url.pathname === "/v1/rows") {
    const t = table(q.get("table"), ["organization", "member", "user"]);
    const ids = (q.get("ids") ?? "").split(",").filter(Boolean);
    if (!t || ids.length === 0 || ids.length > MAX_LIMIT || !ids.every(id => /^\d{1,16}$/.test(id))) {
      return json({ error: "bad request" }, 400);
    }
    const { results } = await env.DB.prepare(BY_IDS[t]).bind(JSON.stringify(ids.map(Number))).all();
    return json({ rows: results });
  }
  if (url.pathname === "/v1/ids") {
    const t = table(q.get("table"), ["organization", "member", "user"]);
    const afterId = int(q.get("after_id"), 0);
    const limit = int(q.get("limit"), MAX_LIMIT);
    if (!t || afterId === null || limit === null || limit < 1 || limit > MAX_LIMIT) {
      return json({ error: "bad request" }, 400);
    }
    const { results } = await env.DB.prepare(IDS[t]).bind(afterId, limit).all<{ id: number }>();
    return json({ ids: results.map(r => r.id) });
  }
  return json({ error: "not found" }, 404);
}

export default {
  async fetch(request: Request, env: Env): Promise<Response> {
    if (request.method !== "GET") return json({ error: "not found" }, 404);
    if (!(await verifySignature(request, env.SYNC_HMAC_KEY))) return json({ error: "unauthorized" }, 401);
    try {
      return await handle(new URL(request.url), env);
    } catch (error) {
      console.error("organization-read-sync failed", error);
      return json({ error: "internal" }, 500);
    }
  },
};
