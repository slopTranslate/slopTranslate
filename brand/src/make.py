import json,math
G=json.load(open('glyphs.json'))
def squircle(cx=512,cy=512,a=412,n=5.2,N=240):
    pts=[]
    for i in range(N):
        t=2*math.pi*i/N; c,s=math.cos(t),math.sin(t)
        pts.append((cx+a*math.copysign(abs(c)**(2/n),c), cy+a*math.copysign(abs(s)**(2/n),s)))
    return 'M'+' L'.join(f'{x:.1f} {y:.1f}' for x,y in pts)+'Z'
SQ=squircle()
def word(key,width,cx,baseline):
    g=G[key]; x0,y0,x1,y1=g['bounds']; s=width/(x1-x0)
    tx=cx-(x0+x1)/2*s
    return f'<path transform="translate({tx:.2f} {baseline:.2f}) scale({s:.5f})" d="{g["d"]}"/>', s
def sliced(key,width,cx,baseline,cut,shift,angle,fill,bg,xh=-1077):
    p,s=word(key,width,cx,baseline)
    ymid=baseline+xh/2*s
    # cut line through (cx,ymid) with angle; top part shifted along the cut
    a=math.radians(angle); dx,dy=math.cos(a),math.sin(a)
    big=4000
    def half(sign):
        # polygon on one side of the line, offset by cut/2
        ox,oy=-dy*sign*cut/2,dx*sign*cut/2
        px,py=cx+ox,ymid+oy
        nx,ny=-dy*sign*big,dx*sign*big
        return f'M{px-dx*big:.1f} {py-dy*big:.1f} L{px+dx*big:.1f} {py+dy*big:.1f} L{px+dx*big+nx:.1f} {py+dy*big+ny:.1f} L{px-dx*big+nx:.1f} {py-dy*big+ny:.1f}Z'
    uid=f'{key.replace(":","")}{width}{cut}{shift}{angle}'.replace('.','_').replace('-','m')
    sx,sy=dx*shift,dy*shift
    return (f'<defs><clipPath id="t{uid}"><path d="{half(-1)}"/></clipPath><clipPath id="b{uid}"><path d="{half(1)}"/></clipPath></defs>'
            f'<g fill="{fill}"><g clip-path="url(#b{uid})">{p}</g><g transform="translate({sx:.2f} {sy:.2f})"><g clip-path="url(#t{uid})">{p}</g></g></g>')
def icon(var,size=1024,word_w=640):
    cut,shift,angle={'plain':(26,0,0),'offset':(24,16,0),'angled':(24,14,-8)}[var]
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 1024 1024"><path d="{SQ}" fill="#0a0a0a"/>{sliced("Black:slop",word_w,512,600,cut,shift,angle,"#f5f5f5","#0a0a0a")}</svg>'
def small_s(var,size):
    cut,shift,angle={'plain':(70,0,0),'offset':(64,40,0),'angled':(64,36,-8)}[var]
    return f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 1024 1024"><path d="{SQ}" fill="#0a0a0a"/>{sliced("Black:s",520,512,780,cut,shift,angle,"#f5f5f5","#0a0a0a")}</svg>'
def menu_word(var,h,color):
    # template glyph: sliced 'slop' for a variable-width status item, viewBox height 18
    cut,shift,angle={'plain':(1.4,0,0),'offset':(1.3,0.9,0),'angled':(1.3,0.8,-8)}[var]
    w=34
    return f'<svg xmlns="http://www.w3.org/2000/svg" height="{h}" width="{h*w/18:.1f}" viewBox="0 0 {w} 18">{sliced("Black:slop",31,w/2,12.6,cut,shift,angle,color,"none")}</svg>'
def menu_s(var,h,color):
    cut,shift,angle={'plain':(1.6,0,0),'offset':(1.5,1.0,0),'angled':(1.5,0.9,-8)}[var]
    return f'<svg xmlns="http://www.w3.org/2000/svg" height="{h}" width="{h}" viewBox="0 0 18 18">{sliced("Black:s",12,9,14.2,cut,shift,angle,color,"none")}</svg>'
if __name__=='__main__':
    rows=[]
    names={'plain':'C1. Straight cut','offset':'C2. Cut and shifted','angled':'C3. Angled cut'}
    notes={'plain':'Your pick as drawn, cleaned up: real macOS icon shape, Inter Display Black.','offset':'The top half slides over a little, like the word was actually cut. Reads as sliced, not crossed out.','angled':'A slight blade angle. More motion, a bit louder.'}
    for v in ['plain','offset','angled']:
        rows.append(f'''<div class="row"><div><h2>{names[v]}</h2><p>{notes[v]}</p></div>{icon(v,256)}
<div class="small">{icon(v,64)}{small_s(v,64)}<span class="cap">64: word, or just s</span><div style="display:flex;gap:10px;align-items:center">{icon(v,32)}{small_s(v,32)}{small_s(v,16)}</div><span class="cap">32 and 16</span></div>
<div class="bars"><div class="bar light">Menu bar {menu_word(v,18,"#0a0a0a")} {menu_s(v,18,"#0a0a0a")}<span class="cap">real Retina size: word, or s</span></div>
<div class="bar dark">Menu bar {menu_word(v,18,"#f5f5f5")} {menu_s(v,18,"#f5f5f5")}</div>
<div class="lock">{icon(v,48)}<span class="word">slopTranslate</span></div></div></div>''')
    html=open('sheet.html').read().split('<svg width="0"')[0]+''.join(rows)+'</body></html>'
    html=html.replace('.cap{','.cap{')+''
    html=html.replace('</style>','.cap{font-size:12px;color:#888}.small{gap:8px}</style>')
    open('sheet2.html','w').write(html)
    for v in ['plain','offset','angled']:
        open(f'icon-{v}.svg','w').write(icon(v))
