"""Validate decoded RGB for each numbered still against the actual film frame."""
from pathlib import Path
import re,subprocess as sp
D=Path(__file__).resolve().parent.parent
def digest(f):
    out=sp.check_output(['ffmpeg','-nostdin','-v','error','-i',str(f),'-map','0:v:0','-pix_fmt','rgb24','-fps_mode','passthrough','-f','framemd5','-'],text=True)
    return [li.split(',')[-1].strip() for li in out.splitlines() if li and li[0]!='#']
for folder,src in [('film',D/'references/Porchlight-Clean.mp4'), ('play',D/'Anemoia-Porchlight.mp4')]:
    frames=digest(src);assert len(frames)==720,(src,len(frames))
    files=sorted((D/'references'/folder).glob('*.png'))
    for p in files:
        i=int(p.stem.split('-')[0])
        f=digest(p)[0]
        assert f==frames[i],(p,i,frames.index(f) if f in frames else 'unknown')
    print(folder,len(files),'correct frame numbers and RGB matches')
