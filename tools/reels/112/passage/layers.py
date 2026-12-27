"""Reconcile the hand-keyed shell with the moving eyestalks and boots."""
import cv2 as cv, numpy as np, sys
from pathlib import Path
from functools import lru_cache
root=Path(sys.argv[1])
cv.setNumThreads(3)
Y,X=np.indices((1344,768),np.float32)
def ease(q):
    t=q.clip(0,1)
    return t*t*(3-2*t)
def alpha(a,s=1.):
    return cv.GaussianBlur(a,(0,0),s)
def load(key,n):
    a=cv.imread(str(root/key/('%03d.png'%n)),0)
    assert a is not None,(key,n)
    return a
anchor=np.median([load('masks',i) for i in (145,156,163,168,173,178,183)],axis=0).astype(np.uint8)
upper=alpha(((X>510)&(Y<640)&(X>510+.34*(Y-336))).astype(np.float32),3.)
outer=alpha(((Y>802)|((X<150)&(Y>515))|((X>490)&(Y>482))).astype(np.float32),2.3)
walk=ease((Y-817)/60)
# Keep the static shell perimeter stable even when Vision switches emphasis
# from the animal to its passengers. Only the top-right moves independently.
@lru_cache(6)
def build(n):
    src=load('masks',n)
    if n>=276:
        people=load('people',n)
        # Preserve limbs against soft, defocused foliage.
        moving=np.maximum(src, np.uint8(people*walk))
        if n>294:
            active=cv.dilate(people,np.ones((15,15),np.uint8))
            moving=np.minimum(moving,np.maximum(active,np.where(Y>=914,255,0).astype(np.uint8)))
            # Allow the blowing ribbon and the arm reaches.
            moving[Y>946]=src[Y>946]
            moving=np.maximum(moving,np.uint8(people*walk))
        src2=moving
    else:src2=src
    coverage=np.maximum(np.float32(anchor),np.float32(src2)*outer)
    coverage=coverage*(1-upper)+np.float32(src)*upper
    return np.uint8(coverage+.5)
@lru_cache(5)
def grey(n):
    return cv.resize(load('frames',n),(384,672),interpolation=cv.INTER_AREA)
def register(n,j):
    track=cv.DISOpticalFlow_create(cv.DISOPTICAL_FLOW_PRESET_FAST)
    flow=track.calc(grey(n),grey(j),None)
    coords=cv.resize(flow,(768,1344))*2
    return cv.remap(build(j),X+coords[:,:,0],Y+coords[:,:,1],cv.INTER_LINEAR,borderMode=cv.BORDER_REPLICATE)
for n in range(124,360):
    a=build(n)
    if 124<n<359:
        b,c=register(n,n-1),register(n,n+1)
        med=cv.max(cv.min(a,b),cv.min(c,cv.max(a,b)))
        a=cv.addWeighted(a,.48,med,.52,0)
    # Softer focus on the parked animal as the two walkers approach us.
    s=0.65+min(1.,max(0.,(n-279)/67))*2.1
    soft=alpha(a,s)
    a=np.uint8(soft*(1-walk)+alpha(a,.70)*walk+.5)
    cv.imwrite(str(root/'surface'/('%03d.png'%n)),a)
