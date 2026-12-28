"""Rebuild the self-contained nine-second README lockups with Python 3."""
from pathlib import Path
import re
root=Path(__file__).resolve().parents[1]
for mode,ink,paper in [('dark','#EFECE7','#161614'),('light','#161614','#FFFFFF')]:
    master=(root/f'Logo/primary-on-{mode}.svg').read_text()
    out=root/f'logos/lockup-{mode}'
    out.with_suffix('.svg').write_text(master)
    head,body=master.split('>',1)
    mark,word=body.split('<g fill=',1)
    letters=re.findall('<path [^>]+/>',word)
    assert len(letters)==10
    css=[]
    def move(name,raw,keys,hidden=False):
        frames=''
        if keys[0][0]>0: keys.insert(0,(0,*keys[0][1:]))
        if keys[-1][0]<9: keys.append((9,*keys[-1][1:]))
        for time,opacity,x,y in keys:
            frames+=f'{100*time/9:.4f}%{{opacity:{opacity};transform:translate({x}px,{y}px)}}'
        css.append(f'@keyframes {name}{{{frames}}}.{name}{{animation:{name} 9s cubic-bezier(.25,.7,.25,1) infinite both}}')
        return f'<g class="{name}" opacity="{0 if hidden else 1}">{raw}</g>'
    message=f'<rect x="178" y="12" width="339" height="92" rx="20" fill="none" stroke="currentColor" stroke-width="4"/><path d="M201 40h48v36h-48z M202 42l23 18 23-18" stroke="currentColor" stroke-width="4" stroke-linejoin="round" fill="none"/>'
    for j,width in enumerate([106,86,53]):
        t=.45+j*.24
        message+=move('line'+str(j),f'<rect x="270" y="{36+j*18}" width="{width}" height="7" rx="3.5" fill="{ink}"/>',[(t,0,-9,0),(t+.35,1,0,0)])
    message+=move('button',f'<rect x="397" y="32" width="99" height="52" rx="26"/><path d="M433 58l10 10 18-21" fill="none" stroke="{paper}" stroke-width="6" stroke-linecap="round" stroke-linejoin="round"/>',[(1.25,0,0,6),(1.6,1,0,0),(2.6,1,0,0),(2.74,1,0,4),(2.93,1,0,0)])
    message+=move('pointer',f'<path d="M465 62l6 40 9-12 13-3z" fill="{ink}" stroke="{paper}" stroke-width="3" stroke-linejoin="round"/>',[(1.8,0,66,16),(2.46,1,0,0),(2.6,1,0,0),(2.74,1,0,4),(2.93,1,0,0),(3.16,0,10,5)])
    art=move('draft',message,[(0,0,-40,0),(.52,1,0,0),(3.05,1,0,0),(3.55,0,115,0)],True)
    art+=move('approval',mark,[(3.15,0,290,0),(3.58,1,290,0),(3.83,1,290,0),(4.52,1,0,0),(8.38,1,0,0),(8.96,0,0,12)])
    art+='<g fill='+word.split('<path')[0]
    for j,letter in enumerate(letters):
        t=4.26+.065*j
        art+=move('letter'+str(j),letter,[(t,0,0,12),(t+.28,1,0,-2),(t+.46,1,0,0),(8.08+.03*j,1,0,0),(8.58+.03*j,0,0,9)])
    svg=head+f' color="{ink}" role="img" aria-label="SwytchFlow"><style>'+''.join(css)+'@media(prefers-reduced-motion:reduce){*{animation:none!important}}</style>'+art+'</g></svg>'
    out.with_name(out.name+'-animated.svg').write_text(svg)
