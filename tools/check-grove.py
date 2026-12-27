"""Measure architecture regressions independently from matching the source movie."""
import argparse
from pathlib import Path
import numpy as np
from skimage.color import rgb2lab, deltaE_ciede2000
from checkpoints import FRAMES, swatches

parser = argparse.ArgumentParser()
parser.add_argument('--baseline', type=Path, default=Path("captures/card-baseline"))
parser.add_argument('--current', type=Path, default=Path("captures"))
args = parser.parse_args()

checks = []
for f in FRAMES:
    old, new = (rgb2lab(swatches(folder / f"ref-{f:03}.png")) for folder in (args.baseline, args.current))
    checks.append(np.percentile(deltaE_ciede2000(old, new), (50, 95)))
    print(f"Frame {f:03}   median {checks[-1][0]:.3f}     p95 {checks[-1][1]:.3f}")
median, p95 = np.max(checks, axis=0)
print(f"Worst of {len(checks)} frame comparisons   median {median:.3f}   p95 {p95:.3f}")
if median > 1 or p95 > 3:
    raise SystemExit("Unexpected grove drift. Review the paired frames.")
