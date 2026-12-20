#!/usr/bin/env python3
"""Writes lab/x/index.html from the live site/index.html: same page, the hero swapped for the pinned
"One shot" story (built by x.js), plus x.css / x.js. Without JS the original hero shows as a static block.
Run: python3 site/lab/x/build-x.py"""
import pathlib, re
x = pathlib.Path(__file__).resolve().parent
site = x.parent.parent
src = (site / "index.html").read_text()

HEAD = ('<link rel="preload" href="vendor/InterVariable.woff2" as="font" type="font/woff2" crossorigin>\n'
        '<link rel="stylesheet" href="style.css">\n<link rel="stylesheet" href="x.css">\n'
        '<script>document.documentElement.classList.add("js");'
        'if(matchMedia("(prefers-reduced-motion: reduce)").matches)document.documentElement.classList.add("rm")</script>')

a = src.index('<div class="wrap hero">')
b = src.index('<section id="how">')
hero = src[a:b]
# Static hero (no JS): the live hero minus its JS demo stage, plus the case-1 before/after as plain text.
static = hero[:hero.index('<div class="stage" id="stage"')]
static = static.replace('<div class="wrap hero">', '<div class="wrap hero x-static">', 1)
static += '''  <figure class="x-fallback">
    <p class="ctx">Cursor &middot; eval case 1</p>
    <p class="said-line">&ldquo;<s>ok so</s> the hero section looks <s>kinda</s> cheap <s>honestly, like,</s> make it feel more premium, more like linear <s>or something</s>, and the buttons are <s>kind of</s> all over the place&rdquo;</p>
    <p class="res">Redesign the hero section to feel premium and in the spirit of Linear, using restraint, generous whitespace, considered typography, and a single accent color. Align the buttons into a clear hierarchy with one primary and one secondary style, shared size, and grid\u2011aligned placement. Keep the existing content and functionality unchanged. Check it in the browser at phone and desktop width before you call it done.</p>
    <p class="src">gpt-oss-120b &middot; 797 ms</p>
  </figure>
</div>
'''
story = '<section class="story" id="story" aria-label="Story: a sloppy spoken request becomes an expert prompt, lands in the app, and the app\'s result transforms"></section>\n\n'
html = src[:a] + static + story + src[b:]
html = html.replace('<link rel="stylesheet" href="style.css">', HEAD, 1)
html = html.replace('<script src="demo.js" defer></script>', '<script src="x.js" defer></script>', 1)
html = html.replace('<html lang="en">', '<html lang="en" data-motion="x">', 1)
assert html.count('x.js') == 1 and 'id="story"' in html and 'id="how"' in html
(x / "index.html").write_text(html)
print("wrote", x / "index.html", len(html))
