// Divider test + recording for the hero (headless Chrome over CDP).
//   node dv.mjs <url> <desktop|phone> <out.mp4> <scratchDir>
// ~25 s: entry sweep, a real drag (mouse on desktop, touch on phone), the film's reveal, then a jump near the end so the loop back plays.
// Prints JSON: drag follow error, scrollX during drag, hold + resume, keyboard aria values, rAF stats, JS errors.
import { spawn, execFileSync } from "node:child_process";
import fs from "node:fs"; import path from "node:path";
const [pageUrl, dev, out, scratch] = process.argv.slice(2);
const V = dev === "phone" ? { w: 390, h: 844, dsf: 2, mobile: true } : { w: 1440, h: 900, dsf: 1, mobile: false };
const prof = path.join(scratch, `prof-dv-${dev}`), frames = path.join(scratch, `frames-dv-${dev}`);
for (const d of [prof, frames]) { fs.rmSync(d, { recursive: true, force: true }); fs.mkdirSync(d, { recursive: true }); }
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${prof}`, "--hide-scrollbars", "--mute-audio", "--no-first-run", "--no-default-browser-check", "--disable-extensions", `--window-size=${V.w},${V.h}`, "about:blank"], { stdio: "ignore" });
const kill = () => { try { process.kill(chrome.pid); } catch {} }; process.on("exit", kill);
setTimeout(() => { console.error("watchdog"); kill(); process.exit(2); }, 110000);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let port; for (let i = 0; i < 100 && !port; i++) { await sleep(100); try { port = fs.readFileSync(path.join(prof, "DevToolsActivePort"), "utf8").split("\n")[0]; } catch {} }
const tl = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const ws = new WebSocket(tl.find((t) => t.type === "page").webSocketDebuggerUrl); await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const pend = new Map(), H = {};
ws.addEventListener("message", (ev) => { const m = JSON.parse(ev.data); if (m.id && pend.has(m.id)) { const p = pend.get(m.id); pend.delete(m.id); m.error ? p.rej(new Error(JSON.stringify(m.error))) : p.res(m.result); } else if (m.method && H[m.method]) H[m.method](m.params); });
const send = (method, params = {}) => new Promise((res, rej) => { const i = ++id; pend.set(i, { res, rej }); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (e) => (await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true })).result.value;
const errs = []; H["Runtime.exceptionThrown"] = (p) => errs.push(p.exceptionDetails.exception?.description || p.exceptionDetails.text);
await send("Page.enable"); await send("Runtime.enable");
await send("Emulation.setDeviceMetricsOverride", { width: V.w, height: V.h, deviceScaleFactor: V.dsf, mobile: V.mobile });
if (V.mobile) await send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 5 });
if (process.env.REDUCE) await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
await send("Page.addScriptToEvaluateOnNewDocument", { source: "window.__fr=[];(function f(t){__fr.push(t);requestAnimationFrame(f)})(0);" });
const shots = [];
H["Page.screencastFrame"] = (p) => { const f = path.join(frames, String(shots.length).padStart(5, "0") + ".jpg"); fs.writeFileSync(f, Buffer.from(p.data, "base64")); shots.push([f, p.metadata.timestamp]); send("Page.screencastFrameAck", { sessionId: p.sessionId }).catch(() => {}); };
await send("Page.startScreencast", { format: "jpeg", quality: 88, maxWidth: V.w * V.dsf, maxHeight: V.h * V.dsf, everyNthFrame: 1 });
const loaded = new Promise((r) => (H["Page.loadEventFired"] = r)); await send("Page.navigate", { url: pageUrl }); await loaded;
const t0 = Date.now(), at = (s) => sleep(Math.max(0, t0 + s * 1000 - Date.now()));
const R = {};
const geo = () => ev("(()=>{const s=document.querySelector('.site').getBoundingClientRect(),h=document.querySelector('.dvh').getBoundingClientRect();return {sx:s.left,sw:s.width,sy:s.top,sh:s.height,hx:h.left+h.width/2,hy:h.top+h.height/2}})()");
const st = () => ev("({pos:+__X.divider().pos.toFixed(3),on:__X.divider().on,sx:scrollX,sy:scrollY,aria:+document.querySelector('.dvh').getAttribute('aria-valuenow'),T:+__X.T().toFixed(2)})");
R.first = await st();
await at(process.env.QUICK ? 1.5 : 4.6);
// a drag: from the handle to 22%, then to 78%, sampling how well the divider follows
const g = await geo(); R.handleAt = g; const errsF = []; let maxSX = 0;
const path1 = []; for (let i = 0; i <= 24; i++) path1.push(g.hx + ((g.sx + g.sw * 0.22) - g.hx) * (i / 24)); for (let i = 1; i <= 36; i++) path1.push(g.sx + g.sw * (0.22 + 0.56 * i / 36));
if (!V.mobile) {
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: g.hx, y: g.hy });
  await send("Input.dispatchMouseEvent", { type: "mousePressed", x: g.hx, y: g.hy, button: "left", clickCount: 1, buttons: 1 });
  for (const x of path1) { await send("Input.dispatchMouseEvent", { type: "mouseMoved", x, y: g.hy + 3, button: "left", buttons: 1 }); await sleep(28); const s = await st(); errsF.push(Math.abs(s.pos - (x - g.sx) / g.sw)); maxSX = Math.max(maxSX, Math.abs(s.sx)); }
  await send("Input.dispatchMouseEvent", { type: "mouseReleased", x: path1.at(-1), y: g.hy + 3, button: "left", clickCount: 1 });
  await send("Input.dispatchMouseEvent", { type: "mouseMoved", x: 4, y: 4 }); // leave the preview
} else {
  await send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ x: g.hx, y: g.hy }] });
  for (const x of path1) { await send("Input.dispatchTouchEvent", { type: "touchMove", touchPoints: [{ x, y: g.hy + 2 }] }); await sleep(28); const s = await st(); errsF.push(Math.abs(s.pos - (x - g.sx) / g.sw)); maxSX = Math.max(maxSX, Math.abs(s.sx)); }
  await send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
}
R.drag = { samples: errsF.length, maxFollowErr: +Math.max(...errsF).toFixed(3), meanFollowErr: +(errsF.reduce((a, b) => a + b, 0) / errsF.length).toFixed(4), maxScrollX: maxSX };
R.afterRelease = await st();
if (process.env.QUICK) {
  if (V.mobile) { await send("Input.synthesizeScrollGesture", { x: g.sx + g.sw / 2, y: g.sy + g.sh * 0.6, yDistance: -300, xDistance: 0, speed: 1200, gestureSourceType: "touch" }); await sleep(500); R.afterVerticalSwipeOnPreview = await st(); }
  R.rmClass = await ev("document.documentElement.className"); console.log(JSON.stringify({ dev, ...R, errs })); kill(); process.exit(0);
} await sleep(2000); R.held2s = await st(); await sleep(3200); R.resumed = await st();
// the film's reveal plays (T ~ 12-15.4); then jump close to the end so the loop back to the 50% split shows
await at(17.6); R.revealSettled = await st();
await ev("__X.seek(__X.total - 0.25)");
await at(26.5); R.loopedBack = await st();
// keyboard: focus the slider, press arrows
await ev("document.querySelector('.dvh').focus()");
const key = async (k, code) => { await send("Input.dispatchKeyEvent", { type: "rawKeyDown", key: k, code: k, windowsVirtualKeyCode: code }); await send("Input.dispatchKeyEvent", { type: "keyUp", key: k, code: k, windowsVirtualKeyCode: code }); await sleep(120); };
R.kbStart = await st(); await key("ArrowLeft", 37); await key("ArrowLeft", 37); R.kbLeft2 = await st(); await key("ArrowRight", 39); R.kbRight1 = await st(); await key("End", 35); R.kbEnd = await st();
R.focused = await ev("document.activeElement.className");
await send("Page.stopScreencast");
R.raf = await ev("(()=>{const a=__fr.filter(x=>x>0),g=a.slice(1).map((t,i)=>t-a[i]);return {fps:+(g.length/(g.reduce((s,x)=>s+x,0)/1000)).toFixed(1),over50:g.filter(x=>x>50).length}})()");
try { await send("Browser.close"); } catch {} kill();
const lines = ["ffconcat version 1.0"]; const end = shots.findIndex((s) => s[1] - shots[0][1] > 26.6); const use = end > 0 ? shots.slice(0, end) : shots;
for (let i = 0; i < use.length; i++) { const d = i + 1 < use.length ? use[i + 1][1] - use[i][1] : 0.1; lines.push(`file '${use[i][0]}'`, `duration ${Math.max(0.001, d).toFixed(4)}`); }
lines.push(`file '${use.at(-1)[0]}'`); const lf = path.join(frames, "list.ffconcat"); fs.writeFileSync(lf, lines.join("\n"));
execFileSync("ffmpeg", ["-hide_banner", "-loglevel", "error", "-y", "-f", "concat", "-safe", "0", "-i", lf, "-vf", "fps=30,scale=trunc(iw/2)*2:trunc(ih/2)*2,format=yuv420p", "-c:v", "libx264", "-preset", "veryfast", "-crf", "21", "-movflags", "+faststart", out]);
const span = use.at(-1)[1] - use[0][1], gaps = use.slice(1).map((s, i) => s[1] - use[i][1]);
console.log(JSON.stringify({ dev, ...R, screencast: { frames: use.length, s: +span.toFixed(1), fps: +(use.length / span).toFixed(1), gapsOver50: gaps.filter((x) => x > 0.05).length }, errs }));
process.exit(0);
