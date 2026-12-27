"""The last train through the Grove. Render the projected encounter at 24 Hz."""
from pathlib import Path
import numpy as np, cv2 as c, sys,math
from scipy.interpolate import CubicHermiteSpline
folder=Path(__file__).resolve().parent
root=folder.parents[3]
d=Path(sys.argv[1])
c.setNumThreads(2)
w,h=720,1280
y,x=np.indices((h,w),np.float32)
def blur(a,s):
    return c.GaussianBlur(a,(0,0),s)
def smooth(a):
    u=np.clip(a,0.,1.)
    return u*u*(3-2*u)
def mix(a,b,t):
    return c.blendLinear(a,b,np.float32(1-t),np.float32(t))
def get(file,flag=1):
    a=c.imread(str(file),flag)
    if a is None: raise RuntimeError(str(file))
    return a
def f3(x):return np.float32(x)
path=np.loadtxt(d/'path.csv',delimiter=',')
dirs=np.vstack((path[1]-path[0],path[2:]-path[:-2],path[-1]-path[-2]))
pathAt=CubicHermiteSpline(path[:,0],path[:,1:],dirs[:,1:]/dirs[:,:1])
f=h/(2*np.tan(.56))
def camera(t):
    X,Y,Z,az,el,focus,stop=pathAt(t)
    ca,sa,ce,se=np.cos(az),np.sin(az),np.cos(el),np.sin(el)
    axes=np.array([[ca,0.,sa],[sa*se,-ce,-ca*se],[sa*ce,se,-ca*ce]])
    return np.array([X,Y,Z]),axes
def placement(n):
    # Position the snail in world metres, then project into the moving
    # eye. The moving camera and its turned, stopped position share a lens.
    home,view=camera(30)
    origin,r=camera((720+min(n,0))/24)
    u=max(0.,-n/24.)
    extra=.34*(u-.31*(1.-np.exp(-u/.31)))
    ref=4.02
    corner=np.array([[0,0],[768,0],[768,1344],[0,1344]],np.float32)
    local=np.column_stack(((corner-[384,672])*(ref*1280/(1344*f)),np.full(4,ref)))
    right=.118*np.sin(u*1.12)*smooth(u)
    world=home+local@view+(view[2]*extra+view[0]*right)*[1,0,1]
    points=(world-origin)@r.T
    points[:,2]=np.maximum(points[:,2],.01)
    dest=points[:,:2]*f/points[:,2:]+[w/2,h/2]
    return c.getPerspectiveTransform(corner,np.float32(dest)),float(points[:,2].mean())
def base(i):
    if i<360:return get(root/('captures/movie-%03d.png'%i))
    return get(d/('captures/pass-%04d.png'%i))
def warp(a,H):
    return c.warpPerspective(a,H,(w,h),flags=c.INTER_LINEAR)
def streak(frame,i):
    if not 400<i<691:return frame
    t=i/24
    yaw,pitch=(pathAt(t+.5/24)-pathAt(t-.5/24))[3:5]
    dx,dy=.43*f*yaw,-.43*f*pitch
    if np.hypot(dx,dy)<1.6:return frame
    ks=2*int(np.ceil(np.hypot(dx,dy)*.55))+3
    ker=np.zeros((ks,ks),dtype=np.uint8)
    center=ks//2
    c.line(ker,(round((center-dx*.5)*16),round((center-dy*.5)*16)),(round((center+dx*.5)*16),round((center+dy*.5)*16)),255,1,c.LINE_AA,4)
    return c.filter2D(frame,-1,f3(ker/ker.sum()))
def lowblur(a,s):
    return c.resize(blur(c.resize(a,(180,320),interpolation=c.INTER_AREA),s*.25),(w,h))
# Lift the lilac skylight out of the deep brown blacks in the source.
# Green reflected from the moss reaches the underside of the animal.
def grade(pic,m,n,z):
    b,g,r=[f3(p) for p in c.split(pic)]
    y1=.23*r+.62*g+.15*b
    shine=smooth((y1-153)/102)
    low=smooth((122-y1)/122)
    close=smooth((n-201)/134)
    actors=0.
    if n>=200:
        person=get(d/'people'/('%03d.png'%n),0)
        # The body of the snail remains behind the travellers.
        person[:490]=0
        actors=lowblur(c.resize(person,(w,h))*(1./255),10)*smooth((y-453)/115)*close
    near=1.-actors
    reflected=smooth((y-585)/279)*(1.-smooth((y-977)/170))*near
    # The distant parked shell receives both the scattered prismatic
    # light in the air and a small amount of the existing rim light.
    base=1.055+y1*.00021
    shadow=low*(.87+.22*near)
    g=g*base+15.2*shadow+reflected*10+3
    b=b*base+25.5*shadow+reflected*6+12.
    r=r*(base-.063)+11.*shadow+4.6
    tint=np.exp(-((x-.68*(604-y)-169)/115.)**2)*smooth((765-y)/385)
    # Atmospheric depth falls off along the walking line.
    fog=min(.68,.182+.145*max(0.,z-4.02))-.093*smooth(n/98)
    light=fog*(.99+.38*smooth((688-y)/400))+.058*tint
    light=light*(1.-.97*actors)
    # The spectral shaft crossing the grove picks up the wet shell.
    light+=.08*tint*(1.-actors)
    b=b*(1.-light)+238*light+6*tint+5*shine
    g=g*(1.-light)+204*light+4*tint+4*shine
    r=r*(1.-light)+224*light+6*tint+6*shine
    pix=np.uint8(np.clip(c.merge((b,g,r)),0,255))
    # Diffuse the lens just a little over the micro-texture. The film's
    # original depth of field remains strongest behind the travellers.
    amt=.39+min(.44,max(0.,(z-4.)*.21))
    return c.addWeighted(pix,1.-amt,blur(pix,1.34),amt,0)
def comp(i,debug=False):
    scene=base(i)
    if i<600:return streak(scene,i)
    n=i-720
    H,z=placement(n)
    sub=warp(get(d/'frames'/('%03d.png'%n)),H)
    a=warp(get(d/'surface'/('%03d.png'%n),0),H)
    depth=8.-f3(get(d/('depth/captures/pass-%04d.png'%i),0))*(7./255)
    # Local slope of the support plane. Terrain and fronds in front of
    # the projected plane remain sharp even as the shell passes behind.
    # Only the nearby tree and its roots should cross in front of the
    # moving animal. The walkers are already in front of that tree.
    trunk=smooth((depth-2.08)/.87)
    arrival=smooth((n+63)/49)
    front=trunk*(1-arrival)+arrival
    m=blur(smooth((f3(a)-24.)/208.),.58)*front
    # Retain fine close blades. The only part below the turf is the
    # bottom strip of the sole. Follow its actual contour in each column.
    profile=c.resize(get(d/'surface'/'164.png',0),(w,h)) if n>164 else a
    clip=(profile>128)
    bottom=(h-1-np.argmax(clip[::-1],axis=0)).astype(np.float32)
    bottom[~np.any(clip,axis=0)]=-600
    bottom=c.dilate(bottom[None],np.ones((1,9),np.uint8))
    bottom=blur(bottom,2.05)
    contact=y-bottom
    # Light on moving grass tips. Never project grass on a body or arm.
    green=f3(scene[:,:,1])
    stem=np.clip((green-lowblur(green,3.2))*.036,-.47,.65)
    fall=smooth((contact+11.+9.*stem)/10.)*(1-smooth((contact-1.)/6.))
    ground_fall=fall*(.93+.1*stem)
    if n>=201:
        walk=smooth((n-201)/16.)
        ground_fall*=1-walk*smooth((y-744)/52.)*smooth((x-90+1.8*(n-218))/43.)*smooth((635-x+1.6*(n-218))/52.)
    # Fine bent tips break the silhouette where the foot meets the moss.
    # Follow the blade heads in the moving light, keyed from the turf.
    tips=smooth((stem-.05)*2.)*smooth((contact+22)/14.)*smooth((-contact+2)/6.)
    tips*=smooth((n+68)/34.)*(1.-smooth((n-168)/40.))
    m*=1.-np.maximum(ground_fall,.92*tips)
    # A shadow below the mantle, much softer than the downward contact.
    foot_zone=smooth((contact+30.)/18.)*(1-smooth((contact+3.)/29.))
    foot_zone=lowblur(foot_zone,6.5)*front
    dark=foot_zone*.54+lowblur(foot_zone,31)*.69
    if 198<n<304:
        # Offset the contact point of each boot, including the lifted boot.
        boot=(m*smooth((y-905.)/44.))*smooth((1300.-y)/38.)
        lo=(h-1-np.argmax(boot[::-1]>.45,axis=0))[None].astype(np.float32)
        lo[~(boot>.45).any(0)[None]]=0
        lo=c.dilate(lo,np.ones((1,15),np.uint8))
        lo=blur(lo,3.3)
        zone=smooth((y-lo+42.)/26.)*smooth((lo-y+3.)/9.)
        toe=boot*zone
        shot=smooth((n-198)/13.)*(1.-smooth((n-266)/32.))
        # Broaden across the toe and wrap the grassy edge around the sole.
        under=lowblur(np.roll(toe,9,axis=0),10.)
        along=lowblur(np.roll(c.dilate(toe,np.ones((9,22),np.uint8)),13,axis=0),22)
        dark+=shot*(under*1.04+along*.78)
        bite=smooth((y-lo+15.+stem*9)/12.)
        m*=1.-shot*zone*bite*(.76+.26*stem)
    dark=np.minimum(dark,.91)
    # Amber reflections of the pendant near the stair.
    shine=np.exp(-(((x-337)/151)**2+((y-940)/64)**2))*smooth((n-90)/38)
    scene=c.merge([np.uint8(np.clip(ch*(1-dark*amt)+warm*shine,0,255)) for ch,amt,warm in zip(c.split(scene),(.65,.8,.69),(3,16,27))])
    surface=grade(sub,m,n,z)
    # Green occlusion and weak bounce under the mantle.
    heel=smooth((contact+34)/31.)*(1.-smooth((contact-1)/7.))*(1.-smooth((n-180)/40.))
    surface=mix(surface,c.multiply(surface,(.68,.84,.71,1)),heel)
    # Light scattered by wet edges, in the colour of the adjacent grove.
    # In a close portrait the foreground subjects stay sharp.
    halo=np.maximum(0.,m-lowblur(m,8.))
    weight=(.61-.21*smooth((n-178)/98))*(1-.55*smooth((y-785)/136))
    surface=mix(surface,lowblur(scene,15),halo*weight)
    b,g,r=c.split(surface)
    # A faint bloom, strongest on the wet top of the shell.
    energy=np.clip(((f3(r)+f3(b)+2.*g)*.25-161)*m,0,95.)
    halo=lowblur(energy,12)*.52+lowblur(energy,26)*.32
    final=mix(scene,surface,m)
    final=c.add(final,c.merge([np.uint8(halo),np.uint8(.88*halo),np.uint8(halo)]))
    return streak(final,i)
if __name__=='__main__':
    if len(sys.argv)>2:
        for k in sys.argv[2:]:
            i=int(k)
            out=comp(i)
            c.imwrite(str(d/('review-%04d.jpg'%i)),out,[c.IMWRITE_JPEG_QUALITY,97])
    else:
        for i in range(1080):
            sys.stdout.buffer.write(comp(i).tobytes())
