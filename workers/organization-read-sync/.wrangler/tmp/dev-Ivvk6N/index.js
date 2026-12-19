var __defProp = Object.defineProperty;
var __name = (target, value) => __defProp(target, "name", { value, configurable: true });

// src/auth.ts
var WINDOW_MS = 5 * 60 * 1e3;
function hexToBytes(hex) {
  if (!/^[0-9a-f]{64}$/.test(hex)) return null;
  const out = new Uint8Array(32);
  for (let i = 0; i < 32; i += 1) out[i] = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  return out;
}
__name(hexToBytes, "hexToBytes");
async function verifySignature(request, secret, now = Date.now()) {
  if (!secret) return false;
  const ts = request.headers.get("x-sync-time") ?? "";
  const sig = hexToBytes(request.headers.get("x-sync-signature") ?? "");
  const tsMs = Number(ts);
  if (!sig || !/^\d{13}$/.test(ts) || Math.abs(now - tsMs) > WINDOW_MS) return false;
  const url = new URL(request.url);
  const message = `${ts}
${request.method}
${url.pathname}${url.search}`;
  const key = await crypto.subtle.importKey("raw", new TextEncoder().encode(secret), { name: "HMAC", hash: "SHA-256" }, false, [
    "verify"
  ]);
  return crypto.subtle.verify("HMAC", key, sig, new TextEncoder().encode(message));
}
__name(verifySignature, "verifySignature");

// src/queries.ts
var MS = /* @__PURE__ */ __name((col) => `CAST(ROUND((julianday(${col}) - 2440587.5) * 86400000) AS INTEGER)`, "MS");
var ISO = /* @__PURE__ */ __name((col) => `strftime('%Y-%m-%dT%H:%M:%fZ', ${col})`, "ISO");
var ORG_COLS = `id, parentId, path, status, isDeleted, kind, ${MS("updatedAt")} AS updatedMs`;
var MEMBER_COLS = `id, organizationId, userId, role, isRootOwner, ${ISO("joinedAt")} AS joinedAt,
  ${ISO("deletedAt")} AS deletedAt, ${ISO("createdAt")} AS createdAt, ${ISO("updatedAt")} AS updatedAt,
  ${MS("updatedAt")} AS updatedMs`;
var CHANGES = {
  organization: `SELECT * FROM (SELECT ${ORG_COLS} FROM "Organization")
    WHERE updatedMs > ?1 OR (updatedMs = ?1 AND id > ?2) ORDER BY updatedMs, id LIMIT ?3`,
  member: `SELECT * FROM (SELECT ${MEMBER_COLS} FROM "OrganizationMember")
    WHERE updatedMs > ?1 OR (updatedMs = ?1 AND id > ?2) ORDER BY updatedMs, id LIMIT ?3`
};
var BY_IDS = {
  organization: `SELECT ${ORG_COLS} FROM "Organization" WHERE id IN (SELECT value FROM json_each(?1))`,
  member: `SELECT ${MEMBER_COLS} FROM "OrganizationMember" WHERE id IN (SELECT value FROM json_each(?1))`,
  user: `SELECT id, email, userName FROM "User" WHERE id IN (SELECT value FROM json_each(?1))`
};
var IDS = {
  organization: `SELECT id FROM "Organization" WHERE id > ?1 ORDER BY id LIMIT ?2`,
  member: `SELECT id FROM "OrganizationMember" WHERE id > ?1 ORDER BY id LIMIT ?2`,
  user: `SELECT id FROM "User" WHERE id > ?1 ORDER BY id LIMIT ?2`
};

// src/index.ts
var MAX_LIMIT = 500;
function json(body, status = 200) {
  return new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });
}
__name(json, "json");
function int(value, fallback) {
  if (value === null) return fallback;
  return /^\d{1,16}$/.test(value) ? Number(value) : null;
}
__name(int, "int");
function table(value, allowed) {
  return value !== null && allowed.includes(value) ? value : null;
}
__name(table, "table");
async function handle(url, env) {
  const q = url.searchParams;
  if (url.pathname === "/v1/changes") {
    const t = table(q.get("table"), ["organization", "member"]);
    const afterMs = int(q.get("after_ms"), 0);
    const afterId = int(q.get("after_id"), 0);
    const limit = int(q.get("limit"), 200);
    if (!t || afterMs === null || afterId === null || limit === null || limit < 1 || limit > MAX_LIMIT) {
      return json({ error: "bad request" }, 400);
    }
    const sql = CHANGES[t];
    const { results } = await env.DB.prepare(sql).bind(afterMs, afterId, limit).all();
    return json({ rows: results });
  }
  if (url.pathname === "/v1/rows") {
    const t = table(q.get("table"), ["organization", "member", "user"]);
    const ids = (q.get("ids") ?? "").split(",").filter(Boolean);
    if (!t || ids.length === 0 || ids.length > MAX_LIMIT || !ids.every((id) => /^\d{1,16}$/.test(id))) {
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
    const { results } = await env.DB.prepare(IDS[t]).bind(afterId, limit).all();
    return json({ ids: results.map((r) => r.id) });
  }
  return json({ error: "not found" }, 404);
}
__name(handle, "handle");
var src_default = {
  async fetch(request, env) {
    if (request.method !== "GET") return json({ error: "not found" }, 404);
    if (!await verifySignature(request, env.SYNC_HMAC_KEY)) return json({ error: "unauthorized" }, 401);
    try {
      return await handle(new URL(request.url), env);
    } catch (error) {
      console.error("organization-read-sync failed", error);
      return json({ error: "internal" }, 500);
    }
  }
};

// ../../../../../claude/lumilink-be/node_modules/.pnpm/wrangler@4.170.0_@cloudflare+workers-types@5.20261201.1_@types+node@26.6.6_bufferutil@4_6b9116289a39cfdd921cc0d458a46018/node_modules/wrangler/templates/middleware/middleware-ensure-req-body-drained.ts
var drainBody = /* @__PURE__ */ __name(async (request, env, _ctx, middlewareCtx) => {
  try {
    return await middlewareCtx.next(request, env);
  } finally {
    try {
      if (request.body !== null && !request.bodyUsed) {
        const reader = request.body.getReader();
        while (!(await reader.read()).done) {
        }
      }
    } catch (e) {
      console.error("Failed to drain the unused request body.", e);
    }
  }
}, "drainBody");
var middleware_ensure_req_body_drained_default = drainBody;

// ../../../../../claude/lumilink-be/node_modules/.pnpm/wrangler@4.170.0_@cloudflare+workers-types@5.20261201.1_@types+node@26.6.6_bufferutil@4_6b9116289a39cfdd921cc0d458a46018/node_modules/wrangler/templates/middleware/middleware-miniflare3-json-error.ts
function reduceError(e) {
  return {
    name: e?.name,
    message: e?.message ?? String(e),
    stack: e?.stack,
    cause: e?.cause === void 0 ? void 0 : reduceError(e.cause)
  };
}
__name(reduceError, "reduceError");
var jsonError = /* @__PURE__ */ __name(async (request, env, _ctx, middlewareCtx) => {
  try {
    return await middlewareCtx.next(request, env);
  } catch (e) {
    const error = reduceError(e);
    const body = JSON.stringify(error);
    const headers = {
      "Content-Type": "application/json",
      "MF-Experimental-Error-Stack": "true"
    };
    const encoded = encodeURIComponent(body);
    if (encoded.length <= 8192) {
      headers["MF-Experimental-Error-Stack-Payload"] = encoded;
    }
    return new Response(body, { status: 500, headers });
  }
}, "jsonError");
var middleware_miniflare3_json_error_default = jsonError;

// .wrangler/tmp/bundle-4jGTO0/middleware-insertion-facade.js
var __INTERNAL_WRANGLER_MIDDLEWARE__ = [
  middleware_ensure_req_body_drained_default,
  middleware_miniflare3_json_error_default
];
var middleware_insertion_facade_default = src_default;

// ../../../../../claude/lumilink-be/node_modules/.pnpm/wrangler@4.170.0_@cloudflare+workers-types@5.20261201.1_@types+node@26.6.6_bufferutil@4_6b9116289a39cfdd921cc0d458a46018/node_modules/wrangler/templates/middleware/common.ts
var __facade_middleware__ = [];
function __facade_register__(...args) {
  __facade_middleware__.push(...args.flat());
}
__name(__facade_register__, "__facade_register__");
function __facade_invokeChain__(request, env, ctx, dispatch, middlewareChain) {
  const [head, ...tail] = middlewareChain;
  const middlewareCtx = {
    dispatch,
    next(newRequest, newEnv) {
      return __facade_invokeChain__(newRequest, newEnv, ctx, dispatch, tail);
    }
  };
  return head(request, env, ctx, middlewareCtx);
}
__name(__facade_invokeChain__, "__facade_invokeChain__");
function __facade_invoke__(request, env, ctx, dispatch, finalMiddleware) {
  return __facade_invokeChain__(request, env, ctx, dispatch, [
    ...__facade_middleware__,
    finalMiddleware
  ]);
}
__name(__facade_invoke__, "__facade_invoke__");

// .wrangler/tmp/bundle-4jGTO0/middleware-loader.entry.ts
var __Facade_ScheduledController__ = class ___Facade_ScheduledController__ {
  constructor(scheduledTime, cron, noRetry) {
    this.scheduledTime = scheduledTime;
    this.cron = cron;
    this.#noRetry = noRetry;
  }
  scheduledTime;
  cron;
  static {
    __name(this, "__Facade_ScheduledController__");
  }
  #noRetry;
  noRetry() {
    if (!(this instanceof ___Facade_ScheduledController__)) {
      throw new TypeError("Illegal invocation");
    }
    this.#noRetry();
  }
};
function wrapExportedHandler(worker) {
  if (__INTERNAL_WRANGLER_MIDDLEWARE__ === void 0 || __INTERNAL_WRANGLER_MIDDLEWARE__.length === 0) {
    return worker;
  }
  for (const middleware of __INTERNAL_WRANGLER_MIDDLEWARE__) {
    __facade_register__(middleware);
  }
  const fetchDispatcher = /* @__PURE__ */ __name(function(request, env, ctx) {
    if (worker.fetch === void 0) {
      throw new Error("Handler does not export a fetch() function.");
    }
    return worker.fetch(request, env, ctx);
  }, "fetchDispatcher");
  return {
    ...worker,
    fetch(request, env, ctx) {
      const dispatcher = /* @__PURE__ */ __name(function(type, init) {
        if (type === "scheduled" && worker.scheduled !== void 0) {
          const controller = new __Facade_ScheduledController__(
            Date.now(),
            init.cron ?? "",
            () => {
            }
          );
          return worker.scheduled(controller, env, ctx);
        }
      }, "dispatcher");
      return __facade_invoke__(request, env, ctx, dispatcher, fetchDispatcher);
    }
  };
}
__name(wrapExportedHandler, "wrapExportedHandler");
function wrapWorkerEntrypoint(klass) {
  if (__INTERNAL_WRANGLER_MIDDLEWARE__ === void 0 || __INTERNAL_WRANGLER_MIDDLEWARE__.length === 0) {
    return klass;
  }
  for (const middleware of __INTERNAL_WRANGLER_MIDDLEWARE__) {
    __facade_register__(middleware);
  }
  return class extends klass {
    #fetchDispatcher = /* @__PURE__ */ __name((request, env, ctx) => {
      this.env = env;
      this.ctx = ctx;
      if (super.fetch === void 0) {
        throw new Error("Entrypoint class does not define a fetch() function.");
      }
      return super.fetch(request);
    }, "#fetchDispatcher");
    #dispatcher = /* @__PURE__ */ __name((type, init) => {
      if (type === "scheduled" && super.scheduled !== void 0) {
        const controller = new __Facade_ScheduledController__(
          Date.now(),
          init.cron ?? "",
          () => {
          }
        );
        return super.scheduled(controller);
      }
    }, "#dispatcher");
    fetch(request) {
      return __facade_invoke__(
        request,
        this.env,
        this.ctx,
        this.#dispatcher,
        this.#fetchDispatcher
      );
    }
  };
}
__name(wrapWorkerEntrypoint, "wrapWorkerEntrypoint");
var WRAPPED_ENTRY;
if (typeof middleware_insertion_facade_default === "object") {
  WRAPPED_ENTRY = wrapExportedHandler(middleware_insertion_facade_default);
} else if (typeof middleware_insertion_facade_default === "function") {
  WRAPPED_ENTRY = wrapWorkerEntrypoint(middleware_insertion_facade_default);
}
var middleware_loader_entry_default = WRAPPED_ENTRY;
export {
  __INTERNAL_WRANGLER_MIDDLEWARE__,
  middleware_loader_entry_default as default
};
//# sourceMappingURL=index.js.map
