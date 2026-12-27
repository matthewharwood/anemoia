"""Measure whole-frame continuity at and around each hand-off. No frame changes."""
import sys,subprocess as sp
import numpy as np
from pathlib import Path
from skimage.metrics import structural_similarity as ssim
os=Path(__file__).resolve().parent.parent
def frames(src):
    return np.frombuffer(sp.check_output(['ffmpeg','-loglevel','error','-i',str(src),'-vf','scale=144:256:flags=area','-pix_fmt','gray','-f','rawvideo','-']),dtype=np.uint8).reshape((-1,256,144))
def score(a,b):
    return '%.2f, SSIM %.4f'%(np.mean(np.abs(a.astype(float)-b)),ssim(a,b,data_range=255))
last=None
for f in sorted((os/'shots').glob('*.mp4')) if len(sys.argv)==1 else [Path(arg) for arg in sys.argv[1:]]:
    v=frames(f)
    print(f.name,len(v))
    if last is not None and len(v)!=720:
        print(' join',score(last[-1],v[0]),'at -2/+2',score(last[-3],v[2]))
    dif=np.mean(abs(np.diff(v.astype(float),axis=0)),axis=(1,2))
    print(' median %.2f, largest'%np.median(dif),[(int(i+1),round(float(dif[i]),2)) for i in np.argsort(dif)[-4:]],'ends',dif[:5].round(2),dif[-5:].round(2))
    if len(v)==720:
        print(' joins',[(i,score(v[i-1],v[i]))for i in (124,242,358,474,596)])
        print(' near still:',np.where(dif < .1)[0].tolist()[:40])
    last=None if len(v)==720 else v
