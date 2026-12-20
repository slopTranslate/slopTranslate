#!/usr/bin/env python3
"""Build dist/ for sloptranslate.com.
  python3 -I site/prelaunch.py --launch   the live site: GitHub links, downloads and the one-line installer
  python3 -I site/prelaunch.py            the old pre-launch copy: no GitHub links, "Coming soon" buttons
Both serve the installer at /install (curl -fsSL https://sloptranslate.com/install | sh), copied from ../install.sh."""
import os, re, shutil, sys
here = os.path.dirname(os.path.abspath(__file__))
dist = os.path.join(here, 'dist')
shutil.rmtree(dist, ignore_errors=True)
os.makedirs(dist)
# everything the page loads: the "One shot" story (x.css, x.js), its font and the generated cafe image
for f in ['style.css', 'x.css', 'x.js', 'favicon.svg', 'og.png']:
    shutil.copy(os.path.join(here, f), dist)
for d in ['vendor', 'assets']:
    shutil.copytree(os.path.join(here, d), os.path.join(dist, d))
s = open(os.path.join(here, 'index.html')).read()
LAUNCH = '--launch' in sys.argv
if not LAUNCH:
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
    # fail on any GitHub link left, in the page or in the scripts the story builds itself from
    left = [m for m in re.findall(r'href="([^"]+)"', s) if 'github.com' in m]
    for f in ['x.js', 'x.css', 'style.css']:
        if 'github.com' in open(os.path.join(here, f)).read():
            left.append(f)
    if left:
        sys.exit(f'prelaunch: GitHub links left: {left}')
# every local file the page references must be in dist
refs = re.findall(r'(?:src|href)="([^"#:]+)"', s) + re.findall(r'url\("?([^")]+)"?\)', open(os.path.join(here, 'x.css')).read())
refs += re.findall(r'"(assets/[^"]+)"', open(os.path.join(here, 'x.js')).read())
missing = [r for r in refs if not r.startswith('data:') and not os.path.exists(os.path.join(dist, r))]
if missing:
    sys.exit(f'prelaunch: missing assets: {missing}')
# lab/ (option builds, the detector fixtures, recordings) never ships
if any(os.path.exists(os.path.join(dist, d)) for d in ['lab', 'fixtures']):
    sys.exit('prelaunch: lab files leaked into dist')
open(os.path.join(dist, 'index.html'), 'w').write(s)
css = open(os.path.join(dist, 'style.css')).read()
# filter, not opacity: the story's end frame animates the buttons' opacity
if not LAUNCH:
    css += '\n.btn.soon{filter:opacity(.55);cursor:default;pointer-events:none}\n'
open(os.path.join(dist, 'style.css'), 'w').write(css)
# the one-line installer, served as text so a browser shows it instead of downloading it
shutil.copy(os.path.join(here, '..', 'install.sh'), os.path.join(dist, 'install'))
open(os.path.join(dist, '_headers'), 'w').write('/install\n  Content-Type: text/plain; charset=utf-8\n  Cache-Control: public, max-age=300\n')
print('launch' if LAUNCH else 'pre-launch', 'dist ok:', sorted(os.listdir(dist)))
