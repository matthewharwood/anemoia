"""Open the delivered rehearsal and verify loaded poses, VSE audio and bounds.
Set ANEMOIA_PROOFS to a list of integer frame numbers to draw viewport proofs.
"""

import json
import os
from pathlib import Path

import bpy
import numpy as np
from mathutils import Vector

assert bpy.app.background
root = Path(__file__).resolve().parents[2]
dest = root / "tmp/first-catch/blender"
dest.mkdir(exist_ok=True, parents=True)
s = bpy.context.scene
s.render.engine = "BLENDER_WORKBENCH"
s.display.shading.color_type = "TEXTURE"
s.display.shading.show_cavity = True
s.display.shading.cavity_type = "WORLD"
s.render.resolution_percentage = 50
s.render.image_settings.file_format = "JPEG"
s.render.image_settings.quality = 93
actors = {o["role"]: o for o in bpy.data.objects if "role" in o}
assert len(actors) == 9 and len(s.timeline_markers) == 19
assert len([o for o in bpy.data.objects if o.type == "ARMATURE"]) == 5
assert s.frame_start == 0 and s.frame_end == 2819
assert s.render.fps == 30
assert not [img.filepath for img in bpy.data.images if img.source == "FILE" and not img.packed_file]
assert not [a.filepath for a in bpy.data.sounds if not a.packed_file]
assert len(s.sequence_editor.strips) >= 15
frames = [int(n) for n in os.environ.get("ANEMOIA_PROOFS", "").split()]
a = root / "assets/encounters/first-catch"
data = np.fromfile(a / "FirstCatch.bin", "<f4")
meta = json.loads((a / "FirstCatch.json").read_text())
tracks = {t["id"]: t for t in meta["tracks"] if t["key"] == "@"}
result = {
    "max_error": 0,
    "fps": s.render.fps,
    "strips": len(s.sequence_editor.strips),
    "inside": 0,
    "armatures": [],
    "tested": 0,
}
for o in bpy.data.objects:
    if o.type == "ARMATURE":
        assert o.animation_data and o.animation_data.action
        result["armatures"].append([o.name, len(o.pose.bones), o.animation_data.action.name])
for frame in sorted(
    set(frames)
    | set(range(0, 2820, 37))
    | {0, 113, 1586, 1602, 2075, 2119, 2214, 2440, 2500, 2650, 2775, 2819}
):
    s.frame_set(frame)
    for key, track in tracks.items():
        offset = track["first"] + 11 * (min(track["last"], max(track["start"], frame)) - track["start"])
        p = data[offset : offset + 3]
        ob = s.camera if key == "Eye" else actors[key]
        d = (ob.matrix_world.translation - Vector((p[0], -p[2], p[1]))).length
        assert d < 0.002, (key, frame, d)
        result["max_error"] = max(d, result["max_error"])
    if frame >= 2119:
        delta = (
            actors["Rose"].matrix_world.inverted() @ actors["Copper"].matrix_world.translation
        ).length
        result["inside"] = max(result["inside"], delta)
        assert delta < 0.034
    result["tested"] += 1
    if frame in frames:
        s.render.filepath = str(dest / (str(frame) + ".jpg"))
        bpy.ops.render.render(write_still=True)
print(json.dumps(result))
(dest / "report.json").write_text(json.dumps(result, indent=2))
