"""Run from the unpacked kit. Requires only Python 3."""
import json, re, csv, xml.etree.ElementTree as ET
from pathlib import Path
root=Path(__file__).resolve().parents[1]
def read(file):return (root/file).read_text(encoding='utf8')
def luminance(color):
    channels=[v/255 for v in bytes.fromhex(color[1:])]
    return .05+sum(k*(v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4) for v,k in zip(channels,[.2126,.7152,.0722]))
def check():
    tokens=json.loads(read('Design/tokens.json'))
    css=read('Design/tokens.css')
    blocks=re.findall(r'([^{}]+)\{([^{}]*)\}',css)
    ratios=[['theme','foreground','background','ratio','minimum']]
    for mode,selector in [('shared',':root'),('light',':root, [data-theme="light"]'),('dark','[data-theme="dark"]')]:
        body=next(b for s,b in blocks if s.strip()==selector)
        t=tokens[mode]
        assert dict(re.findall(r'--sf-([\w-]+): ([^;]+);',body))=={k:str(v) for k,v in t.items()},mode
        if mode=='shared':continue
        for k in t:
            if k in ['background','surface']:continue
            for bg in (['brand'] if k=='on-brand' else ['background','surface']):
                a,b=map(luminance,[t[k],t[bg]])
                r=max(a,b)/min(a,b);minimum=3 if k=='border' else 4.5
                assert r>=minimum,(mode,k,r)
                ratios.append([mode,k,bg,f'{r:.2f}',str(minimum)])
    for f in root.rglob('*.svg'):ET.parse(f)
    assert len(list((root/'UI').glob('*.svg')))==20
    for path in re.findall(r'url\("([^"]+)"',read('Design/fonts.css')):assert (root/'Design'/path).is_file()
    for name in ['dark','light']:
        assert read('logos/lockup-'+name+'.svg')==read('Logo/primary-on-'+name+'.svg')
        assert 'prefers-reduced-motion' in read('logos/lockup-'+name+'-animated.svg')
    assert all((root/f'Icons/icon-{v}.png').is_file() for v in [16,32,48,128,256,512,1024])
    return ratios
if __name__=='__main__':
    import sys
    data=check()
    if '--export' in sys.argv:
        with (root/'Design/contrast.csv').open('w',newline='') as f:csv.writer(f,lineterminator='\n').writerows(data)
    assert list(csv.reader(read('Design/contrast.csv').splitlines()))==data
    print('Passed: tokens,',len(data)-1,'contrast pairs, SVGs, icons, fonts and motion fallbacks.')
