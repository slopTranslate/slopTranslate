// Entry + scroll feel probe for the live hero (headless Chrome over CDP, no dependencies).
//   node x3.mjs probe  <url> <desktop|phone> <outDir>     CLS in the first 3 s (throttled network), 100 ms frames 0-1.5 s + diffs
//   node x3.mjs record <url> <desktop|phone> <out.mp4> <scratchDir>   ~8 s of the film, then a real wheel (desktop) or touch (phone) scroll to the end
// Run through ~/.claude/scripts/heavy-lock.sh. Serve the site over http (file:// hides font loading).
import { spawn, execFileSync } from "node:child_process";
import fs from "node:fs"; import path from "node:path"; import os from "node:os";

const [mode, pageUrl, dev, out, scratchArg] = process.argv.slice(2);
const V = dev === "phone" ? { w: 390, h: 844, dsf: 2, mobile: true } : { w: 1440, h: 900, dsf: 1, mobile: false };
const scratch = scratchArg || fs.mkdtempSync(path.join(os.tmpdir(), "x3-"));
const prof = path.join(scratch, `prof-${mode}-${dev}`), frames = path.join(scratch, `frames-${mode}-${dev}`);
for (const d of [prof, frames]) { fs.rmSync(d, { recursive: true, force: true }); fs.mkdirSync(d, { recursive: true }); }
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", [
  "--headless=new", "--remote-debugging-port=0", `--user-data-dir=${prof}`, "--hide-scrollbars", "--mute-audio",
  "--no-first-run", "--no-default-browser-check", "--disable-extensions", `--window-size=${V.w},${V.h}`, "about:blank"], { stdio: "ignore" });
const kill = () => { try { process.kill(chrome.pid); } catch {} };
process.on("exit", kill);
setTimeout(() => { console.error("watchdog timeout"); kill(); process.exit(2); }, 100000);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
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

await send("Page.enable"); await send("Runtime.enable"); await send("Network.enable");
await send("Network.setCacheDisabled", { cacheDisabled: true });
await send("Emulation.setDeviceMetricsOverride", { width: V.w, height: V.h, deviceScaleFactor: V.dsf, mobile: V.mobile });
if (V.mobile) await send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
const errs = []; handlers["Runtime.exceptionThrown"] = (p) => errs.push(String(p.exceptionDetails.exception?.description || p.exceptionDetails.text).slice(0, 160));
// layout shifts + rAF frame timing, from the first byte
await send("Page.addScriptToEvaluateOnNewDocument", { source: `
  window.__ls = []; window.__fr = [];
  try { new PerformanceObserver((l) => l.getEntries().forEach((e) => { if (!e.hadRecentInput) __ls.push({ t: Math.round(e.startTime), v: e.value, src: (e.sources || []).map((s) => s.node ? (s.node.className || s.node.nodeName) + "" : "?").slice(0, 3) }); })).observe({ type: "layout-shift", buffered: true }); } catch (e) {}
  (function f(t) { __fr.push(t); requestAnimationFrame(f); })(0);` });
const shots = [];
handlers["Page.screencastFrame"] = (p) => {
  const f = path.join(frames, String(shots.length).padStart(5, "0") + ".jpg");
  fs.writeFileSync(f, Buffer.from(p.data, "base64")); shots.push([f, p.metadata.timestamp]);
  send("Page.screencastFrameAck", { sessionId: p.sessionId }).catch(() => {});
};
const rafStats = (a) => { const g = a.slice(1).map((t, i) => t - a[i]).filter((x) => x > 0); const span = g.reduce((s, x) => s + x, 0) / 1000; return { fps: +(g.length / span).toFixed(1), longOver50: g.filter((x) => x > 50).length, worstMs: Math.round(Math.max(...g)) }; };

if (mode === "probe") {
  // a realistic first visit: ~12 Mbit/s, 120 ms RTT, cold cache
  await send("Network.emulateNetworkConditions", { offline: false, latency: 120, downloadThroughput: 1.5e6, uploadThroughput: 4e5 });
  fs.mkdirSync(out, { recursive: true });
  await send("Page.startScreencast", { format: "jpeg", quality: 92, maxWidth: V.w * V.dsf, maxHeight: V.h * V.dsf, everyNthFrame: 1 });
  await sleep(300); shots.length = 0;
  const tNav = Date.now() / 1000;
  await send("Page.navigate", { url: pageUrl });
  await sleep(3200);
  await send("Page.stopScreencast");
  const ls = await evalJs("__ls"), fonts = await evalJs("[...document.fonts].filter(f=>f.status==='loaded').map(f=>f.family)");
  const cls3 = ls.filter((e) => e.t < 3000).reduce((s, e) => s + e.v, 0);
  // sample every 100 ms, 0..1500 ms after navigation (the frame on screen at that moment)
  const samples = [];
  for (let t = 0; t <= 1500; t += 100) { let f = null; for (const s of shots) if (s[1] - tNav <= t / 1000) f = s[0]; samples.push([t, f]); }
  const gray = (f) => f ? execFileSync("ffmpeg", ["-hide_banner", "-loglevel", "error", "-i", f, "-vf", "scale=160:-2,format=gray", "-f", "rawvideo", "-"]) : null;
  const G = samples.map(([t, f]) => [t, f, gray(f)]);
  const rows = []; let prev = null;
  G.forEach(([t, f, g], i) => {
    const c = path.join(out, `f${String(t).padStart(4, "0")}.jpg`); if (f) fs.copyFileSync(f, c);
    let all = null, top = null;
    if (g && prev) { let s = 0, st = 0, nt = 0; const W = 160, n = Math.min(g.length, prev.length), H = n / W; for (let k = 0; k < n; k++) { const d = Math.abs(g[k] - prev[k]); s += d; if (k / W < H * 0.45) { st += d; nt++; } } all = +(s / n).toFixed(2); top = +(st / nt).toFixed(2); }
    rows.push({ t, painted: !!f, diffAll: all, diffTop45: top }); prev = g || prev;
  });
  const have = samples.filter((s) => s[1]).map((s) => s[1]);
  if (have.length) execFileSync("ffmpeg", ["-hide_banner", "-loglevel", "error", "-y", ...have.flatMap((f) => ["-i", f]), "-filter_complex",
    have.map((_, i) => `[${i}]scale=360:-2[v${i}]`).join(";") + ";" + have.map((_, i) => `[v${i}]`).join("") + `xstack=inputs=${have.length}:layout=${have.map((_, i) => `${(i % 4) ? Array.from({ length: i % 4 }, () => "w0").join("+") : "0"}_${Math.floor(i / 4) ? Array.from({ length: Math.floor(i / 4) }, () => "h0").join("+") : "0"}`).join("|")}:fill=black`,
    path.join(out, "sheet.jpg")]);
  console.log(JSON.stringify({ dev, cls3s: +cls3.toFixed(4), shifts: ls.slice(0, 6), frames: rows, fonts: [...new Set(fonts)], errs }, null, 0));
} else if (mode === "eval") {
  const loaded = new Promise((r) => (handlers["Page.loadEventFired"] = r));
  await send("Page.navigate", { url: pageUrl }); await loaded; await sleep(800);
  console.log(JSON.stringify(await evalJs(process.env.EXPR)));
} else if (mode === "check") {
  // behaviour: plays, rail jumps, pause holds, offscreen pauses, loops after the end; reduced motion holds still
  if (process.env.REDUCE) await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
  const loaded = new Promise((r) => (handlers["Page.loadEventFired"] = r));
  await send("Page.navigate", { url: pageUrl }); await loaded;
  const T = () => evalJs("+__X.T().toFixed(2)"), r = {};
  await sleep(300); r.t300 = await T(); await sleep(2500); r.t2800 = await T();
  await evalJs("document.querySelectorAll('.rail button')[2].click()"); await sleep(700); r.afterRail3 = await T(); r.scene2t0 = await evalJs("+__X.scenes[2].t0.toFixed(2)");
  r.railCurrent = await evalJs("document.querySelector('.rail button[aria-current]')?.textContent");
  await evalJs("document.querySelector('.xpp').click()"); await sleep(100); const p0 = await T(); await sleep(1200); r.pausedDelta = +((await T()) - p0).toFixed(3);
  r.ppLabel = await evalJs("document.querySelector('.xpp').getAttribute('aria-label')");
  await evalJs("document.querySelector('.xpp').click()"); await sleep(400);
  await evalJs("window.scrollTo(0, innerHeight * 2.5)"); await sleep(300); const o0 = await T(); await sleep(1200); r.offscreenDelta = +((await T()) - o0).toFixed(3);
  await evalJs("window.scrollTo(0, 0)"); await sleep(300);
  await evalJs("__X.seek(__X.total - 0.4)"); await sleep(6500); r.afterLoop = await T();
  r.wide = await evalJs("(() => { const W = document.documentElement.clientWidth, o = []; document.querySelectorAll('body *').forEach((e) => { const b = e.getBoundingClientRect(); if (b.right > W + 1 && !e.closest('table') && !e.closest('.pane') && o.length < 12) o.push((e.className || e.tagName) + ':' + Math.round(b.right)); }); return { W, sw: document.documentElement.scrollWidth, o }; })()");
  r.scrollY = await evalJs("scrollY"); r.storyH = await evalJs("document.getElementById('story').offsetHeight"); r.vh = await evalJs("innerHeight");
  console.log(JSON.stringify({ dev, reduce: !!process.env.REDUCE, ...r, errs }));
} else {
  await send("Page.startScreencast", { format: "jpeg", quality: 88, maxWidth: V.w * V.dsf, maxHeight: V.h * V.dsf, everyNthFrame: 1 });
  const loaded = new Promise((r) => (handlers["Page.loadEventFired"] = r));
  await send("Page.navigate", { url: pageUrl }); await loaded;
  shots.length = 0; await evalJs("__fr.length = 0");
  await sleep(8000);
  const film = rafStats(await evalJs("__fr.slice()")); await evalJs("__fr.length = 0");
  const t0 = Date.now(); let n = 0;
  const atEnd = () => evalJs("Math.ceil(scrollY + innerHeight) >= document.documentElement.scrollHeight - 2");
  if (!V.mobile) {
    // a trackpad-ish flick train: small deltas every frame, ~2.6 s, then keep rolling until the bottom
    while (Date.now() - t0 < 9000 && !(await atEnd())) {
      const k = n++, dy = 40 + 30 * Math.sin(Math.min(1, k / 60) * Math.PI);
      await send("Input.dispatchMouseEvent", { type: "mouseWheel", x: V.w / 2, y: V.h / 2, deltaX: 0, deltaY: dy, pointerType: "mouse" });
      await sleep(16);
    }
  } else {
    while (Date.now() - t0 < 16000 && !(await atEnd())) {
      await send("Input.synthesizeScrollGesture", { x: V.w / 2, y: V.h * 0.75, yDistance: -900, speed: 2600, gestureSourceType: "touch", repeatCount: 1 }); n++;
    }
  }
  const scrollMs = Date.now() - t0; await sleep(700);
  const scroll = rafStats(await evalJs("__fr.slice()"));
  const fin = await evalJs("({y: scrollY, max: document.documentElement.scrollHeight - innerHeight, storyH: document.getElementById('story').offsetHeight, iw: innerWidth, vv: visualViewport.scale})");
  await send("Page.stopScreencast"); try { await send("Browser.close"); } catch {} kill();
  const lines = ["ffconcat version 1.0"];
  for (let i = 0; i < shots.length; i++) { const d = i + 1 < shots.length ? shots[i + 1][1] - shots[i][1] : 0.1; lines.push(`file '${shots[i][0]}'`, `duration ${Math.max(0.001, d).toFixed(4)}`); }
  lines.push(`file '${shots[shots.length - 1][0]}'`);
  const lf = path.join(frames, "list.ffconcat"); fs.writeFileSync(lf, lines.join("\n"));
  execFileSync("ffmpeg", ["-hide_banner", "-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i", lf,
    "-vf", "fps=30,scale=trunc(iw/2)*2:trunc(ih/2)*2,format=yuv420p", "-c:v", "libx264", "-preset", "veryfast", "-crf", "21", "-movflags", "+faststart", out]);
  const span = shots[shots.length - 1][1] - shots[0][1], gaps = shots.slice(1).map((s, i) => s[1] - shots[i][1]);
  console.log(JSON.stringify({ dev, film8s: film, scroll, scrollEvents: n, scrollMs, fin, screencast: { frames: shots.length, s: +span.toFixed(1), fps: +(shots.length / span).toFixed(1), gapsOver50: gaps.filter((g) => g > 0.05).length }, errs }));
}
process.exit(0);
