# WHY: the old read keeps a stored time zone only when Intl.DateTimeFormat (V8's ICU) knows it;
# the new side asks the tz database (chrono-tz). This sweeps every zone name the host's tzdata
# lists, in three casings, plus odd shapes, through GET .../locale-defaults on both sides and
# prints every name the two answer differently. Run with both backends up (see diff_old_new.py)
# and the fixed test secret. It writes org 1's two locale columns on D1 and on Postgres, then
# puts them back to NULL.
import base64, hashlib, hmac, json, subprocess, sys, time, urllib.request, zoneinfo

SECRET = b"contract-test-secret"
OLD, NEW = "http://127.0.0.1:8787", "http://127.0.0.1:8000"
ORG, USER = 1, 1

def b64(b): return base64.urlsafe_b64encode(b).rstrip(b"=").decode()

def token(uid):
    h = b64(json.dumps({"alg": "HS256"}).encode())
    p = b64(json.dumps({"userId": str(uid), "iat": int(time.time())}).encode())
    return f"{h}.{p}." + b64(hmac.new(SECRET, f"{h}.{p}".encode(), hashlib.sha256).digest())

def d1(sql):
    req = urllib.request.Request(OLD + "/api/dev/test-sql", data=json.dumps({"sql": sql, "mode": "exec"}).encode(),
        headers={"Authorization": "Bearer contract-test-worker-service-token", "content-type": "application/json"})
    urllib.request.urlopen(req).read()

def pg(sql):
    subprocess.run(["psql", "-h", "127.0.0.1", "-U", "postgres", "studio_api", "-qtc", sql], check=True)

def lit(v): return "NULL" if v is None else "'" + v.replace("'", "''") + "'"

def read(base):
    req = urllib.request.Request(f"{base}/api/v1/organizations/{ORG}/locale-defaults",
                                 headers={"Authorization": "Bearer " + token(USER)})
    with urllib.request.urlopen(req) as r: return json.loads(r.read())["data"]["timeZone"]

names = sorted(zoneinfo.available_timezones())
odd = ["", "UTC", "utc", "GMT", "Etc/GMT+7", "etc/gmt-14", "Etc/GMT0", "+07", "-0730", "Mars/Base",
       "Asia/", "a/b", "SystemV/EST5", "Etc/Unknown", "America/Ciudad_Juarez", "Europe/Kyiv"]
cases = odd + [v for n in names for v in (n, n.lower(), n.upper())]
diffs = []
for tz in cases:
    d1(f'UPDATE "Organization" SET "defaultTimeZone" = {lit(tz)} WHERE id = {ORG}')
    pg(f'UPDATE "Organization" SET "defaultTimeZone" = {lit(tz)} WHERE id = {ORG}')
    a, b = read(OLD), read(NEW)
    if a != b: diffs.append((tz, a, b))
d1(f'UPDATE "Organization" SET "defaultTimeZone" = NULL, "defaultLocale" = NULL WHERE id = {ORG}')
pg(f'UPDATE "Organization" SET "defaultTimeZone" = NULL, "defaultLocale" = NULL WHERE id = {ORG}')
print(f"{len(cases) - len(diffs)}/{len(cases)} names answered the same ({len(names)} zones from host tzdata)")
for d in diffs[:30]: print("DIFF", d)
sys.exit(1 if diffs else 0)
