#!/usr/bin/env python3
"""Build dist/ for the pre-launch site: the repo is still private, so no link may point at GitHub.
Download buttons become a disabled "Coming soon"; GitHub links and the Gatekeeper note go away.
Run: python3 -I site/prelaunch.py  (from the repo root or site/)."""
import os, re, shutil, sys
here = os.path.dirname(os.path.abspath(__file__))
dist = os.path.join(here, 'dist')
shutil.rmtree(dist, ignore_errors=True)
os.makedirs(dist)
for f in ['style.css', 'demo.js', 'favicon.svg', 'og.png']:
    shutil.copy(os.path.join(here, f), dist)
s = open(os.path.join(here, 'index.html')).read()
GH = 'https://github.com/slopTranslate/slopTranslate'
SOON = '<span class="{cls} soon" aria-disabled="true">Coming soon</span>'
# download buttons (keep their classes, drop the icon)
s = re.sub(r'<a class="([^"]*btn[^"]*)" href="' + re.escape(GH) + r'/releases/latest">.*?</a>',
           lambda m: SOON.format(cls=m.group(1)), s, flags=re.S)
# source buttons
s = re.sub(r'<a class="(btn[^"]*)" href="' + re.escape(GH) + r'">\s*<svg.*?</svg>\s*Source on GitHub\s*</a>',
           '<span class="\\1 soon" aria-disabled="true">Source opens at launch</span>', s, flags=re.S)
s = re.sub(r'<p style="margin-top:26px"><a class="btn" href="' + re.escape(GH) + r'">github.com/slopTranslate</a></p>',
           '<p style="margin-top:26px"><span class="btn soon" aria-disabled="true">Source opens at launch</span></p>', s)
s = re.sub(r'\s*<a class="btn" href="' + re.escape(GH) + r'">Build from source</a>', '', s)
# nav and footer links
s = re.sub(r'\s*<a class="hide-sm" href="' + re.escape(GH) + r'">GitHub</a>', '', s)
s = re.sub(r'\s*<a href="' + re.escape(GH) + r'[^"]*">(GitHub|Releases|Issues)</a>', '', s)
# the Gatekeeper note only matters once there is a download
s = re.sub(r'\s*<p class="anyway">.*?</p>', '', s, flags=re.S)
left = [m for m in re.findall(r'href="([^"]+)"', s) if 'github.com' in m]
if left:
    sys.exit(f'prelaunch: GitHub links left: {left}')
open(os.path.join(dist, 'index.html'), 'w').write(s)
css = open(os.path.join(dist, 'style.css')).read()
css += '\n.btn.soon{opacity:.55;cursor:default;pointer-events:none}\n'
open(os.path.join(dist, 'style.css'), 'w').write(css)
print('dist ok:', sorted(os.listdir(dist)))
