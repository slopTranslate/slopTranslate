// Stills of option X at given timeline times (seconds), via headless Chrome + CDP. Usage:
//   node shoot.mjs <desktop|phone> <outDir> <t1,t2,...|page:y1,y2> [scratchDir]
// PAGE=<path/to/index.html> picks the page (default: ../index.html), e.g. PAGE=site/index.html for the live site.
// Times are story timeline seconds (window.__X); "page:" values are absolute scrollY in px after the story.
import { spawn } from "node:child_process";
import fs from "node:fs"; import path from "node:path"; import url from "node:url";
const [dev, outDir, list, scratch = "/tmp"] = process.argv.slice(2);
const here = path.dirname(url.fileURLToPath(import.meta.url));
const page = url.pathToFileURL(process.env.PAGE ? path.resolve(process.env.PAGE) : path.join(here, "..", "index.html")).href + "?noauto&nosmooth" + (process.env.QS || "");
const V = dev === "phone" ? { w: 390, h: 844, dsf: 2, mobile: true } : { w: 1440, h: 900, dsf: 1, mobile: false };
const prof = path.join(scratch, `prof-xshoot-${dev}`); fs.rmSync(prof, { recursive: true, force: true }); fs.mkdirSync(prof, { recursive: true }); fs.mkdirSync(outDir, { recursive: true });
const chrome = spawn("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${prof}`, "--hide-scrollbars", "--mute-audio", "--no-first-run", "--disable-extensions", `--window-size=${V.w},${V.h}`, "--allow-file-access-from-files", "about:blank"], { stdio: "ignore" });
const kill = () => { try { process.kill(chrome.pid); } catch {} }; process.on("exit", kill);
setTimeout(() => { console.error("watchdog"); kill(); process.exit(2); }, 90000);
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
let port; for (let i = 0; i < 100 && !port; i++) { await sleep(100); try { port = fs.readFileSync(path.join(prof, "DevToolsActivePort"), "utf8").split("\n")[0]; } catch {} }
const tl = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
const ws = new WebSocket(tl.find((t) => t.type === "page").webSocketDebuggerUrl); await new Promise((r) => ws.addEventListener("open", r));
let id = 0; const pend = new Map(), H = {};
ws.addEventListener("message", (ev) => { const m = JSON.parse(ev.data); if (m.id && pend.has(m.id)) { const p = pend.get(m.id); pend.delete(m.id); m.error ? p.rej(new Error(JSON.stringify(m.error))) : p.res(m.result); } else if (m.method && H[m.method]) H[m.method](m.params); });
const send = (method, params = {}) => new Promise((res, rej) => { const i = ++id; pend.set(i, { res, rej }); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async (e) => (await send("Runtime.evaluate", { expression: e, awaitPromise: true, returnByValue: true })).result.value;
const errs = []; H["Runtime.exceptionThrown"] = (p) => errs.push(p.exceptionDetails.exception?.description || p.exceptionDetails.text);
H["Runtime.consoleAPICalled"] = (p) => { if (p.type === "warning" || p.type === "error") errs.push(p.args.map((a) => a.value).join(" ")); };
await send("Page.enable"); await send("Runtime.enable");
await send("Emulation.setDeviceMetricsOverride", { width: V.w, height: V.h, deviceScaleFactor: V.dsf, mobile: V.mobile });
if (process.env.REDUCE) await send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-reduced-motion", value: "reduce" }] });
if (process.env.NOJS) await send("Emulation.setScriptExecutionDisabled", { value: true });
const loaded = new Promise((r) => (H["Page.loadEventFired"] = r)); await send("Page.navigate", { url: page }); await loaded;
if (!process.env.NOJS) for (let i = 0; i < 50; i++) { if (await ev("!!(window.__X&&__X.ready)")) break; await sleep(100); }
const info = process.env.NOJS ? {} : await ev("({site: (r=>[r.x,r.y,r.width,r.height].map(Math.round))(document.querySelector('.site').getBoundingClientRect()), total: __X.total, scenes: __X.scenes.map(s=>[s.app, +s.t0.toFixed(2), +s.end.toFixed(2)]), end: __X.end})");
const isPage = list.startsWith("page:"); const vals = (isPage ? list.slice(5) : list).split(",").map(Number);
for (const v of vals) {
  if (isPage) await ev(`scrollTo(0, ${v})`); else await ev(`scrollTo(0, __X.scrollFor(${v}))`);
  await sleep(isPage ? 1400 : 260);
  const shot = await send("Page.captureScreenshot", { format: "png" });
  fs.writeFileSync(path.join(outDir, `${dev}-${isPage ? "p" + v : "t" + v.toFixed(2)}.png`), Buffer.from(shot.data, "base64"));
}
console.log(JSON.stringify({ info, errs: errs.slice(0, 8), docH: await ev("document.documentElement.scrollHeight").catch(() => 0) }));
try { await send("Browser.close"); } catch {} kill(); process.exit(0);
