# WHY: the contract cases build small trees; this checks per-org reads on every org the old D1
# holds, after `org-sync:pull` copied it. Default: the four hierarchy reads; pass other read
# names to check those instead (for example: management-permissions locale-defaults). Same token, same path, old Worker (8787)
# vs new app (8000); bodies must match byte for byte, key order included.
# Run with both up, the copier just run, and the fixed test secret (see diff_old_new.py).
import base64, hashlib, hmac, json, os, signal, sys, time, urllib.request

SECRET = b"contract-test-secret"
OLD, NEW = "http://127.0.0.1:8787", os.environ.get("NEW_URL", "http://127.0.0.1:8000")

def b64(b): return base64.urlsafe_b64encode(b).rstrip(b"=").decode()

def token(uid):
    h = b64(json.dumps({"alg": "HS256"}).encode())
    p = b64(json.dumps({"userId": str(uid), "iat": int(time.time())}).encode())
    return f"{h}.{p}." + b64(hmac.new(SECRET, f"{h}.{p}".encode(), hashlib.sha256).digest())

def sql(q):
    req = urllib.request.Request(OLD + "/api/dev/test-sql", data=json.dumps({"sql": q, "mode": "query"}).encode(),
        headers={"Authorization": "Bearer contract-test-worker-service-token", "content-type": "application/json"})
    with urllib.request.urlopen(req) as r: return json.loads(r.read())["data"]["results"]

def raw(base, path, uid):
    req = urllib.request.Request(base + path, headers={"Authorization": "Bearer " + token(uid)})
    try:
        with urllib.request.urlopen(req) as r: return r.status, r.read().decode()
    except urllib.error.HTTPError as e: return e.code, e.read().decode()

def canon(text):
    try: return json.dumps(json.loads(text), separators=(",", ":"))
    except ValueError: return text

checked = same = settings_msg = 0; diffs = []; statuses = {}

def report(*_):
    # Also on SIGTERM (a timeout): a long run on a slow local Worker must not end silent.
    print(f"{same}/{checked} identical over {len(orgs)} orgs; {settings_msg} same but for V8's parse text; old statuses {statuses}", flush=True)
    for d in diffs[:5]: print("DIFF", d, flush=True)
    sys.exit(1 if diffs else 0)

signal.signal(signal.SIGTERM, report)
# ID_FROM/ID_TO: one slice of orgs per run, so a long check can restart the local Worker
# between slices (it slows to a stop after ~1000 error responses).
orgs = sql(f'SELECT id, rootOwnerId owner FROM Organization WHERE id BETWEEN {int(os.environ.get("ID_FROM", 0))} AND {int(os.environ.get("ID_TO", 2**62))} ORDER BY id')
members = sql('SELECT organizationId o, userId u FROM OrganizationMember WHERE deletedAt IS NULL ORDER BY id')
first_member = {}
for m in members: first_member.setdefault(m["o"], m["u"])
outsider = 2_000_000_000
for o in orgs:
    users = {o["owner"], outsider}
    if o["id"] in first_member: users.add(first_member[o["id"]])
    for read in sys.argv[1:] or ["ancestors", "children", "descendants", "tree"]:
        path = f"/api/v1/organizations/{o['id']}/{read}"
        for uid in sorted(users):
            a, b = raw(OLD, path, uid), raw(NEW, path, uid)
            checked += 1; statuses[a[0]] = statuses.get(a[0], 0) + 1
            if a[0] == b[0] and canon(a[1]) == canon(b[1]): same += 1
            elif a[0] == b[0] == 400 and '"ORG_INVALID_SETTINGS"' in a[1] and '"ORG_INVALID_SETTINGS"' in b[1]:
                # Known gap: the old message ends with V8's JSON.parse text, which no other
                # parser copies. Status and code match; counted apart, not as identical.
                settings_msg += 1
            else: diffs.append((path, uid, a[0], b[0], a[1][:200], b[1][:200]))
            if checked % 500 == 0: print(f"progress {checked} checked, org {o['id']}, {len(diffs)} diffs", file=sys.stderr, flush=True)
report()
