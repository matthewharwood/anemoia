"""Compare live WebGL images with the native Grove at the same 19 camera keys."""
from pathlib import Path
import subprocess
import sys
import numpy as np
from skimage.color import rgb2lab, deltaE_ciede2000

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
from checkpoints import FRAMES, swatches

name = sys.argv[1] if len(sys.argv) > 1 else 'grade'
web = ROOT / 'web'
subprocess.run(['node', 'tools/checkpoints.mjs', name, *map(str, FRAMES)], cwd=web, check=True)
errors, differences = [], []
for i in FRAMES:
    path = f'ref-{i:03}.png'
    src = swatches(ROOT / 'captures' / path)
    game = swatches(web / 'playtest' / name / path)
    d = deltaE_ciede2000(rgb2lab(src), rgb2lab(game))
    errors.append(d)
    differences.append((game-src)*255)
    print(f'{i:3}  median {np.median(d):.2f}  p95 {np.percentile(d,95):.2f}  mean RGB difference',differences[-1].mean((0,1)).round(1))
print('Combined ΔE00 (p25, p50, p75, p95)',np.round(np.percentile(errors,[25,50,75,95]),3))
np.savez(web / 'playtest' / name / 'measurement.npz',errors=errors,differences=differences)
