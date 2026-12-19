// Request signing (ADR-004 #2). WHY: this Worker exposes member and user rows, so only the
// copier may call it. The copier signs `${ts}\n${method}\n${pathAndQuery}` with HMAC-SHA256;
// a request older or newer than 5 minutes is refused. crypto.subtle.verify compares in
// constant time.

const WINDOW_MS = 5 * 60 * 1000;

function hexToBytes(hex: string): Uint8Array | null {
  if (!/^[0-9a-f]{64}$/.test(hex)) return null;
  const out = new Uint8Array(32);
  for (let i = 0; i < 32; i += 1) out[i] = parseInt(hex.slice(i * 2, i * 2 + 2), 16);
  return out;
}

export async function verifySignature(request: Request, secret: string | undefined, now = Date.now()): Promise<boolean> {
  if (!secret) return false; // fail closed when the secret is missing
  const ts = request.headers.get("x-sync-time") ?? "";
  const sig = hexToBytes(request.headers.get("x-sync-signature") ?? "");
  const tsMs = Number(ts);
  if (!sig || !/^\d{13}$/.test(ts) || Math.abs(now - tsMs) > WINDOW_MS) return false;
  const url = new URL(request.url);
  const message = `${ts}\n${request.method}\n${url.pathname}${url.search}`;
  const key = await crypto.subtle.importKey("raw", new TextEncoder().encode(secret), { name: "HMAC", hash: "SHA-256" }, false, [
    "verify",
  ]);
  return crypto.subtle.verify("HMAC", key, sig, new TextEncoder().encode(message));
}
