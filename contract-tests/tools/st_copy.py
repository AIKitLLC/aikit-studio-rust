# ST checks on the real copy path: old Worker (D1) -> sync Worker -> copier -> new module.
import json, subprocess, time, sys
sys.path.insert(0, __import__("os").path.dirname(__file__))
from diff_old_new import get, sql, OLD, NEW, token  # noqa: E402  (reuses helpers; diff runs on import)
import urllib.request

def delete(base, path, uid):
    req = urllib.request.Request(base + path, method="DELETE", headers={"Authorization": "Bearer " + token(uid)})
    try:
        with urllib.request.urlopen(req) as r: return r.status
    except urllib.error.HTTPError as e: return e.code

def run(cmd):
    out = subprocess.run(cmd, cwd="/home/user/work/aikit-studio-rust/apps/studio-api", capture_output=True, text=True)
    return (out.stdout + out.stderr).strip().splitlines()[-1]

# An org with an OWNER and at least one MEMBER, members visible on both sides.
rows = sql("""SELECT m.organizationId o, m.id m, m.userId u, m.role r FROM OrganizationMember m
              WHERE m.deletedAt IS NULL AND m.role IN ('OWNER','MEMBER','VIEWER') ORDER BY m.organizationId, m.id""")
orgs = {}
for r in rows: orgs.setdefault(r["o"], []).append(r)
org, ms = next((o, v) for o, v in orgs.items() if len(v) >= 3 and v[0]["r"] == "OWNER")
owner, victim, hard, renamed = ms[0], ms[1], ms[2], ms[0]
lst = f"/api/v1/organizations/{org}/members?limit=100"
ids = lambda body: [m["id"] for m in body[1]["data"]["data"]]

# ST-01: remove through the old API, measure until the new module stops listing the member.
st = delete(OLD, f"/api/v1/organizations/{org}/members/{victim['m']}", owner["u"])
t0 = time.time()
while victim["m"] in ids(get(NEW, lst, owner["u"])) and time.time() - t0 < 30: time.sleep(0.2)
lag = time.time() - t0
print(f"ST-01 old DELETE={st}; new stopped listing member {victim['m']} after {lag:.1f}s; "
      f"old lists it: {victim['m'] in ids(get(OLD, lst, owner['u']))}; new get one: {get(NEW, f'/api/v1/organizations/{org}/members/{victim['m']}', owner['u'])[0]}")

# ST-07: hard delete (as a cascade would) — the pull cannot see it, reconcile must.
sql(f"DELETE FROM OrganizationMember WHERE id = {hard['m']}")
time.sleep(6)
before = hard["m"] in ids(get(NEW, lst, owner["u"]))
print("ST-07 after pull only, new still lists hard-deleted member:", before)
print("ST-07 reconcile:", run(["/tmp/cargo-target/debug/studio-api", "org-sync:reconcile"]))
print("ST-07 after reconcile, new lists it:", hard["m"] in ids(get(NEW, lst, owner["u"])), "| old lists it:", hard["m"] in ids(get(OLD, lst, owner["u"])))

# Users have no updatedAt: a rename is seen by reconcile's refresh.
sql(f"UPDATE User SET userName = 'Renamed{renamed['u']}' WHERE id = {renamed['u']}")
print("rename reconcile:", run(["/tmp/cargo-target/debug/studio-api", "org-sync:reconcile"]))
name = lambda body: [m["user"]["userName"] for m in body[1]["data"]["data"] if m["userId"] == renamed["u"]]
print("rename old:", name(get(OLD, lst, owner["u"])), "new:", name(get(NEW, lst, owner["u"])))
print("final diff on this org:", get(OLD, lst, owner["u"]) == get(NEW, lst, owner["u"]))
