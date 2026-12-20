// Hero demo: live words -> filler struck and dripped away -> the prompt streams in.
// Every "said", span and prompt is real: spans from `slop score`, prompts from evals/ab-v2.md.
(function () {
  "use strict";

  var EXAMPLES = [
    {
      app: "Cursor", where: "Cursor · Unity platformer",
      cap: "eval case 3 · gpt-oss-120b on Cerebras · full prompt in 577 ms",
      said: "um so the jump feels super floaty, like he just hangs up there forever, and the landing is kind of meh, fix it",
      spans: [[0, 2], [35, 39], [91, 98]], removed: 4,
      out: "The jump feels floaty and the player hangs at the top too long, and the landing feels meh. Make the jump feel snappier and weightier and give the landing more impact, using the game-feel options that fit: a faster fall than rise, variable jump height, a landing squash or dust puff, and a satisfying landing sound. Keep the rest of the platformer mechanics unchanged and play-test the result before marking it done."
    },
    {
      app: "Roblox Studio", where: "Roblox Studio",
      cap: "eval case 11 · qwen-3.8-27b, the optional quality model · 791 ms",
      said: "yo chat look at this, the sword is so bad bro, like when I hit the guy nothing happens, make it feel like a real game, like actually good, it's so bad",
      spans: [[0, 7], [8, 20], [35, 41], [42, 45], [47, 51], [119, 132], [139, 150]], removed: 14,
      out: "My sword hits feel like nothing happens when I hit someone. Make combat feel impactful, like a real game, using the game-feel tools that fit: hit-stop, a hit flash on the target, knockback, a punchy hit sound, a clear swing, and a small camera shake. Keep everything else about the sword as it is. Test it in Play mode."
    },
    {
      app: "Veo in Flow", where: "Google Flow",
      cap: "eval case 8 · gpt-oss-120b on Cerebras · 315 ms",
      said: "like a drone shot flying over tokyo at night, slow, neon everywhere, kinda blade runner, and then it goes down to a guy standing in the rain",
      spans: [[0, 4], [69, 74]], removed: 2,
      out: "Aerial flyover of Tokyo at night, slow forward drift over neon-lit skyscrapers and rain-slick streets, then a descending crane move down to a lone man standing in the rain, wet street reflections and a moody, cyber-punk glow."
    },
    {
      app: "Cursor", where: "Cursor · Next.js + Tailwind",
      cap: "eval case 1 · gpt-oss-120b, reasoning medium · 1,107 ms",
      said: "ok so the hero section looks kinda cheap honestly, like, make it feel more premium, more like linear or something, and the buttons are kind of all over the place",
      spans: [[0, 5], [29, 34], [41, 49], [51, 55], [101, 113], [135, 142]], removed: 9,
      out: "Make the hero section feel premium instead of cheap. Choose a restrained layout with generous whitespace and a single accent, a dark-dense style with precise small type and subtle motion, or a clean minimal design with clear hierarchy and a primary button. Keep the existing copy and images, but reorganize the buttons into a primary/secondary hierarchy aligned to a grid. Show me a screenshot of the result before you consider it done."
    },
    {
      app: "Suno", where: "Suno",
      cap: "eval case 9 · gpt-oss-120b on Cerebras · 404 ms",
      said: "make a chill lofi beat for studying, kinda sad but cozy, rain sounds maybe, no vocals",
      spans: [[37, 42]], removed: 1,
      out: "lo-fi hip hop, melancholic, soft piano and warm keys, rain ambience, instrumental, laid-back"
    }
  ];

  var $ = function (id) { return document.getElementById(id); };
  var out = $("out"), said = $("said"), score = $("score"), wave = $("wave"), cap = $("cap"),
      where = $("stage-where"), body = $("pill-body"), dots = $("dots"), stage = $("stage"), mode = $("mode");
  if (!out) return;

  var reduce = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  var run = 0, idx = 0, visible = true, waveTimer = null;

  // Waveform bars
  var BARS = 22;
  for (var b = 0; b < BARS; b++) wave.appendChild(document.createElement("i"));
  function waveOn() {
    wave.classList.remove("flat"); wave.classList.add("live");
    clearInterval(waveTimer);
    waveTimer = setInterval(function () {
      var bars = wave.children;
      for (var i = 0; i < bars.length; i++) {
        var mid = 1 - Math.abs(i - (bars.length - 1) / 2) / (bars.length / 2);
        bars[i].style.height = (2 + Math.random() * 16 * (0.35 + mid)) + "px";
      }
    }, 90);
  }
  function waveOff() {
    clearInterval(waveTimer); waveTimer = null;
    wave.classList.add("flat"); wave.classList.remove("live");
  }

  // Build the "said" line: words as fade-in spans, filler spans grouped.
  // A filler swallows one following comma/space so the sentence closes up cleanly when it leaves.
  function buildSaid(ex) {
    said.textContent = "";
    var t = ex.said, pos = 0, words = [];
    var spans = ex.spans.map(function (s) {
      var a = s[0], e = s[1];
      if (t[e] === "," && t[e + 1] === " " && (a === 0 || t[a - 1] === " ")) e += 2;
      else if (t[e] === " ") e += 1;
      return [a, e];
    });
    function addText(str) {
      str.split(/(\s+)/).forEach(function (part) {
        if (!part) return;
        if (/^\s+$/.test(part)) { said.appendChild(document.createTextNode(part)); return; }
        var w = document.createElement("span"); w.className = "w"; w.textContent = part;
        said.appendChild(w); words.push(w);
      });
    }
    var slops = [];
    spans.forEach(function (s) {
      if (s[0] > pos) addText(t.slice(pos, s[0]));
      var el = document.createElement("span"); el.className = "slop w";
      el.textContent = t.slice(s[0], s[1]);
      var drop = document.createElement("i"); drop.className = "drop"; el.appendChild(drop);
      said.appendChild(el); words.push(el); slops.push(el);
      pos = s[1];
    });
    if (pos < t.length) addText(t.slice(pos));
    return { words: words, slops: slops };
  }

  // Reserve the tallest moment (full prompt + said line) so the page never jumps.
  function reserve() {
    var probe = document.createElement("div");
    probe.style.cssText = "position:absolute;visibility:hidden;left:0;right:0;top:0";
    body.appendChild(probe);
    var max = 0;
    EXAMPLES.forEach(function (ex) {
      probe.innerHTML = "";
      var o = document.createElement("div"); o.className = "out"; o.textContent = ex.out;
      var s = document.createElement("div"); s.className = "said"; s.textContent = ex.said;
      probe.appendChild(o); var ho = probe.offsetHeight;
      probe.removeChild(o); probe.appendChild(s); var hs = probe.offsetHeight;
      max = Math.max(max, ho, hs);
    });
    body.removeChild(probe);
    body.style.minHeight = max + "px";
  }

  function sleep(ms, my) {
    return new Promise(function (res, rej) {
      setTimeout(function () { (my === run) ? res() : rej("cancel"); }, ms);
    });
  }
  function waitVisible(my) {
    return new Promise(function (res, rej) {
      (function check() {
        if (my !== run) return rej("cancel");
        if (visible && !document.hidden) return res();
        setTimeout(check, 400);
      })();
    });
  }

  function setDots(i) {
    Array.prototype.forEach.call(dots.children, function (d, j) { d.setAttribute("aria-current", j === i ? "true" : "false"); });
  }

  function showStatic(ex) {
    out.textContent = ex.out; said.textContent = ""; score.textContent = "-" + ex.removed + " slop";
    score.classList.add("on"); where.textContent = ex.where; cap.textContent = ex.cap;
  }

  async function play(i, my) {
    var ex = EXAMPLES[i];
    setDots(i);
    out.textContent = ""; score.classList.remove("on"); score.textContent = "-0 slop";
    said.className = "said"; said.style.cssText = "";
    where.textContent = ex.where; cap.textContent = ex.cap;
    var built = buildSaid(ex);
    await waitVisible(my);
    await sleep(500, my);

    // 1. Listening: live words.
    waveOn();
    for (var w = 0; w < built.words.length; w++) {
      built.words[w].classList.add("on");
      await sleep(70 + Math.random() * 70, my);
    }
    await sleep(380, my);
    waveOff();

    // 2. Let go: strike the filler, then it drips away.
    for (var s = 0; s < built.slops.length; s++) {
      built.slops[s].classList.add("struck");
      await sleep(110, my);
    }
    await sleep(260, my);
    score.classList.add("on");
    var perDrip = ex.removed / Math.max(1, built.slops.length), shown = 0;
    for (var d = 0; d < built.slops.length; d++) {
      var el = built.slops[d];
      el.style.maxWidth = el.offsetWidth + "px";
      el.classList.add("drip");
      (function (el) {
        // Collapse only after the drip has played; hide first so nothing can overlap the next word.
        setTimeout(function () { el.style.visibility = "hidden"; el.style.overflow = "hidden"; el.style.maxWidth = "0px"; }, 660);
      })(el);
      shown = Math.round(perDrip * (d + 1));
      score.textContent = "-" + shown + " slop";
      await sleep(90, my);
    }
    score.textContent = "-" + ex.removed + " slop";
    await sleep(520, my);

    // 3. The prompt streams in; the said line folds away under it.
    said.style.maxHeight = said.offsetHeight + "px";
    said.offsetHeight; // commit the height before collapsing
    said.style.overflow = "hidden";
    said.style.transition = "opacity .35s ease, transform .35s ease, max-height .7s cubic-bezier(.4,0,.2,1) .15s";
    said.classList.add("away"); said.style.maxHeight = "0px";
    var text = ex.out, n = 0, step = Math.max(2, Math.ceil(text.length / 75));
    var caret = document.createElement("span"); caret.className = "caret";
    while (n < text.length) {
      n = Math.min(text.length, n + step + Math.floor(Math.random() * 3));
      out.textContent = text.slice(0, n); out.appendChild(caret);
      await sleep(20, my);
    }
    out.textContent = text;
    await sleep(4200, my);
    said.style.transition = "";
    out.style.transition = "opacity .35s"; out.style.opacity = "0";
    await sleep(380, my);
    out.style.opacity = ""; out.style.transition = "";
  }

  async function loop(start) {
    var my = ++run; idx = start;
    try {
      for (;;) {
        if (reduce) { setDots(idx); showStatic(EXAMPLES[idx]); await sleep(6000, my); }
        else await play(idx, my);
        idx = (idx + 1) % EXAMPLES.length;
      }
    } catch (e) { if (e !== "cancel") throw e; }
  }

  EXAMPLES.forEach(function (ex, i) {
    var d = document.createElement("button");
    d.type = "button"; d.setAttribute("role", "tab");
    d.setAttribute("aria-label", "Example " + (i + 1) + ": " + ex.where);
    d.addEventListener("click", function () { waveOff(); loop(i); });
    dots.appendChild(d);
  });

  if ("IntersectionObserver" in window) {
    new IntersectionObserver(function (es) { visible = es[0].isIntersecting; }, { threshold: 0.2 }).observe(stage);
  }
  var rt; window.addEventListener("resize", function () { clearTimeout(rt); rt = setTimeout(reserve, 150); });

  var nav = $("nav");
  window.addEventListener("scroll", function () { nav.classList.toggle("scrolled", window.scrollY > 8); }, { passive: true });

  reserve();
  mode.textContent = "Cracked";
  // ?demo=N shows example N finished and still (screenshots, no-motion checks).
  var q = new URLSearchParams(location.search);
  // ?demo=N&stage=listen|struck|drip|stream freezes one moment of the morph (visual checks).
  if (q.has("demo")) {
    var k = +q.get("demo") || 0, st = q.get("stage"), ex = EXAMPLES[k];
    setDots(k);
    if (!st) { showStatic(ex); return; }
    where.textContent = ex.where; cap.textContent = ex.cap;
    var bl = buildSaid(ex);
    bl.words.forEach(function (w) { w.classList.add("on"); });
    if (st === "listen") {
      wave.classList.remove("flat"); wave.classList.add("live");
      Array.prototype.forEach.call(wave.children, function (bar, i) { bar.style.height = (3 + ((i * 7) % 13)) + "px"; });
      return;
    }
    bl.slops.forEach(function (el) { el.classList.add("struck"); });
    if (st === "struck") return;
    score.classList.add("on"); score.textContent = "-" + ex.removed + " slop";
    bl.slops.forEach(function (el) {
      el.classList.add("drip");
      [el, el.firstElementChild].forEach(function (n) { n.style.animationDelay = "-0.3s"; n.style.animationPlayState = "paused"; });
    });
    if (st === "drip") return;
    bl.slops.forEach(function (el) { el.style.visibility = "hidden"; el.style.overflow = "hidden"; el.style.maxWidth = "0px"; });
    said.style.opacity = "0.35";
    out.textContent = ex.out.slice(0, Math.round(ex.out.length * 0.45));
    var c = document.createElement("span"); c.className = "caret"; out.appendChild(c);
    return;
  }
  loop(0);
})();
