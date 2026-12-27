"""Conform the existing H3 performance to the new set in a 24 fps video stream.
Uses the original moving take as the sole performance source. No paid services.
Usage: .venv/bin/python cut.py MASK_DIR | ffmpeg -f rawvideo -pixel_format bgr24 -video_size 756x1344 -framerate 24 -i pipe:0 ...
"""
from pathlib import Path
from math import pi, sin, exp
import cv2 as cv
import numpy as np
import sys
P=Path(__file__).resolve().parent
masks=Path(sys.argv[1])
source=cv.VideoCapture(str(P/'../lilac-mist/h3-original.mp4'))
W,H=756,1344
cv.setNumThreads(4)
room=cv.resize(cv.imread(str(P/'03-Empty-Chairs.png')),(W,H),interpolation=cv.INTER_AREA)
def smooth(t):
    t=np.clip(t,0.,1.)
    return t*t*(3.-2.*t)
def key(n,ks,vs): return float(np.interp(n,ks,vs))
def iris(plate,a,n,a_frame):
    # Rephotograph the original moving room through the new circular aperture.
    # The threshold in the take approaches the camera. Track the bottom tread.
    x0,y0=168,500
    yy,xx=np.mgrid[500:857,168:538].astype(np.float32)
    x=(xx-353)/165
    y=(yy-686)/176
    r=np.sqrt(x*x+y*y)
    t=(n-62)/24
    track=[83,94,105,119,130,143,155,165]
    foot=key(a,track,[916,938,962,987,1010,1024,1038,1045])
    half=key(a,track,[315,320,329,347,358,371,382,385])
    # Travel of the capillary wave, confined to the clear film. Keep wood opaque.
    wave=r-(t-.18)*1.28
    crest=np.exp(-wave*wave*65)
    ripple=crest*np.cos(wave*27)*12
    u=380+x*(half+ripple)
    v=foot+(y-1)*half+y*ripple
    movie=cv.remap(a_frame,u,v,cv.INTER_CUBIC,borderMode=cv.BORDER_REFLECT)
    movie=movie.astype(np.float32)*np.array([.97,1.025,1.072],np.float32)
    # Warm specular ring followed by a subtler reflection on the water.
    movie+=crest[...,None]*np.array([26.,54.,72.],np.float32)
    sheen=np.exp(-((x*.61+y+.75-t*.95)**2)*65.)*(.5+.5*np.cos(5*x+2*y+t))
    movie+=sheen[...,None]*np.array([47.,38.,31.],np.float32)
    # Backlit condensation on the door clears from the middle, with a travelling
    # meniscus that carries its reflection to the edge of the glass.
    if t<1.38:
        theta=np.arctan2(y,x)
        rim=r+.024*np.sin(6*theta+9*t+r*4)+.015*np.sin(11*theta-10*t)
        delta=rim-1.22*smooth((t-.05)/1.25)
        soft=cv.GaussianBlur(movie,(0,0),18)
        fog=soft*np.float32([.83,.88,.96])+np.float32([14,11,7])
        opacity=smooth((delta+.13)/.23)[...,None]*.995
        edge=np.exp(-delta**2*1600)*(.65+.35*np.cos(5*theta+3*t))
        ripple2=np.exp(-(delta+.095)**2*1350)*.3
        movie+=(fog-movie)*opacity
        movie+=(edge+ripple2)[...,None]*np.float32([77.,95.,110.])
    mask=(smooth((1.01-r)/.055)*smooth((840-yy)/6))[...,None]
    back=plate[500:857,168:538]
    back[:]=np.clip(back+(movie-back)*mask,0,255)
    return plate
# Manual track on the bound edge of each bodice in the 288 x 504 proxy.
frames=np.arange(175,316,10)
left=[(93,207,48),(96,207,51),(94,216,57),(78,232,56),(74,236,67),(76,225,72),(74,231,76),(66,217,84),(65,222,89),(74,214,96),(77,215,91),(80,212,94),(80,211,93),(81,213,91),(86,215,94)]
right=[(169,216,45),(169,215,48),(172,225,52),(184,244,51),(188,256,59),(190,253,65),(201,253,68),(207,251,74),(210,247,78),(209,253,82),(218,244,82),(217,245,88),(214,244,92),(212,246,88),(208,248,89)]
def step_response(clip,n,track,contacts,rate):
    # Damped vertical response to separately marked boot contacts. Both ends
    # of the flexible material are constrained at straps and waist.
    x,y,width=[key(n,frames,t)*8/3 for t in zip(*track)]
    z=sum(sin((n-k)*rate)*exp(-.21*(n-k))*amp for k,amp in contacts if k<=n<k+20)
    if abs(z)<.008: return
    shift=width*.080*z
    lo,hi=max(0,int(x-.60*width)),min(768,int(x+.60*width))
    top,bt=int(y-.42*width),int(y+.56*width)
    Y,X=np.mgrid[top:bt,lo:hi].astype(np.float32)
    dx=(X-x)/width
    h=(Y-y)/width
    # Load falls away continuously toward the seams. No facial or hand motion.
    weight=smooth(1-(dx/.57)**2)*smooth(1-((h-.045)/.44)**2)
    sample_y=Y-shift*weight*(.78+.22*np.sin(6.2*np.abs(dx)))
    clip[top:bt,lo:hi]=cv.remap(clip,X,sample_y,cv.INTER_CUBIC)
def landing(clip,n):
    step_response(clip,n,left,[(183,.77),(195,1.10),(205,1.05),(216,.91),(227,.85),(239,.81),(249,.78),(261,.72),(273,.6),(286,.50),(296,.35)],.76)
    step_response(clip,n,right,[(188,.79),(199,1.13),(211,1.13),(222,.97),(233,.92),(245,.86),(257,.78),(269,.71),(281,.57),(293,.46),(301,.33)],.72)
    return clip
def in_front(plate,clip,n):
    # Hold the actors' actual performance, remove the original late background dissolve.
    a=cv.imread(str(masks/f'{n:03d}.png'),0)
    if a is None: raise FileNotFoundError(str(n))
    # Restore the trailing rose ribbon excluded by the person matte.
    hsv=cv.cvtColor(clip[225:422,563:],cv.COLOR_BGR2HSV)
    c=hsv[:,:,0]
    sat=hsv[:,:,1]
    val=hsv[:,:,2]
    pink=(((c>=167)|(c<3))&(sat>62)&(val>100)).astype(np.uint8)*255
    pink=cv.morphologyEx(pink,cv.MORPH_CLOSE,np.ones((5,7),np.uint8))
    count,ids,stats,_=cv.connectedComponentsWithStats(pink)
    for k in range(1,count):
        if stats[k,-1]>225:
            a[225:422,563:][ids==k]=255
    a=cv.GaussianBlur(a,(5,5),.85)
    scale=.855
    x=round(-1+29*smooth((n-314)/36))
    y=round(319-12*smooth((n-303)/44))
    mat=np.float32([[scale,0,x],[0,scale,y]])
    c=cv.warpAffine(clip,mat,(W,H),flags=cv.INTER_CUBIC,borderMode=cv.BORDER_REPLICATE)
    alpha=cv.warpAffine(a,mat,(W,H),flags=cv.INTER_LINEAR)
    alpha=np.minimum(1,alpha.astype(np.float32)*.00418)[...,None]
    plate=cv.GaussianBlur(plate,(9,9),1.64)
    return cv.convertScaleAbs(plate+(c.astype(np.float32)-plate)*alpha)
# Rain travels across cuts, with a separate velocity and defocus for each depth.
rng=np.random.default_rng(117)
streaks=[(rng.uniform(-100,W),rng.uniform(-50,H),rng.uniform(20,59),rng.uniform(0,6.28)) for _ in range(650)]
def rain(clip,n):
    l=np.zeros((H,W),np.uint8)
    for sx,sy,v,p in streaks:
        y=int((sy+n*v)%(H+60)-42)
        x=int((sx+n*v*.047+1.1*sin(p+n*.081))%(W+8)-5)
        cv.line(l,(x,y),(x+1,y+int(.42*v)),int(11+v*.115+5*sin(n*.25+p)),1,cv.LINE_AA)
    l=cv.GaussianBlur(l,(3,3),.58)
    return cv.add(clip,cv.cvtColor(l,cv.COLOR_GRAY2BGR))
def read(idx):
    source.set(cv.CAP_PROP_POS_FRAMES,idx)
    ok,f=source.read()
    assert ok,idx
    return f
def wide(n):
    plate=room.copy()
    # A low diffuse pass of sun on the parked shell during the rain.
    strength=.028*sin(.067*n-.9)+.017*sin(.124*n)
    exposed=cv.convertScaleAbs(plate,alpha=.988+strength,beta=-.6)
    # Short glints at existing dew highlights, with independent lifetimes.
    for x,y,seed in [(550,413,7),(360,343,17),(313,317,38),(138,377,22),(546,267,9),(736,279,27),(377,869,14),(432,837,3)]:
        amount=max(0.,sin(n*.194+seed))**12
        if amount<.008:continue
        yy,xx=np.mgrid[-8:9,-8:9]
        delta=amount*(90*np.exp(-(xx**2+yy**2)*.23)+24*np.exp(-(xx**2+yy**2)*.049))
        exposed[y-8:y+9,x-8:x+9]=cv.add(exposed[y-8:y+9,x-8:x+9],cv.cvtColor(delta.astype(np.uint8),cv.COLOR_GRAY2BGR))
    return exposed
def emit(clip):
    sys.stdout.buffer.write(clip.tobytes())
def fetch(n):
    ok,f=source.read()
    assert ok,n
    return f
# Cut away before the original bad dissolve. Stretch only the kitchen insert.
for n in range(62): emit(rain(fetch(n)[:,6:762],n))
a_frame=read(84)
following=fetch(85)
i=84
for n in range(62,156):
    a=84+72*(n-62)/94
    while i<int(a):
        a_frame=following
        following=fetch(i+2)
        i+=1
    before=a_frame
    a_frame=cv.addWeighted(before,1-(a-i),following,a-i,0.)
    emit(rain(iris(wide(n),a,n,a_frame),n))
    a_frame=before
source.set(cv.CAP_PROP_POS_FRAMES,156)
for n in range(156,360):
    live=fetch(n)
    if n<=308:live=landing(live,n)
    if n<302:
        frame=live[:,6:762]
    else:
        frame=in_front(wide(n),live,n)
    emit(rain(frame,n))
source.release()
