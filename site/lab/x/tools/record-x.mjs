// Records one lab option in headless Chrome via the CDP screencast, then encodes an MP4 whose frame timing
// follows the real screencast timestamps (so any jank shows). Usage:
// PAGE=<path/to/index.html> picks the page (default: ../index.html), e.g. PAGE=site/index.html for the live site.
//   node record-x.mjs <desktop|phone> <out.mp4> <scratchDir>
import { spawn, execFileSync } from "node:child_process";
import fs from "node:fs"; import path from "node:path"; import url from "node:url";

const [dev, outMp4, scratch] = process.argv.slice(2); const opt = "x";
const here = path.dirname(url.fileURLToPath(import.meta.url));
const page = url.pathToFileURL(process.env.PAGE ? path.resolve(process.env.PAGE) : path.join(here, "..", "index.html")).href + "?noauto" + (process.env.QS || "");
const V = dev === "phone" ? { w: 390, h: 844, dsf: 2, mobile: true } : { w: 1440, h: 900, dsf: 1, mobile: false };
const prof = path.join(scratch, `prof-${opt}-${dev}`), frames = path.join(scratch, `frames-${opt}-${dev}`);
fs.rmSync(prof, { recursive: true, force: true }); fs.rmSync(frames, { recursive: true, force: true });
fs.mkdirSync(prof, { recursive: true }); fs.mkdirSync(frames, { recursive: true });

const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", [
  "--headless=new", "--remote-debugging-port=0", `--user-data-dir=${prof}`, "--hide-scrollbars", "--mute-audio",
  "--no-first-run", "--no-default-browser-check", "--disable-extensions", `--window-size=${V.w},${V.h}`,
  "--allow-file-access-from-files", "about:blank"], { stdio: "ignore" });
const kill = () => { try { process.kill(chrome.pid); } catch {} };
process.on("exit", kill);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const deadline = Date.now() + 90000;
let lastPhase = "start";
// Watchdog: never hold the shared heavy lock for long; report where it stuck, close Chrome, exit non-zero.
setTimeout(() => { console.error(JSON.stringify({ opt, dev, error: "watchdog timeout", lastPhase })); kill(); process.exit(2); }, 110000);

let port; for (let i = 0; i < 100 && !port; i++) { await sleep(100); try { port = fs.readFileSync(path.join(prof, "DevToolsActivePort"), "utf8").split("\n")[0]; } catch {} }
if (!port) { console.error("no devtools port"); process.exit(1); }
const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const ws = new WebSocket(list.find((t) => t.type === "page").webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const pending = new Map(), handlers = {};
ws.addEventListener("message", (ev) => {
  const m = JSON.parse(ev.data);
  if (m.id && pending.has(m.id)) { const p = pending.get(m.id); pending.delete(m.id); m.error ? p.rej(new Error(JSON.stringify(m.error))) : p.res(m.result); }
  else if (m.method && handlers[m.method]) handlers[m.method](m.params);
});
const send = (method, params = {}) => new Promise((res, rej) => { const i = ++id; pending.set(i, { res, rej }); ws.send(JSON.stringify({ id: i, method, params })); });
const evalJs = async (expr) => (await send("Runtime.evaluate", { expression: expr, awaitPromise: true, returnByValue: true })).result.value;

await send("Page.enable"); await send("Runtime.enable");
await send("Emulation.setDeviceMetricsOverride", { width: V.w, height: V.h, deviceScaleFactor: V.dsf, mobile: V.mobile });
if (process.env.REDUCE) await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });

const shots = [], errsJs = [];
handlers["Runtime.exceptionThrown"] = (p) => errsJs.push(p.exceptionDetails.exception?.description || p.exceptionDetails.text);
handlers["Page.screencastFrame"] = (p) => {
  const f = path.join(frames, String(shots.length).padStart(5, "0") + ".jpg");
  fs.writeFileSync(f, Buffer.from(p.data, "base64")); shots.push([f, p.metadata.timestamp]);
  send("Page.screencastFrameAck", { sessionId: p.sessionId }).catch(() => {});
};
const loaded = new Promise((r) => (handlers["Page.loadEventFired"] = r));
await send("Page.navigate", { url: page });
await loaded;
await send("Page.startScreencast", { format: "jpeg", quality: 90, maxWidth: V.w * V.dsf, maxHeight: V.h * V.dsf, everyNthFrame: 1 });
const t0 = Date.now();

// 1. Wait for the story engine, a short beat on the opening frame.
while (Date.now() < deadline) { if (await evalJs("!!(window.__X&&__X.ready)")) break; await sleep(100); }
await sleep(900);
// 2. Scrub the story with a speed profile (scene 1 slower, the four app scenes faster), then scroll the page.
lastPhase = "scrolling";
const ph = dev === "phone";
const scrollMs = await evalJs(`(async () => {
  const X = window.__X, s1 = X.scenes[1].t0, e0 = X.end.t0, tot = X.total;
  const ease = (t) => t < .5 ? 4*t*t*t : 1 - Math.pow(-2*t + 2, 3) / 2;
  const top = (el) => { let y = 0; while (el) { y += el.offsetTop; el = el.offsetParent; } return y; };
  const run = (f, ms) => new Promise((res) => { const s = performance.now(); (function g(n) { const t = Math.min(1, (n - s) / ms); f(t); t < 1 ? requestAnimationFrame(g) : res(); })(s); });
  const tl = (a, b, ms) => run((t) => scrollTo({ top: X.scrollFor(a + (b - a) * t), behavior: "instant" }), ms);
  const py = (to, ms) => { const from = scrollY; return run((t) => scrollTo({ top: from + (to - from) * ease(t), behavior: "instant" }), ms); };
  const wait = (ms) => new Promise((r) => setTimeout(r, ms));
  const t = performance.now();
  await tl(0, s1, 10000); await tl(s1, e0, 12000); await tl(e0, tot, 2400); await wait(700);
  const vh = innerHeight, end = document.documentElement.scrollHeight - vh;
  const v = Math.min(end, top(document.querySelector(".variety .said-line")) - vh * 0.22);
  await py(v, 1400); await wait(1000); await py(end, ${ph ? 3600 : 3000}); await wait(400);
  return performance.now() - t; })()`);
await send("Page.stopScreencast");
const errs = errsJs.map((e) => String(e).slice(0, 200));
try { await send("Browser.close"); } catch {}
kill();

// Encode: each frame lasts until the next one's timestamp.
const lines = ["ffconcat version 1.0"];
for (let i = 0; i < shots.length; i++) {
  const d = i + 1 < shots.length ? shots[i + 1][1] - shots[i][1] : 0.1;
  lines.push(`file '${shots[i][0]}'`, `duration ${Math.max(0.001, d).toFixed(4)}`);
}
lines.push(`file '${shots[shots.length - 1][0]}'`);
const list2 = path.join(frames, "list.ffconcat"); fs.writeFileSync(list2, lines.join("\n"));
execFileSync("ffmpeg", ["-hide_banner", "-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i", list2,
  "-vf", "fps=30,scale=trunc(iw/2)*2:trunc(ih/2)*2,format=yuv420p", "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-movflags", "+faststart", outMp4]);
const span = shots.length ? shots[shots.length - 1][1] - shots[0][1] : 0;
const gaps = shots.slice(1).map((s, i) => s[1] - shots[i][1]);
const big = gaps.filter((g) => g > 0.05).length;
console.log(JSON.stringify({ opt, dev, frames: shots.length, seconds: +span.toFixed(2), avgFps: +(shots.length / span).toFixed(1), gapsOver50ms: big, scrollMs: Math.round(scrollMs), recordWall: Date.now() - t0, errs }));
process.exit(0);
