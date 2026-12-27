"""Encode the six ElevenLabs source takes. Run with .venv/bin/python tools/audio.py."""
from pathlib import Path
import numpy as np
import soundfile as sf
out = Path('assets/sounds')
out.mkdir(exist_ok=True,parents=True)
def save(name, x, rate):
    x=x.copy()
    x *= .68/np.max(np.abs(x))
    sf.write(out/(name+'.ogg'), x, rate, subtype='VORBIS',compression_level=.15)
for name in ('canopy','leaves','fern','bird','drop','step'):
    x, rate = sf.read('art/'+name+'.mp3',always_2d=True)
    if name=='step':
        for i,t in enumerate([.05,.71,1.39,2.07]):
            take=x[round(rate*t):round(rate*(t+.57))].copy()
            take[:800]*=np.linspace(0,1,800)[:,None]
            take[-4000:]*=np.linspace(1,0,4000)[:,None]
            save('step'+str(i),take,rate)
    else:
        if name in ('canopy','leaves'):
            n=round(rate*.21)
            a=np.linspace(0,np.pi/2,n)[:,None]
            x[-n:]=np.cos(a)*x[-n:]+np.sin(a)*x[:n]
            x=x[n:]
        save(name,x,rate)
