"""Render the approach to the continuous walk in h3-original.mp4.
Uses the H3 camera, a 3-D shell projection, articulated head and ground contact.
Run through export.sh. Frame numbers refer to H3 source time.
"""
import cv2 as cv, numpy as np, ctypes as ct, os, sys, math
from pathlib import Path
from scipy.interpolate import PchipInterpolator
os.chdir(Path(__file__).parent)
cv.setNumThreads(4)
H,W=1344,768
shape=(H,W)
y,x=np.indices(shape,dtype=np.float32)
def ease(q):
    t=np.clip(q,0,1)
    return t*t*(3-2*t)
def blur(im,s):
    return cv.GaussianBlur(im,(0,0),s)
def plate(path,mono=False):
    a=cv.imread(path,0 if mono else 1)
    return cv.resize(a,(W,H),interpolation=cv.INTER_AREA)
def polygon(verts,feather=1.):
    m=np.zeros(shape,np.float32)
    cv.fillPoly(m,[np.array(verts,np.int32)],1.)
    return blur(m,feather)
def over(a,b,t):
    return cv.blendLinear(a,b,np.float32(1-t),np.float32(t))
def grow(m,r):
    return cv.dilate(m,cv.getStructuringElement(cv.MORPH_ELLIPSE,(r*2+1,r*2+1)))
def remap(a,mp):
    return cv.remap(a,mp,None,cv.INTER_LINEAR,borderMode=cv.BORDER_CONSTANT)
cap=cv.VideoCapture("h3-original.mp4")
cap.set(cv.CAP_PROP_POS_FRAMES,124)
ok,V=cap.read()
assert ok
D=plate('closed.png')
B=plate('grove.png')
m=plate('closed-luma.png',True).astype(np.float32)/255.
mv=plate('waiting-luma.png',True).astype(np.float32)/255.
stairs=polygon([(208,680),(482,678),(521,965),(450,975),(278,976),(207,960)])
vAlpha=np.maximum(mv,stairs)
# Fixed grove, with the H3 edges and ground left in place. No scenery changes.
pad=blur(grow(vAlpha,32),10.5)
background=over(V,B,pad)
# Recorded snail and 3-D closed shell share their silhouette. The lower rim and
# doorway are hidden under the natural shell until the water opens.
cover=polygon([(156,422),(430,388),(537,472),(578,581),(625,697),(567,843),(543,997),(174,990),(89,886),(109,586)],14)
back=over(V,D,cover)
alpha=vAlpha*(1-cover)+m*cover
# Separate the lit tentacles and the neck. Hide the far side under the shell.
head_region=polygon([(510,200),(768,200),(768,955),(640,955),(604,875),(540,807),(574,764),(601,707),(607,667),(601,626),(590,592),(569,533),(550,484),(532,397)],1.3)
horn=np.clip(alpha*head_region,0,1)
head_zone=grow(head_region,20)
# Establish the edge of the shell against the mantle.
pts=np.array([(0,681),(9,738),(42,785),(77,810),(146,828),(239,840),(312,842),(411,835),(487,820),(544,789),(576,758),(593,724),(604,671)])
lip=PchipInterpolator(*pts.T,extrapolate=False)(np.clip(x,0,604)).astype(np.float32)
shellmask=alpha*(1-head_region)*ease((lip-y+3)/4)
# The part of the foot normally concealed under the rigid shell gets texture
# from the adjacent foot surface. Continuous small contractions travel along it.
footm=alpha*ease((y-lip+92)/90)
footm*=ease((y-698)/70)
footm=np.maximum(footm,ease((y-600)/30)*ease((864-y)/30)*ease((x-65)/32)*ease((636-x)/36))
foottex=back.copy()
uv=np.dstack((x,np.where(y<lip+5,lip+8+np.abs(np.sin((lip-y)/78))*42,y))).astype(np.float32)
foottex=over(foottex,remap(back,uv),ease((lip-y+6)/3)*ease((599-x)/28))
# Cross sections of the curved shell anchored to the live animal.
section=np.zeros((H,2),np.float32)
for row in range(302,850):
    xx=np.where(shellmask[row]>.34)[0]
    if len(xx)>2:
        section[row]=[xx.min(),xx.max()]
    else:
        section[row]=[251,252]
section=cv.GaussianBlur(section,(1,9),1.4)
maps=[np.empty((H,W,2),np.float32) for i in range(3)]
lit=np.empty(shape,np.float32)
lib=ct.CDLL(sys.argv[1])
project=lib.project
project.argtypes=[ct.c_float]+[ct.c_void_p]*5
project.restype=None
dist=((x-363)/223)**2+((y-720)/258)**2
theta=np.arctan2(y-720,x-363)
rad=np.sqrt(dist)
def approach(n):
    project(n,*[arr.ctypes.data for arr in [*maps,lit,section]])
    sm,hm,fm=maps
    shellA=remap(shellmask,sm)
    headA=remap(horn,hm)
    footA=remap(footm,fm)
    extended=ease((n-39)/24)
    high=ease((n-8)/86)
    fy=966.-109*(1-high)+11*np.sin(high*np.pi)
    neckBand=ease((fy-y-30+extended*18)/16)*(1-ease((hm[:,:,1]-535)/75)*(1-ease((hm[:,:,0]-592)/23)))
    floorCurve=.0015*(x-445-210*ease(n/74.))**2*ease((fm[:,:,1]-815)/50)
    headA*=np.float32(neckBand+(1-neckBand)*ease((n-59)/9))*ease((927-fm[:,:,1]-floorCurve)/16+ease((n-62)/12)*8)
    fyv=fm[:,:,1]
    fxv=fm[:,:,0]
    # Anchor the foot beneath the shell, never allow daylight through the contact.
    earlyFoot=ease((fyv-645)/52)*ease((586-fxv+56*high)/21)
    earlyFoot=np.maximum(earlyFoot,ease((fyv-754)/62)*ease((604-fxv+145*ease((n-49)/12.)+25*high)/15))
    footA*=np.float32(earlyFoot*ease((n-67)/-8)+ease((n-59)/8))
    # Cover the contact patch while the head leads the turn.
    reach=423+259*ease((n+5)/83.)
    round_edge=(x-reach)/80.
    connection=ease((fy-y-32.-22*round_edge**2)/6)*ease((y-fy+108)/39)*ease((1.-abs(round_edge))/.22)
    footA=np.maximum(footA,np.float32((1-extended)*connection*ease((625-fxv+90*ease((n-49)/12.))/18)))
    shell=remap(back,sm)
    head=remap(back,hm)
    foot=remap(foottex,fm)
    falloff=1-ease((n-86)/30)
    # As the head lifts, the projecting body occludes the lower lip.
    # Contact shadow follows the sole instead of hovering under the shell.
    a=np.maximum.reduce((shellA,headA,footA))
    shadow=blur(cv.resize(a,(192,336),interpolation=cv.INTER_AREA),3.8)
    shadow=cv.resize(shadow,(W,H))
    shadow=np.roll(shadow,9,0)*ease((y-716)/90)
    base=np.uint8(background*(1-.75*falloff*shadow[...,None]))
    if n<118:
        shell=np.uint8(np.clip(shell*lit[...,None],0,255))
        foot=np.uint8(foot*(1.-.26*falloff*blur(shellA,7)[...,None]))
    foot=np.uint8(foot*(1.-.37*falloff*ease((822-fyv)/115)[...,None]))
    base=over(base,foot,footA)
    base=over(base,shell,shellA)
    base=over(base,head,headA)
    if n>=94:
        # Subpixel edge correction as the mesh meets the recorded smile.
        rimLock=ease((n-105)/18)*(1-head_zone)+ease((n-120)/3)*head_zone
        base=over(base,V,np.float32(rimLock*(1-cover)))

    # A shallow luminous water lens grows from the center and rolls into its rim.
    # Only the material enclosed by the door changes. The forest stays fixed.
    p=ease((n-84)/45.)
    if n>82:
        d=rad-1.45*p+.016*np.sin(9*theta+rad*6-n*.12)*np.minimum(1.,rad*3)
        bare=ease((.018-d)/.036)
        strength=float(ease((n-84)/9.)*ease((124-n)/7.))
        meniscus=(np.exp(-d*d*1250)*.49+np.exp(-d*d*135)*.19)*strength*(1-ease((p-.54)/.205))*ease((964-y)/62.)
        underlying=over(base,V,bare)
        stain=np.float32([87,165,235])
        base=np.uint8(np.clip(underlying+meniscus[...,None]*stain,0,255))
    return base
# A wave travels down the thin water surface, joining the opening at its base.
# Refract the scene behind it with a moving normal, limited to the actual lens.
roi=np.s_[480:907,164:556]
rx=x[roi]-359
ry=y[roi]-690
lens=ease((1.-np.sqrt((rx/167)**2+(ry/176)**2))/.075)
u0=np.ascontiguousarray(x[roi]-164)
v0=np.ascontiguousarray(y[roi]-480)
def wave(fr,n):
    if n<=95 or n>=135:return fr
    # Reflections of the lamp and trees wrap over the wavefront.
    t=(n-95)/40.
    env=ease(t*3.5)*ease((1-t)*5.)
    dy=ry+193-363*t+rx**2*.0018+5*np.sin(rx*.042+n*.19)
    h=dy*.089+.035*np.sin(rx*.054+n*.25)
    e=lens*np.float32(env)*np.exp(-(dy/67)**2)
    sx=2.2*np.cos(h)*rx*.012*e
    sy=5.4*np.sin(h)*e
    normal=e*(.39*np.cos(h-.6)+.085*np.cos(2*h-.2))
    refl=normal[...,None]*np.float32([61,72,85])
    moved=cv.remap(fr[roi],np.float32(u0+sx),np.float32(v0+sy),cv.INTER_LINEAR)
    fr[roi]=np.uint8(np.clip(moved+refl+.5,0,255))
    return fr

# Small falling drops and drifting backlit mist catch the canopy light.
# Use one set of trajectories through all 360 frames.
rng=np.random.default_rng(17849)
ax,ay,z,seed=rng.uniform(0,1,(4,530))
speed=5+24*z**2
def rain(fr,n):
    drop=np.zeros(shape,np.uint8)
    px=(ax*840-.75*n*speed/16.+1.8*np.sin(n*.042+seed*12))%840-36
    py=(ay*1470+speed*n)%1470-63
    beam=.27+.83*np.exp(-((px+py*.57-632)/199)**2)
    opacity=(12+27*seed)*beam*(.84+.16*np.sin(n*.09+seed*93))
    for a,b,c,v in zip(px,py,speed,opacity):
        if a<0 or a>=W or b<0 or b>=H:continue
        cv.line(drop,(round(16*a),round(16*b)),(round(16*a-.29*c),round(16*b+6.6*c)),round(v),1,cv.LINE_AA,4)
    drop=blur(drop,.56)
    return cv.add(fr,cv.cvtColor(drop,cv.COLOR_GRAY2BGR))
def finish(fr,n):
    return rain(wave(fr,n),n)
def render():
    if len(sys.argv)>2:
        for label in sys.argv[2:]:
            k=int(label)
            cv.imwrite('/tmp/continuity-3d/v%03d.jpg'%k,finish(approach(k),k),[cv.IMWRITE_JPEG_QUALITY,96])
        return
    for k in range(124):
        sys.stdout.buffer.write(finish(approach(k),k).tobytes())
    # Native walk. Two near-identical lead-in frames from H3 are not needed.
    for k in range(125,362):
        ok,fr=cap.read()
        assert ok
        if k>=126:sys.stdout.buffer.write(finish(fr,k-2).tobytes())
render()
