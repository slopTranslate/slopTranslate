import json
from make import sliced, G
# wordmark: sliced "slop" + "Translate" set right after it, same weight, one word
def lockup(color, h=40):
    gs=G['Black:slopTranslate']; x0,y0,x1,y1=gs['bounds']
    s=h/(y1-y0); W=(x1-x0)*s
    gsl=G['Black:slop']; sx1=gsl['bounds'][2]
    # full word path for Translate part: clip x > end of 'slop'
    tx=-x0*s; base=-y0*s
    cutx=(sx1+8)*s+tx
    full=f'<path transform="translate({tx:.2f} {base:.2f}) scale({s:.5f})" d="{gs["d"]}"/>'
    slop_w=(sx1-gsl['bounds'][0])*s
    sl=sliced('Black:slop',slop_w,tx+(gsl['bounds'][0]+sx1)/2*s,base,max(1.2,h*0.045),0,0,color,'none')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{W:.0f}" height="{h}" viewBox="0 0 {W:.1f} {h}">'
            f'<defs><clipPath id="tr{color[1:]}"><rect x="{cutx:.1f}" y="0" width="{W}" height="{h}"/></clipPath></defs>'
            f'{sl}<g fill="{color}" clip-path="url(#tr{color[1:]})">{full}</g></svg>')
L=lockup('#0a0a0a',22); D=lockup('#f5f5f5',22)
html=f'''<html><body style="margin:0;font:14px system-ui;display:flex">
<div style="background:#f3f3f3;width:300px;padding:30px 24px">
<div style="color:#888;font-size:12px;margin-bottom:10px">A. Logo as the name</div>{L}
<div style="color:#888;font-size:12px;margin:34px 0 10px">B. Logo alone</div>{L.split('<g fill')[0]+'</svg>' if False else ''}<img src="final/menubar.svg" height="22">
<div style="color:#888;font-size:12px;margin:34px 0 10px">C. Today</div><img src="final/menubar.svg" height="15"> <b style="font-size:15px;vertical-align:3px">slopTranslate</b></div>
<div style="background:#141414;width:300px;padding:30px 24px;color:#eee">
<div style="color:#888;font-size:12px;margin-bottom:10px">A. Logo as the name</div>{D}
<div style="color:#888;font-size:12px;margin:34px 0 10px">B. Logo alone</div><img src="final/menubar.svg" height="22" style="filter:invert(1)">
<div style="color:#888;font-size:12px;margin:34px 0 10px">C. Today</div><img src="final/menubar.svg" height="15" style="filter:invert(1)"> <b style="font-size:15px;vertical-align:3px">slopTranslate</b></div>
</body></html>'''
open('lockup.html','w').write(html)
open('final/wordmark.svg','w').write(lockup('#0a0a0a',64))
