"""Export the three Blender layout volumes into a new copy of grove.json."""
from pathlib import Path
from math import degrees, isclose, isfinite
import sys
import json

import bpy
from mathutils import Vector

ROOT = Path(__file__).resolve().parents[2]
src = ROOT / 'assets/encounters/grove.json'
scene = bpy.context.scene
argv = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
out = Path(argv[0]).resolve() if argv else ROOT / 'web/playtest/stage/grove.json'
data = json.loads(src.read_text())
group = next(c for c in scene.collection.children if c.name.startswith('06   Volumes'))
seen = set()
if out == src or out.suffix != '.json':
    raise ValueError("Supply a separate .json file for reviewing the layout")


def clean(x):
    x = round(float(x), 5)
    if not isfinite(x):
        raise ValueError("Expected a finite dimension in metres")
    return x or 0


def same(x, y):
    return isclose(x, y, abs_tol=.00001)


for obj in group.objects:
    name = obj['key']
    if name in seen or name not in ['wayfinder', 'approach', 'aisle']:
        raise ValueError(f"Unexpected or duplicate volume {name}")
    seen.add(name)
    desc = data[name]
    # Each volume keeps its ID and behaviour in the hand-authored file.
    if obj['shape'] != desc['shape']:
        raise ValueError(f"Regenerate the layout after changing the shape of {name}")
    pos, orientation, scale = obj.matrix_world.decompose()
    if obj['space'] == "Meeting":
        pos -= Vector(scene['meeting_local'])
    if (orientation @ Vector((0, 0, 1))).z < .999999:
        raise ValueError(f"{name} must remain upright, rotate around Z only")
    up = orientation.to_euler('XYZ').z
    bounds = [Vector(v) for v in obj.bound_box]
    lo, hi = [Vector(f(v[i] for v in bounds) for i in range(3)) for f in (min, max)]
    half = (hi - lo)*.5
    pos += orientation @ ((lo + half)*scale)
    x, y, z = [clean(v) for v in half*scale]
    if min(x, y, z) <= 0 or obj['margin'] < 0:
        raise ValueError(f"Invalid size or margin at {name}")
    desc['center'] = [clean(pos.x), clean(pos.z), clean(-pos.y)]
    desc['margin'] = clean(obj['margin'])
    if desc['shape'] == 'box':
        desc.update(half=[x, z, y], yawDegrees=clean(degrees(up)))
    else:
        if not same(x, y) or (desc['shape'] == 'sphere' and not same(x, z)):
            raise ValueError(f"Keep the radius uniform for {name}")
        desc['radius'] = x
        if desc['shape'] == 'cylinder':
            desc['halfHeight'] = z
    print(name, desc)
if len(seen) != 3:
    raise ValueError("Expected one object per volume")
out.parent.mkdir(exist_ok=True, parents=True)
out.write_text(json.dumps(data, indent=2, ensure_ascii=False, allow_nan=False)+'\n')
print("Volume layout written to", out)
