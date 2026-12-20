// Renders the Cursor preview pane's two states as standalone pages, straight from the live x.js / x.css,
// so `impeccable detect` judges exactly what ships. Run: node site/lab/fixtures/build.mjs
// before.html: the AI-slop TaskFlow hero. after.html: the crafted one, in its end state (accent on).
import fs from "node:fs"; import path from "node:path"; import url from "node:url"; import vm from "node:vm";
const here = path.dirname(url.fileURLToPath(import.meta.url)), site = path.join(here, "..", "..");
const js = fs.readFileSync(path.join(site, "x.js"), "utf8"), css = fs.readFileSync(path.join(site, "x.css"), "utf8");
const cut = (s, a, b) => { const i = s.indexOf(a), j = s.indexOf(b, i); if (i < 0 || j < 0) throw new Error(`markers ${a} / ${b} missing`); return s.slice(i, j); };
const ctx = {}; vm.runInNewContext(cut(js, "// fixture:begin", "// fixture:end") + "; this.SLOP = SLOP; this.CLEAN = CLEAN;", ctx);
const rel = (s) => s.replace(/url\("vendor\//g, 'url("../../vendor/');
const beforeCss = rel(cut(css, "/* fixture:before", "/* fixture:after")), afterCss = rel(cut(css, "/* fixture:after", "/* fixture:end */"));
const [W, H] = [786, 586]; // the pane's size on a 1440x900 screen
const page = (title, head, body, bg) => `<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>${title}</title>
<style>
${head}
body { margin: 0; min-height: 100vh; display: grid; place-items: center; background: #151515; }
.site { position: relative; width: ${W}px; height: ${H}px; overflow: hidden; border-radius: 10px; background: ${bg}; }
.site > * { position: absolute; inset: 0; }
</style></head>
<body><main class="site">${body}</main></body></html>
`;
const inter = '@font-face { font-family: "InterX"; src: url("../../vendor/InterVariable.woff2") format("woff2"); font-weight: 100 900; }\n';
fs.writeFileSync(path.join(here, "before.html"), page("TaskFlow, before", inter + beforeCss, ctx.SLOP, "#1d1046"));
// end state of the morph: the page and its accent are fully in
fs.writeFileSync(path.join(here, "after.html"), page("TaskFlow, after", afterCss + ".clean, .clean .acc { opacity: 1; }\n", ctx.CLEAN, "#0c0c0d"));
console.log("fixtures written:", ["before.html", "after.html"].map((f) => path.join(here, f)).join(" "));
