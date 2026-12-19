"""Read the old backend's OpenAPI files and say which module owns each operation.

WHY: the roadmap's L2/L3 levels must count operations from the source of truth (the old repo's
contracts at a known commit), not from memory. One operation = one distinct (method, path).
"""
import glob
import json
import os
import subprocess

METHODS = ("get", "post", "put", "patch", "delete")
ROOT_SPECS = ("src/contracts/openapi.json", "src/contracts/openapi.admin.json",
              "src/contracts/openapi.internal.json")


def _ops(path):
    with open(path, encoding="utf-8") as f:
        spec = json.load(f)
    out = []
    for p, item in spec.get("paths", {}).items():
        for m, op in item.items():
            if m in METHODS and isinstance(op, dict):
                out.append((m.upper(), p, (op.get("tags") or ["?"])[0]))
    return out


def load(repo, connector_tags):
    """Return (commit, {(method, path): {"module": str, "tag": str}})."""
    commit = subprocess.run(["git", "-C", repo, "rev-parse", "HEAD"], capture_output=True,
                            text=True, check=True).stdout.strip()
    every = {}
    for rel in ROOT_SPECS:
        for m, p, tag in _ops(os.path.join(repo, rel)):
            every.setdefault((m, p), tag)
    owner = {}
    for path in sorted(glob.glob(os.path.join(repo, "src/modules/*/contracts/*.json"))):
        module = path.split(os.sep)[-3]
        for m, p, _ in _ops(path):
            owner.setdefault((m, p), module)
    result = {}
    for key, tag in every.items():
        module = owner.get(key) or ("connectors" if tag in connector_tags else "unassigned")
        result[key] = {"module": module, "tag": tag}
    return commit, result


def served_status(repo_root):
    """Map (method, path) -> entry from every operations.json in docs/contracts."""
    status = {}
    for path in glob.glob(os.path.join(repo_root, "docs/contracts/*/*/operations.json")):
        with open(path, encoding="utf-8") as f:
            data = json.load(f)
            for op in (data["operations"] if isinstance(data, dict) else data):
                status[(op["method"], norm(op["path"]))] = op
    return status


def norm(path):
    """Old specs name the org param {orgId}, {id} or {organizationId}; compare on one name."""
    for name in ("{orgId}", "{id}", "{organizationId}"):
        path = path.replace(name, "{X}")
    return path
