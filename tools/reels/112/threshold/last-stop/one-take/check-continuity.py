"""Read-only cut/freeze triage. Frame 0 is first decoded frame. Prints JSON."""
import argparse, json
import cv2 as cv
import numpy as np

arg=argparse.ArgumentParser(description=__doc__)
arg.add_argument('video')
path=arg.parse_args().video
cv.setNumThreads(2)
cap=cv.VideoCapture(path)
if not cap.isOpened(): raise SystemExit("Unable to open "+path)
fps=float(cap.get(cv.CAP_PROP_FPS)) or 24.0
frames=[]; diff=[]; changed=[]; identical=[]; last=None
while True:
    ok,f=cap.read()
    if not ok: break
    h,w=f.shape[:2]; k=min(1,480/max(w,h))
    g=cv.cvtColor(cv.resize(f,(round(k*w),round(k*h)),interpolation=cv.INTER_AREA),cv.COLOR_BGR2GRAY)
    if frames:
        d=cv.absdiff(frames[-1],g)
        diff.append(float(d.mean()))
        changed.append(float((d>20).mean()))
        identical.append(diff[-1]==0 and np.array_equal(last,f))
    frames.append(g); last=f
cap.release()
if not diff: raise SystemExit('Need at least two frames')
# A hard cut changes much of the image in one frame. Reject quick coherent
# camera moves where corresponding ORB features agree on the same transform.
orb=cv.ORB_create(nfeatures=700,edgeThreshold=10,fastThreshold=10)
matcher=cv.BFMatcher(cv.NORM_HAMMING)
def support(a,b):
    x,p=orb.detectAndCompute(a,None); y,q=orb.detectAndCompute(b,None)
    if min(len(x),len(y))<10: return 0,0,1.0
    match=[u for u,v in matcher.knnMatch(p,q,k=2) if u.distance<.74*v.distance]
    if len(match)<5: return len(match),0,1.0
    src=np.float32([x[m.queryIdx].pt for m in match]); dst=np.float32([y[m.trainIdx].pt for m in match])
    T,mask=cv.estimateAffinePartial2D(src,dst,method=cv.RANSAC,ransacReprojThreshold=3)
    if T is None: return len(match),0,1.0
    # A moving subject may match even when the background has been cut.
    # Test agreement over the entire overlapping field, including background.
    size=b.shape[::-1]
    aligned=cv.warpAffine(a,T,size)
    valid=cv.warpAffine(np.ones_like(a),T,size)>0
    err=cv.absdiff(cv.GaussianBlur(aligned,(5,5),1.3),cv.GaussianBlur(b,(5,5),1.3))
    residual=float((err[valid]>22).mean()) if valid.any() else 1.0
    return len(match),int(mask.sum()),residual

def spans(flags):
    edges=np.flatnonzero(np.diff(np.r_[0,np.asarray(flags,dtype=int),0]))
    return [dict(first=int(a),last=int(b),repeats=int(b-a)) for a,b in edges.reshape(-1,2)]

cuts=[]; quick=[]
for i,m in enumerate(diff):
    local=diff[max(0,i-6):i]+diff[i+1:i+7]
    if m<12 or changed[i]<.17: continue
    ratio=m/max(1,float(np.median(local)) if local else 1)
    if ratio<1.8: continue
    matches,inliers,residual=support(frames[i],frames[i+1])
    entry=dict(frame=i+1,seconds=round((i+1)/fps,4),mad=round(m,2),local_ratio=round(ratio,2),inliers=inliers,matches=matches,changed_after_alignment=round(residual,3))
    (quick if inliers>=12 and inliers>=.38*matches and residual<.15 else cuts).append(entry)
# Tiny differences are only candidates: quiet scenes and codec quantization can
# look frozen. Exact repeats are checked separately against full-resolution BGR.
near=spans([m<.35 and c<.00015 for m,c in zip(diff,changed)])
print(json.dumps(dict(frames=len(frames),fps=fps,seconds=round(len(frames)/fps,4),
    cuts=cuts,coherent_motion=quick,exact_repeats=spans(identical),possible_freezes=near,
    min_mad=round(min(diff),3),max_mad=round(max(diff),3)),indent=2))
