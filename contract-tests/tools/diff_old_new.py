# Run with both backends up (old on 8787 with its fixed test secrets, new on 8000 with
# JWT_SECRET=contract-test-secret and the copier running). Prints how many answers match.
# Differential check: same token, same path, old Worker vs new module; bodies must be equal.
import hmac, hashlib, base64, json, time, urllib.request, sys
SECRET = b"contract-test-secret"
OLD, NEW = "http://127.0.0.1:8787", "http://127.0.0.1:8000"
def b64(b): return base64.urlsafe_b64encode(b).rstrip(b"=").decode()
def token(uid):
    h = b64(json.dumps({"alg": "HS256"}).encode()); p = b64(json.dumps({"userId": str(uid), "iat": int(time.time())}).encode())
    return f"{h}.{p}." + b64(hmac.new(SECRET, f"{h}.{p}".encode(), hashlib.sha256).digest())
def get(base, path, uid):
    req = urllib.request.Request(base + path, headers={"Authorization": "Bearer " + token(uid)})
    try:
        with urllib.request.urlopen(req) as r: return r.status, json.loads(r.read())
    except urllib.error.HTTPError as e: return e.code, json.loads(e.read() or b"null")
def sql(q):
    req = urllib.request.Request(OLD + "/api/dev/test-sql", data=json.dumps({"sql": q, "mode": "query"}).encode(),
        headers={"Authorization": "Bearer contract-test-worker-service-token", "content-type": "application/json"})
    with urllib.request.urlopen(req) as r: return json.loads(r.read())["data"]["results"]
pairs = sql('SELECT organizationId o, userId u, id m FROM OrganizationMember WHERE deletedAt IS NULL ORDER BY organizationId, id')
by_org = {}
for p in pairs: by_org.setdefault(p["o"], []).append(p)
checked = same = 0; diffs = []
outsider = 2_000_000_000
for org, ms in by_org.items():
    uid = ms[0]["u"]
    for path in [f"/api/v1/organizations/{org}/members?limit=100", f"/api/v1/organizations/{org}/members/{ms[-1]['m']}",
                 f"/api/v1/organizations/{org}/members?role=OWNER&page=1&limit=1"]:
        for who in [uid, outsider]:
            a, b = get(OLD, path, who), get(NEW, path, who)
            checked += 1
            if a == b: same += 1
            elif len(diffs) < 5: diffs.append((path, who, a, b))
print(f"orgs={len(by_org)} requests={checked} identical={same}")
for d in diffs: print("DIFF", d[0], d[1], "\n old:", json.dumps(d[2])[:400], "\n new:", json.dumps(d[3])[:400])
