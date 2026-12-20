"""Build evals/ab-clean-slate.html: blind A/B of the current engine vs the clean-slate engine.

Inputs: clean-slate-runs/all-cases.jsonl (rp = real presses with their current output, up, ho),
clean-slate-runs/new-all.jsonl (the new engine's live run, same order), round2-runs/final-{up,ho}.jsonl (current).
Order inside each card is randomized with a fixed seed; the mapping ships in the page and in "Copy results".
"""
import html, json, random, sys
from pathlib import Path

here = Path(__file__).parent
cases = [json.loads(l) for l in open(here / "clean-slate-runs/all-cases.jsonl")]
new = [json.loads(l) for l in open(here / "clean-slate-runs/new-all.jsonl")]
cur = {"up": [json.loads(l) for l in open(here / "round2-runs/final-up.jsonl")],
       "ho": [json.loads(l) for l in open(here / "round2-runs/final-ho.jsonl")]}
assert len(new) == len(cases), (len(new), len(cases))
APPS = {"terminal": "Terminal (Claude Code)", "cursor": "Cursor", "claude": "Claude", "claude.ai": "Claude (web)", "chatgpt": "ChatGPT",
        "midjourney": "Midjourney", "flow": "Google Flow", "suno": "Suno", "slack": "Slack", "notes": "Notes", "vscode": "VS Code"}
rng = random.Random(20261220)
cards = []
idx = {"up": 0, "ho": 0}
for c, n in zip(cases, new):
    s = c["set"]
    if s == "rp":
        current = c["current"]
    else:
        current = cur[s][idx[s]]["prompt"]
        assert cur[s][idx[s]]["said"] == c["said"], (s, idx[s])
        idx[s] += 1
    newtext = n["prompt"] or "(error: %s)" % n.get("error")
    flip = rng.random() < 0.5
    a, b = (newtext, current) if flip else (current, newtext)
    cards.append({"id": c["cid"], "set": s, "said": c["said"], "app": APPS.get(c.get("app", ""), c.get("app_name") or c.get("app", "")),
                  "window": c.get("window", ""), "A": a, "B": b, "map": {"A": "new" if flip else "current", "B": "current" if flip else "new"},
                  "same": a.strip() == b.strip()})
# Real presses first, then the requests.
cards.sort(key=lambda x: (x["set"] != "rp",))
data = json.dumps(cards, ensure_ascii=False).replace("</", "<\\/")
page = r"""<!doctype html><html lang=en><meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1">
<title>slopTranslate A/B: clean slate</title>
<style>
@font-face{font-family:Inter;font-style:normal;font-weight:100 900;src:url(data:font/woff2;base64,__FONT__) format('woff2')}
:root{--ink:#0a0a0a;--paper:#fff;--mute:#6b6b6b;--line:#e6e6e6}
*{box-sizing:border-box}html{font-family:Inter,ui-sans-serif,-apple-system,system-ui,sans-serif;font-feature-settings:'cv11','ss01'}
body{margin:0;background:var(--paper);color:var(--ink)}
header{position:sticky;top:0;z-index:2;background:var(--ink);color:var(--paper);padding:14px 28px;display:flex;gap:20px;align-items:center}
header h1{font-size:17px;font-weight:600;letter-spacing:-.01em;margin:0;flex:1}
header .count{font-variant-numeric:tabular-nums;color:#bdbdbd;font-size:14px}
header button{font:inherit;font-size:14px;background:var(--paper);color:var(--ink);border:0;border-radius:999px;padding:8px 16px;cursor:pointer}
header button.ghost{background:transparent;color:var(--paper);border:1px solid #444}
main{max-width:1180px;margin:0 auto;padding:28px 28px 120px}
.intro{color:var(--mute);font-size:16px;line-height:1.5;margin:0 0 28px;max-width:760px}
.intro b{color:var(--ink);font-weight:600}
.sec{font-size:13px;letter-spacing:.08em;text-transform:uppercase;color:var(--mute);margin:44px 0 14px;font-weight:600}
.card{border:1px solid var(--line);border-radius:18px;padding:26px 28px;margin:0 0 22px;scroll-margin-top:90px;transition:border-color .15s}
.card.cur{border-color:var(--ink);box-shadow:0 0 0 1px var(--ink)}
.meta{display:flex;gap:10px;align-items:center;font-size:13px;color:var(--mute);margin-bottom:10px}
.meta .id{font-variant-numeric:tabular-nums;color:var(--ink);font-weight:600}
.meta .app{border:1px solid var(--line);border-radius:999px;padding:3px 10px}
.said{font-size:21px;line-height:1.45;letter-spacing:-.01em;margin:0 0 20px}
.said:before{content:'Said';display:block;font-size:12px;letter-spacing:.08em;text-transform:uppercase;color:var(--mute);margin-bottom:6px;font-weight:600}
.pair{display:grid;grid-template-columns:1fr 1fr;gap:16px}
.opt{border:1px solid var(--line);border-radius:14px;padding:18px 20px;font-size:17px;line-height:1.55;white-space:pre-wrap;word-wrap:break-word}
.opt h3{margin:0 0 8px;font-size:13px;letter-spacing:.08em;color:var(--mute);font-weight:600}
.opt.pick{border-color:var(--ink);background:var(--ink);color:var(--paper)}.opt.pick h3{color:#bdbdbd}
.btns{display:flex;gap:10px;margin-top:16px;flex-wrap:wrap}
.btns button{font:inherit;font-size:15px;border:1px solid var(--ink);background:var(--paper);color:var(--ink);border-radius:999px;padding:9px 18px;cursor:pointer}
.btns button kbd{font:inherit;font-size:12px;color:var(--mute);margin-right:6px}
.btns button.on{background:var(--ink);color:var(--paper)}.btns button.on kbd{color:#bdbdbd}
.same{font-size:13px;color:var(--mute);margin-top:10px}
@media (max-width:820px){.pair{grid-template-columns:1fr}}
textarea{position:fixed;left:-9999px}
</style>
<header><h1>slopTranslate: which output would you rather have pasted?</h1><span class=count id=count></span>
<button class=ghost id=reset title="Clear all picks">Reset</button><button id=copy>Copy results</button></header>
<main>
<p class=intro>Each card shows what was said and the app it went to. <b>A</b> and <b>B</b> are the current engine and the new one, in random order. Pick the one you'd want pasted. Keys: <b>1</b> A, <b>2</b> B, <b>3</b> tie, <b>4</b> both bad, <b>j</b>/<b>k</b> next and previous. Picks save in this browser; <b>Copy results</b> gives JSON with the label mapping.</p>
<div id=cards></div></main>
<script>
const CARDS = __DATA__;
const KEY = 'ab-clean-slate-v1';
const PICKS = ['A', 'B', 'tie', 'both bad'];
let picks = JSON.parse(localStorage.getItem(KEY) || '{}');
let cur = 0;
const root = document.getElementById('cards');
const esc = s => s.replace(/[&<>"]/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
let lastSet = null;
CARDS.forEach((c, i) => {
  if (c.set === 'rp' && lastSet !== 'rp') root.insertAdjacentHTML('beforeend', '<div class=sec>Real presses from history</div>');
  if (c.set !== 'rp' && (lastSet === 'rp' || lastSet === null)) root.insertAdjacentHTML('beforeend', '<div class=sec>Requests: build, fix, design, formats</div>');
  lastSet = c.set;
  const el = document.createElement('section');
  el.className = 'card'; el.id = 'c' + i;
  el.innerHTML = `<div class=meta><span class=id>${esc(c.id)}</span><span class=app>${esc(c.app)}</span>${c.window ? `<span>${esc(c.window)}</span>` : ''}</div>
    <p class=said>${esc(c.said)}</p>
    <div class=pair><div class=opt data-o=A><h3>A</h3>${esc(c.A)}</div><div class=opt data-o=B><h3>B</h3>${esc(c.B)}</div></div>
    <div class=btns>${PICKS.map((p, k) => `<button data-p="${p}"><kbd>${k + 1}</kbd>${p === 'A' || p === 'B' ? p + ' is better' : p}</button>`).join('')}</div>
    ${c.same ? '<div class=same>Both outputs are identical.</div>' : ''}`;
  el.addEventListener('click', e => { const b = e.target.closest('button'); cur = i; if (b) pick(i, b.dataset.p); focus(i, false); });
  root.appendChild(el);
});
function paint(i) {
  const el = document.getElementById('c' + i), p = picks[CARDS[i].id];
  el.querySelectorAll('.btns button').forEach(b => b.classList.toggle('on', b.dataset.p === p));
  el.querySelectorAll('.opt').forEach(o => o.classList.toggle('pick', o.dataset.o === p));
}
function count() { document.getElementById('count').textContent = `${Object.keys(picks).filter(k => CARDS.some(c => c.id === k)).length} / ${CARDS.length} picked`; }
function pick(i, p) {
  picks[CARDS[i].id] = p; localStorage.setItem(KEY, JSON.stringify(picks)); paint(i); count();
  if (i + 1 < CARDS.length) setTimeout(() => focus(i + 1, true), 160);
}
function focus(i, scroll) {
  document.querySelectorAll('.card.cur').forEach(e => e.classList.remove('cur'));
  cur = Math.max(0, Math.min(CARDS.length - 1, i));
  const el = document.getElementById('c' + cur); el.classList.add('cur');
  if (scroll) el.scrollIntoView({behavior: 'smooth', block: 'start'});
}
document.addEventListener('keydown', e => {
  if (e.metaKey || e.ctrlKey || e.altKey) return;
  const k = e.key;
  if ('1234'.includes(k) && k.length === 1) pick(cur, PICKS[+k - 1]);
  else if (k === 'j' || k === 'ArrowDown') { focus(cur + 1, true); e.preventDefault(); }
  else if (k === 'k' || k === 'ArrowUp') { focus(cur - 1, true); e.preventDefault(); }
});
document.getElementById('copy').onclick = async () => {
  const out = {};
  CARDS.forEach(c => { if (picks[c.id]) out[c.id] = {pick: picks[c.id], winner: picks[c.id] === 'A' || picks[c.id] === 'B' ? c.map[picks[c.id]] : picks[c.id], A: c.map.A, B: c.map.B}; });
  const text = JSON.stringify(out, null, 1);
  try { await navigator.clipboard.writeText(text); } catch { const t = document.createElement('textarea'); t.value = text; document.body.appendChild(t); t.select(); document.execCommand('copy'); t.remove(); }
  const b = document.getElementById('copy'); b.textContent = 'Copied'; setTimeout(() => b.textContent = 'Copy results', 1400);
};
document.getElementById('reset').onclick = () => { if (confirm('Clear all picks?')) { picks = {}; localStorage.removeItem(KEY); CARDS.forEach((_, i) => paint(i)); count(); } };
CARDS.forEach((_, i) => paint(i)); count(); focus(0, false);
</script></html>
"""
import base64
font = base64.b64encode((here.parent / "site/lab/x/vendor/InterVariable.woff2").read_bytes()).decode()
(here / "ab-clean-slate.html").write_text(page.replace("__DATA__", data).replace("__FONT__", font))
print("wrote", here / "ab-clean-slate.html", len(cards), "cards")
