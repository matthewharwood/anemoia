"""Build the editable 94-second take in a fresh Blender background process.

Run the scripts in docs/first-catch.md. All positions in the runtime are Y up.
The transform on each group, including the two hands, stays in metres.
"""

import json
import sys
from math import ceil, pi, tan
from pathlib import Path

import bpy
import numpy as np
from mathutils import Quaternion, Vector

if not bpy.app.background:
    raise RuntimeError("The rehearsal builder needs a new background Blender process")
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(Path(__file__).parent))
from silk import bow

ASSET = ROOT / "assets/encounters/first-catch"
WORK = ROOT / "tmp/first-catch/animated"
TARGET = ROOT / "art/jar/rig/The Lesson.blend"
take = json.loads((ASSET / "FirstCatch.json").read_text())
shape = json.loads((ROOT / "assets/encounters/grove.json").read_text())
sound = json.loads((ASSET / "speech.json").read_text())
stream = np.fromfile(ASSET / "FirstCatch.bin", dtype="<f4")
fps, frames = take["fps"], take["frames"]
tracks = {(r["id"], r["key"]): r for r in take["tracks"]}


def pose(actor, key="@"):
    r = tracks[actor, key]
    begin = r["first"]
    return stream[begin : begin + 11 * (r["last"] - r["start"] + 1)].reshape(-1, 11)


def sample(actor, frame):
    row = tracks[actor, "@"]
    i = min(max(frame, row["start"]), row["last"]) - row["start"]
    return pose(actor)[i]


def point(p):
    return Vector((p[0], -p[2], p[1]))


def group(label, color):
    col = bpy.data.collections.new(label)
    scene.collection.children.link(col)
    col.color_tag = "COLOR_0" + str(color)
    return col


def import_glb(src, collection):
    before = set(bpy.data.objects)
    scene.frame_set(0)
    bpy.ops.import_scene.gltf(filepath=str(src), import_pack_images=True, disable_bone_shape=True)
    imported = [o for o in bpy.data.objects if o not in before]
    for o in imported:
        for col in list(o.users_collection):
            col.objects.unlink(o)
        collection.objects.link(o)
        if o.type == "EMPTY":
            o.empty_display_size = 0.07
    return imported


def show(o, frame, on):
    for field in ("hide_render", "hide_viewport"):
        setattr(o, field, not on)
        o.keyframe_insert(data_path=field, frame=frame, group="Sight line")


def material(name, rgb, rough=0.65, image=None):
    m = bpy.data.materials.new(name)
    if bpy.app.version < (5, 0, 0):
        m.use_nodes = True
    m.diffuse_color = (*rgb, 1)
    tree = m.node_tree
    shader = tree.nodes["Principled BSDF"]
    shader.inputs["Base Color"].default_value = (*rgb, 1)
    shader.inputs["Roughness"].default_value = rough
    if image:
        tex = tree.nodes.new("ShaderNodeTexImage")
        tex.image = bpy.data.images.load(str(ROOT / "assets/textures" / image), check_existing=True)
        tex.location = (-650, 200)
        tree.links.new(tex.outputs[0], shader.inputs["Base Color"])
        tree.nodes.active = tex
    return m


def light(name, location, color, power, size, target=None):
    data = bpy.data.lights.new(name, "AREA" if target else "POINT")
    data.color, data.energy = color, power
    obj = bpy.data.objects.new(name, data)
    rig.objects.link(obj)
    obj.location = point(location)
    if target:
        data.shape = "DISK"
        data.size = size
        obj.rotation_euler = (point(target) - obj.location).to_track_quat("-Z", "Y").to_euler()
    else:
        data.shadow_soft_size = size
    return obj


bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.name = "First Catch · Grove 112"
scene.unit_settings.system = "METRIC"
scene.render.resolution_x, scene.render.resolution_y = 1920, 1200
scene.render.resolution_percentage = 100
scene.render.fps, scene.render.fps_base = fps, 1
scene.frame_start, scene.frame_end = 0, frames - 2
scene.render.engine = "BLENDER_EEVEE"
scene.sync_mode = "FRAME_DROP"
scene.world = bpy.data.worlds.new("Lilac through the canopy")
if bpy.app.version < (5, 0, 0):
    scene.world.use_nodes = True
world = scene.world.node_tree.nodes["Background"]
world.inputs[0].default_value = (0.73, 0.48, 0.82, 1)
world.inputs[1].default_value = 0.54
scene.world.color = (0.51, 0.328, 0.48)
scene.render.use_sequencer = False
scene.render.use_compositing = False
scene["sample_rate"] = fps
scene["seconds"] = (frames - 1) / fps
scene["route"] = "assets/encounters/lesson.csv"

rig = group("00    Eye and light", 5)
collections = {
    "Walker": group("01    Linen and barefoot gait", 4),
    "Left": group("02    Left hand", 4),
    "Right": group("03    Right hand", 4),
    "Copper": group("04    Copper butterfly", 2),
    "Rose": group("05    The borrowed jar", 1),
    "Mint": group("06    The empty jar", 4),
    "Venn": group("07    Venn", 5),
    "Nella": group("08    Nella", 6),
    "Cabin": group("09    The Last Stop", 3),
}
geometry = group("10    Roots and path", 7)
plants = group("11    Ferns and clover", 7)
trees = group("12    Grove canopy", 7)
principals = {}
bands = []
for actor, col in collections.items():
    objects = import_glb(WORK / (actor + ".glb"), col)
    skeleton = [o for o in objects if o.type == "ARMATURE"]
    if skeleton:
        arm = skeleton[0]
        arm.data.display_type = "STICK"
        arm.show_in_front = True
        arm.data.name = actor + " · pose"
        if actor in ("Left", "Right"):
            arm.name = actor + " hand · fingers"
    armature = next((o for o in objects if o.name.startswith("Base · " + actor)), None)
    principal = armature or next(o for o in objects if o.parent is None)
    principals[actor] = principal
    principal["channels"] = sum(int(k[0] == actor) for k in tracks)
    principal["role"] = actor
    print("Actor", actor, principal.name, "root", [o.name for o in objects if o.parent is None])
    for obj in objects:
        if obj.type != "MESH":
            continue
        if actor in ("Mint", "Rose"):
            if obj.name.startswith("Heirloom trim"):
                bow(obj, actor == "Mint")
            if obj.name.startswith("Glass"):
                g = obj.data.materials[0]
                g.diffuse_color = (0.90, 0.99, 0.98, 0.16)
                b = g.node_tree.nodes["Principled BSDF"]
                b.inputs["Transmission Weight"].default_value = 0.84
                b.inputs["IOR"].default_value = 1.48
                b.inputs["Roughness"].default_value = 0.066
                b.inputs["Alpha"].default_value = 0.21
                obj.display_type = "WIRE"
            obj.name = actor + " · " + obj.name.split(".")[0]
        # Show changes on the meshes. The armatures must keep evaluating
        # outside their first-person frustum and during the jar's stow.
        keys = ["@"]
        if actor == "Cabin":
            if obj.name.startswith("Membrane "):
                frame = ceil(take["gate"] * fps + int(obj.name.split()[1]))
                show(obj, 0, True)
                show(obj, frame, False)
                bands.append(obj)
                continue
            ancestor = obj
            while ancestor:
                if (actor, ancestor.name) in tracks:
                    keys.append(ancestor.name)
                ancestor = ancestor.parent
        visible = np.ones(frames, dtype=bool)
        for key in keys:
            row = tracks[actor, key]
            q = pose(actor, key)[:, 10]
            visible &= np.pad(q > 0.5, (row["start"], frames - row["last"] - 1), mode="edge")
        if not visible.all():
            show(obj, 0, bool(visible[0]))
            for i in np.flatnonzero(np.diff(visible)) + 1:
                show(obj, int(i), bool(visible[i]))

# The camera has its own local -Z axis. Unlike the model nodes, it takes a
# left multiplication by the Y-up to Z-up rotation, without conjugation.
eye_data = bpy.data.cameras.new("High elf · vertical gate")
eye = bpy.data.objects.new("Through her eyes", eye_data)
rig.objects.link(eye)
scene.camera = eye
eye.rotation_mode = "QUATERNION"
eye_data.sensor_fit = "VERTICAL"
eye_data.sensor_height = 24
eye_data.clip_start, eye_data.clip_end = 0.016, 100
eye_data.dof.use_dof = True
eye_data.dof.aperture_blades = 8
turn = Quaternion((1.0, 0.0, 0.0), pi / 2)
for frame, row in enumerate(pose("Eye")):
    eye.location = point(row)
    eye.rotation_quaternion = turn @ Quaternion((row[6], *row[3:6])).normalized()
    eye_data.lens = 12 / tan(0.5 * row[9])
    eye_data.dof.focus_distance = row[7]
    eye_data.dof.aperture_fstop = max(0.4, row[8])
    for key in ("location", "rotation_quaternion"):
        eye.keyframe_insert(data_path=key, frame=frame)
    for key in ("lens", "dof.focus_distance", "dof.aperture_fstop"):
        eye_data.keyframe_insert(data_path=key, frame=frame)
light("Pearl", (3, 7, -8), (1.0, 0.8, 0.66), 1070, 5.5, (7, 0.8, -5.66))
light("Canopy", (-0.2, 6.5, -3), (0.82, 1.0, 0.93), 880, 7, (0.0, 0.0, -3.0))
light("Orchid", (10, 4.5, -3), (0.94, 0.58, 0.89), 1480, 4.0, (8.0, 1.0, -6.0))
light("Window", (14.6, 2.0, -5.75), (1.0, 0.44, 0.19), 84, 0.55)
light("Porch", (11.75, 2.5, -5.75), (1.0, 0.62, 0.4), 65, 0.47)
print("Camera ·", eye.name, "and", len(bands), "shell bands")

# The collision surface and leaf landmarks are the runtime data. Keep the
# full ground height samples near the player and simplify away from the path.
soil = np.fromfile(ASSET / "Grove.rgba", dtype=np.uint8).reshape(925, 925, 4)
height = soil[:, :, 0].astype(float) / 127.5 - 0.25


def h(x, z):
    px, pz = np.clip((np.array([x, z]) + 22) * 21, 0, 923.999)
    i, j = int(px), int(pz)
    u, v = px - i, pz - j
    return float(
        (1 - v) * ((1 - u) * height[j, i] + u * height[j, i + 1])
        + v * ((1 - u) * height[j + 1, i] + u * height[j + 1, i + 1])
    )


def grid(low, high):
    a, b = (low + 22) * 21, (high + 22) * 21
    return np.unique(np.r_[0:a:5, a:b, b:924:5, 924])


ix, iz = grid(-3, 14), grid(-10, 3)
x, z = np.meshgrid(ix / 21 - 22, iz / 21 - 22)
v = np.stack([x, -z, height[np.ix_(iz, ix)]], -1).reshape(-1, 3)
nx = len(ix)
j = np.arange(len(v)).reshape(len(iz), nx)[:-1, :-1].ravel()
faces = np.stack([j, j + nx, j + nx + 1, j + 1], -1)
floor = bpy.data.meshes.new("Moss · 21 samples per metre along the route")
floor.from_pydata(v.tolist(), [], faces.tolist())
floor.update()
floor.polygons.foreach_set("use_smooth", np.ones(len(faces), dtype=bool))
uv = np.stack([x * 0.89 + z * 0.24, 1 - z * 0.87 + x * 0.24], -1).reshape(-1, 2)
floor.uv_layers.new(name="Moss").data.foreach_set("uv", uv[faces.ravel()].astype(np.float32).ravel())
floor.materials.append(material("Moss", (0.13, 0.32, 0.1), 0.88, "moss.png"))
geometry.objects.link(bpy.data.objects.new("Grove · walking surface", floor))

layout = json.loads((ROOT / "assets/cards/grove.json").read_text())
for i, x, z in shape["relocateTrees"]:
    layout["trunks"][i][:2] = [x, z]
wood = material("Cedar", (0.23, 0.15, 0.06), 0.87, "bark.png")
leaf = material("Canopy", (0.049, 0.17, 0.042), 0.75)
kit = {}


def place(species, x, y, z, size, yaw, trunk=False):
    for part, mat in (("wood", wood), ("leaves", leaf)):
        key = species + "_" + part
        if key not in kit:
            found = import_glb(ROOT / "assets/trees" / (key + ".glb"), trees)
            mesh = next(o.data for o in found if o.type == "MESH")
            mesh.materials.clear()
            mesh.materials.append(mat)
            mesh.polygons.foreach_set("use_smooth", np.ones(len(mesh.polygons), dtype=bool))
            kit[key] = mesh
            for obj in found:
                bpy.data.objects.remove(obj, do_unlink=True)
        obj = bpy.data.objects.new(key, kit[key])
        trees.objects.link(obj)
        obj.location, obj.rotation_euler.z = point((x, y, z)), yaw
        obj.scale = (size, size, max(0.85, size) if trunk else size)


for i, (x, z, r) in enumerate(layout["trunks"]):
    place(
        layout["variants"].get(str(i), "cedar"),
        x,
        0.045 if i < 2 else h(x, z) - 0.02,
        z,
        r,
        0 if i < 2 else 2.39996 * i,
        True,
    )
for x, y, z, size, yaw in layout["suspended"]:
    place("islet", x, y, z, size, yaw)
place("bough", 0, 0, 0, 1.0, 0.0)

herbs = json.loads((WORK / "forest.json").read_text())
foliage = material("Bracken", (0.065, 0.36, 0.14), 0.43)
water = material("Dew", (0.73, 0.93, 0.98), 0.12)
clover = material("Wood sorrel", (0.08, 0.28, 0.06), 0.74)
herb_kit = {}
for obj in import_glb(WORK / "Plants.glb", plants):
    mesh = obj.data
    mesh.materials.append(clover if "sorrel" in obj.name else water if "water" in obj.name else foliage)
    if obj.name.startswith("fern-"):
        obj.location = point(herbs["ferns"]["root"])
    else:
        herb_kit[obj.name] = mesh
        bpy.data.objects.remove(obj, do_unlink=True)


def plant(leaf, xyz, size, rotation):
    obj = bpy.data.objects.new(leaf, herb_kit[leaf])
    plants.objects.link(obj)
    obj.location = point(xyz)
    if isinstance(size, list):
        obj.scale = (size[0], size[2], size[1])
        obj.rotation_mode = "QUATERNION"
        q = rotation
        obj.rotation_quaternion = Quaternion((q[3], q[0], -q[2], q[1]))
    else:
        obj.scale = (size, size, size)
        obj.rotation_euler.z = rotation


for i, (xyz, size, yaw) in enumerate(herbs["ferns"]["sites"]):
    x, y, z = xyz
    if (x > 2.3 and abs(z + 5.75) < 1.7 and x < 12.4) or ((z + 5.75) / 3.8) ** 2 + (
        (x - 12.4) / 3.5
    ) ** 2 < 1:
        continue
    plant(f"rosette-{i % 4}-1", xyz, size, yaw)
for i, (x, z, size) in enumerate(shape["plusFerns"]):
    plant(f"rosette-{i % 4}-1", (x, h(x, z) - 0.085, z), size, i * 2.39996)
for kind, (x, y, z), q, size, _ in herbs["sprigs"]:
    if not (-3 < x < 9 and -8 < z < 1.2):
        continue
    if x > 3.15 and abs(z + 5.75) < 1.8:
        continue
    plant("sorrel-" + str(kind), (x, h(x, z) - 0.018 if x > 1.8 else y, z), size, q)
print("Planting ·", len(geometry.objects), len(plants.objects), len(trees.objects))


# Each strip follows the in-game queue. The scene camera stays on throughout.
# Retain original .ogg files in the project and pack the takes in this file.
seq = scene.sequence_editor_create()
slots = [0] * 10
for event in take["cues"]:
    name, at = event["name"], round(event["at"] * fps)
    line = name.startswith("line")
    actor = sound[int(name[4:]) - 1]["actor"] if line else ""
    i = (1 if actor == "Venn" else 2) if line else next(i for i in range(3, 10) if slots[i] < at)
    label = actor + " · " + sound[int(name[4:]) - 1]["text"] if line else name
    strip = seq.strips.new_sound(label, str(ASSET / (name + ".ogg")), i, at)
    strip.volume = event["level"]
    strip.pan = event["pan"]
    slots[i] = strip.frame_start + strip.frame_duration
    strip.color_tag = ("COLOR_05" if i == 1 else "COLOR_06") if line else "COLOR_03"
marks = [
    (0, "01  Walk"),
    (3.78, "02  Barefoot"),
    (9.4, "03  Copper"),
    (23.07, "04  Around the tree"),
    (take["gate"], "05  The seal"),
    (36.75, "06  Two chairs"),
    (39.22, "07  Steps"),
    (44.04, "08  Venn"),
    (52.17, "09  Take"),
    (57.18, "10  Pocket"),
    (61.56, "11  Follow"),
    (68.53, "12  Click"),
    (69.18, "13  Rim"),
    (70.57, "14  Caught"),
    (76.81, "15  Return"),
    (81.7, "16  Give"),
    (84.27, "17  Both jars"),
    (88.36, "18  Accept"),
    (90.46, "19  Yours"),
]
for at, label in marks:
    scene.timeline_markers.new(label, frame=round(at * fps))


def verify():
    assert len(bands) == 47
    assert not any(o.name.startswith("Icosphere") for o in bpy.data.objects)
    assert len([o for o in bpy.data.objects if o.type == "ARMATURE"]) == 5
    assert len([s for s in seq.strips if s.channel in (1, 2)]) == 7
    errors = {}
    for frame in [0, 113, 245, 892, 1005, 1140, 1325, 1586, 1724, 1905, 2075, 2214, 2457, 2669, 2819]:
        scene.frame_set(frame)
        d = bpy.context.evaluated_depsgraph_get()
        for actor, ob in principals.items():
            expected = sample(actor, frame)
            mat = ob.evaluated_get(d).matrix_world
            diff = (mat.translation - point(expected)).length
            errors[actor] = max(errors.get(actor, 0), diff)
            if actor != "Cabin":
                vis = [not o.hide_render for o in collections[actor].objects if o.type == "MESH"]
                assert all(flag == bool(expected[10]) for flag in vis), (frame, actor, vis)
        assert (eye.location - point(sample("Eye", frame))).length < 1e-4
        if frame < 970:
            assert not any(b.hide_render for b in bands)
        if frame > 1050:
            assert all(b.hide_render for b in bands)
        if frame == 2075 or frame == 2214:
            print(
                "Contact",
                frame,
                [
                    (k, [round(v, 4) for v in ob.matrix_world.translation])
                    for k, ob in principals.items()
                    if k in ("Rose", "Copper", "Right")
                ],
            )
    print("Worst position errors", errors)
    assert max(errors.values()) < 0.0015, errors


verify()
scene.frame_set(1392)
bpy.ops.object.select_all(action="DESELECT")
bpy.context.view_layer.objects.active = None
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type != "VIEW_3D":
            continue
        space = area.spaces.active
        space.overlay.show_overlays = False
        space.shading.type = "SOLID"
        space.shading.color_type = "TEXTURE"
        space.shading.light = "STUDIO"
        space.shading.show_cavity = True
        space.shading.cavity_type = "WORLD"
        space.shading.background_type = "WORLD"
        space.clip_start = 0.01
        space.clip_end = 120
        space.region_3d.view_location = (6.55, 5.75, 1.65)
        space.region_3d.view_distance = 8.8
        space.region_3d.view_perspective = "CAMERA"
        space.region_3d.view_camera_zoom = 9.0
notes = bpy.data.texts.new("READ ME · First Catch")
notes.write("""ANEMOIA     /     FIRST CATCH

94 s    ·    30 pose samples per second    ·    metres
Frames 0 through 2819 play once. The last interpolation key is at 2820.

Press Space for the take. In the timeline jump between the 19 markers to
review an action. Numpad 0 leaves the eye camera. Turn on overlays for the
rigs and select a bone to inspect its action. The two bows are independent
materials. Their glass is wireframe in solid view so you can see the contact
and the butterfly. Use material preview or render for the clear surfaces.
Audio strips 1 and 2 carry Venn and Nella. The higher strips hold Foley.

The Grove has its native ground profile, tree kit and hero fern. Only nearby
clover is loaded. The game adds the living grass, full solar lighting, hair,
flecks, skin detail, dialogue faces, refraction, HUD and final colour. It
drives the same actors in response to player input. This file is the editable
performance, sampled on the guided route. Changes here are independent of
the running game. See docs/first-catch.md for rebuilding the scene.
""")
bpy.ops.file.pack_all()
assert not [img.filepath for img in bpy.data.images if img.source == "FILE" and not img.packed_file]
assert not [s.filepath for s in bpy.data.sounds if not s.packed_file]
TARGET.parent.mkdir(exist_ok=True, parents=True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(TARGET), compress=True)
print("Saved", TARGET, TARGET.stat().st_size, "bytes")
