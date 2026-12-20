"""Merge the re-run of changed cases into clean-slate-runs/new-all.jsonl (the first run stays as new-all-r1.jsonl)."""
import json, shutil
from pathlib import Path
d = Path(__file__).parent / "clean-slate-runs"
if not (d / "new-all-r1.jsonl").exists():
    shutil.copy(d / "new-all.jsonl", d / "new-all-r1.jsonl")
cases = [json.loads(l) for l in open(d / "all-cases.jsonl")]
first = [json.loads(l) for l in open(d / "new-all-r1.jsonl")]
rc = [json.loads(l) for l in open(d / "rerun-cases.jsonl")]
rr = [json.loads(l) for l in open(d / "rerun.jsonl")]
by = {c["cid"]: r for c, r in zip(rc, rr)}
out = []
for c, r in zip(cases, first):
    x = by.get(c["cid"], r)
    x["run"] = "rerun" if c["cid"] in by else "r1"
    out.append(x)
(d / "new-all.jsonl").write_text("".join(json.dumps(x, ensure_ascii=False) + "\n" for x in out))
print("merged", len(by), "of", len(out))
