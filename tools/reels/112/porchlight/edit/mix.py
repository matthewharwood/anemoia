"""Rebuild the dialogue and location mix. Audio only. All cue times in seconds."""
import math, os, json, subprocess as sp
from pathlib import Path
import numpy as np
import soundfile as sf
from scipy.signal import butter,sosfilt,resample_poly,fftconvolve
from scipy.ndimage import maximum_filter1d,gaussian_filter1d
from fractions import Fraction
D=Path(__file__).resolve().parent.parent
os.chdir(D)
root=D.parents[3]
T=root/'tmp/passage/porch'
T.mkdir(exist_ok=True,parents=True)
R=48000
N=R*30
t=np.arange(N)/R
rand=np.random.default_rng(814)
def gain(d):return 10**(d/20)
def db(x):return 20*np.log10(np.maximum(np.abs(x),1e-8))
def rms(v):return np.sqrt(np.mean(v**2))
def stamp(s):return round(R*s)
def fade(v,a=.012,b=.043):
    v=v.copy()
    ia,ib=min(len(v)//2,stamp(a)),min(len(v)//2,stamp(b))
    v[:ia]*=np.sin(np.linspace(0,np.pi*.5,ia))**2
    v[-ib:]*=np.cos(np.linspace(0,np.pi*.5,ib))**2
    return v
def shape(v,hp=65,lp=17000):
    return sosfilt(butter(2,[hp,lp],btype='bandpass',fs=R,output='sos'),v,axis=0)
def read(name):
    x,s=sf.read(str(name),always_2d=True)
    a=x.mean(1)
    if s!=R:a=resample_poly(a,R,s)
    return a
def pan(v,p):
    w=1.+np.zeros_like(v)
    return v[:,None]*np.sqrt(np.stack((w-p,w+p),axis=1)*.5)
def put(tr,v,at,p):
    i=stamp(at); j=min(N,i+len(v))
    tr[i:j]+=pan(v,p)[:j-i]
def ease(x):
    f=np.clip(x,0,1);return f*f*(3-2*f)
def norm(v,target):
    a=v[:len(v)//960*960].reshape(-1,960)
    e=np.sqrt(np.mean(a*a,axis=1)); base=rms(e[e>max(e)*.075])
    return v*gain(target)/max(base,.00001)
def peak(v,target):return v*gain(target)/max(.000001,np.max(abs(v)))
def air(x,seconds,amount):
    # Short indirect sound from wet wood and the trees behind the listener.
    ret=np.zeros_like(x)
    for ch in range(2):
        n=stamp(seconds);u=np.arange(n)/R
        ir=rand.normal(0.,1.,n)*np.exp(-u*6.3/seconds)*ease((u-.017)/.026)
        ir=shape(ir,145,6250)
        ir/=np.linalg.norm(ir)
        for at,g in [(.016,.18),(.031,.22),(.049,.13),(.082,.08)]:ir[stamp(at+.0025*ch)]+=g
        ret[:,ch]=fftconvolve(x[:,ch]*.69+x[:,1-ch]*.31,ir)[:N]*amount
    return ret
S=(N,2)
voice,location,effects=[np.zeros(S) for _ in range(3)]
for ni,(who,words,start,end,file,si,so,level,pos) in enumerate(json.load(open('edit/dialogue.json'))):
    y=read('dialogue/'+file+'.mp3')[stamp(si):stamp(so)]
    y=fade(y,.004,.011)
    sf.write(T/'source.wav',y,R,subtype='PCM_24')
    # Keep the speaking pace close to the on-camera guide, preserve formants.
    sp.run(['rubberband','-q','-3','--formant','-D',str(end-start),'-p','-0.65' if who=='Venn' else '0',str(T/'source.wav'),str(T/'spoken.wav')],check=True,capture_output=True)
    v=read(T/'spoken.wav')
    v=shape(v,88 if who=='Venn' else 100,10400 if 4<=ni<=7 else 14800)
    v+=shape(v,2350,4600)*.075
    v=norm(v,level)
    v=np.tanh(1.13*v)/1.095
    if ni in (9,10,11):v+=shape(v,185,1200)*.026
    put(voice,fade(v,.004,.01),start,pos)
    print('%2d  %5.2f  %s  %s'%(ni+1,start,who,words))
voice+=air(voice,.64,.095)+air(voice*(((t>9)&(t<18)).astype(float))[:,None],.95,.09)
def bed(file,level,rate,pos,phase=0):
    x=read(file)
    v=np.interp(((t+phase)*R*rate)%len(x),np.arange(len(x)),x)
    return pan(v*gain(level)/rms(v),pos)
A=root/'assets/sounds'
location+=bed(A/'canopy.ogg',-36.3,1.,.1*np.sin(t),45)
location+=bed(A/'leaves.ogg',-38.9,.91,.45*np.sin(t*.56),45)
location+=bed(A/'leaves.ogg',-39.4,1.14,-.61*np.cos(t*.61),45)
location+=bed(root/'atlas/sound/1.mp3',-33.4,.87,.31*np.cos(t*.22))
location+=bed(root/'atlas/sound/1.mp3',-38.5,1.07,-.45*np.cos(t*.21),3.77)
location=shape(location,85,11600)
# The grove hushes when she folds her wings. Then the little room has its own air.
hush=1.-.45*ease((t-12.9)/1.7)*ease((18.6-t)/1.25)-.52*ease((t-25.22)/1.7)
location*=hush[:,None]
room=bed(root/'atlas/sound/8.mp3',-32.6,.9,.05)
location+=shape(room,150,4500)*(ease((t-26.31)/.9)[:,None])
def sound(name,at,db_peak,p=0,rate=1.,lo=80,hi=14000,drift=0,skip=0,until=None):
    path=(A/(name+'.ogg')) if '-' not in name else Path('foley/'+name+'.mp3')
    v=read(path)[stamp(skip):None if until==None else stamp(until)]
    if rate!=1.:
        rat=Fraction(1/rate).limit_denominator(500);v=resample_poly(v,rat.numerator,rat.denominator)
    v=shape(v,lo,hi)
    v=fade(v,.003,.032)
    put(effects,peak(v,db_peak),at,p+np.linspace(0,drift,len(v)))
for i,at in enumerate([.21,1.16,6.56,7.11,8.25,9.44,10.16,10.87,11.60,12.29,20.33,21.02,21.68,22.38,22.99,23.57]):
    sound('step'+str(i%4),at,-19-(i%3)*1.25-(2 if i<2 else 0),.18*(-1)**i,.96+.07*np.cos(i),61,9000)
for at,p,speed,level in [(2.12,-.30,.84,-28),(4.06,.5,.83,-28),(5.04,.28,.75,-24),(6.87,-.66,1.09,-22),(11.26,.6,.89,-28),(15.92,.42,.9,-30),(19.99,.46,.86,-25),(21.44,-.6,.93,-29),(24.61,.32,.71,-28)]:
    sound('fern',at,level,p,speed,120,8400,-p*.5)
for at,pos,level,rate,slide,n in [(1.2,.45,-30,.67,-.64,1),(3.21,.08,-29,.8,-.14,2),(5.5,.06,-26,.72,-.82,3),(8.25,-.62,-30,.73,.40,1),(11.1,-.35,-28,.6,.1,2),(12.3,-.22,-31,.81,-.1,2),(14.87,-.27,-26,.66,.14,4),(16.54,-.2,-25,.83,.18,2),(18.16,0,-29,.64,0,1),(20.6,.12,-28,.70,.02,1),(23.09,.02,-31,.82,-.1,2),(25.61,0,-29,.76,.14,4),(26.38,.16,-30,.71,-.34,2)]:
    sound('wing-'+str(n),at,level,pos,rate,620,6000 if 18<=at<25 else 13000,slide)
sound('bird',7.9,-30,-.77,.94,840,8500)
sound('bird',20.17,-33,.74,.88,750,7000)
sound('glass-1',3.66,-24,.21,.86,390,9100)
sound('glass-4',6.23,-17,.09,1.04)
sound('glass-3',7.94,-22,-.4,1.12)
sound('room1',8.27,-26,-.5,1.2)
sound('drop',11.81,-22,.42,.98)
sound('drop',13.42,-24,-.27,1.28)
sound('seal-2',16.96,-14,.05,.97,80,10000)
sound('glass-2',17.21,-21,.08,.97,190,12000)
sound('seal-4',18.71,-17,-.06,1.04)
sound('drop',18.79,-17,.00,.89)
sound('glass-3',18.34,-23,-.28,.93)
sound('glass-4',25.27,-21,.21,.94)
sound('seal-3',25.5,-21,.055,1.09)
sound('kitchen-2',27.12,-21,-.085,.93,120,7900)
sound('room0',27.31,-24,.10,.83)
sound('kitchen-1',29.02,-31,.07,.82,160,7000)
effects+=air(effects,.66,.15)
duck=gaussian_filter1d(maximum_filter1d(np.max(np.abs(voice[::120]),axis=1),size=71),sigma=25)
duck=1.-.22*np.clip(np.repeat(duck,120)*3,0,1)
location*=duck[:,None];effects*=duck[:,None]
# Save cues separately so they can be taken into the game.
for name,b in [('speech',voice),('grove',location),('detail',effects)]:
    b*=ease(t/.12)[:,None]*ease((30-t)/.19)[:,None]
    sf.write('edit/'+name+'.wav',b,R,subtype='PCM_24')
mix=voice+location+effects
sf.write(T/'premix.wav',mix,R,subtype='FLOAT')
print('Premix peak',db(np.max(abs(mix))),'RMS',db(rms(mix)))
