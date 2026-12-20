import json,sys
from fontTools.ttLib import TTFont
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.pens.boundsPen import BoundsPen
out={}
for wt in ['Black','ExtraBold']:
    f=TTFont(f'font/extras/otf/InterDisplay-{wt}.otf'); gs=f.getGlyphSet(); cmap=f.getBestCmap(); hmtx=f['hmtx']
    for word,track in [('slop',-40),('s',0),('slopTranslate',-20)]:
        pen=SVGPathPen(gs); bp=BoundsPen(gs); x=0
        for ch in word:
            g=cmap[ord(ch)]
            t=(1,0,0,-1,x,0)
            gs[g].draw(TransformPen(pen,t)); gs[g].draw(TransformPen(bp,t))
            x+=hmtx[g][0]+track
        out[f'{wt}:{word}']=dict(d=pen.getCommands(),bounds=bp.bounds,upm=f['head'].unitsPerEm)
json.dump(out,open('glyphs.json','w'))
for k,v in out.items(): print(k,[round(b) for b in v['bounds']])
