"""Fit one smooth, camera-independent display transform to paired swatches.
Use a ridge penalty towards identity so rare colors preserve their contrast.
Training and scoring use disjoint frame indices.
"""
import numpy as np
from PIL import Image
from skimage.color import rgb2lab,deltaE_ciede2000
from pathlib import Path
from checkpoints import FRAMES, filmed, swatches

frames = FRAMES[:-2]
def basis(q):
    r,g,b=q.T
    return np.stack([r,g,b,r*g,r*b,g*b,r*r,g*g,b*b,(g-r)**2*(g-b),g*g*g],axis=1)
inputs=[]
targets=[]
for i in frames:
    targets.append(swatches(f'reference/{i:03}.png')[filmed(i)])
    inputs.append(swatches(f'captures/neutral/ref-{i:03}.png')[filmed(i)])
train=np.vstack(inputs[::2]);target=np.vstack(targets[::2])
test=np.vstack(inputs[1::2]);expected=np.vstack(targets[1::2])
a=basis(train)
weight=np.maximum(0,1.-np.linalg.norm(train-target,axis=1)/.37)**2
weights=a.T*weight
coeff=np.linalg.solve(weights@a+0.43*np.eye(a.shape[1]),weights@(target-train))
def fit(x):
    return np.clip(x+np.clip(basis(x)@coeff,-.067,.067),0.,1.)
def delta(x,y):
    return np.median(deltaE_ciede2000(rgb2lab(x),rgb2lab(y)))
print('Held-out swatches:',delta(test,expected),'→',delta(fit(test),expected))
print(np.round(coeff,4))
for i in [0,4,10]:
    sample=np.array(Image.open(f'captures/neutral/ref-{frames[i]:03}.png').convert('RGB').resize((360,640)))/255.
    print('Mean correction:',np.mean((fit(sample.reshape(-1,3))-sample.reshape(-1,3)),axis=0)*255)
terms=['r','g','b','r*g','r*b','g*b','r*r','g*g','b*b','(g-r)*(g-r)*(g-b)','g*g*g']
shader="""// Residual display transform. Coefficients fitted by tools/grade.py.
@group(0) @binding(0) var image: texture_2d<f32>;
@group(0) @binding(2) var<uniform> intensity: f32;

@fragment
fn fragment(@builtin(position) pixel: vec4f, @location(0) uv: vec2f) -> @location(0) vec4f {
    let linear = clamp(textureLoad(image,vec2i(pixel.xy),0).rgb, vec3f(0.),vec3f(1.));
    let display = select(1.055*pow(linear,vec3f(1./2.4))-0.055,12.92*linear,linear<vec3f(0.0031308));
    let r = display.x;
    let g = display.y;
    let b = display.z;
    let correction =
"""
shader+=' +\n'.join(f'        {t} * vec3f({v[0]:.7f},{v[1]:.7f},{v[2]:.7f})' for t,v in zip(terms,coeff))
shader+=""";
    // Keep the spectrum in the mist. A fit to mixed canopy blocks alone would mute it.
    let green = smoothstep(0.0,0.18,display.y - display.x);
    let adjusted = display + mix(0.43,0.85,green) * clamp(correction,vec3f(-0.067),vec3f(0.067));
    let luminance = dot(adjusted,vec3f(0.2126,0.7152,0.0722));
    let contrast = (adjusted-0.63)*0.086 + (adjusted-luminance)*mix(0.13,0.055,green);
    let rgb = saturate(mix(display,adjusted+contrast,intensity));
    return vec4f(select(pow((rgb+0.055)/1.055,vec3f(2.4)),rgb/12.92,rgb<vec3f(0.04045)),1.);
}
"""
Path("assets/shaders/grade.wgsl").write_text(shader.replace('; \n',';\n'))
