"""Slice independent artwork cells and transcode source captures for the editions."""
import subprocess as sp
from pathlib import Path
import json
import numpy as np
from PIL import Image
ROOT=Path(__file__).resolve().parent
dst=ROOT/'reader/img'
dst.mkdir(exist_ok=True,parents=True)
overrides=json.loads((ROOT/'crops.json').read_text()) if (ROOT/'crops.json').exists() else {}
def crop(path,name,box,force=False):
    out=dst/(name+'.jpg')
    x,y,w,h=map(int,box)
    if not force and out.exists() and out.stat().st_mtime>max(path.stat().st_mtime,Path(__file__).stat().st_mtime,(ROOT/'crops.json').stat().st_mtime if overrides else 0):return
    sp.run(['magick',str(path),'-crop',f'{w}x{h}+{x}+{y}','+repage','-resize','1180x1180>','-strip','-sampling-factor','4:4:4','-quality','91',str(out)],check=True)
def cuts(q,n):
    axis=np.arange(len(q))
    step=len(q)/n
    return [0]+[int(np.argmin(np.where(abs(axis-step*i)<step*.18,q+((axis-step*i)/step)**2*.12,1e7))) for i in range(1,n)]+[len(q)]
for p in sorted((ROOT/'art').glob('?[1-8][ab].png')):
    tp,b,h=p.stem
    start=4 if h=='b' else 0
    im=Image.open(p)
    w,H=im.size
    if tp=='b':
        mx,my=overrides.get(p.stem,[w//2,H//2])
        for j in range(4):
            x0,x1=[0,mx,w][j%2:j%2+2]
            y0,y1=[0,my,H][j//2:j//2+2]
            crop(p,f'B{b}{start+j+1}',(x0+5,y0+5,x1-x0-10,y1-y0-10))
    else:
        # Find strips of paper between individual studies without retouching the source.
        ink=np.asarray(im.convert('L'))<210
        yr=cuts(ink.mean(1),4)
        if p.stem in overrides:yr=overrides[p.stem][0]
        for r in range(4):
            y0,y1=yr[r:r+2]
            xr=cuts(ink[y0:y1].mean(0),5)
            if p.stem in overrides:xr=overrides[p.stem][1+r]
            for j in range(5):
                x0,x1=xr[j:j+2]
                crop(p,f'S{b}{start+r+1}{j+1}',(x0+2,y0+2,x1-x0-4,y1-y0-4))
for tag in ['movie-000','movie-212','route-city','route-lens','route-grove','route-threshold','route-ascent','route-moon','route-sun','route-return']:
    p=ROOT.parent/'captures'/(tag+'.png')
    w,h=Image.open(p).size
    a=int(min(w,h)*(.7 if tag.startswith('route') else .99))
    crop(p,tag,((w-a)//2,(h-a)//2,a,a))
print('Illustrations and stills:',len(list(dst.glob('*.jpg'))))
for i in range(8):
    p=ROOT/'art'/('echo'+'ab'[i//4]+'.png')
    if not p.exists():continue
    w,h=Image.open(p).size
    crop(p,f'E{i+1}',(w//2*(i%2)+5,h//2*(i//2%2)+5,w//2-10,h//2-10))

# Retain silhouettes when a giant is introduced, then move into an anatomical study.
# Re-extracting the original cell prevents swaps from cascading on later builds.
profile_cells={'511':'513','512':'514','513':'511','514':'512','521':'523','522':'524',
               '531':'533','541':'543','551':'553','561':'563','562':'561','563':'564',
               '571':'573','572':'574','574':'572','581':'583','582':'581'}
for k,source in profile_cells.items():
    r=int(source[1])-1
    p=ROOT/'art'/('s5'+('a' if r<4 else 'b')+'.png')
    ink=np.asarray(Image.open(p).convert('L'))<210
    boundaries=cuts(ink.mean(1),4)
    top,bottom=boundaries[r%4:r%4+2]
    j=int(source[2])-1
    left,right=cuts(ink[top:bottom].mean(0),5)[j:j+2]
    crop(p,'S'+k,(left+2,top+2,right-left-4,bottom-top-4),force=True)

corrected=json.loads((ROOT/'art/corrections.json').read_text())
for letter,group in corrected.items():
    path=ROOT/'art'/('plates-'+letter+'.png')
    w,h=Image.open(path).size
    for i,k in enumerate(group['keys']):
        y,x=divmod(i,5)
        xs=[round(w*j/5) for j in range(6)]
        ys=[round(h*j/4) for j in range(5)]
        if letter=='b':
            xs=[[0,278,577,856,1127,w],[0,262,560,826,1132,w],[0,303,539,843,1104,w],[0,276,564,847,1111,w]][y]
            ys=[0,281,563,833,h]
        margin=3 if letter=='b' else 5
        crop(path,'S'+k,(xs[x]+margin,ys[y]+margin,xs[x+1]-xs[x]-2*margin,ys[y+1]-ys[y]-2*margin),force=True)
keys=['S'+n for n in [*profile_cells,*[k for group in corrected.values() for k in group['keys']]]]
assert len(set(keys))==len(keys)==77
(ROOT/'art/revised.json').write_text(json.dumps(sorted(keys))+'\n')
