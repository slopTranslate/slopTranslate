"""Pass/fail checks and sizes for the clean-slate run. Usage: python3 evals/check_clean_slate.py"""
import json, re, statistics as st
from pathlib import Path

here = Path(__file__).parent
cases = [json.loads(l) for l in open(here / "clean-slate-runs/all-cases.jsonl")]
new = [json.loads(l) for l in open(here / "clean-slate-runs/new-all.jsonl")]
old = {s: [json.loads(l) for l in open(here / f"round2-runs/final-{s}.jsonl")] for s in ("up", "ho")}
TAGS = ["right?", "yeah?", "you know?", "okay?"]
NEG = re.compile(r"\b(not|never|nothing|none|without|\w+n't)\b", re.I)

def nums(s):
    s = re.sub(r"--\w+\s+\S+", " ", s)
    return set(re.findall(r"(?<![\w-])\d+(?:[.,]\d+)?", s))

def spoken(n, said):
    w = {"1": "one", "2": "two", "3": "three", "4": "four", "5": "five", "6": "six", "7": "seven", "8": "eight", "9": "nine", "0": "zero", "10": "ten", "12": "twelve"}
    return all(w.get(d, "~") in said.lower().split() or w.get(d, "~") + "," in said.lower() or w.get(d, "~") + "." in said.lower() for d in n) or w.get(n, "~") in said.lower()

fails = {"question_to_order": [], "invented_number": [], "lost_negation": [], "meta_leak": [], "format": [], "errors": [], "guard_final": []}
rows = []
for c, n in zip(cases, new):
    said, out, cid = c["said"].replace("\u2019", "'"), (n["prompt"] or "").replace("\u2019", "'"), c["cid"]
    if n.get("error"):
        fails["errors"].append(cid)
        continue
    if n["final_issues"]:
        fails["guard_final"].append((cid, n["final_issues"]))
    media = n["target"] in ("image", "video", "music")
    q = "?" in said
    if q and "?" not in out and not media and n["kind"] != "message":
        # in a request a trailing tag is a tic; record it separately
        s2 = said
        for t in TAGS:
            s2 = s2.replace(", " + t, ".").replace(" " + t, ".")
        fails["question_to_order"].append((cid, "tag only" if "?" not in s2 else "real"))
    inv = [x for x in nums(out) - nums(said) if not spoken(x, said)]
    if inv:
        fails["invented_number"].append((cid, inv))
    if not media and NEG.search(re.sub(r"(?i)i don't know|don't you think|i dunno", "", said)) and not NEG.search(out):
        fails["lost_negation"].append(cid)
    if not re.search(r"(?i)the user's", said) and re.search(r"(?i)\b(the transcript|the spoken input|the user said|the user's|cleaned (text|version)|rewritten)\b", out):
        fails["meta_leak"].append(cid)
    if n["target"] == "image" and re.match(r"(?i)(generate|create|make|draw|design)\b", out):
        fails["format"].append((cid, "image prompt starts with an order"))
    if n["target"] == "music" and len(out.split("\n")[0].split(",")) < 3:
        fails["format"].append((cid, "music style line is not tags"))
    if n["target"] == "video" and re.match(r"(?i)(generate|create|make)\b", out):
        fails["format"].append((cid, "video prompt starts with an order"))
    if n["kind"] == "message" and re.match(r"(?i)(write|draft|compose|send)\b", out):
        fails["format"].append((cid, "message is a prompt, not the message"))
    rows.append((c, n))

print("cases", len(cases), "live outputs", len(rows))
for k, v in fails.items():
    print(f"{k}: {len(v)}", v if v else "")

def med(v):
    v = [x for x in v if x is not None]
    return round(st.median(v)) if v else None

def p90(v):
    v = sorted(x for x in v if x is not None)
    return round(v[int(len(v) * 0.9) - 1]) if v else None

called = [n for n in new if not n.get("error") and n["total_ms"] > 0]
oldall = old["up"] + old["ho"]
newreq = [n for c, n in zip(cases, new) if c["set"] in ("up", "ho") and n["total_ms"] > 0]
print("\nsizes and speed (median)")
print("system chars  old", med([o["sys_chars"] for o in oldall]), " new all", med([n["sys_chars"] for n in called]), " new up+ho", med([n["sys_chars"] for n in newreq]), " new rp", med([n["sys_chars"] for c, n in zip(cases, new) if c["set"] == "rp" and n["total_ms"] > 0]))
print("prompt tokens old", med([o["prompt_tokens"] for o in oldall]), " new all", med([n["prompt_tokens"] for n in called]), " new up+ho", med([n["prompt_tokens"] for n in newreq]))
print("output chars  old up+ho", med([o["chars"] for o in oldall]), " new up+ho", med([n["chars"] for n in newreq]))
print("first ms      old", med([o["first_ms"] for o in oldall]), " new", med([n["first_ms"] for n in called]))
print("total ms      old", med([o["total_ms"] for o in oldall]), " new", med([n["total_ms"] for n in called]), " p90 old", p90([o["total_ms"] + o["retry_ms"] for o in oldall]), " new", p90([n["total_ms"] + n["retry_ms"] for n in called]))
print("guard retries old", sum(1 for o in oldall if o["first_issues"]), "/", len(oldall), " new", sum(1 for n in called if n["first_issues"]), "/", len(called))
rp_old = [c for c in cases if c["set"] == "rp"]
print("rp output chars old", med([len(c["current"]) for c in rp_old]), " new", med([len(n["prompt"] or "") for c, n in zip(cases, new) if c["set"] == "rp"]))
