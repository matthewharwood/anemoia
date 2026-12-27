"""Build the Last Stop animation study in a new background Blender process.

The real-time scene owns the art, choreography and camera. No change to
this working file is required to build, play or capture the browser edition.
"""
from math import cos, sin, pi, radians
from pathlib import Path
import json
import sys

import bpy
from mathutils import Quaternion, Vector
import numpy as np

if not bpy.app.background:
    raise RuntimeError("Run with npm run stage in a clean background process")

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / "web/playtest/stage"
MOTION = ROOT / "art/encounter/motion"
TARGET = Path(sys.argv[sys.argv.index("--") + 1]).resolve()
SITE = json.loads((ROOT / "assets/encounters/grove.json").read_text())
TAKE = json.loads((WORK / "take.json").read_text())
SHAPE, BEATS = SITE["shell"], SITE["beats"]
WIDTH, FPS = SITE["width"], TAKE["fps"]
FRAMES = TAKE["frames"]
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.name = "Anemoia · The Last Stop"
scene.unit_settings.system = 'METRIC'
scene['meeting_local'] = [TAKE['meeting'][0], -TAKE['meeting'][2], TAKE['meeting'][1]]
scene.render.fps = FPS
scene.render.fps_base = 1
scene.frame_start, scene.frame_end = 0, len(FRAMES) - 1
scene.render.resolution_x, scene.render.resolution_y = 1920, 1200
scene.render.resolution_percentage = 100
scene.render.engine = 'BLENDER_EEVEE'
scene.sync_mode = 'FRAME_DROP'
scene.world = bpy.data.worlds.new("Evening haze")
if bpy.app.version < (5, 0, 0):
    scene.world.use_nodes = True
bg = scene.world.node_tree.nodes.get('Background')
bg.inputs[0].default_value = (.6, .43, .68, 1)
bg.inputs[1].default_value = .49


def group(label, tag):
    col = bpy.data.collections.new(label)
    scene.collection.children.link(col)
    col.color_tag = tag
    return col


def move(o, col):
    for c in list(o.users_collection):
        c.objects.unlink(o)
    col.objects.link(o)
    return o


def import_glb(path, group):
    prior = set(bpy.data.objects)
    scene.frame_set(0)
    bpy.ops.import_scene.gltf(filepath=str(path))
    return [move(o, group) for o in bpy.data.objects if o not in prior]


def custom_mesh(name, col, verts, edges, faces):
    geo = bpy.data.meshes.new(name)
    geo.from_pydata(verts, edges, faces)
    geo.update()
    ob = bpy.data.objects.new(name, geo)
    col.objects.link(ob)
    return ob


def bpoint(p):
    x, y, z = p
    return x, -z, y


def key(obj, field, frame):
    obj.keyframe_insert(data_path=field, frame=frame, group=obj.name)


def aim(o, point):
    o.rotation_euler = (Vector(point) - o.location).to_track_quat('-Z', 'Y').to_euler()


def lamp(name, point, rgb, energy, size, col, target=None):
    light = bpy.data.lights.new(name, 'AREA' if target else 'POINT')
    light.color, light.energy = rgb, energy
    obj = bpy.data.objects.new(name, light)
    col.objects.link(obj)
    obj.location = point
    if target:
        light.shape, light.size = 'DISK', size
        aim(obj, target)
    else:
        light.shadow_soft_size = size
    return obj


stage = group("01   The Last Stop", 'COLOR_02')
cast = [group("02   Venn", 'COLOR_04'), group("03   Nella", 'COLOR_03')]
lights = group("04   Studio and camera", 'COLOR_05')
cutters = group("05   Opening controls", 'COLOR_02')
gates = group("06   Volumes · shell coordinates", 'COLOR_04')
marks = group("07   Foot contacts", 'COLOR_06')
meshes = import_glb(WORK / "Carriage.glb", stage)
hull = next(o for o in meshes if o.name == 'LastStop')
hull.name = "The Last Stop · shell and mantle"
props = {int(o.name.split(' · ')[0].split()[1]): o for o in meshes if o.name.startswith('Set ')}
rigs = []
for col, name, joints in zip(cast, ["Venn", "Nella"], [45, 44]):
    objects = import_glb(MOTION / f"{name}.glb", col)
    arm = next(o for o in objects if o.type == 'ARMATURE')
    main = next(o for o in objects if o.type == 'MESH' and len(o.data.vertices) > 50000)
    assert len(arm.pose.bones) == joints
    assert arm.animation_data.action.name.startswith('The Last Stop')
    assert arm.animation_data.action.frame_range[:] == (0., 900.)
    assert {tr.name for tr in arm.animation_data.nla_tracks} == {'Arrival', 'Make room', 'The Last Stop'}
    arm.data.display_type = 'OCTAHEDRAL'
    arm.display_type = 'WIRE'
    arm.show_in_front = False
    rigs.append((arm, main))
    for o in objects:
        if o.name.startswith('prop-'):
            o.name = name + ' · ' + o.name
    for t in (0, 2.5, 4, 5, 6, 7.5, 9, 11.6, 12.5, 14.7):
        scene.frame_set(round(t*FPS))
        hips = arm.matrix_world @ arm.pose.bones["Hips"].head
        evaluated = main.evaluated_get(bpy.context.evaluated_depsgraph_get())
        h = min((evaluated.matrix_world @ v.co).z for v in evaluated.data.vertices)
        if t <= 5:
            assert abs(h - SHAPE["landingY"]) < .002, (name, t, h)
        if t >= 7.5:
            assert abs(h) < .025, (name, t, h)
        if t == 6:
            assert abs(h - SHAPE["landingY"]*.5) < .002, (name, t, h)
        if t == 11.6:
            assert -hips.y > 7.45 and abs(hips.x) < .36
        if t == 14.7:
            assert abs(hips.x) > .59
        print(f"{name:5} {t:5.1f}s  sole {h:.4f} m  hips {tuple(round(d, 3) for d in hips)}")

scene.frame_set(0)
for k, idx in enumerate(TAKE['props']):
    # Direct quaternion conversion from +Y up to Blender's +Z up.
    obj = props[idx]
    obj.rotation_mode = 'QUATERNION'
    prior = None
    for frame, sample in enumerate(FRAMES):
        v = sample['props'][k]
        if frame and prior == v:
            continue
        if prior is not None and FRAMES[frame-1]['props'][k] == prior:
            for prop in ('location', 'rotation_quaternion', 'scale'):
                key(obj, prop, frame-1)
        obj.location = bpoint(v[:3])
        obj.rotation_quaternion = Quaternion((v[6], v[3], -v[5], v[4]))
        obj.scale = (v[7], v[9], v[8]) if v[10] else (.00001,) * 3
        for prop in ('location', 'rotation_quaternion', 'scale'):
            key(obj, prop, frame)
        prior = v

# Thin feelers share the live vertex weights. Each key has a one-unit range
# in sculpt coordinates, keyed at the same clock as the visitors.
basis = hull.shape_key_add(name="At rest", from_mix=False)
verts = np.zeros((len(hull.data.vertices), 3), dtype=np.float32)
basis.data.foreach_get("co", verts.ravel())
x, _, y = verts.T
assert .6 < y.max() < 1.0 and abs(x.max() - .5) < .01


def ease(a, b, v):
    t = np.clip((v-a)/(b-a), 0, 1)
    return t*t*(3-2*t)


neck = ease(.288, .373, x) * ease(.14, .52, y)
stalk = ease(.612, .793, y) * ease(.203, .25, x)
for code, weight, label in [('head', neck, 'Head'), ('left', stalk*(x < .399), 'Left feeler'),
                            ('right', stalk*(x >= .399), 'Right feeler')]:
    sides = -1 if code == 'left' else 1
    for axis in range(3):
        sk = hull.shape_key_add(name=label + " · " + "XYZ"[axis], from_mix=False)
        sk.slider_min = -1.
        dst = verts.copy()
        dst[:, axis] += weight*.06
        sk.data.foreach_set('co', dst.ravel())
        for f in range(0, len(FRAMES), 3):
            data = FRAMES[f]
            t, wake, (a, b) = data['clock'], data['wake'], data['watch']
            phase = t*.81+sides*.78
            if code == 'head':
                d = (sin(t*.59)*.0065-.011*wake+.009*a, .002*sin(t*1.48)+.006*wake, .003*sin(t*.71)+.01*wake)
            else:
                d = (sides*(.006+.006*sin(phase))+.013*a+.004*sin(t*1.2),
                     .006*cos(phase)-wake*.009+.009*b, .011*sin(phase)+.02*wake)
            sk.value = bpoint(d)[axis]/.06
            sk.keyframe_insert(data_path="value", frame=f)

# Keep both cutters live. Their sweep ends behind the cabin's back wall.
# Artists can resize and retime the doorway without touching the passengers.
bpy.ops.mesh.primitive_cylinder_add(vertices=128, radius=1., depth=5.15,
                                   location=(0, -1.425, SHAPE["centerY"]), rotation=(pi/2, 0, 0))
iris = move(bpy.context.object, cutters)
iris.name = "Aperture · radius"
bpy.ops.mesh.primitive_cube_add(size=2.)
sill = move(bpy.context.object, cutters)
sill.name = "Sill · clearance"
for f, sample in enumerate(FRAMES):
    r = max(.0001, SHAPE["radius"]*sample["opening"])
    retract = sample["retract"]
    if f > 0 and FRAMES[f-1]['retract'] == 1:
        break
    iris.scale = (r, r, 1)
    key(iris, 'scale', f)
    hem = .744 - retract*.86
    sill.scale = (max(.0001, .922*retract**.5), 1.57, (.749-hem)/2)
    sill.location = (0, -2.43, (.749+hem)/2)
    key(sill, 'scale', f)
    key(sill, 'location', f)

weld = hull.modifiers.new("Join UV boundaries", 'WELD')
weld.merge_threshold = .00001
for tool in [iris, sill]:
    tool.display_type = 'WIRE'
    tool.hide_render = True
    tool.hide_set(True)
    cut = hull.modifiers.new(tool.name, 'BOOLEAN')
    cut.operation = 'DIFFERENCE'
    cut.solver = 'FLOAT'
    cut.object = tool
    for current, enabled in [(0, False), ((29 if tool == iris else 94), True)]:
        cut.show_viewport = cut.show_render = enabled
        for attr in ("show_viewport", "show_render"):
            cut.keyframe_insert(data_path=attr, frame=current)

# The game takes the WebGL camera through the volume in a single shot.
bpy.ops.object.camera_add()
camera = move(bpy.context.object, lights)
camera.name = "Player · approach and second step"
camera.data.sensor_fit = 'VERTICAL'
camera.data.sensor_height = 24.
camera.data.angle_y = radians(TAKE['fov'])
camera.data.clip_start = .035
camera.data.dof.use_dof = False
scene.camera = camera
for f, sample in enumerate(FRAMES):
    camera.location = bpoint(sample["eye"])
    camera.rotation_euler = (pi/2 + sample["pitch"], 0, -sample['yaw'] - radians(SITE['yawDegrees']))
    camera.data.dof.focus_distance = sample['focus']
    key(camera, 'location', f)
    key(camera, 'rotation_euler', f)
    camera.data.dof.keyframe_insert(data_path='focus_distance', frame=f)

# Optional greybox, invisible guides and named contact points are for layout.
ground = json.loads((WORK / "ground.json").read_text())
verts, cols, rows = ground["vertices"], ground["cols"], ground["rows"]
quads = [(i, i+cols, i+cols+1, i+1)
         for i in range(cols*(rows-1)) if i % cols != cols-1]
moss = custom_mesh('Grove · collision surface', lights, verts, [], quads)
felt = bpy.data.materials.new("Forest floor · study")
felt.diffuse_color = (.044, .108, .079, 1)
felt.roughness = .89
moss.data.materials.append(felt)
for poly in moss.data.polygons:
    poly.use_smooth = True
lamp('Canopy key', (-4, 2.63, 8), (1, .79, .69), 1840, 5., lights, (0, -3.37, .75))
lamp('Sky fill', (4, -8, 5), (1, .94, .87), 920, 7., lights, (0, -3, 1.39))
lamp('Lavender rim', (3, 4, 3), (1, .5, .87), 981, 4., lights, (0, -1., 1.33))
lamp('Eye light', (-1, -9.8, 2.56), (1, .86, .76), 93, 3., lights, (0, -5.4, 1.64))
inside = lamp('Pendant', (0, -.68, 2.44), (1., .55, .21), 34, .245, lights)
glow = lamp('Seam', (0, -2.96, SHAPE['centerY']), (1., .55, .207), 1, .75, lights)
for f, sample in enumerate(FRAMES[:181]):
    glow.data.energy = 93*sample['pulse']
    key(glow.data, "energy", f)
    inside.data.energy = 43*ease(.2, .934, sample['time'])
    key(inside.data, "energy", f)
for mat in bpy.data.materials:
    if not mat.node_tree:
        continue
    node = next((n for n in mat.node_tree.nodes if n.type == 'BSDF_PRINCIPLED'), None)
    if not node:
        continue
    if mat.name.startswith(("Opal", "Dawn")):
        node.inputs['Emission Strength'].default_value = 3.8 if mat.name.startswith("Opal") else 1.3
    if mat.name.startswith('LastStop'):
        node.inputs['Coat Weight'].default_value = .38
        node.inputs['Coat Roughness'].default_value = .21

for name in ('wayfinder', 'approach', 'aisle'):
    v = SITE[name]
    if v['shape'] == "cylinder":
        bpy.ops.mesh.primitive_cylinder_add(vertices=64, radius=1, depth=2)
        scale = (v['radius'], v['radius'], v['halfHeight'])
    elif v['shape'] == 'sphere':
        bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=16, radius=1)
        scale = (v['radius'],)*3
    else:
        bpy.ops.mesh.primitive_cube_add(size=2)
        x, y, z = v['half']
        scale = (x, z, y)
    tool = move(bpy.context.object, gates)
    tool.name = v['id']
    tool.location = bpoint(v['center'])
    if name == 'aisle':
        tool.location += Vector(bpoint(TAKE['meeting']))
    tool.rotation_euler.z = radians(v.get('yawDegrees', 0))
    tool.scale = scale
    tool.display_type, tool.hide_render = 'WIRE', True
    tool.color = (.261, .95, .712, 1.)
    tool['shape'] = v['shape']
    tool['margin'] = v['margin']
    tool['policy'] = v['policy']
    tool['space'] = "Meeting" if name == 'aisle' else "Shell"
    tool['key'] = name

for name, data, color in zip(("Venn", "Nella"), TAKE['markers'], ((.41, .58, .99, 1), (1, .39, .64, 1))):
    for k, step in enumerate(data['steps']):
        p = bpy.data.objects.new(f"{name} · {k+1:02} · {round(step['at']*FPS)}f", None)
        marks.objects.link(p)
        p.empty_display_type = 'CIRCLE'
        p.empty_display_size = .075
        p.color, p.hide_render, p.show_in_front = color, True, True
        p.location = bpoint([step['x'], step['y'], step['z']])
        p.rotation_euler = (pi/2, 0, step['yaw'])
        p['frame'], p['leg'] = round(step['at']*FPS), step['leg']
gates.hide_render = marks.hide_render = True
for col in [gates, marks]:
    bpy.context.view_layer.layer_collection.children[col.name].hide_viewport = True

for label, t in [('Entry', 0), ('Spark', BEATS['spark']), ('Open', BEATS['open']),
                 ('Rise', BEATS['rise']), ('Stride', BEATS['stride']), ('Moss', 6.667),
                 ('Meet', TAKE['markers'][1]['stopAt']), ('Hold', BEATS['settled']),
                 ('Make room', TAKE['markers'][0]['steps'][-2]['at']-.348)]:
    scene.timeline_markers.new(label, frame=round(t*FPS))

# Check the actual evaluated carve in front of the passenger seats. Make
# sure the head and body both survive. These probes are in hull-local units.
def depth_at(h, x, z):
    inv = h.matrix_world.inverted()
    start = inv @ Vector((x, -5., z))
    hit, p, _, _ = h.ray_cast(start, Vector((0, 1, 0)))
    return -(h.matrix_world @ p).y if hit else None


for f in [0, 57, 123, 157, 365, 699, 875]:
    scene.frame_set(f)
    dg = bpy.context.evaluated_depsgraph_get()
    ob = hull.evaluated_get(dg)
    centre = depth_at(ob, 0., SHAPE['centerY'])
    head = depth_at(ob, 2.861, 3.53)
    side = depth_at(ob, -2., 2.16)
    print('Shell', f, 'central depth', centre, 'outer whorl', side, 'head', head)
    if f == 0:
        assert centre is not None and centre > 1.
    if f >= 123:
        assert centre is None or centre < -.75
        assert len(ob.data.vertices) > 30000
        assert side is not None and side > .6
        assert head is not None and head > .23
        for idx in TAKE["props"][3:]:
            assert props[idx].location.z > 0

scene.frame_set(352)
bpy.ops.object.select_all(action='DESELECT')
bpy.context.view_layer.objects.active = None
for screen in bpy.data.screens:
    for area in screen.areas:
        if area.type != 'VIEW_3D':
            continue
        space = area.spaces.active
        space.overlay.show_overlays = False
        space.shading.type = 'SOLID'
        space.shading.color_type = 'TEXTURE'
        space.shading.light = 'STUDIO'
        space.shading.show_cavity = True
        space.shading.cavity_type = 'WORLD'
        space.shading.background_type = 'WORLD'
        space.region_3d.view_location = (0, -2.55, 1.84)
        space.region_3d.view_distance = 10.86
        space.region_3d.view_rotation = Quaternion((0., 0., 1.), -.29) @ Quaternion((1., 0., 0.), 1.352)
        space.region_3d.view_perspective = 'PERSP'
notes = bpy.data.texts.new("READ ME · The Last Stop")
notes.write("""ANEMOIA    /    THE LAST STOP

15 s   ·   60 fps   ·   metres   ·   shell centred at the origin

Press Space to run the take. Jump to the timeline markers to review each beat.
Switch to camera view for the actual desktop approach, including the step
forward after the silent greeting. Each passenger has three animation takes.
The full take is active. Arrival and Make room are in the muted NLA tracks.

The aperture and lower sill are live Boolean cutters. The head and feelers
are shape keys. Enable collections 06 and 07 and turn on overlays to inspect
the gate dimensions and boot contacts. The last gate follows the meeting point.
Use web/tools/gates.py to write the new layout to a separate file.
The developer map in the game shows the same coordinates as you walk.

This file is a staging study. The terrain here is the collision surface.
The browser supplies the forest, light field, water refraction, fine hair,
portrait detail, cloth effects, sound, player tracking and final colour.
For edits to the live game see docs/last-stop.md and assets/encounters/grove.json.
""")
bpy.ops.file.pack_all()
assert not [img.filepath for img in bpy.data.images if img.source == 'FILE' and not img.packed_file]
TARGET.parent.mkdir(parents=True, exist_ok=True)
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(TARGET), compress=True)
print("Saved", TARGET, TARGET.stat().st_size, "bytes")
