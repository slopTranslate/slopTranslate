/* Option X, "One shot". A one-viewport hero film: one pill carries every transition.
   render(T) is a pure function of the timeline T (seconds at 1x). T runs on the clock while the hero is in view;
   the page itself always scrolls natively (no scroll scrubbing, the script never moves the page).
   Only transform, opacity, filter and clip-path are animated. No dependencies. */
(function () {
  "use strict";
  var root = document.documentElement, story = document.getElementById("story");
  if (!story) return;
  var RM = root.classList.contains("rm"), QS = new URLSearchParams(location.search);

  // ---------- math
  function cl(x, a, b) { return x < a ? a : x > b ? b : x; }
  function seg(t, a, d) { return d <= 0 ? (t >= a ? 1 : 0) : cl((t - a) / d, 0, 1); }
  function mix(a, b, k) { return a + (b - a) * k; }
  function bell(t) { t = cl(t, 0, 1); return Math.sin(Math.PI * t); }
  function frac(x) { return x - Math.floor(x); }
  var E = {
    io: function (t) { return t < .5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2; },
    o3: function (t) { return 1 - Math.pow(1 - t, 3); },
    o5: function (t) { return 1 - Math.pow(1 - t, 5); },
    i2: function (t) { return t * t; },
    back: function (t) { var c = 1.7; return 1 + (c + 1) * Math.pow(t - 1, 3) + c * Math.pow(t - 1, 2); },
    expo: function (t) { return t >= 1 ? 1 : 1 - Math.pow(2, -10 * t); }
  };
  // style writes only when the value changed
  var REG = [];
  function S(el, p, v) { var c = el.__c; if (!c) { c = el.__c = {}; REG.push(el); } if (c[p] !== v) { c[p] = v; el.style[p] = v; } }
  function op(el, v) { S(el, "opacity", v <= 0.001 ? "0" : v >= 0.999 ? "1" : v.toFixed(3)); }
  function blur(el, px) { S(el, "filter", px < 0.05 ? "none" : "blur(" + px.toFixed(2) + "px)"); }
  function tf(el, x, y, sx, sy, rot) {
    var s = "translate3d(" + x.toFixed(2) + "px," + y.toFixed(2) + "px,0)";
    if (sy === undefined) sy = sx;
    if (sx !== undefined && (Math.abs(sx - 1) > 1e-4 || Math.abs(sy - 1) > 1e-4)) s += " scale(" + sx.toFixed(4) + "," + sy.toFixed(4) + ")";
    if (rot) s += " rotate(" + rot.toFixed(2) + "deg)";
    S(el, "transform", s);
  }
  function el(tag, cls, html) { var e = document.createElement(tag); if (cls) e.className = cls; if (html != null) e.innerHTML = html; return e; }
  function esc(s) { return s.replace(/&/g, "&amp;").replace(/</g, "&lt;"); }
  function norm(w) { return w.toLowerCase().replace(/[^a-z0-9]/g, ""); }

  // ---------- content: verbatim from evals/round2-runs/final-up.jsonl (cases 1, 23, 16, 19, 21)
  var SC = [
    { app: "Cursor", n: 1, ms: 797,
      said: "ok so the hero section looks kinda cheap honestly, like, make it feel more premium, more like linear or something, and the buttons are kind of all over the place",
      slop: ["ok so", "kinda", "honestly, like,", "or something", "kind of"],
      prompt: "Redesign the hero section to feel premium and in the spirit of Linear, using restraint, generous whitespace, considered typography, and a single accent color. Align the buttons into a clear hierarchy with one primary and one secondary style, shared size, and grid\u2011aligned placement. Keep the existing content and functionality unchanged. Check it in the browser at phone and desktop width before you call it done.",
      terms: ["restraint", "generous whitespace", "considered typography", "single accent color"] },
    { app: "Roblox Studio", n: 23, ms: 259,
      said: "yo chat look at this, the sword is so bad bro, like when I hit the guy nothing happens, make it feel like a real game, like actually good, it's so bad",
      slop: ["yo chat", "look at this", "so bad", "bro", "like", "like actually", "it's so bad"],
      prompt: "My sword hits register nothing. Make combat feel impactful using the usual game\u2011feel tools that fit: hit\u2011stop, a hit flash on the target, knockback, a punchy hit sound, a clear swing animation, a small camera shake. Leave all other sword behavior unchanged. Test it in Play mode, with two players when it\u2019s multiplayer, before you call it done.",
      terms: ["hit\u2011stop", "hit flash", "knockback", "camera shake"] },
    { app: "Midjourney", n: 16, ms: 471,
      said: "a cozy coffee shop like at night, rainy outside, kinda moody, warm lights, for my desktop wallpaper",
      slop: ["like", "kinda"],
      prompt: "A cozy coffee shop interior at night with rain streaking the windows, warm glowing lights casting soft shadows, a moody low\u2011key atmosphere, and a view of the wet street outside; composition centered for a wide desktop wallpaper \u2013ar 16:9",
      terms: ["rain streaking the windows", "low\u2011key atmosphere", "\u2013ar 16:9"] },
    { app: "Suno", n: 19, ms: 281,
      said: "make a chill lofi beat for studying, kinda sad but cozy, rain sounds maybe, no vocals",
      slop: ["kinda", "maybe"],
      prompt: "lo-fi hip hop, melancholic, warm keys, soft brushed drums, rain ambience, instrumental, laid-back",
      terms: ["melancholic", "warm keys", "soft brushed drums", "instrumental"] },
    { app: "Slack", n: 21, ms: 280,
      said: "hey um tell Sam that the demo is moved to Thursday at 3, and he should bring the new build, thanks",
      slop: ["um"],
      prompt: "Hey Sam, the demo has been moved to Thursday at 3. Please bring the new build. Thanks.",
      terms: [] }
  ];

  // ---------- tokenising the said line: a filler swallows the space that would be left behind
  function tokenize(sc) {
    var t = sc.said, pos = 0, R = [];
    sc.slop.forEach(function (ph) {
      var a = t.indexOf(ph, pos); if (a < 0) throw new Error("slop not found: " + ph);
      R.push([a, a + ph.length]); pos = a + ph.length;
    });
    R.forEach(function (r, i) {
      var a = r[0], e = r[1], adj = i > 0 && R[i - 1][1] === a;
      if (t[e] === ",") { if (!adj && a > 0 && t[a - 1] === " ") a -= 1; else { e += 1; if (t[e] === " ") e += 1; } }
      else if (t[e] === " ") e += 1;
      r[0] = a; r[1] = e;
    });
    var toks = [], p = 0;
    function plain(str) {
      var m, re = /(\s*)(\S+)(\s*)/g;
      while ((m = re.exec(str))) { if (m[1]) toks.push({ ws: m[1] }); toks.push({ word: m[2], trail: m[3] }); }
    }
    R.forEach(function (r) {
      if (r[0] > p) plain(t.slice(p, r[0]));
      var s = t.slice(r[0], r[1]), m = /^(\s*)(.*?)(\s*)$/.exec(s);
      toks.push({ word: m[2], lead: m[1], trail: m[3], slop: true }); p = r[1];
    });
    if (p < t.length) plain(t.slice(p));
    var back = toks.map(function (k) { return k.ws || ((k.lead || "") + k.word + (k.trail || "")); }).join("");
    if (back !== t) console.warn("tokenize mismatch", sc.n);
    return toks;
  }
  function promptToks(sc) {
    var t = sc.prompt, out = [], m, re = /(\S+)(\s*)/g, ranges = sc.terms.map(function (x) { var a = t.indexOf(x); return [a, a + x.length]; });
    while ((m = re.exec(t))) {
      var a = m.index, term = -1;
      ranges.forEach(function (r, i) { if (a >= r[0] && a < r[1]) term = i; });
      out.push({ word: m[1], trail: m[2], term: term });
    }
    return out;
  }

  // ---------- timing (seconds at 1x). Scene 1 is the long one; the next four are about three beats each.
  var END = {}, TOTAL = 0;
  function plan() {
    var T = 0;
    SC.forEach(function (s, i) {
      var first = i === 0, n = s.tok.filter(function (k) { return k.word; }).length, L = {}, k = first ? 1 : 0.56;
      if (first) { L.dot = 1.0; L.cap = 1.22; L.panel = 1.55; L.w0 = 1.9; L.dt = 0.14; }
      else { L.cap = 0.1; L.panel = 0.62; L.w0 = 0.95; L.dt = 0.062; }
      L.w1 = L.w0 + n * L.dt; L.rel = L.w1 + 0.15;
      L.strike = L.rel + 0.02; L.drip = L.rel + 0.42 * k; L.dripD = 1.15 * k;
      L.close = L.drip + L.dripD * 0.7; L.closeD = 0.55 * k;
      L.card = L.close + L.closeD * 0.75; L.cardD = (first ? 0.7 : 0.85) * k;
      L.fly = L.card + (first ? 0.08 : -0.04); L.flyD = 0.8 * k; L.flySpread = 0.42 * k;
      L.mat = L.card + 0.42 * k; L.matD = 1.1 * k;
      L.terms = L.mat + L.matD - 0.25 * k; L.termsD = 0.85 * k;
      L.paste = L.terms + L.termsD + (first ? 0.45 : 0.25); L.pasteD = first ? 0.8 : 0.5;
      L.res = L.paste + L.pasteD + (first ? 0.1 : 0); L.resD = [4.6, 1.9, 1.6, 1.4, 1.2][i];
      L.end = L.res + L.resD + (first ? 0.9 : 0.5);
      s.L = L; s.t0 = T; T += L.end;
    });
    END.t0 = T; END.d = 3.9; TOTAL = T + END.d;
  }

  // ---------- scene 1 preview pane: the two states of the TaskFlow hero
  // fixture:begin  (site/lab/fixtures/build.mjs renders SLOP and CLEAN standalone for the slop detector; keep them plain strings)
  // SLOP is the landing page every AI builder ships, with every tell on purpose. CLEAN is the same hero after the translated prompt.
  // Elements with the same data-k morph into each other; .pop elements are stripped off; .fin elements only exist after.
  var SLOP = '<div class="slop"><div class="sbg"><i class="cgrid"></i></div><div class="halo"></div>' +
    '<div class="nav-s"><b data-k="n"><i class="lg"></i>TaskFlow<sup>AI</sup></b><span data-k="l"><u>Features</u><u>Pricing</u><u>Docs</u><u>Blog</u></span><span class="pop nb">Sign up free</span></div>' +
    '<div class="hero-s"><span class="pop chip">\u2728 Introducing TaskFlow AI <em>\u2192</em></span>' +
    '<h1 data-k="h" class="h-s"><span>Supercharge Your Workflow with AI\u2011Powered Productivity</span></h1>' +
    '<p data-k="s" class="s-s">Unlock seamless collaboration and unleash your team\u2019s full potential.</p>' +
    '<div class="bt-s"><span data-k="b1" class="b1s">Get Started Free \ud83d\ude80</span><span data-k="b2" class="b2s">\u25b6 Watch Demo</span><span class="pop b3s">Learn more \u2192</span></div>' +
    '<div class="pop st-s"><span class="lv"><i class="live"></i>Live</span><span><b>10x</b> faster</span><span><b>99.9%</b> uptime</span><span><b>50k+</b> teams</span></div></div>' +
    '<div class="cards">' +
    '<div data-k="r1" class="cd"><i class="pop tile">\ud83d\ude80</i><h3>Lightning Fast</h3><p>Blazing\u2011fast performance that scales with your team.</p></div>' +
    '<div data-k="r2" class="cd"><i class="pop tile">\u26a1</i><h3>AI\u2011Powered Insights</h3><p>Smart automation that works while you sleep.</p></div>' +
    '<div data-k="r3" class="cd"><i class="pop tile">\ud83d\udd12</i><h3>Enterprise Security</h3><p>Bank\u2011grade encryption keeps your data safe.</p></div>' +
    '</div></div>';
  var ST = {
    prog: '<svg class="st on" viewBox="0 0 14 14" aria-label="In progress"><circle cx="7" cy="7" r="5.6" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M7 3.6a3.4 3.4 0 0 1 0 6.8z" fill="currentColor"/></svg>',
    todo: '<svg class="st" viewBox="0 0 14 14" aria-label="Todo"><circle cx="7" cy="7" r="5.6" fill="none" stroke="currentColor" stroke-width="1.5"/></svg>',
    done: '<svg class="st" viewBox="0 0 14 14" aria-label="Done"><circle cx="7" cy="7" r="6.4" fill="currentColor"/><path d="M4.4 7.2l1.8 1.8 3.4-3.6" fill="none" stroke="#0c0c0d" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>'
  };
  function ROW(k, id, st, t, who, d) { return '<div' + (k ? ' data-k="' + k + '" class="tr"' : ' class="tr fin"') + '><span class="id">' + id + '</span>' + ST[st] + '<span class="tt">' + t + '</span><span class="as">' + who + '</span><span class="dt">' + d + '</span></div>'; }
  var CLEAN = '<div class="clean"><div class="nav-c"><b data-k="n">TaskFlow</b><span data-k="l"><a>Pricing</a><a>Changelog</a><a>Sign in</a></span></div>' +
    '<h1 data-k="h" class="h-c">Plan the work.<br>Ship it.</h1>' +
    '<p data-k="s" class="s-c">One quiet list for what your team ships this week: owners, dates, status. Nothing else.</p>' +
    '<div class="bt-c"><span data-k="b1" class="b-c b1c"><em>Get started</em><i class="acc"><em>Get started</em></i></span><span data-k="b2" class="b-c b2c">Watch demo</span></div>' +
    '<div class="list"><i class="fin frm"></i><div class="fin lh"><b>Cycle 14</b><span>Dec 16\u201322</span><em>12 open</em></div>' +
    ROW("r1", "TF\u2011128", "prog", "Ship the onboarding checklist", "AK", "Dec 22") +
    ROW("r2", "TF\u2011131", "todo", "Invite email breaks in Safari", "MR", "Dec 23") +
    ROW("r3", "TF\u2011117", "done", "Rewrite the pricing page", "JL", "Dec 19") +
    ROW("", "TF\u2011140", "todo", "Empty state for new projects", "SN", "Jan 06") +
    '</div></div>';
  // fixture:end
  // the comparison chrome: a label per side (each clipped to its own side), a hairline, a round handle (a real slider)
  var CMP = '<div class="cmp-l" aria-hidden="true"><span class="lb"><span class="lg">What AI usually makes</span><span class="sh">AI slop</span></span></div>' +
    '<div class="cmp-r" aria-hidden="true"><i class="dsh"></i><span class="lb"><span class="lg">After slopTranslate</span><span class="sh">After</span></span></div>' +
    '<i class="dvl" aria-hidden="true"></i>' +
    '<div class="dvh" role="slider" tabindex="0" aria-label="Before and after: what AI usually makes, and the page after slopTranslate" aria-orientation="horizontal" aria-valuemin="0" aria-valuemax="100" aria-valuenow="50" aria-valuetext="Before 50%, after 50%">' +
    '<svg viewBox="0 0 20 12" aria-hidden="true"><path d="M7 2.2 3.2 6 7 9.8M13 2.2 16.8 6 13 9.8" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg></div>';

  // ---------- app panes (generic chrome, app names as plain text)
  function phIn(s, ph) { return '<div class="inp ph-in" data-in><span class="ph">' + ph + '</span><span class="typed">' + esc(s.prompt) + "</span></div>"; }
  function lines(ws) { return ws.map(function (w, i) { return '<i class="ln' + (i ? "" : " l") + '" style="width:' + w + '%"></i>'; }).join(""); }
  function PANE(i, s) {
    var P = esc(s.prompt);
    if (i === 0) return '<div class="side"><div class="side-h"><span>Agent</span><span>taskflow</span></div><div class="log">' +
      '<div class="msg old">' + lines([68, 92, 44]) + '</div><div class="msg user"><p>' + P + '</p></div><div class="think"><span>Thinking</span><i class="gl"></i></div>' +
      '<div class="msg ai"><em>Editing</em> hero.tsx<br><em>Editing</em> globals.css</div></div>' +
      '<div class="inp dk-in" data-in><span class="ph">Message the agent</span><span class="typed">' + P + '</span></div></div>' +
      '<div class="main"><div class="tabs"><span class="tab">hero.tsx</span><span class="tab on">Preview</span></div><div class="prev"><div class="url">localhost:3000</div><div class="site">' +
      // before/after: the crafted page sits over the slop one and is clipped at the divider, so the first frame is a comparison
      SLOP.replace('<div class="slop"', '<div class="slop" aria-hidden="true"') + CLEAN.replace('<div class="clean"', '<div class="clean" aria-hidden="true"') +
      '<div class="shim"></div>' + CMP + '</div></div>' + phIn(s, "Message the agent") + "</div>";
    if (i === 1) {
      var sp = ""; for (var k = 0; k < 7; k++) sp += '<i style="transform:rotate(' + (k * 51 - 20) + 'deg)"></i>';
      return '<div class="main"><div class="tool-strip"><b>Home</b><span>Model</span><span>Test</span><span>View</span><span style="margin-left:auto">Play</span></div>' +
        '<div class="vp"><div class="cam"><div class="floor"></div>' +
        '<div class="fig e"><i class="la"></i><i class="ra"></i><i class="ar"></i><i class="to"></i><i class="al"></i><i class="hd"></i><i class="flash"></i></div>' +
        '<div class="fig p"><i class="la"></i><i class="ra"></i><i class="ar"></i><i class="to"></i><i class="hd"></i><i class="al"></i><div class="sword"></div></div>' +
        '<div class="spark">' + sp + '</div><div class="ring"></div></div><span class="hitlabel">Play mode</span></div>' + phIn(s, "Ask the assistant") + "</div>" +
        '<div class="side" style="border-right:0;border-left:1px solid #262626"><div class="side-h"><span>Assistant</span><span>SwordFight</span></div><div class="log"><div class="msg old">' + lines([70, 88, 52]) + '</div></div>' +
        '<div class="inp dk-in" data-in><span class="ph">Ask the assistant</span><span class="typed">' + P + "</span></div></div>";
    }
    if (i === 2) return '<div class="mj-main"><div class="inp" data-in><span class="ph">Describe an image</span><span class="typed">' + P + '</span></div>' +
      '<div class="gal"><i></i><i></i><i></i><i></i><i></i><i></i><i></i><i></i></div>' +
      '<div class="shot"><img alt="Generated: a cozy coffee shop at night, rain on the windows" src="assets/cafe.jpg" decoding="async"><canvas width="160" height="90"></canvas><span class="meta">\u2013ar 16:9</span></div></div>';
    if (i === 3) {
      var b = ""; for (var j = 0; j < 64; j++) b += "<i></i>";
      var tags = s.prompt.split(", ").map(function (x) { return "<span>" + esc(x) + "</span>"; }).join("");
      return '<div class="su-left"><div class="lab">Style of music</div><div class="inp dk-in" data-in><span class="ph">Describe the sound</span><span class="typed">' + P + '</span></div>' +
        '<div class="lab">Lyrics</div><div class="inp" style="height:84px;align-items:flex-start;padding-top:12px"><span class="ph">Instrumental</span></div><span class="btn sm solid" style="justify-content:center">Create</span></div>' +
        '<div class="su-right"><div class="trk new"><div class="tt">Untitled</div><div class="tags">' + tags + '</div><div class="bars">' + b + '<i class="playhead"></i></div></div>' +
        '<div class="trk"><i class="cv"></i><i class="ln" style="width:30%;margin:0"></i></div><div class="trk"><i class="cv"></i><i class="ln" style="width:22%;margin:0"></i></div>' + phIn(s, "Describe the sound") + "</div>";
    }
    return '<div class="sl-side"><p>Channels</p><p># general</p><p># launch</p><p style="margin-top:16px">Direct messages</p><p class="on">Sam</p><p>Priya</p></div>' +
      '<div class="sl-main"><div class="sl-h">Sam</div><div class="sl-log">' +
      '<div class="sm"><span class="av">S</span><div class="bd"><b>Sam</b><time>2:41 PM</time><br>' + lines([58, 34]) + '</div></div>' +
      '<div class="sm"><span class="av">Y</span><div class="bd"><b>You</b><time>2:44 PM</time><br>' + lines([40]) + '</div></div>' +
      '<div class="sm new"><span class="av">Y</span><div class="bd"><b>You</b><time>3:02 PM</time><p>' + P + '</p></div></div></div>' +
      '<div class="typing">Sam is typing\u2026</div><div class="sl-comp"><div class="inp" data-in><span class="ph">Message Sam</span><span class="typed">' + P + "</span></div></div></div>";
  }

  // ---------- build the stage
  SC.forEach(function (s) { s.tok = tokenize(s); s.ptok = promptToks(s); });
  plan();
  var xs = el("div", "xs"); story.appendChild(xs);
  var bars = ""; for (var b = 0; b < 24; b++) bars += "<i></i>";
  var titles = SC.map(function (s) { return "<b>" + s.app + "</b>"; }).join("");
  var rail = SC.map(function (s, i) { return '<button type="button" data-i="' + i + '" aria-label="Scene ' + (i + 1) + ": " + s.app + '"><i>0' + (i + 1) + '</i><span class="nm"> ' + s.app + '</span><span class="bar"></span></button>'; }).join("");
  xs.innerHTML = '<svg width="0" height="0" style="position:absolute" aria-hidden="true"><defs class="goodefs"></defs></svg>' +
    '<div class="world"><div class="desk"></div><div class="menubar"><b class="mb-app">Cursor</b><span>File</span><span>Edit</span><span>View</span><span>Window</span><span class="clock">Fri 3:02 PM</span></div>' +
    '<div class="frame-shadow"></div><div class="frame-ring"></div><div class="frame"></div>' +
    SC.map(function (s, i) { return '<div class="pane row" data-p="' + i + '">' + PANE(i, s) + "</div>"; }).join("") +
    '<div class="tbar"><i></i><i></i><i></i></div><div class="ttl">' + titles + '</div><div class="iris"></div><div class="dim"></div></div>' +
    '<div class="x-h"><h1>You write the slop. <span>We do the rest.</span></h1><p class="x-sub">Hold Fn and say it however it comes out. Let go, and an expert prompt lands in the app you\u2019re in.</p></div>' +
    '<nav class="rail" aria-label="Use cases">' + rail + "</nav>" +
    '<div class="pg"></div><div class="pr"></div><div class="pf"></div>' +
    '<div class="prow"><span class="fn"><i class="dn"></i><em>fn</em></span><span class="wv">' + bars + '</span><span class="mode-l">Cracked</span></div>' +
    '<div class="caps"></div><div class="xend"></div>' +
    '<button type="button" class="xpp" aria-label="Pause the story"><svg class="pa" viewBox="0 0 12 12" aria-hidden="true"><path d="M3 1.5h2v9H3zM7 1.5h2v9H7z" fill="currentColor"/></svg><svg class="pl" viewBox="0 0 12 12" aria-hidden="true"><path d="M3 1.2v9.6L10.6 6z" fill="currentColor"/></svg></button>';
  var Q = function (s, r) { return (r || xs).querySelector(s); }, QA = function (s, r) { return Array.prototype.slice.call((r || xs).querySelectorAll(s)); };
  var world = Q(".world"), frame = Q(".frame"), ring = Q(".frame-ring"), fshadow = Q(".frame-shadow"), tbar = Q(".tbar"), ttl = Q(".ttl"), ttlB = QA(".ttl b"),
    iris = Q(".iris"), dim = Q(".dim"), head = Q(".x-h"), ppB = Q(".xpp"), railEl = Q(".rail"), railB = QA(".rail button"),
    pg = Q(".pg"), pr = Q(".pr"), pf = Q(".pf"), prow = Q(".prow"), fnDn = Q(".fn .dn"), fnK = Q(".fn"), wvB = QA(".wv i"), caps = Q(".caps"),
    xend = Q(".xend"), mbApp = Q(".mb-app"), mbK = QA(".menubar > *"), panes = QA(".pane"), defs = Q(".goodefs");

  // end frame: the slop logo (from the nav wordmark), the headline, the lede and the CTAs (cloned from the static hero)
  (function () {
    var wm = document.querySelector(".nav .wordmark"), stat = document.querySelector(".x-static");
    var logo = wm ? wm.cloneNode(true) : el("span");
    logo.setAttribute("class", "logo"); logo.setAttribute("viewBox", "0 0 42.4 20"); logo.removeAttribute("width"); logo.removeAttribute("height");
    xend.appendChild(logo);
    var h2 = el("h2", "xw"), words = "You write the slop.".split(" "), w2 = "We do the rest.".split(" ");
    h2.innerHTML = words.map(function (w) { return '<span class="wd" style="color:inherit">' + w + "</span>"; }).join(" ") + " " + '<span style="display:block">' + w2.map(function (w) { return '<span class="wd">' + w + "</span>"; }).join(" ") + "</span>";
    xend.appendChild(h2);
    ["lede", "ctas", "fine"].forEach(function (c) { var n = stat && stat.querySelector("." + c); if (n) xend.appendChild(n.cloneNode(true)); });
  })();
  var endLogo = Q(".logo", xend), endWords = QA(".wd", xend), endLede = Q(".lede", xend), endBtns = QA(".btn", xend), endFine = Q(".fine", xend);

  // captions, cards and goo, one set per scene
  SC.forEach(function (s, si) {
    var cap = el("div", "cap"), mea = el("div", "cap measure"), ch = el("div", "card-h"), ci = el("div", "card-in");
    s.W = []; s.ST = [];
    function fill(box, measure) {
      var list = [];
      s.tok.forEach(function (k) {
        if (k.ws) { box.appendChild(document.createTextNode(k.ws)); return; }
        if (k.lead) box.appendChild(el("span", "sp-s", k.lead));
        var w = el("span", k.slop ? "w wslop" : "w"); w.textContent = k.word;
        if (k.slop && !measure) { var st = el("i", "st"); w.appendChild(st); w.__st = st; }
        box.appendChild(w); list.push({ el: w, slop: !!k.slop });
        if (k.trail) box.appendChild(el("span", k.slop ? "sp-s" : "sp", k.trail));
      });
      return list;
    }
    s.W = fill(cap, false);
    var mw = fill(mea, true).filter(function (x) { return !x.slop; }), si2 = 0;
    s.W.forEach(function (w) { if (!w.slop) w.mel = mw[si2++].el; });
    ch.innerHTML = "<span>" + s.app + " \u00b7 Cracked</span><span class=\"ms\">0 ms</span>";
    s.T = []; s.terms = [];
    var curTerm = null, curIdx = -1;
    s.ptok.forEach(function (k, j) {
      var t = el("span", "t"); t.textContent = k.word;
      if (k.term >= 0) {
        if (k.term !== curIdx) { curTerm = el("span", "term"); curTerm.appendChild(el("i", "ul")); curTerm.appendChild(el("i", "gl")); ci.appendChild(curTerm); curIdx = k.term; s.terms.push({ el: curTerm, ul: curTerm.firstChild, gl: curTerm.childNodes[1] }); }
        var nextIn = s.ptok[j + 1] && s.ptok[j + 1].term === k.term;
        curTerm.appendChild(t); if (nextIn) curTerm.appendChild(document.createTextNode(k.trail)); else { curTerm = null; curIdx = -1; ci.appendChild(document.createTextNode(k.trail)); }
      } else { ci.appendChild(t); if (k.trail) ci.appendChild(document.createTextNode(k.trail)); }
      s.T.push({ el: t, w: k.word, pair: -1 });
    });
    // survivors -> prompt tokens, greedy and roughly in order
    var used = {}, last = -1, surv = s.W.filter(function (w) { return !w.slop; });
    surv.forEach(function (w) {
      var n = norm(w.el.textContent), hit = -1, j;
      if (!n) return;
      for (j = last + 1; j < s.T.length && hit < 0; j++) if (!used[j] && norm(s.T[j].w) === n) hit = j;
      for (j = 0; j < s.T.length && hit < 0; j++) if (!used[j] && norm(s.T[j].w) === n) hit = j;
      if (hit >= 0) { used[hit] = 1; last = hit; w.pair = hit; s.T[hit].pair = 1; s.T[hit].el.classList.add("m"); }
      else w.pair = -1;
    });
    var q = 0; s.T.forEach(function (t) { if (t.pair < 0) t.q = q++; }); s.NQ = q;
    s.surv = surv;
    caps.appendChild(cap); caps.appendChild(mea); caps.appendChild(ch); caps.appendChild(ci);
    s.cap = cap; s.mea = mea; s.ch = ch; s.ci = ci; s.msEl = Q(".ms", ch); s.msLast = -1;
    // goo blobs for each filler
    s.G = s.W.filter(function (w) { return w.slop; }).map(function (w, m) {
      var id = "xg" + si + "-" + m, f = document.createElementNS("http://www.w3.org/2000/svg", "filter");
      f.setAttribute("id", id); f.setAttribute("x", "-30%"); f.setAttribute("y", "-10%"); f.setAttribute("width", "160%"); f.setAttribute("height", "130%"); f.setAttribute("color-interpolation-filters", "sRGB");
      f.innerHTML = '<feGaussianBlur stdDeviation="0.3"/><feColorMatrix type="matrix" values="1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 19 -8"/>';
      defs.appendChild(f);
      var g = el("div", "goo"); g.style.filter = "url(#" + id + ")";
      var gw = el("span", "gw"); gw.textContent = w.el.firstChild.textContent; gw.appendChild(el("i", "st2")); g.appendChild(gw);
      var drops = []; [[0.2, 0.1, 0.62], [0.55, 0.22, 0.5], [0.84, 0.04, 0.56]].forEach(function (q) { [[1, 1], [0.72, 0.66], [0.5, 0.36]].forEach(function (c) { var d = el("i", "gd"); g.appendChild(d); drops.push({ el: d, fx: q[0], dl: q[1], sz: q[2] * c[0], lag: c[1] }); }); });
      caps.insertBefore(g, caps.firstChild);
      return { w: w, el: g, gw: gw, fe: f.firstChild, drops: drops, sd: -1 };
    });
  });

  // ---------- layout: measure everything once (transforms cleared), then render from numbers
  var G = { W: 0, H: 0 };
  function rel(e) { var r = e.getBoundingClientRect(), o = G.o; return { x: r.left - o.left, y: r.top - o.top, w: r.width, h: r.height }; }
  function layout() {
    REG.forEach(function (e) { e.style.transform = ""; e.style.clipPath = ""; e.__c = null; }); REG.length = 0;
    var W = xs.clientWidth, H = xs.clientHeight, ph = W < 700; G.W = W; G.H = H; G.ph = ph; G.o = xs.getBoundingClientRect();
    // window rects, one shape per app so the morph between apps reads
    var top = ph ? 100 : 98, F = ph ? [[1, 1], [1, .9], [1, .95], [1, .88], [1, .97]] : [[1, 1], [.94, .92], [.84, .97], [.9, .88], [.72, .95]];
    var ww = ph ? W - 20 : Math.min(1180, W - 120), wh = ph ? Math.round(Math.min(H - top - 190, H * 0.64)) : Math.min(720, H - top - 26);
    G.win = F.map(function (f) { var w = Math.round(ww * f[0]), h = Math.round(wh * f[1]); return { x: Math.round((W - w) / 2), y: top, w: w, h: h }; });
    panes.forEach(function (p, i) { var r = G.win[i]; p.style.left = r.x + "px"; p.style.top = (r.y + 36) + "px"; p.style.width = r.w + "px"; p.style.height = (r.h - 36) + "px"; });
    fshadow.style.width = G.win[0].w + "px"; fshadow.style.height = G.win[0].h + "px";
    head.style.top = (ph ? 104 : 112) + "px";
    var capF = ph ? 17 : 22, mb = ph ? 14 : 26;
    G.capF = capF;
    G.dot = { x: W / 2 - 7, y: H - mb - 30, w: 14, h: 14, r: 7 }; G.dot0 = { x: W / 2, y: H - mb - 23, w: 0, h: 0, r: 0 };
    G.capR = { x: W / 2 - 118, y: H - mb - 46, w: 236, h: 46, r: 23 };
    SC.forEach(function (s, si) {
      var first = si === 0, pw = ph ? W - 20 : Math.min(first ? 820 : 700, W - 80), pad = ph ? 16 : 26;
      [s.cap, s.mea].forEach(function (c) { c.style.width = (pw - pad * 2) + "px"; c.style.fontSize = capF + "px"; c.style.lineHeight = "1.42"; });
      var chh = s.cap.offsetHeight, phh = (ph ? 16 : 20) + chh + 10 + 46;
      s.panel = { x: (W - pw) / 2, y: H - mb - phh, w: pw, h: phh, r: ph ? 22 : 26 };
      [s.cap, s.mea].forEach(function (c) { c.style.left = (s.panel.x + pad) + "px"; c.style.top = (s.panel.y + (ph ? 16 : 20)) + "px"; });
      var cw = ph ? W - 20 : Math.min(first ? 1000 : 740, W - 80), cpad = ph ? 18 : (first ? 36 : 28), cf = ph ? (first ? 17.5 : 15) : (first ? 29 : 20);
      s.ci.style.width = (cw - cpad * 2) + "px"; s.ci.style.fontSize = cf + "px"; s.ci.style.lineHeight = first ? "1.3" : "1.42";
      var cih = s.ci.offsetHeight, chT = 34, chH = cpad + chT + cih + cpad;
      var cy = first ? (H - chH) / 2 + (ph ? 10 : 18) : (H - chH) / 2 - (ph ? 40 : 10);
      s.card = { x: (W - cw) / 2, y: Math.max(96, cy), w: cw, h: chH, r: ph ? 22 : 28 };
      s.ci.style.left = (s.card.x + cpad) + "px"; s.ci.style.top = (s.card.y + cpad + chT) + "px";
      s.ch.style.left = (s.card.x + cpad) + "px"; s.ch.style.top = (s.card.y + cpad) + "px"; s.ch.style.width = (cw - cpad * 2) + "px";
      s.cf = cf;
      s.W.forEach(function (w) { w.A = rel(w.el); w.B = w.mel ? rel(w.mel) : w.A; });
      s.T.forEach(function (t) { t.R = rel(t.el); });
      var ins = QA("[data-in]", panes[si]).filter(function (n) { return n.offsetParent !== null; });
      s.inp = ins.length ? rel(ins[ins.length - 1]) : { x: W / 2 - 150, y: H - 100, w: 300, h: 46 }; s.inp.r = 12;
      s.typed = ins.length ? Q(".typed", ins[ins.length - 1]) : null; s.phEl = ins.length ? Q(".ph", ins[ins.length - 1]) : null;
      s.G.forEach(function (g) {
        var A = g.w.A; g.el.style.left = (A.x - 20) + "px"; g.el.style.top = (A.y - 20) + "px"; g.el.style.width = (A.w + 40) + "px"; g.el.style.height = (H - A.y + 60) + "px";
        g.gw.style.fontSize = capF + "px"; g.gw.style.lineHeight = "1.42"; g.h = H - A.y;
        g.drops.forEach(function (d) { var z = capF * d.sz; d.el.style.width = z + "px"; d.el.style.height = z + "px"; d.el.style.left = (20 + A.w * d.fx - z / 2) + "px"; d.el.style.top = (20 + capF * 1.0 - z * 0.7) + "px"; });
      });
    });
    // payoff elements (scene 1 preview)
    // the comparison: pane width, label widths, and when the reveal sweep passes each part of the crafted page
    var sr = DVE.site.getBoundingClientRect(); G.sw = DVE.site.clientWidth; G.lbL = DVE.ll.offsetWidth; G.lbR = DVE.lr.offsetWidth;
    var kx = sr.width ? G.sw / sr.width : 1, nb = Q(".slop .nav-s b", panes[0]).getBoundingClientRect(), nl = Q(".clean .nav-c span", panes[0]).getBoundingClientRect();
    G.lbMin = (nb.right - sr.left) * kx + 10; G.lbMax = (nl.left - sr.left) * kx - 10; // labels never sit on either page's nav
    var L0 = SC[0].L, s0 = L0.res + 1.0;
    CL.forEach(function (c) {
      var r = c.el.getBoundingClientRect(), f = sr.width ? cl((r.right - sr.left) / sr.width, 0, 1) : .5, a = 0, b = 1;
      for (var i = 0; i < 24; i++) { var m = (a + b) / 2; if (1 - E.io(m) > f) a = m; else b = m; } // when the sweep (1 -> 0 on E.io) first uncovers it
      c.tk = s0 + SWD * b;
    });
    var lg = rel(endLogo); G.logo = { x: lg.x - 44, y: lg.y - 24, w: lg.w + 88, h: lg.h + 48, r: (lg.h + 48) / 2 };
    G.endCap = { x: W / 2 - 118, y: lg.y + lg.h / 2 - 23, w: 236, h: 46, r: 23 };
    buildPill();
    // Midjourney noise
    var cv = Q(".shot canvas", panes[2]);
    if (cv && !cv.__done) { var x = cv.getContext("2d"), im = x.createImageData(160, 90); for (var i = 0; i < im.data.length; i += 4) { var v = Math.random() * 255 | 0; im.data[i] = im.data[i + 1] = im.data[i + 2] = v; im.data[i + 3] = 255; } x.putImageData(im, 0, 0); cv.__done = 1; }
    var bh = QA(".bars i:not(.playhead)", panes[3]); G.bars = bh; G.barH = bh.map(function (_, i) { var x = i / bh.length; return 0.22 + 0.78 * Math.abs(Math.sin(i * 1.7) * 0.55 + Math.sin(i * 0.37) * 0.45) * (0.55 + 0.45 * Math.sin(x * Math.PI)); });
    G.lastT = -1;
  }

  // ---------- the pill: one shape, keyframed through every scene
  var K = [];
  function buildPill() {
    K = [];
    function k(t, r, f, e) { K.push({ t: t, r: r, f: f, e: e || E.io }); }
    SC.forEach(function (s, i) {
      var L = s.L, t0 = s.t0;
      if (i === 0) { k(0, G.dot0, 0); k(L.dot, G.dot0, 0); k(L.dot + 0.2, G.dot, 1, E.back); k(L.cap, G.dot, 1); k(L.cap + 0.3, G.capR, 1, E.back); k(L.panel, G.capR, 1); }
      else { k(t0 + L.cap, s.prevInp, 0); k(t0 + L.cap + 0.45, G.capR, 1, E.o3); k(t0 + L.panel, G.capR, 1); }
      k(t0 + L.panel + 0.32, s.panel, 1, E.o5);
      k(t0 + L.card, s.panel, 1); k(t0 + L.card + L.cardD, s.card, 1, E.o5);
      k(t0 + L.paste, s.card, 1); k(t0 + L.paste + L.pasteD, s.inp, 1, E.io); k(t0 + L.paste + L.pasteD + 0.3, s.inp, 0);
      if (SC[i + 1]) SC[i + 1].prevInp = s.inp;
    });
    var li = SC[SC.length - 1].inp; k(END.t0, li, 0); k(END.t0 + 0.7, G.endCap, 1, E.o3); k(END.t0 + 1.0, G.endCap, 1); k(END.t0 + 1.45, G.logo, 1, E.back);
    // later scenes start from the previous input; patch the refs now that they exist
    SC.forEach(function (s, i) { if (i) K.forEach(function (q) { if (q.r === undefined) q.r = s.prevInp; }); });
  }
  function pillAt(T) {
    if (T <= K[0].t) return K[0];
    for (var i = 1; i < K.length; i++) if (T < K[i].t) {
      var a = K[i - 1], b = K[i], u = b.e(seg(T, a.t, b.t - a.t)), ra = a.r, rb = b.r;
      return { r: { x: mix(ra.x, rb.x, u), y: mix(ra.y, rb.y, u), w: Math.max(0, mix(ra.w, rb.w, u)), h: Math.max(0, mix(ra.h, rb.h, u)), r: mix(ra.r, rb.r, u) }, f: mix(a.f, b.f, seg(T, a.t, b.t - a.t)) };
    }
    return K[K.length - 1];
  }
  function inset(r, grow) {
    var g = grow || 0, W = G.W, H = G.H;
    return "inset(" + (r.y - g).toFixed(1) + "px " + (W - r.x - r.w - g).toFixed(1) + "px " + (H - r.y - r.h - g).toFixed(1) + "px " + (r.x - g).toFixed(1) + "px round " + Math.max(0, r.r + g).toFixed(1) + "px)";
  }

  // ---------- render(T): everything is a function of T (plus real time for the live waveform)
  var wave = { cur: wvB.map(function () { return 0.08; }), kick: 0, env: 0, lastWord: -1 };
  function curScene(T) { var c = 0; SC.forEach(function (s, i) { if (T >= s.t0) c = i; }); return c; }
  function render(T, now, dt) {
    var W = G.W, H = G.H, ph = G.ph, cur = curScene(T), sc = SC[cur], lt = T - sc.t0, inEnd = T >= END.t0, e = T - END.t0;
    // camera: starts pushed in, the headline drifts away; a dolly dip on each app morph
    var c = E.io(seg(T, 0.1, 1.9)), camS = 1.08 - 0.08 * c, camY = H * (ph ? 0.3 : 0.34) * (1 - c);
    var morph = cur > 0 ? seg(lt, 0, 0.9) : 1;
    if (cur > 0 && morph < 1) { camS -= 0.07 * bell(morph); camY += 16 * bell(morph); }
    if (inEnd) { camS -= 0.05 * E.io(seg(e, 0, 1.2)); }
    tf(world, 0, camY, camS);
    // the pushed-in camera crops the menubar's ends; its labels arrive as the camera settles
    var mbo = seg(c, 0.35, 0.5); op(mbK[0].parentNode, mbo);
    var h = E.io(seg(T, 0.45, 1.15)); tf(head, 0, -70 * h, 1 - 0.04 * h); op(head, 1 - h); blur(head, 4 * bell(h * 0.5));
    op(railEl, seg(T, 1.35, 0.45) * (1 - seg(T, END.t0, 0.5)));
    railB.forEach(function (bt, i) { var on = i === cur && !inEnd; if (bt.__on !== on) { bt.__on = on; bt.classList.toggle("on", on); if (on) bt.setAttribute("aria-current", "step"); else bt.removeAttribute("aria-current"); } var s = SC[i]; tf(bt.lastChild, 0, 0, cl((T - s.t0) / s.L.end, 0, 1), 1); });
    if (mbApp.__t !== sc.app) { mbApp.__t = sc.app; mbApp.textContent = sc.app; }
    // window frame + panes + titles
    var fr = G.win[cur];
    if (cur > 0 && morph < 1) { var a = G.win[cur - 1], b = G.win[cur], u = E.io(morph); fr = { x: mix(a.x, b.x, u), y: mix(a.y, b.y, u), w: mix(a.w, b.w, u), h: mix(a.h, b.h, u) }; }
    fr.r = 14; S(frame, "clipPath", inset(fr)); S(ring, "clipPath", inset(fr, 1));
    tf(fshadow, fr.x, fr.y, fr.w / G.win[0].w, fr.h / G.win[0].h);
    tf(tbar, fr.x, fr.y); tf(ttl, fr.x + fr.w / 2, fr.y);
    var PP = pillAt(T).r, icx = (PP.x + PP.w / 2 - W / 2) / camS + W / 2, icy = (PP.y + PP.h / 2 - camY) / camS, iR = 0;
    panes.forEach(function (p, i) {
      var o = 0, bl = 0, s = 1, clip = "none", br = 1, R = G.win[i];
      if (i === cur) { o = 1; if (cur > 0 && morph < 1) { var v = E.io(seg(morph, .05, .85)); iR = v * Math.hypot(R.w, R.h) * 1.05; clip = "circle(" + iR.toFixed(1) + "px at " + (icx - R.x).toFixed(1) + "px " + (icy - R.y - 36).toFixed(1) + "px)"; s = 1.05 - .05 * v; if (iR < 1) o = 0; } }
      else if (i === cur - 1 && morph < 1) { o = 1 - seg(morph, .8, .2); s = 1 - .04 * E.io(morph); br = 1 - .55 * E.io(morph); }
      op(p, o); S(p, "filter", br < .999 ? "brightness(" + br.toFixed(3) + ")" : "none"); S(p, "clipPath", clip); tf(p, 0, 0, s); S(p, "visibility", o > 0 ? "visible" : "hidden");
      var tb = ttlB[i]; op(tb, i === cur ? (cur > 0 && morph < 1 ? seg(morph, .4, .5) : 1) : (i === cur - 1 && morph < 1 ? 1 - seg(morph, 0, .5) : 0));
    });
    tf(iris, icx, icy, Math.max(0.001, iR / 100)); op(iris, cur > 0 && morph < 1 && iR > 2 ? 0.9 * (1 - seg(morph, .6, .3)) : 0);
    var dimV = 0;
    SC.forEach(function (s) { var t = T - s.t0, L = s.L; dimV = Math.max(dimV, (s === SC[0] ? .62 : .5) * seg(t, L.card, .4) * (1 - seg(t, L.paste, .4))); });
    if (inEnd) dimV = Math.max(dimV, .94 * E.io(seg(e, 0, 1.1)));
    op(dim, dimV);
    // pill
    var P = pillAt(T), r = P.r, vis = r.w > 0.5;
    S(pf, "clipPath", inset(r)); S(pr, "clipPath", inset(r, 1)); op(pf, vis ? P.f : 0); op(pr, vis ? P.f : 0);
    tf(pg, r.x + r.w / 2 - r.w * 0.9, r.y + r.h / 2 - r.h * 1.2, Math.max(0.01, r.w * 1.8 / 100), Math.max(0.01, r.h * 2.4 / 100)); op(pg, vis ? 0.7 * P.f : 0);
    // pill row (fn, live waveform, mode) rides the bottom of the pill while it is a capsule or panel
    var rowO = 0, live = false, pressed = 0, words = -1;
    SC.forEach(function (s, i) {
      var t = T - s.t0, L = s.L, a0 = i === 0 ? L.cap + 0.15 : L.cap + 0.3;
      rowO = Math.max(rowO, seg(t, a0, .2) * (1 - seg(t, L.card, .25)));
      if (t > a0 && t < L.rel) { live = true; pressed = 1; words = Math.floor((t - L.w0) / L.dt) + i * 100; }
    });
    tf(prow, r.x + r.w / 2 - 118, r.y + r.h - 46); op(prow, rowO);
    op(fnDn, pressed * 0.22); tf(fnK, 0, pressed ? 1 : 0);
    if (words !== wave.lastWord) { if (live && words >= 0) wave.kick = 1; wave.lastWord = words; }
    var d = dt || 0.016; wave.kick *= Math.exp(-d / 0.16);
    var syl = 0.72 + 0.28 * Math.sin(now * 2 * Math.PI * 4.6), tgt = live ? 0.1 + 0.9 * wave.kick * syl : 0;
    wave.env += (tgt - wave.env) * (1 - Math.exp(-d / 0.045));
    var kk = 1 - Math.exp(-d / 0.065);
    wvB.forEach(function (bi, i) {
      var x = (i - 11.5) / 7.2, shape = Math.exp(-x * x), n = 0.35 + 0.5 * (0.5 + 0.5 * Math.sin(now * 3.1 + i * 0.9)) + 0.15 * Math.sin(now * 7.3 + i * 1.7);
      wave.cur[i] += (0.08 + 0.92 * wave.env * shape * n - wave.cur[i]) * kk; S(bi, "transform", "scaleY(" + wave.cur[i].toFixed(3) + ")");
    });
    // each scene's words, fillers, flights, card and paste
    SC.forEach(function (s, si) { scene(s, si, T - s.t0, T, now); });
    // results
    divider(T); payoff(T - SC[0].t0, SC[0].L);
    roblox(T - SC[1].t0, SC[1].L, now); mj(T - SC[2].t0, SC[2].L); suno(T - SC[3].t0, SC[3].L, now); slack(T - SC[4].t0, SC[4].L);
    // end frame
    var lk = E.io(seg(e, 1.15, 0.6));
    S(endLogo, "clipPath", "inset(0 " + ((1 - lk) * 100).toFixed(2) + "% 0 0)"); blur(endLogo, 6 * (1 - lk)); op(endLogo, lk > 0 ? 1 : 0);
    endWords.forEach(function (w, i) { var v = E.o3(seg(e, 1.5 + i * 0.07, 0.5)); op(w, v); tf(w, 0, 18 * (1 - v)); blur(w, 8 * (1 - v)); });
    var lv = E.o3(seg(e, 2.15, 0.5)); if (endLede) { op(endLede, lv); tf(endLede, 0, 12 * (1 - lv)); }
    endBtns.forEach(function (bt, i) { var v = E.o5(seg(e, 2.45 + i * 0.12, 0.55)); op(bt, v > 0 ? 1 : 0); S(bt, "clipPath", "inset(0 " + (50 * (1 - v)).toFixed(2) + "% 0 " + (50 * (1 - v)).toFixed(2) + "% round " + mix(23, 12, v).toFixed(1) + "px)"); });
    if (endFine) op(endFine, seg(e, 2.9, .4));
    var live2 = e > 2.4; if (xend.__l !== live2) { xend.__l = live2; xend.classList.toggle("live", live2); }
  }

  function scene(s, si, t, T, now) {
    var L = s.L, nS = s.surv.length, cf = s.cf / G.capF, wi = 0, mi = 0, sv = 0;
    var off = t < -0.5 || t > L.end + 0.5; if (off && s.__off) return; s.__off = off;
    var close = E.io(seg(t, L.close, L.closeD)), fade = seg(t, L.fly - 0.05, 0.4);
    s.W.forEach(function (w) {
      var a = seg(t, L.w0 + wi * L.dt, 0.22), o = a, x = 0, y = (1 - a) * 8, sc = 1, bl = (1 - a) * 5; wi++;
      if (w.slop) {
        var m = mi++, st = seg(t, L.strike + m * 0.08, 0.24), u = seg(t, L.drip + m * 0.09, L.dripD);
        S(w.el.__st, "transform", "scaleX(" + E.o3(st).toFixed(3) + ")");
        o *= 1 - seg(u, 0, 0.12);
        goo(s.G[m], u);
      } else {
        x = (w.B.x - w.A.x) * close; y += (w.B.y - w.A.y) * close;
        if (w.pair >= 0) {
          var R = s.T[w.pair].R, f = seg(t, L.fly + (sv / Math.max(1, nS)) * L.flySpread, L.flyD), ef = E.io(f);
          x = mix(x, R.x - w.A.x, ef); y = mix(y, R.y - w.A.y, ef) - bell(f) * (G.ph ? 40 : 70);
          sc = mix(1, cf, ef); bl += bell(f) * 2.4; o *= 1 - seg(f, 0.88, 0.12);
          s.T[w.pair].f = f;
        } else { o *= 1 - fade; y -= 14 * fade; bl += 6 * fade; }
        sv++;
      }
      op(w.el, o); if (o > 0) { tf(w.el, x, y, sc); blur(w.el, bl); }
    });
    // card: matched words arrive by flight, the rest materialise in reading order, expert terms get a sweep
    var paste = E.io(seg(t, L.paste, L.pasteD));
    s.T.forEach(function (tk) {
      if (tk.pair >= 0) { op(tk.el, seg(tk.f || 0, 0.8, 0.2)); return; }
      var a = L.mat + (tk.q / Math.max(1, s.NQ)) * (L.matD - 0.3), k = E.o3(seg(t, a, 0.32));
      op(tk.el, k); if (k > 0 && k < 1) { tf(tk.el, 0, 10 * (1 - k)); blur(tk.el, 8 * (1 - k)); } else { tf(tk.el, 0, 0); blur(tk.el, 0); }
    });
    s.terms.forEach(function (z, i) { var g = seg(t, L.terms + i * 0.14, 0.55); S(z.ul, "transform", "scaleX(" + E.o3(g).toFixed(3) + ")"); S(z.gl, "transform", "translateX(" + (-110 + 220 * E.io(g)).toFixed(1) + "%)"); op(z.gl, g > 0 && g < 1 ? 1 : 0); });
    op(s.ch, seg(t, L.card + 0.2, 0.3) * (1 - seg(t, L.paste, 0.2)));
    var ms = Math.round(s.ms * E.o3(seg(t, L.card + 0.15, 0.7))); if (ms !== s.msLast) { s.msLast = ms; s.msEl.textContent = ms + " ms"; }
    // paste: the card shrinks into the app's input
    var C = s.card, I = s.inp, cpx = parseFloat(s.ci.style.left), cpy = parseFloat(s.ci.style.top), sc2 = mix(1, (I.w - 28) / parseFloat(s.ci.style.width), paste);
    tf(s.ci, (I.x + 14 - cpx) * paste, (I.y + 10 - cpy) * paste, sc2); op(s.ci, 1 - seg(paste, 0.5, 0.42));
    if (s.typed) { var ty = seg(t, L.paste + L.pasteD * 0.72, 0.25); if (si === 0 || si === 4) ty *= 1 - seg(t, L.res, 0.15); op(s.typed, ty); if (s.phEl) op(s.phEl, 1 - seg(t, L.paste + L.pasteD * 0.6, 0.15) + (si === 0 || si === 4 ? seg(t, L.res + 0.1, 0.2) : 0)); }
  }

  function goo(g, u) {
    var on = u > 0 && u < 1; S(g.el, "display", on ? "block" : "none"); if (!on) return;
    op(g.el, seg(u, 0, 0.1));
    var sd = +(0.3 + 3.6 * E.io(seg(u, 0, 0.4))).toFixed(1); if (sd !== g.sd) { g.sd = sd; g.fe.setAttribute("stdDeviation", sd); }
    tf(g.gw, 0, 16 * E.i2(u), 1 - 0.18 * u, 1 + 0.9 * E.i2(u)); op(g.gw, 1 - seg(u, 0.5, 0.35));
    g.drops.forEach(function (d) {
      var v = seg(u, d.dl, 1 - d.dl), y = Math.pow(v, 2.4) * g.h * 1.1 * d.lag + 4 * seg(v, 0, .15), st = 1 + 1.2 * bell(v * 0.9);
      tf(d.el, 0, y, 1 - 0.2 * v, st); op(d.el, 1 - seg(v, 0.8, 0.2));
    });
  }

  // ---------- scene 1: before / after. The crafted page is clipped at a divider over the slop one. The film moves the
  // divider (an idle sweep, a glide to all-slop while the user speaks, a right-to-left reveal on paste, a settle at 50%);
  // the visitor can take it at any time (pointer, touch, keys). Their position holds while engaged, then hands back.
  var P0 = Q(".msg.user", panes[0]), PT = Q(".think", panes[0]), PTg = Q(".think .gl", panes[0]), PA = Q(".msg.ai", panes[0]),
    clean = Q(".clean", panes[0]), shim = Q(".shim", panes[0]), acc = Q(".acc", panes[0]);
  var DVE = { site: Q(".site", panes[0]), line: Q(".dvl", panes[0]), h: Q(".dvh", panes[0]), cl: Q(".cmp-l", panes[0]), cr: Q(".cmp-r", panes[0]),
    ll: Q(".cmp-l .lb", panes[0]), lr: Q(".cmp-r .lb", panes[0]), sh: Q(".dsh", panes[0]) };
  var CL = QA(".clean [data-k], .clean .fin", panes[0]).map(function (n) { return { el: n, tk: 0 }; });
  var SWD = 1.4, IDLE = 4000, BACK = 900;
  var DV = { u: .5, on: false, drag: null, focus: false, last: 0, w: 0, pos: .5, aria: -1 };
  // the film's divider, by scene-1 time t: [time, position], eased between keys (position = share of the pane that is "before")
  function divFilm(t, L) {
    if (RM) return { p: .5, lab: 1, sh: 0 };
    var s0 = L.res + 1.0, K = [[.3, .5], [.85, .62], [1.45, .4], [1.95, .5], [2.5, .5], [3.8, 1], [s0, 1], [s0 + SWD, 0], [L.res + 3.0, 0], [L.res + 3.9, .5]], p = .5;
    if (t <= K[0][0]) p = K[0][1]; else if (t >= K[K.length - 1][0]) p = K[K.length - 1][1];
    else for (var i = 1; i < K.length; i++) if (t < K[i][0]) { p = mix(K[i - 1][1], K[i][1], E.io(seg(t, K[i - 1][0], K[i][0] - K[i - 1][0]))); break; }
    return { p: p, lab: cl(1 - seg(t, 2.3, .35) + seg(t, L.res + 3.5, .5), 0, 1), sh: .9 * bell(seg(t, s0, SWD)) };
  }
  function divider(T) {
    var L = SC[0].L, t = T - SC[0].t0, now = performance.now(), w = 0, W = G.sw;
    if (DV.on) {
      if (DV.drag || DV.focus) DV.last = now;
      var idle = now - DV.last - IDLE; w = idle <= 0 ? 1 : 1 - E.io(cl(idle / BACK, 0, 1));
      if (w <= 0) DV.on = false;
    }
    DV.w = w;
    var f = divFilm(t, L), pos = cl(mix(f.p, DV.u, w), 0, 1), X = pos * W, ex = Math.abs(pos - .5);
    DV.pos = pos;
    var right = "inset(0 0 0 " + X.toFixed(1) + "px)";
    S(clean, "clipPath", right); S(DVE.cr, "clipPath", right); S(DVE.cl, "clipPath", "inset(0 " + (W - X).toFixed(1) + "px 0 0)");
    tf(DVE.line, X - 1, 0); op(DVE.line, Math.max(w, 1 - seg(ex, .47, .03)));
    tf(DVE.h, cl(X, 22, W - 22) - 22, 0); op(DVE.h, Math.max(w, 1 - seg(ex, .4, .08)));
    var lo = Math.max(f.lab, w);
    var xl = cl(X - 10 - G.lbL, 10, W - 10 - G.lbL), xr = cl(X + 10, 10, W - 10 - G.lbR);
    tf(DVE.ll, xl, 0); op(DVE.ll, lo * seg(xl, G.lbMin - 18, 18));
    tf(DVE.lr, xr, 0); op(DVE.lr, lo * (1 - seg(xr + G.lbR, G.lbMax, 18)));
    tf(DVE.sh, X, 0); op(DVE.sh, f.sh * (1 - w));
    var a = Math.round(pos * 100);
    if (a !== DV.aria) { DV.aria = a; DVE.h.setAttribute("aria-valuenow", a); DVE.h.setAttribute("aria-valuetext", "Before " + a + "%, after " + (100 - a) + "%"); }
  }
  function payoff(t, L) {
    var send = seg(t, L.res, 0.25); op(P0, send); tf(P0, 0, 10 * (1 - send));
    var th = seg(t, L.res + 0.2, .15) * (1 - seg(t, L.res + 1.05, .15)); op(PT, th); S(PTg, "transform", "translateX(" + (-100 + 260 * frac((t - L.res) * 1.3)).toFixed(1) + "%)");
    op(PA, seg(t, L.res + 1.0, .25));
    op(shim, th * 0.9); tf(shim, -0.6 * 900 + 1800 * frac((t - L.res) * 0.9), 0);
    // behind the reveal edge, each part of the crafted page settles in as the sweep passes it (film only, never under a drag)
    var s0 = L.res + 1.0, sweep = !RM && DV.w < 0.01 && t >= s0 && t < s0 + SWD + 0.8;
    CL.forEach(function (c) { var e = sweep ? E.o3(seg(t, c.tk, 0.45)) : 1; tf(c.el, 8 * (1 - e), 0); op(c.el, 0.78 + 0.22 * e); });
    // the one accent fills the primary button once the page is in
    op(acc, !RM && t >= s0 ? E.o3(seg(t, s0 + SWD + 0.1, .4)) : 1);
  }
  function setFromX(x) {
    var r = DVE.site.getBoundingClientRect(); if (!r.width) return;
    DV.u = cl((x - r.left) / r.width, 0, 1); DV.on = true; DV.last = performance.now(); if (!running && booted) draw();
  }
  function release() { DV.on = false; DV.drag = null; DV.u = .5; }
  DVE.site.addEventListener("pointerdown", function (e) {
    if (e.button > 0) return;
    DV.drag = { id: e.pointerId, mouse: e.pointerType === "mouse" };
    try { DVE.site.setPointerCapture(e.pointerId); } catch (x) {}
    if (DV.drag.mouse) { e.preventDefault(); setFromX(e.clientX); } else { DV.on = true; DV.u = DV.pos; DV.last = performance.now(); }
  });
  DVE.site.addEventListener("pointermove", function (e) {
    if (DV.drag && e.pointerId === DV.drag.id) setFromX(e.clientX);
    else if (DV.on) DV.last = performance.now(); // a pointer resting over the preview keeps the visitor's position
  });
  function up(e) { if (!DV.drag || e.pointerId !== DV.drag.id) return; if (e.type === "pointerup") setFromX(e.clientX); DV.drag = null; DV.last = performance.now(); }
  DVE.site.addEventListener("pointerup", up); DVE.site.addEventListener("pointercancel", up); DVE.site.addEventListener("lostpointercapture", up);
  DVE.h.addEventListener("keydown", function (e) {
    var k = e.key, v = DV.on ? DV.u : DV.pos, st = e.shiftKey ? .1 : .05;
    if (k === "ArrowLeft" || k === "ArrowDown") v -= st; else if (k === "ArrowRight" || k === "ArrowUp") v += st;
    else if (k === "PageDown") v -= .25; else if (k === "PageUp") v += .25; else if (k === "Home") v = 0; else if (k === "End") v = 1; else return;
    e.preventDefault(); DV.u = cl(v, 0, 1); DV.on = true; DV.last = performance.now(); if (!running && booted) draw();
  });
  DVE.h.addEventListener("focus", function () { var fv = true; try { fv = DVE.h.matches(":focus-visible"); } catch (x) {} DV.focus = fv; if (fv) { DV.on = true; DV.u = DV.pos; DV.last = performance.now(); } });
  DVE.h.addEventListener("blur", function () { DV.focus = false; DV.last = performance.now(); });
  // ---------- Roblox: a dead swing, then the prompt's game feel: hit-stop, hit flash, knockback, shake
  var RB = { cam: Q(".cam", panes[1]), en: Q(".fig.e", panes[1]), fl: Q(".flash", panes[1]), sw: Q(".sword", panes[1]), sp: QA(".spark i", panes[1]), ring: Q(".ring", panes[1]) };
  function roblox(t, L, now) {
    var ang, r = seg(t, L.res, L.resD);
    if (t < L.res) { var a = frac(Math.max(0, t) * 0.75); ang = -65 + 110 * (a < .5 ? E.io(a / .5) : 1 - E.io((a - .5) / .5)); }
    else if (r < .18) ang = -65 - 30 * E.o3(r / .18);
    else if (r < .25) ang = -95 + 115 * E.i2((r - .18) / .07);
    else if (r < .40) ang = 20; // hit-stop: the swing freezes on contact
    else if (r < .52) ang = 20 + 40 * E.o3((r - .4) / .12);
    else ang = 60 - 125 * E.io(seg(r, .62, .3));
    S(RB.sw, "transform", "rotate(" + ang.toFixed(1) + "deg)");
    var hit = r >= .25;
    op(RB.fl, hit ? 1 - seg(r, .38, .12) : 0);
    var kb = E.expo(seg(r, .40, .35)); tf(RB.en, 70 * kb, -6 * bell(seg(r, .4, .3)), 1, 1, 14 * bell(seg(r, .4, .55)));
    var sh = hit && r < .62 ? (1 - seg(r, .25, .37)) : 0; tf(RB.cam, Math.sin(r * 190) * 9 * sh, Math.cos(r * 150) * 6 * sh);
    RB.sp.forEach(function (s, i) { var v = seg(r, .25, .14), w = 1 - seg(r, .34, .14); S(s, "transform", "rotate(" + (i * 51 - 20) + "deg) translateX(" + (8 + 26 * E.o3(v)).toFixed(1) + "px) scaleX(" + (E.o3(v) * w).toFixed(3) + ")"); op(s, hit ? w : 0); });
    var rv = seg(r, .25, .3); tf(RB.ring, 0, 0, .3 + 1.4 * E.o3(rv)); op(RB.ring, hit ? 1 - rv : 0);
  }
  // ---------- Midjourney: the image resolves out of noise
  var MJ = { shot: Q(".shot", panes[2]), img: Q(".shot img", panes[2]), cv: Q(".shot canvas", panes[2]), meta: Q(".shot .meta", panes[2]) };
  function mj(t, L) {
    var r = seg(t, L.res - 0.1, L.resD + 0.1);
    op(MJ.shot, seg(r, 0, .1)); op(MJ.cv, 1 - E.io(seg(r, .04, .7)));
    var k = E.o3(seg(r, 0, .9)); S(MJ.img, "filter", r <= 0 ? "none" : k >= 1 ? "none" : "blur(" + (22 * (1 - k)).toFixed(1) + "px) saturate(" + (0.2 + 0.8 * k).toFixed(2) + ")"); tf(MJ.img, 0, 0, 1.08 - 0.08 * k);
    op(MJ.meta, seg(r, .8, .2));
  }
  // ---------- Suno: the voice waveform becomes music
  var SU = { trk: Q(".trk.new", panes[3]), tags: QA(".trk.new .tags span", panes[3]), ph: Q(".playhead", panes[3]) };
  function suno(t, L, now) {
    var r = seg(t, L.res - 0.1, L.resD + 0.1); op(SU.trk, seg(r, 0, .12)); tf(SU.trk, 0, 14 * (1 - E.o3(seg(r, 0, .2))));
    var n = G.bars.length;
    G.bars.forEach(function (b, i) { var k = E.back(seg(r, .08 + (i / n) * .42, .28)), pulse = r >= 1 ? 1 + 0.1 * Math.sin(now * 9 + i * 0.7) : 1; S(b, "transform", "scaleY(" + (mix(.02, G.barH[i], k) * pulse).toFixed(3) + ")"); });
    SU.tags.forEach(function (s, i) { op(s, seg(r, .3 + i * .05, .15)); });
    op(SU.ph, seg(r, .6, .1)); S(SU.ph, "transform", "translateX(" + (SU.ph.parentNode.clientWidth * 0.62 * seg(r, .6, .4)).toFixed(1) + "px)");
  }
  // ---------- Slack: the message itself is posted
  var SL = { m: Q(".sm.new", panes[4]), ty: Q(".typing", panes[4]) };
  function slack(t, L) {
    var r = seg(t, L.res, L.resD), v = seg(r, .05, .35); op(SL.m, seg(r, .05, .15)); tf(SL.m, 0, 26 * (1 - E.back(v)), .96 + .04 * E.o3(v)); op(SL.ty, seg(r, .55, .15));
  }

  // ---------- driving T: a clock, not the scroll position. The film plays while the hero is in view and the tab is
  // visible, holds on the end frame, then dips back to scene 1. The page always scrolls natively.
  var T = 0, clk = 0, last = 0, inView = true, running = false, booted = false, playing = !RM, holdUntil = 0, fading = false;
  var START_DELAY = 400, HOLD_END = 4500, RM_STEP = 3600, KEYS = null;
  function keys() { return KEYS || (KEYS = [0].concat(SC.map(function (s) { return s.t0 + s.L.end - 0.02; })).concat([TOTAL])); }
  function rate(t) { return t < 1.9 ? 0.62 : 1; } // the opening reads at a calmer pace
  function draw() { render(T, clk, 0.016); }
  function fadeTo(fn) { // a short dip of the stage for chapter jumps and the loop: never a hard cut
    if (!xs.animate) { fn(); return; }
    fading = true;
    var a = xs.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 200, easing: "cubic-bezier(.4,0,1,1)", fill: "forwards" });
    a.onfinish = function () { fn(); a.cancel(); fading = false; xs.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 420, easing: "cubic-bezier(.16,1,.3,1)" }); start(); };
  }
  function frameLoop(nowMs) {
    var dt = last ? Math.min(0.05, (nowMs - last) / 1000) : 0; last = nowMs;
    if (playing && !fading && nowMs >= holdUntil) {
      if (RM) { var K = keys(), i = 0; K.forEach(function (k, j) { if (T >= k - 0.01) i = j; }); var nx = K[(i + 1) % K.length]; holdUntil = nowMs + RM_STEP; fadeTo(function () { T = nx; draw(); }); }
      else if (T < TOTAL) { T = Math.min(TOTAL, T + dt * rate(T)); clk += dt; if (T >= TOTAL) holdUntil = nowMs + HOLD_END; }
      else fadeTo(function () { T = 0; release(); holdUntil = performance.now() + 900; draw(); });
    }
    if (!fading) render(T, clk, dt || 0.016);
    if (inView && !document.hidden && (playing || fading)) requestAnimationFrame(frameLoop); else running = false;
  }
  function start() { if (booted && !running && inView && !document.hidden) { running = true; last = 0; requestAnimationFrame(frameLoop); } }
  function syncPP() { ppB.setAttribute("aria-label", playing ? "Pause the story" : "Play the story"); ppB.setAttribute("data-paused", playing ? "0" : "1"); }
  ppB.addEventListener("click", function () { playing = !playing; if (playing) holdUntil = performance.now() + (RM ? 300 : 0); syncPP(); start(); });
  railB.forEach(function (bt, i) { bt.addEventListener("click", function () {
    var to = RM ? keys()[i + 1] : SC[i].t0 + (i ? 0.02 : 1.6);
    if (!RM) playing = true; syncPP();
    fadeTo(function () { T = to; release(); holdUntil = performance.now() + (RM ? RM_STEP : 200); draw(); });
  }); });
  var rz = 0; addEventListener("resize", function () { clearTimeout(rz); rz = setTimeout(function () { if (booted) { layout(); draw(); } }, 120); });
  document.addEventListener("visibilitychange", function () { if (!document.hidden) start(); });
  if ("IntersectionObserver" in window) new IntersectionObserver(function (es) { inView = es[0].isIntersecting; if (inView) start(); }).observe(story);
  function boot(waited) {
    if (booted) return; booted = true;
    layout(); T = 0; draw(); xs.classList.add("on"); syncPP();
    // where the browser painted before this ran (no render-blocking support), arrive as one calm fade, never a pop
    if (!waited && performance.getEntriesByType) waited = performance.getEntriesByType("paint").length > 0;
    if (waited && xs.animate) xs.animate([{ opacity: 0 }, { opacity: 1 }], { duration: RM ? 200 : 520, easing: "cubic-bezier(.16,1,.3,1)" });
    holdUntil = performance.now() + START_DELAY; start();
    window.__X = { ready: true, total: TOTAL, scenes: SC.map(function (s) { return { app: s.app, t0: s.t0, end: s.L.end, L: s.L }; }), end: END,
      T: function () { return T; }, seek: function (t) { T = cl(t, 0, TOTAL); clk = T; release(); layout(); draw(); }, divider: function () { return { pos: DV.pos, on: DV.on, w: DV.w }; }, pause: function () { playing = false; syncPP(); }, play: function () { playing = true; syncPP(); start(); } };
  }
  // fonts: InterX is preloaded with font-display: optional, so whatever face is on screen at first paint stays for the
  // whole visit. Boot at once, so the first painted frame is already the composed stage (no wait, no fade-in, no swap).
  boot(false);
  // a face that lands after boot (only inside the optional-font block period, before text is shown) re-measures the stage
  if (document.fonts && document.fonts.addEventListener) document.fonts.addEventListener("loadingdone", function () { if (booted) { layout(); draw(); } });

  // ---------- the page below: readable without JS and without being scrolled into. One short exponential ease-out per
  // block, started just before it reaches the viewport, once; anything already on screen is left alone. Never re-animates.
  (function () {
    QA(".variety .said-line s, .x-static s", document).forEach(function (s) { s.style.display = "inline-block"; });
    QA(".card .said s, .mode .said s", document).forEach(function (s) { s.style.display = "inline-block"; });
    if (RM || !("IntersectionObserver" in window) || !Element.prototype.animate) return;
    var EZ = "cubic-bezier(.16,1,.3,1)";
    var groups = [".steps > .step", ".targets > div", ".trio > article", ".modes > .mode", ".areas > .card", ".stats > .stat", ".bake", ".priv > div", ".oss > *", ".get .ctas"];
    var items = [];
    QA("main section h2", document).forEach(function (h) { if (!story.contains(h)) items.push({ el: h, k: "t" }); });
    QA("main section .sub, main section .kicker, .variety .said-line, .anyway", document).forEach(function (n) { items.push({ el: n, k: "t", d: 50 }); });
    groups.forEach(function (sel) { QA(sel, document).forEach(function (n, i) { items.push({ el: n, k: "b", d: (i % 3) * 50 }); }); });
    QA(".bar i", document).forEach(function (n) { items.push({ el: n, k: "bar" }); });
    var io = new IntersectionObserver(function (es) {
      es.forEach(function (en) {
        if (!en.isIntersecting) return; io.unobserve(en.target);
        var it = en.target.__x, n = it.el, d = it.d || 0;
        if (en.boundingClientRect.top < innerHeight - 4) return; // already on screen: leave it exactly as it is
        if (it.k === "bar") { n.animate([{ transform: "scaleX(0)" }, { transform: "scaleX(1)" }], { duration: 800, delay: 150, easing: EZ, fill: "backwards" }); return; }
        n.animate([{ opacity: 0, transform: "translateY(12px)" }, { opacity: 1, transform: "none" }], { duration: it.k === "t" ? 420 : 480, delay: d, easing: EZ, fill: "backwards" });
        if (it.k === "b") QA("s", n).forEach(function (s, j) { try { s.animate([{ transform: "scaleX(0)" }, { transform: "scaleX(1)" }], { duration: 360, delay: d + 420 + j * 90, easing: EZ, fill: "backwards", pseudoElement: "::after" }); } catch (x) {} });
      });
    }, { rootMargin: "0px 0px 60% 0px" });
    items.forEach(function (it) { it.el.__x = it; io.observe(it.el); });
  })();
  // ---------- nav anchors: smooth only here, and only without a reduced-motion request
  QA('.nav a[href^="#"], footer a[href^="#"]', document).forEach(function (a) {
    a.addEventListener("click", function (e) {
      var id = a.getAttribute("href").slice(1), t = id && id !== "top" ? document.getElementById(id) : null;
      if (id && id !== "top" && !t) return;
      e.preventDefault();
      var b = matchMedia("(prefers-reduced-motion: reduce)").matches ? "auto" : "smooth";
      if (t) t.scrollIntoView({ behavior: b, block: "start" }); else scrollTo({ top: 0, behavior: b });
      if (history.pushState) history.pushState(null, "", "#" + id);
    });
  });
})();
