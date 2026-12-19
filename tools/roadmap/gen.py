"""Write the L2 (module) and L3 (operation) roadmap folders from the old repo and plan.json.

WHY: 597 operations are too many to keep by hand. This tool recounts them from the old repo at
a known commit, reads what already runs on the new module (operations.json), and applies the
ratings in docs/roadmap/plan.json, so a rerun after each slice keeps every level true.

Run from the repo root:  LUMILINK_BE=/path/to/lumilink-be python3 tools/roadmap/gen.py
"""
import collections
import json
import os
import sys

sys.path.insert(0, os.path.dirname(__file__))
import old_api  # noqa: E402

ROOT = os.getcwd()
L2 = os.path.join(ROOT, "docs/roadmap/L2-module")
L3 = os.path.join(ROOT, "docs/roadmap/L3-operation")


def score(r, criteria):
    return round(sum(c["weight"] * r[k] for k, c in criteria.items()) / 5)


def module_rows(ops, status):
    rows = collections.defaultdict(list)
    for (m, p), info in sorted(ops.items(), key=lambda kv: (kv[0][0] != "GET", kv[0][1])):
        st = status.get((m, old_api.norm(p)))
        rows[info["module"]].append({"method": m, "path": p, "status": st})
    return rows


def l3_file(module, rows, wave):
    lines = [f"# L3 · {module}: từng operation", "",
             f"[↑ L2: {module}](../L2-module/{module}.md) · [↑ L3: mục lục](README.md)", "",
             "WHY: mỗi dòng là một operation của bản cũ. Tick khi bản mới phục vụ nó và contract "
             "test xanh trên cả hai bên.", ""]
    for kind, title in (("GET", "Đọc"), ("W", "Ghi")):
        sel = [r for r in rows if (r["method"] == "GET") == (kind == "GET")]
        if not sel:
            continue
        lines += [f"## {title} ({len(sel)})", ""]
        for r in sel:
            st = r["status"]
            done = bool(st and st.get("served_by") == "new")
            extra = ""
            if st:
                extra = f" · đang ở: {st.get('served_by')}"
                if st.get("ct"):
                    extra += f" · test: {', '.join(st['ct'])}"
                if st.get("why_old"):
                    extra += " · giữ ở bản cũ: handler cũ còn ghi dữ liệu (xem operations.json)"
            phase = wave if kind == "GET" else "P2"
            lines.append(f"- [{'x' if done else ' '}] `{r['method']} {r['path']}` · {phase}{extra}")
        lines.append("")
    return "\n".join(lines)


def l2_file(module, rows, cfg, plan, has_spec):
    g = sum(1 for r in rows if r["method"] == "GET")
    w = len(rows) - g
    done_g = sum(1 for r in rows if r["method"] == "GET" and r["status"]
                 and r["status"].get("served_by") == "new")
    done_w = sum(1 for r in rows if r["method"] != "GET" and r["status"]
                 and r["status"].get("served_by") == "new")
    wave = cfg["wave"]
    crit = plan["criteria"]
    sc = score(cfg, crit)
    parts = ", ".join(f"{k} {cfg[k]}" for k in crit)

    def box(ok, text):
        return f"- [{'x' if ok else ' '}] {text}"

    full = g > 0 and done_g == g
    prog = f" (đang làm: {done_g}/{g})" if done_g and not full else ""
    lines = [f"# L2 · {module}", "",
             f"[↑ L2: mục lục](README.md) · [↓ L3: từng operation](../L3-operation/{module}.md) · "
             "[↑ L1: hướng chi phí và tốc độ](../L1-huong/1-chi-phi-toc-do.md)", "",
             f"WHY: module này có {len(rows)} operation ({g} đọc, {w} ghi) trong bản cũ. "
             f"Điểm thứ tự {sc}/100 ({parts}), nên nằm ở {wave}: "
             f"{plan['waves'][wave]['name']}, {plan['waves'][wave]['window']}.", ""]
    if cfg.get("note"):
        lines += [f"Ghi chú: {cfg['note']}", ""]
    lines += ["## Checklist đọc (P1, D1 vẫn là nơi ghi)", "",
              box(has_spec, "Chép spec cũ vào docs/contracts/ kèm SHA nguồn"),
              box(full, "Liệt kê bảng D1 mà các GET đọc, thêm vào bộ chép và reconcile" + prog),
              box(full, "Viết contract test cho từng GET, xanh trên bản cũ" + prog),
              box(full, "Port use case đọc vào modules/, không phụ thuộc framework" + prog),
              box(full, "Nối HTTP ở apps/studio-api, xanh trên bản mới 3 lần" + prog),
              box(full, "So câu trả lời cũ và mới trên dữ liệu thật (diff_old_new)" + prog),
              box(full, "Đo p95 và RAM, ghi vào docs/p1-measurements.md" + prog),
              box(full, "Mọi GET có served_by new trong operations.json"), "",
              "## Checklist ghi (P2, cần anh GO lên cloud)", "",
              box(False, "Cổng chuyển chủ dữ liệu sang Postgres, đo được (kiểu ADR-001)"),
              box(False, "Thu quyền deny-first, test ST cho đường ghi"),
              box(w > 0 and done_w == w, f"Port use case ghi, test parity ({done_w}/{w})"),
              box(False, "Chuyển route có đường lùi, theo dõi lỗi và độ trễ"), "",
              "## Luật", "",
              box(False, "Đối chiếu HARD-RULES.md của module cũ (nếu có)"),
              box(False, "Bảo mật review trước khi merge" + (" (bắt buộc ở W4)" if wave == "W4" else "")),
              ""]
    return "\n".join(lines)


def main():
    repo = os.environ.get("LUMILINK_BE")
    if not repo:
        sys.exit("set LUMILINK_BE to a lumilink-be checkout")
    with open(os.path.join(ROOT, "docs/roadmap/plan.json"), encoding="utf-8") as f:
        plan = json.load(f)
    commit, ops = old_api.load(repo, set(plan["connector_tags"]))
    status = old_api.served_status(ROOT)
    rows = module_rows(ops, status)
    missing = sorted(set(rows) - set(plan["modules"]))
    if missing:
        sys.exit(f"modules with operations but no rating in plan.json: {missing}")
    os.makedirs(L2, exist_ok=True)
    os.makedirs(L3, exist_ok=True)
    table = []
    for module, cfg in plan["modules"].items():
        r = rows.get(module, [])
        has_spec = os.path.isdir(os.path.join(ROOT, "docs/contracts", module))
        with open(os.path.join(L2, f"{module}.md"), "w", encoding="utf-8") as f:
            f.write(l2_file(module, r, cfg, plan, has_spec))
        with open(os.path.join(L3, f"{module}.md"), "w", encoding="utf-8") as f:
            f.write(l3_file(module, r, cfg["wave"]))
        g = sum(1 for x in r if x["method"] == "GET")
        done = sum(1 for x in r if x["status"] and x["status"].get("served_by") == "new")
        table.append((cfg["wave"], -score(cfg, plan["criteria"]), module, g, len(r) - g, done))
    table.sort()
    total = sum(t[3] + t[4] for t in table)
    done_all = sum(t[5] for t in table)
    head = [f"Đếm từ lumilink-be `{commit[:7]}`: {total} operation, bản mới chạy {done_all}. "
            "Sinh bởi `tools/roadmap/gen.py`, đừng sửa tay; đổi điểm trong `docs/roadmap/plan.json` "
            "rồi chạy lại.", ""]
    l2 = ["# L2 · Module", "",
          "[↑ L1: hướng chi phí và tốc độ](../L1-huong/1-chi-phi-toc-do.md) · "
          "[↓ L3: từng operation](../L3-operation/README.md) · [↑ L0](../L0-tong-quan/README.md)", "",
          "WHY: chia việc viết lại theo module của bản cũ, thứ tự theo điểm có trọng số, để mỗi "
          "đợt (wave) ra một bằng chứng đo được.", ""] + head + [
          "| Wave | Module | Điểm | Đọc | Ghi | Đã chạy | Khung thời gian |", "|---|---|---|---|---|---|---|"]
    for wave, neg, module, g, w, done in table:
        l2.append(f"| {wave} | [{module}]({module}.md) | {-neg} | {g} | {w} | {done} | "
                  f"{plan['waves'][wave]['window']} |")
    l2 += ["", "Tiêu chí điểm: " + "; ".join(f"{k} = {c['name']} ({c['weight']})"
                                            for k, c in plan["criteria"].items()) + ".",
           "Module không có operation HTTP trong spec: " + ", ".join(plan["no_http_ops"]) + ".", ""]
    with open(os.path.join(L2, "README.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(l2))
    l3 = ["# L3 · Operation", "", "[↑ L2: module](../L2-module/README.md)", ""] + head + [
          "Mỗi file liệt kê từng operation của một module, đọc trước rồi ghi:", ""]
    for wave, neg, module, g, w, done in table:
        l3.append(f"- [{module}]({module}.md): {g + w} operation, đã chạy {done}")
    with open(os.path.join(L3, "README.md"), "w", encoding="utf-8") as f:
        f.write("\n".join(l3) + "\n")
    print(f"commit {commit[:7]} ops {total} done {done_all} modules {len(table)}")


if __name__ == "__main__":
    main()
