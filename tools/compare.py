"""Compare local matched frames without putting any reference imagery in the app."""
import json
import csv
import numpy as np
from skimage.color import rgb2lab, deltaE_ciede2000
from pathlib import Path
from checkpoints import FRAMES, filmed, swatches

stats=[]
errors=[]
for i in FRAMES:
    if i>=324:
        stats.append(None)
        continue
    ref,render=(rgb2lab(swatches(path)) for path in (f'reference/{i:03}.png',f'captures/ref-{i:03}.png'))
    de=deltaE_ciede2000(ref,render)[filmed(i)]
    errors.extend(de)
    stats.append(round(float(np.median(de)),2))

median=np.median(errors)
print(f'{len(errors)} matched blocks. Median ΔE00 {median:.2f}, target <5.')
print(stats)
bench=[]
for tag,file in [('Display','frame-times.csv'),('Full panel offscreen','panel-times.csv')]:
    a=np.loadtxt('captures/'+file)
    assert len(a)==360
    bench.append(f'{tag} &nbsp; {1000/np.mean(a):.1f} fps · p95 {np.sort(a)[342]:.2f} ms')
points=[]
with open('tools/landmarks.csv') as data:
    for point in csv.DictReader(data):
        dx=abs(int(point['source_x'])-int(point['render_x']))/7.2
        dy=abs(int(point['source_y'])-int(point['render_y']))/12.8
        points.append(f"<tr><td>{point['frame']}</td><td>{point['feature']}</td><td>{dx:.1f}%</td><td>{dy:.1f}%</td></tr>")
page="""<!DOCTYPE html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Anemoia · Frame comparisons</title>
<style>
*{box-sizing:border-box}body{background:#101916;color:#e5f2e5;font:15px/1.55 -apple-system,sans-serif;max-width:1180px;margin:auto;padding:3vw}h1{font:44px Georgia;margin:0}p{color:#bbc7c0}b{color:#a8e2bf}main{display:grid;grid-template-columns:minmax(230px,1fr) 2.4fr;gap:5%}section{display:grid;grid-template-columns:1fr 1fr;gap:8px}img{width:100%;height:auto}button{border:1px solid #3b5147;border-radius:6px;color:inherit;background:transparent;padding:8px;min-width:44px;cursor:pointer}button[aria-pressed=true]{background:#afe6bd;color:#111e16}nav{display:flex;gap:4px;flex-wrap:wrap}footer{margin-top:32px;color:#a6b8ad}a{color:#afe6bd}small{display:block;margin-top:18px} @media(max-width:750px){main{display:block}section{margin-top:1em}} </style>
<main><aside><h1>Anemoia</h1><p>Interactive forest · Bevy 0.20.1</p><nav></nav>
<p id="score"></p>
<p><b>All measured frames</b><br>Median ΔE00 METRIC · goal below 5</p>
<p>PERFORMANCE</p>
<a href="Anemoia.mp4">Portrait replay</a> &nbsp; <a href="Walkthrough.mp4">360° walk</a>
</aside><section><div>Source · 24 fps<img id="ref" alt="Source frame"></div><div>Bevy · 3D render<img id="out" alt="3D render"></div></section></main>
<footer>Use the arrow keys or select a time in seconds. Each image opens at full resolution. The two final frames show the forest continuing through the pool dissolve.
<p>Each sample compares corresponding 40 × 40 pixel blocks in sRGB using CIEDE2000. The score includes differences in composition, lighting and surface color. It excludes the lower-right hand region from 7.25 to 12.88 seconds and the entire transition after 13.5 seconds. The samples are visual checks, not a lens calibration or a claim of exact correspondence.</p>
<h3>Landmark spot checks</h3><p>Approximate manual readings on the final 720 × 1280 frames. Horizontal and vertical offsets are percentages of width and height respectively. The goal is ≤2% on both axes. Wind, blur and partial occlusion make these estimates.</p>
<table style="text-align:left;width:100%"><tr><th>Frame</th><th>Feature</th><th>Horizontal</th><th>Vertical</th></tr>LANDMARKS</table>
<p>BENCHINFO</p></footer>
<script>
const ref=document.getElementById("ref"),out=document.getElementById("out"),score=document.getElementById("score");
const frames=FRAMES, scores=SCORES;let at=0;
function select(i){at=Math.max(0,Math.min(frames.length-1,i));let n=frames[at],key=String(n).padStart(3,'0');
ref.src='../reference/'+key+'.png';out.src='ref-'+key+'.png';
score.textContent='Frame '+n+' · '+(scores[at]===null?'Dissolve excluded':'Median ΔE00 '+scores[at]);
document.querySelectorAll('button').forEach((b,j)=>b.setAttribute('aria-pressed',j===at))}
frames.forEach((n,i)=>{let b=document.createElement('button');b.textContent=(n/24).toFixed(n%24===0?0:2)+'s';b.onclick=()=>select(i);document.querySelector('nav').append(b)})
for(let el of [ref,out]) el.onclick=()=>window.open(el.src,'_blank');
onkeydown=e=>{if(e.key==='ArrowRight')select(at+1);if(e.key==='ArrowLeft')select(at-1)};select(0);
</script></html>"""
page=page.replace('LANDMARKS',''.join(points))
page=page.replace('METRIC',f'{median:.2f}').replace('FRAMES',json.dumps(FRAMES)).replace('SCORES',json.dumps(stats)).replace('PERFORMANCE','<br>'.join(bench))
page=page.replace('BENCHINFO','Apple M4 Max · 360 release frames after 72 warm-up frames per run. Full-screen drawable 3456 × 2160. Offscreen render target 3456 × 2234. Both measure real frame intervals including presentation overhead.')
Path('captures/compare.html').write_text(page)
