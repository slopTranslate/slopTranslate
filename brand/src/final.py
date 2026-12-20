import json,math,os
from make import squircle,sliced,SQ
os.makedirs('final',exist_ok=True)
def icon(word_w=640,cut=26,baseline=600,size=1024):
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 1024 1024"><path d="{SQ}" fill="#0a0a0a"/>{sliced("Black:slop",word_w,512,baseline,cut,0,0,"#f5f5f5","#0a0a0a")}</svg>'
# big master, plus a small-size master: word fills more of the tile, thicker cut so it survives 16 and 32 px
open('final/icon.svg','w').write(icon())
open('final/icon-small.svg','w').write(icon(word_w=780,cut=44,baseline=622))
def menu(rec,color='#000'):
    w,h=36,18
    word=sliced("Black:slop",32 if not rec else 27,w/2,12.7 if not rec else 12.2,1.5 if not rec else 1.3,0,0,color,"none")
    if not rec:
        return f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">{word}</svg>'
    # recording: a solid plate with the sliced word knocked out (template-safe, same width)
    knock=word.replace(f'fill="{color}"','fill="#000"')
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><defs><mask id="m"><rect width="{w}" height="{h}" fill="#fff"/>'
            f'<g>{knock}</g></mask></defs><rect x="0.5" y="1" width="{w-1}" height="{h-2}" rx="4.5" fill="{color}" mask="url(#m)"/></svg>')
open('final/menubar.svg','w').write(menu(False))
open('final/menubar-rec.svg','w').write(menu(True))
# favicon: small master in a 32 viewBox
open('final/favicon.svg','w').write(icon(word_w=780,cut=44,baseline=622).replace('width="1024" height="1024" ',''))
print('ok')
