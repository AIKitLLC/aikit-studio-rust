# WHY: ct_org_list builds small worlds; this checks GET /organizations for every user the old
# D1 holds (each member, each root owner, one outsider), with a few filter and paging queries.
# Same token, old Worker (8787) vs new app (8000); bodies must match byte for byte after JSON
# parsing, key order included. D1 has many orgs created in the same second, so the tie order
# (rowid) is checked on real rows too.
# Run with both up, the copier current (`org-sync:watch`), and the fixed test secret.
import base64, hashlib, hmac, json, os, signal, sys, time, urllib.request

SECRET = b"contract-test-secret"
OLD, NEW = "http://127.0.0.1:8787", os.environ.get("NEW_URL", "http://127.0.0.1:8000")
QUERIES = ["", "?limit=3", "?page=2&limit=3", "?includeDeleted=1&limit=50", "?rootOnly=1", "?search=A&limit=-1"]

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

users = sorted({r["u"] for r in sql('SELECT DISTINCT userId u FROM OrganizationMember')}
               | {r["u"] for r in sql('SELECT DISTINCT rootOwnerId u FROM Organization')}
               | {2_000_000_000})
# FROM/TO: a slice of the user list per run (see diff_hierarchy.py for why).
users = users[int(os.environ.get("FROM", 0)):int(os.environ.get("TO", len(users)))]
limit = int(sys.argv[1]) if len(sys.argv) > 1 else len(users)
checked = same = settings_msg = 0; diffs = []; statuses = {}

def report(*_):
    # Also on SIGTERM (a timeout): a long run on a slow local Worker must not end silent.
    print(f"{same}/{checked} identical over {min(limit, len(users))} users; {settings_msg} same but for V8's parse text; old statuses {statuses}", flush=True)
    for d in diffs[:5]: print("DIFF", d, flush=True)
    sys.exit(1 if diffs else 0)

signal.signal(signal.SIGTERM, report)
for uid in users[:limit]:
    for q in QUERIES:
        path = "/api/v1/organizations" + q
        a, b = raw(OLD, path, uid), raw(NEW, path, uid)
        checked += 1; statuses[a[0]] = statuses.get(a[0], 0) + 1
        if a[0] == b[0] and canon(a[1]) == canon(b[1]): same += 1
        elif a[0] == b[0] == 400 and '"ORG_INVALID_SETTINGS"' in a[1] and '"ORG_INVALID_SETTINGS"' in b[1]:
            settings_msg += 1  # known gap: V8's JSON.parse text in the old message
        else: diffs.append((path, uid, a[0], b[0], a[1][:300], b[1][:300]))
        if checked % 500 == 0: print(f"progress {checked} checked, user {uid}, {len(diffs)} diffs", file=sys.stderr, flush=True)
report()
