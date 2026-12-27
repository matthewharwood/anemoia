#!/bin/bash
# Rebuild the unbroken 24-bit location track from local Anemoia sounds.
# Pass a destination as the first argument for an alternate mastering run.
set -euo pipefail
cd "$(dirname "$0")"
out=${1:-sound.wav}
../../../../.venv/bin/python - "$out" <<'PY'
from pathlib import Path
import sys, numpy as np, soundfile as sf
from scipy.signal import butter, sosfilt, resample_poly

root=Path('../../../..')
sys.path.insert(0,str(root/'tools'))
from soundtrack import RATE, pan
R=48000
arrival=30.
end=arrival+15.
t=np.arange(int(RATE*end))/RATE
samples={}
def mono(name):
    if name not in samples:
        a,s=sf.read(root/'assets'/'sounds'/(name+'.ogg'),always_2d=True)
        assert s==RATE
        samples[name]=a.mean(axis=1)
    return samples[name]
def easy(t,a,b):
    u=np.clip((t-a)/(b-a),0.,1.)
    return u*u*(3-2*u)
def loop(name,gain,position,speed=1.):
    m=mono(name)
    where=(t*RATE*speed)%len(m)
    return pan(gain*np.interp(where,np.arange(len(m)),m,left=0,right=0),position)
def cue(name,at,level,pos=0,speed=1.,approach=0):
    m=mono(name)
    i=max(0,int(np.floor(at*RATE)))
    j=min(len(t),int(np.ceil(at*RATE+len(m)/speed)))
    stamp=(t[i:j]-at)*RATE*speed
    y=np.interp(stamp,np.arange(len(m)),m,left=0,right=0)
    if approach:
        y*=easy(stamp,0,90)*easy(stamp,len(m),len(m)-210.)
        pos=pos+approach*easy(stamp,0,len(m))
    forest[i:j]+=pan(y*level,pos)

# Repeat the in-engine camera replay mix from tools/film.py, but leave its air
# running beyond the fern close-up. Keep sample phases, pan and source speed.
forest=loop('canopy',.45,.08*np.sin(t))
forest+=loop('leaves',.12,.52*np.sin(t*.56),.91)
forest+=loop('leaves',.11,-.67*np.cos(t*.61),1.14)
cue('bird',1.7,.038,-.6)
cue('drop',5.,.085,.46)
cue('drop',12.6,.12,-.26)
cue('fern',7.75,.29,.21)
cue('fern',11.7,.17,.09,speed=.82)
for i,at in enumerate([1.4,2.9,4.46,5.89,7.14]):
    cue(f'step{i%4}',at,.31,.14*(-1)**i,.98+.04*np.cos(i))
forest*=np.minimum(t*4,1.)[:,None]
scale=.86/np.max(np.abs(forest[:14*RATE]))
reference=root/'captures'/'movie.wav'
if reference.exists():
    test,sr=sf.read(reference)
    assert sr==RATE
    diff=np.max(np.abs(test[:14*RATE]-scale*forest[:14*RATE]))
    print('First 14 seconds before resampling, max sample error',diff)
    assert diff<2e-6

# The camera lifts away from a leaf and walks to the clearing. Quiet steps
# alternate left and right. A rustle near the lens and drops precede the rain.
for i,(at,gain,speed) in enumerate([
    (16.67,.187,.93),(18.03,.204,.99),(19.55,.154,1.04),
    (22.84,.13,.94),(24.20,.183,1.03),(25.46,.157,.93),
    (26.73,.145,.96),(27.94,.119,1.06),(29.25,.08,.92)]):
    cue(f'step{(i+1)%4}',at,gain,.13*(-1)**(i+1),speed,.025*(-1)**i)
cue('bird',20.53,.029,.67,.87,-.26)
cue('drop',18.36,.069,-.42,.88,.08)
cue('fern',15.1,.16,.53,.95,-.82)
cue('drop',23.19,.083,.45,1.1,.04)
cue('drop',25.8,.053,-.48,.77,.08)
cue('drop',27.21,.08,.26,.97,.08)
cue('drop',28.35,.041,-.65,.87,.12)
cue('drop',29.03,.05,.51,1.05,-.12)
cue('drop',32.33,.03,.41,.89,.04)
cue('bird',42.35,.013,-.6,.93,-.14)
# Keep audible air from the first picture behind the entire new encounter.
forest*=scale*(1.-.082*easy(t,18,25)-.51*easy(t,26,31.7))[:,None]
mix=resample_poly(forest,160,147,axis=0)
assert len(mix)==int(R*end)
u=np.arange(len(mix))/R
def low(a,hz):
    return sosfilt(butter(2,hz,btype='lowpass',fs=R,output='sos'),a,axis=0)
def high(a,hz):
    return sosfilt(butter(2,hz,btype='highpass',fs=R,output='sos'),a,axis=0)

# Match the duller, lower air a few metres ahead. A little of the distant
# rain precedes the snail, so the sound change is not tied to either join.
take,s=sf.read('../threshold/last-stop/one-take/mix.wav',always_2d=True)
assert s==R and take.shape==(15*R,2)
i=int(R*arrival)
pre=take[:int(R*3.61)]
air=resample_poly(high(pre,1040.),3,2,axis=0)
p=np.arange(len(air))/R
air*=((.53*easy(p,0.,4.6))*easy(p,5.4,4.45))[:,None]
j=i-int(R*4.58)
mix[j:j+len(air)]+=air[:,::-1]
# Add distant forest depth, avoiding a second set of close foreground sounds.
wide=resample_poly(low(high(pre,145.),1440.),7,3,axis=0)
p=np.arange(len(wide))/R
wide*=(.43*easy(p,0.,6.52)*easy(p,8.41,7.14))[:,None]
j=i-int(R*6.93)
mix[j:j+len(wide)]+=wide
# A slow movement in the grass reaches the camera first. Let the sound of
# the foot shift from the edge of the clearing into the centre of the path.
slide=resample_poly(low(high(take[round(1.7*R):round(4.58*R)],115.),1050.),8,5,axis=0)
p=np.arange(len(slide))/R
angle=.36*(1.-easy(p,0.,3.7))
slide*=np.sqrt(np.stack((1.-angle,1.+angle),axis=1))
slide*=(.22*easy(p,0.,1.34)*easy(p,4.6,2.61))[:,None]
j=i-int(R*3.97)
mix[j:j+len(slide)]+=slide
# Keep the exact sample positions of every water ripple, stair and footfall.
# Tame the upper rain while letting the bodies of the close sounds through.
v=np.arange(15*R)/R
filtered=.69*take+.31*low(take,1950.)
mix[i:]+=(.28+.69*easy(v,0.,.68))[:,None]*filtered
mix*=easy(u,end,end-.41)[:,None]
peak=np.max(np.abs(mix))
if peak>.86:
    mix*=.86/peak
print('Peak',round(float(np.max(np.abs(mix))),5),'duration',len(mix)/R)
sf.write(sys.argv[1],mix,R,subtype='PCM_24')
PY
ffmpeg -nostdin -hide_banner -nostats -i "$out" -af ebur128=peak=true -f null - 2>&1 | sed -n '/Summary:/,$p'
