"""Build the First Catch assets. Run in Blender background mode after stage.sh.
Artist space is right handed metres (+Y up, -Z along the player's gaze).
A clean bind at frame 0 keeps the rigs usable by Bevy, glTF and the WebGL player.
"""

import json
import sys
from math import cos, hypot, pi, sin, sqrt
from pathlib import Path

import bmesh
import bpy
import numpy as np
from mathutils import Euler, Quaternion, Vector

if not bpy.app.background:
    raise RuntimeError("Use Blender --background --factory-startup")
BASE = Path(__file__).resolve().parents[2]
TMP = BASE / "tmp/first-catch"
ART = BASE / "art/jar/rig"
ART.mkdir(exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
sc = bpy.context.scene
sc.name = "Anemoia  •  First Catch"
sc.render.fps = 30
sc.frame_start = 0
sc.frame_end = 90
sc.unit_settings.system = "METRIC"
sc.render.engine = "BLENDER_EEVEE"
sc.world = bpy.data.worlds.new("Skylight")
sc.world.node_tree.nodes["Background"].inputs[0].default_value = (0.62, 0.54, 0.62, 1)
sc.world.node_tree.nodes["Background"].inputs[1].default_value = 0.7


def b(x, y, z):
    return Vector((x, -z, y))


def g(v):
    return (v.x, v.z, -v.y)


def clamp(a, low=0.0, high=1.0):
    return max(low, min(high, a))


def smooth(a, z, x):
    t = clamp((x - a) / (z - a))
    return t * t * (3 - 2 * t)


def active(o):
    bpy.ops.object.select_all(action="DESELECT")
    bpy.context.view_layer.objects.active = o
    o.select_set(True)


def load(name, title):
    bpy.ops.import_scene.gltf(filepath=str(TMP / (name + ".glb")), merge_vertices=True)
    o = next(x for x in bpy.context.selected_objects if x.type == "MESH")
    o.name = title
    o.data.name = title
    active(o)
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    me = o.data
    if me.has_custom_normals:
        bpy.ops.mesh.customdata_custom_splitnormals_clear()
    mat = me.materials[0]
    mat.name = title + " PBR"
    for im in [n.image for n in mat.node_tree.nodes if n.type == "TEX_IMAGE"]:
        if not im.packed_file:
            im.pack()
    return o


def cut(o, predicate=None, faces=False):
    me = o.data
    bm = bmesh.new()
    bm.from_mesh(me)
    if predicate:
        if faces:
            discard = [f for f in bm.faces if predicate(*g(f.calc_center_median()))]
            bmesh.ops.delete(bm, geom=discard, context="FACES")
        else:
            discard = [v for v in bm.verts if predicate(*g(v.co))]
            bmesh.ops.delete(bm, geom=discard, context="VERTS")
    bmesh.ops.remove_doubles(bm, verts=bm.verts[:], dist=0.000007)
    bmesh.ops.delete(bm, geom=[v for v in bm.verts if not v.link_faces], context="VERTS")
    for face in bm.faces:
        face.smooth = True
    bm.normal_update()
    bm.to_mesh(me)
    bm.free()
    me.update()


def armature(name, bones, meshes):
    data = bpy.data.armatures.new(name)
    rig = bpy.data.objects.new(name, data)
    sc.collection.objects.link(rig)
    rig.show_in_front = True
    data.display_type = "STICK"
    active(rig)
    bpy.ops.object.mode_set(mode="EDIT")
    for key, par, loc, length in bones:
        j = data.edit_bones.new(key)
        j.head = b(*loc)
        j.tail = j.head + b(0, length, 0)
        j.align_roll(b(0, 0, 1))
        if par:
            j.parent = data.edit_bones[par]
    bpy.ops.object.mode_set(mode="OBJECT")
    for mesh, weights in meshes:
        mesh.parent = rig
        mod = mesh.modifiers.new("Deform", "ARMATURE")
        mod.object = rig
        groups = {k: mesh.vertex_groups.new(name=k) for k, *_ in bones}
        for v in mesh.data.vertices:
            w = weights(*g(v.co))
            total = sum(w.values())
            if abs(total - 1.0) > 0.0001:
                raise ValueError(w)
            for k, f in w.items():
                if f > 1e-6:
                    groups[k].add([v.index], f, "REPLACE")
    return rig


def pose(rig, frame, rotations, translations=None):
    sc.frame_set(frame)
    for j in rig.pose.bones:
        j.rotation_mode = "QUATERNION"
        j.rotation_quaternion = Euler(rotations.get(j.name, (0.0, 0.0, 0.0)), "XYZ").to_quaternion()
        j.keyframe_insert("rotation_quaternion", frame=frame, group=j.name)
        if translations and j.name in translations:
            j.location = translations[j.name]
            j.keyframe_insert("location", frame=frame, group=j.name)


def export(name, objs, animated=True):
    sc.frame_set(0)
    active(objs[0])
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.update()
    bpy.ops.export_scene.gltf(
        filepath=str(ART / (name + ".glb")),
        export_format="GLB",
        export_texcoords=True,
        export_normals=True,
        export_tangents=False,
        export_materials="EXPORT",
        export_yup=True,
        export_cameras=False,
        export_lights=False,
        use_selection=True,
        export_skins=animated,
        export_animations=animated,
        export_animation_mode="ACTIVE_ACTIONS",
        export_force_sampling=True,
        export_frame_range=True,
        export_frame_step=1,
        export_optimize_animation_size=True,
        export_rest_position_armature=True,
    )
    col = bpy.data.collections.new(name)
    sc.collection.children.link(col)
    for o in objs:
        for c in list(o.users_collection):
            c.objects.unlink(o)
        col.objects.link(o)


def build_hand():
    mesh = load("hand", "Gilded hand")
    # Rotate out of side elevation. Extend the forearm below the end of
    # the scan, preserving the distal width variation and the gilded wrist.
    for v in mesh.data.vertices:
        xx, yy, zz = g(v.co)
        x, y, z = (-zz - 0.046) * 0.293, (yy + 0.144) * 0.293, (xx - 0.002) * 0.293
        lift = max(0.0, -y - 0.026)
        bulge = 1.0 + 0.49 * smooth(0.007, 0.077, lift)
        y -= 2.95 * lift**1.18 * 1.7
        v.co = b(x * bulge, y, z * bulge)
    cut(mesh)
    # Origin of each phalanx, measured from transverse sections of this scan.
    roots = [
        ("Index", (-0.026, 0.091, 0.004), (-0.026, 0.128, 0.004), (-0.027, 0.153, 0.001)),
        ("Middle", (-0.004, 0.09, 0.005), (-0.003, 0.135, 0.003), (-0.003, 0.161, -0.001)),
        ("Ring", (0.017, 0.086, 0.003), (0.018, 0.128, -0.001), (0.021, 0.151, -0.005)),
        ("Little", (0.035, 0.082, 0.002), (0.042, 0.112, -0.002), (0.045, 0.13, -0.005)),
        ("Thumb", (-0.017, 0.019, -0.007), (-0.041, 0.06, -0.01), (-0.053, 0.085, -0.011)),
    ]
    bones = [
        ("Palm", None, (0, 0, 0), 0.073),
        ("Radius", "Palm", (0, -0.001, 0), 0.034),
        ("Sleeve", "Radius", (0, -0.155, 0), 0.035),
    ]
    for name, first, second, third in roots:
        bones.extend(
            [
                (name, "Palm", first, second[1] - first[1]),
                (name + "II", name, second, third[1] - second[1]),
                (name + "III", name + "II", third, 0.019),
            ]
        )

    def weights(x, y, z):
        if y < 0.023:
            r = smooth(0.019, -0.022, y)
            s = smooth(-0.116, -0.213, y)
            return {"Palm": 1 - r, "Radius": r * (1 - s), "Sleeve": r * s}
        i = 0 if x < -0.014 else 1 if x < 0.007 else 2 if x < 0.027 + 0.076 * max(0.0, y - 0.1) else 3
        # The thumb and index join the palm, but *not* each other.
        # Transition only in the fleshy web, never across the tip.
        a = smooth(0.032, 0.081, y)
        boundary = -0.022 - a * 0.017 - 0.22 * min(0.0, z)
        margin = 0.013 - 0.009 * a
        thumb = smooth(boundary + margin, boundary - margin, x) * smooth(0.021, 0.05, y)
        if y > 0.111 and x > -0.055:
            thumb = 0.0
        if thumb > 0.0001:
            m = smooth(0.045, 0.075, y)
            f = smooth(0.076, 0.095, y)
            return {
                "Palm": 1 - thumb,
                "Thumb": (1 - m) * thumb,
                "ThumbII": m * (1 - f) * thumb,
                "ThumbIII": f * thumb,
            }
        name, a, d, e = roots[i]
        m = smooth(a[1] - 0.017, a[1] + 0.012, y)
        f = smooth(d[1] - 0.011, d[1] + 0.011, y)
        h = smooth(e[1] - 0.008, e[1] + 0.009, y)
        return {"Palm": 1 - m, name: m * (1 - f), name + "II": m * f * (1 - h), name + "III": m * f * h}

    rig = armature("Right hand", bones, [(mesh, weights)])
    loose = {}
    grip = {}
    for i, (n, *_) in enumerate(roots[:4]):
        loose[n] = (-0.218 - 0.061 * i, 0.0, [-0.024, 0.0, 0.05, 0.12][i])
        loose[n + "II"] = (-0.30 - 0.052 * i, 0.0, 0.0)
        loose[n + "III"] = (-0.11 - 0.025 * i, 0.0, 0.0)
        grip[n] = (-0.817 + 0.018 * i, 0.0, [-0.026, 0.015, 0.079, 0.215][i])
        grip[n + "II"] = (-0.61 - 0.068 * i, 0.0, 0.0)
        grip[n + "III"] = (-0.45 - 0.034 * i, 0.0, 0.0)
    loose.update(
        Thumb=(-0.18, -0.14, 0.0), ThumbII=(-0.21, -0.11, -0.04), ThumbIII=(-0.105, 0.0, -0.065)
    )
    grip.update(
        Thumb=(-0.58, -0.58, 0.23), ThumbII=(-0.49, -0.25, -0.06), ThumbIII=(-0.39, -0.10, -0.27)
    )
    pose_file = BASE / "assets/encounters/first-catch/grip.json"
    if pose_file.exists():
        grip = json.loads(pose_file.read_text())["grip"]
    for fr, values in [
        (0, {}),
        (9, loose),
        (15, {}),
        (25, grip),
        (53, grip),
        (65, {}),
        (75, loose),
        (90, loose),
    ]:
        pose(rig, fr, values)
    rig.animation_data.action.name = "Reach and collect"
    export("Hand", [rig, mesh])
    return rig


def surface(name, col, metal, rough, alpha=1.0):
    m = bpy.data.materials.new(name)
    node = m.node_tree.nodes["Principled BSDF"]
    node.inputs["Base Color"].default_value = (*col, 1.0)
    node.inputs["Metallic"].default_value = metal
    node.inputs["Roughness"].default_value = rough
    if alpha < 1.0:
        node.inputs["Alpha"].default_value = alpha
        m.surface_render_method = "BLENDED"
    return m


def turned(name, paths, material, n=88):
    # Closed profiles in mm, running up the exterior and down the return.
    faces = []
    verts = []
    uv = []
    for path in paths:
        j = len(verts)
        for i, (r, y) in enumerate(path):
            for a in range(n):
                h = 2.0 * pi * a / n
                verts.append(b(0.001 * r * sin(h), y * 0.001, 0.001 * r * cos(h)))
                if i:
                    k = j + (i - 1) * n + a
                    l = j + (i - 1) * n + (a + 1) % n
                    faces.append((k, l, l + n, k + n))
                    uv.extend(
                        (
                            (a / n, path[i - 1][1] / 160 + 0.5),
                            ((a + 1) / n, path[i - 1][1] / 160 + 0.5),
                            ((a + 1) / n, y / 160 + 0.5),
                            (a / n, y / 160 + 0.5),
                        )
                    )
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    ob = bpy.data.objects.new(name, me)
    sc.collection.objects.link(ob)
    tex = me.uv_layers.new()
    for i, co in enumerate(uv):
        tex.data[i].uv = co
    for p in me.polygons:
        p.use_smooth = True
    me.materials.append(material)
    cut(ob)
    return ob


def build_vessel():
    ob = load("vessel", "Heirloom trim")
    # Unskew a tilted mouth. Preserve the scan of the woven bow, gold
    # leaf stamp and hanging tails. Replace its solid, open-sided body.
    for v in ob.data.vertices:
        x, y, z = g(v.co)
        v.co = b(-z - 0.02, y + 0.140 * (x + 0.017), x - 0.010)

    def cull(x, y, z):
        r = hypot(x, z)
        neck = 0.303 < y < 0.369 and 0.24 < r < 0.288
        bow = (
            x < -0.073
            and z > 0.103
            and 0.033 < y < 0.442
            and r > 0.305 - 0.045 * smooth(0.175, 0.33, y)
        )
        return not (neck or bow)

    cut(ob, cull, True)
    for v in ob.data.vertices:
        x, y, z = g(v.co)
        r = hypot(x, z)
        # Fit metal to the new round neck with space for the ribbon.
        is_bow = x < -0.07 and z > 0.097 and r > 0.286
        if is_bow:
            radius = max(0.269, r)
            if y < 0.265:
                radius = max(radius, 0.32)
            f = radius / r * 0.153
            v.co = b(x * f, (y + 0.032) * 0.154, z * f)
        else:
            f = clamp(0.0415 + 0.075 * (r - 0.266), 0.04065, 0.04189) / r
            v.co = b(x * f, clamp((y + 0.032) * 0.154, 0.0512, 0.0629), z * f)
    cut(ob)
    glass = surface("Clear flint", (0.88, 0.76, 0.69), 0.09, 0.123, 0.156)
    brass = surface("Milled gold", (0.76, 0.40, 0.128), 0.8, 0.285)
    tube = turned(
        "Glass",
        [
            [
                (0.2, -75.4),
                (29.0, -75.6),
                (36.0, -76.6),
                (40.0, -77.1),
                (43.3, -76.9),
                (45.3, -75.9),
                (46.7, -74.6),
                (47.4, -71.8),
                (47.85, -67.5),
                (48.0, -58.0),
                (48.0, 29.0),
                (47.74, 34.0),
                (47.0, 37.0),
                (45.6, 40.0),
                (42.7, 42.8),
                (40.34, 45.5),
                (39.3, 48.5),
                (39.2, 52.0),
                (39.25, 64.8),
                (39.7, 67.4),
                (41.0, 68.6),
                (41.75, 70.1),
                (41.7, 72.8),
                (41.4, 74.6),
                (40.67, 75.65),
                (39.65, 76.12),
                (38.0, 76.1),
                (37.12, 75.84),
                (36.54, 74.7),
                (36.47, 72.0),
                (36.77, 68.0),
                (36.96, 64.0),
                (37.0, 51.0),
                (38.1, 46.6),
                (40.0, 43.0),
                (44.0, 37.1),
                (45.1, 34.8),
                (45.47, 29.0),
                (45.4, -58.0),
                (45.1, -64.0),
                (43.0, -67.8),
                (40.0, -69.6),
                (34.0, -70.05),
                (22.0, -69.5),
                (0.2, -68.9),
                (0.2, -75.4),
            ]
        ],
        glass,
    )

    def edge(y):
        return [
            (39.1, y - 1.28),
            (41.5, y - 1.2),
            (42.51, y - 0.77),
            (42.93, y),
            (42.6, y + 0.64),
            (41.53, y + 1.04),
            (39.1, y + 1.03),
            (39.1, y - 1.28),
        ]

    bands = turned(
        "Bezel",
        [
            edge(51.9),
            edge(62.9),
            [(39.0, 50.9), (40.93, 50.9), (40.93, 63.8), (39.0, 63.8), (39.0, 50.9)],
        ],
        brass,
    )
    export("Vessel", [ob, tube, bands], False)
    return [ob, tube, bands]


def fair(me, repeats):
    bm = bmesh.new()
    bm.from_mesh(me)
    verts = [v for v in bm.verts if v.co.z > 0.045]
    for _ in range(repeats):
        bmesh.ops.smooth_vert(
            bm, verts=verts, factor=0.55, use_axis_x=True, use_axis_y=True, use_axis_z=True
        )
    bm.normal_update()
    bm.to_mesh(me)
    bm.free()
    me.update()


def build_walker():
    # Keep the embroidered hem and pleats from the body turnaround. The
    # close-up shin scan gives each foot its own ankle and ball joint.
    dress = load("elf", "Ivory linen")
    cut(dress, lambda x, y, z: y < -0.205 or y > 0.031 or abs(z) > 0.155)
    for v in dress.data.vertices:
        x, y, z = g(v.co)
        h = 0.627 + ((y + 0.5) * 1.73 - 0.511) * 0.858
        # Set back the belt and pitch the pelvis very slightly away from
        # the eyes so the near edge cannot cross the first-person camera.
        fold = 0.063 * smooth(0.629, 0.795, h) + 0.016 * smooth(0.66, 0.98, h)
        v.co = b(
            (z - 0.002) * 1.76,
            h,
            x * 1.91 + 0.138 + fold + 0.062 * smooth(0.62, 0.89, h) + 0.174 * smooth(0.81, 0.96, h),
        )
    # Swapping the side scan axes reverses winding. Face the outer folds out.
    dress.data.flip_normals()
    cut(dress)
    right = load("foot", "Right shin")
    cut(right)
    s = 0.749
    c = sqrt(1.0 - s * s)
    for v in right.data.vertices:
        x, y, z = g(v.co)
        x += 0.055
        z -= 0.062
        u = c * x + s * z - 0.005
        f = s * x - c * z
        # Remove the studio camera pitch. Flatten just the contact patch,
        # retaining the arch and the volume of each pad.
        h = (y + 0.45 + 0.222 * f - 0.011) * 0.54
        h += 0.332 * smooth(0.408, 0.499, h)
        floor = 0.0013 + 0.00052 * cos(u * 43.0)
        h = max(h, floor)
        a = smooth(0.39, 0.55, h)
        stride = smooth(0.14, 0.53, h)
        zz = (-f * 0.585 + 0.021 * stride) * (1.0 - 0.24 * smooth(0.45, 0.69, h)) + 0.54 * max(
            0.0, h - 0.445
        )
        xx = u * (0.523 + 0.239 * a) + 0.103 + 0.002 * sin(h * 6.2)
        # Taper the unseen proximal cut inside the hem envelope. This
        # avoids punching a thigh through the linen on the leading step.
        a = smooth(0.49, 0.665, h)
        xx = 0.103 + (xx - 0.103) * (1.0 - 0.37 * a)
        zz += 0.083 * a
        v.co = b(xx, h, zz)
    cut(right, lambda x, y, z: y > 0.714)
    fair(right.data, 6)
    # Near the knee the end of the ankle study is stretched into
    # long triangles. Fair each transverse section towards a patella,
    # then join it to the scan with continuous falloff above the calf.
    anchors = np.array(
        [
            [0.18, 0.103, 0.009, 0.037, 0.041],
            [0.244, 0.104, 0.016, 0.043, 0.055],
            [0.322, 0.105, 0.017, 0.052, 0.062],
            [0.39, 0.104, 0.009, 0.051, 0.059],
            [0.433, 0.103, 0.001, 0.054, 0.065],
            [0.471, 0.103, -0.001, 0.058, 0.066],
            [0.51, 0.103, 0.019, 0.058, 0.065],
            [0.57, 0.103, 0.095, 0.066, 0.075],
            [0.634, 0.103, 0.184, 0.059, 0.057],
            [0.715, 0.103, 0.245, 0.058, 0.058],
        ]
    )
    for vert in right.data.vertices:
        x, y, z = g(vert.co)
        if y < 0.2:
            continue
        cx, cz, rx, rz = (np.interp(y, anchors[:, 0], r) for r in anchors.T[1:])
        a = 0.887 * smooth(0.21, 0.425, y)
        k = hypot((x - cx) / rx, (z - cz) / rz)
        r = 1.0 + a * (1.0 / max(k, 0.44) - 1.0)
        vert.co = b(cx + (x - cx) * r, y, cz + (z - cz) * r)
    fair(right.data, 3)
    left = right.copy()
    left.data = right.data.copy()
    sc.collection.objects.link(left)
    left.name = "Left shin"
    left.data.name = left.name
    for v in left.data.vertices:
        v.co.x *= -1
    left.data.flip_normals()
    cut(left)
    bones = [("Waist", None, (0, 0.858, 0.207), 0.052)]
    for side, suf in [[1, "R"], [-1, "L"]]:
        bones.extend(
            [
                ("Thigh" + suf, "Waist", (0.102 * side, 0.843, 0.21), 0.058),
                ("Shin" + suf, "Thigh" + suf, (0.103 * side, 0.459, 0.004), 0.095),
                ("Foot" + suf, "Shin" + suf, (0.103 * side, 0.074, 0.0), 0.046),
                ("Toe" + suf, "Foot" + suf, (0.103 * side, 0.027, -0.123), 0.026),
                ("Hem" + suf, "Waist", (0.153 * side, 0.604, 0.157), 0.087),
            ]
        )

    def cloth(x, y, z):
        f = 1.0 - smooth(0.625, 0.885, y)
        a = smooth(-0.139, 0.139, x)
        return {"Waist": 1.0 - f, "HemR": f * a, "HemL": f * (1 - a)}

    def limb(x, y, z):
        suffix = "R" if x > 0 else "L"
        a = smooth(0.416, 0.545, y)
        s = smooth(0.036, 0.138, y - 0.28 * min(0.0, z))
        t = smooth(0.098, 0.146, -z)
        return {
            "Thigh" + suffix: a,
            "Shin" + suffix: (1.0 - a) * s,
            "Foot" + suffix: (1.0 - s) * (1.0 - t),
            "Toe" + suffix: (1.0 - s) * t,
        }

    rig = armature("High elf", bones, [(dress, cloth), (right, limb), (left, limb)])
    # Tread cycle, baked in local space. Runtime aligns the contacts to
    # actual terrain and adapts the swing to the stride of the player.
    for frame in range(91):
        rotations = {}
        translations = {}
        w = smooth(0, 13, frame) * (1.0 - smooth(77, 90, frame))
        a = (frame - 13) / 32.0 * (2 * pi)
        translations["Waist"] = (0.016 * sin(a) * w, (-0.024 + 0.013 * cos(a * 2)) * w, 0)
        for sign, suf in [(-1, "L"), (1, "R")]:
            t = a + pi * (sign > 0)
            bend = 0.046 + 0.64 * max(0.0, sin(t))
            rotations["Thigh" + suf] = ((0.403 * cos(t) + 0.44 * bend) * w, 0, 0)
            rotations["Shin" + suf] = (-bend * w, 0, 0)
            rotations["Foot" + suf] = ((-0.32 * cos(t) + 0.35 * bend) * w, -sign * 0.083 * w, 0)
            rotations["Toe" + suf] = (0.24 * max(0.0, -sin(t + 0.84)) ** 5 * w, 0, 0)
            translations["Hem" + suf] = (
                0.011 * sign * sin(t) * w,
                0.024 * w * max(0.0, cos(t)),
                -0.071 * cos(t - 0.156) * w,
            )
        pose(rig, frame, rotations, translations)
    rig.animation_data.action.name = "Moss walk"
    export("Walker", [rig, dress, right, left])
    return rig


def build_copper():
    """Four cambered foils, a tapered abdomen, six feet and two antennae.
    Hinge lines at the thorax; hind wings trail the leading edge by 27°."""
    image = bpy.data.images.load(str(BASE / "art/jar/boards/copper.png"))
    image.pack()
    wingmat = surface("Copper scales", (0.78, 0.48, 0.16), 0.038, 0.63)
    nodes = wingmat.node_tree.nodes
    tex = nodes.new("ShaderNodeTexImage")
    tex.image = image
    wingmat.node_tree.links.new(tex.outputs["Color"], nodes["Principled BSDF"].inputs["Base Color"])
    wingmat.use_backface_culling = False

    def uvpoint(p):
        return p[0] / 1536, 1.0 - p[1] / 1024

    def piece(name, verts, faces, uvs):
        geo = bpy.data.meshes.new(name)
        geo.from_pydata(verts, [], faces)
        geo.update()
        o = bpy.data.objects.new(name, geo)
        sc.collection.objects.link(o)
        geo.materials.append(wingmat)
        uv = geo.uv_layers.new()
        for i, l in enumerate(geo.loops):
            uv.data[i].uv = uvpoint(uvs[l.vertex_index])
        for f in geo.polygons:
            f.use_smooth = True
        return o

    def sample(path, k):
        v = clamp(k) * (len(path) - 1)
        i = int(min(v, len(path) - 2))
        f = v - i
        a, d, e, h = [np.array(path[clamp(i + r, 0, len(path) - 1)], float) for r in [-1, 0, 1, 2]]
        return 0.5 * (
            2 * d + (-a + e) * f + (2 * a - 5 * d + 4 * e - h) * f * f + (-a + 3 * d - 3 * e + h) * f**3
        )

    front = [
        (861, 443),
        (932, 373),
        (1068, 269),
        (1198, 186),
        (1322, 144),
        (1413, 126),
        (1482, 143),
        (1515, 193),
        (1515, 254),
        (1491, 332),
        (1457, 405),
        (1414, 489),
        (1368, 552),
        (1303, 585),
        (1248, 594),
        (1191, 595),
        (1110, 589),
        (984, 563),
        (877, 551),
    ]
    back = [
        (911, 555),
        (1066, 580),
        (1140, 604),
        (1222, 645),
        (1273, 684),
        (1281, 721),
        (1252, 766),
        (1227, 807),
        (1198, 841),
        (1166, 888),
        (1113, 910),
        (1075, 937),
        (1029, 947),
        (988, 935),
        (944, 916),
        (908, 881),
        (876, 825),
        (850, 766),
        (820, 666),
    ]
    objs = []
    for side, label in [(-1, "L"), (1, "R")]:
        for j, outline in enumerate([front, back]):
            verts = []
            faces = []
            uv = []
            rows = 56
            cols = 12
            for r in range(rows + 1):
                k = r / rows
                tip = sample(outline, k)
                for a in range(cols + 1):
                    u = a / cols
                    anchor = (795.0 + 4 * k, (499 + 52 * k if j == 0 else 544 + 39 * k))
                    p = anchor + u * (tip - anchor)
                    uv.append(p)
                    # Camber, fine veins and a turned leading edge. Keep
                    # a small gap between the fore and aft wing planes.
                    x = (p[0] - 768) * 0.0000595
                    y = (520 - p[1]) * 0.0000595
                    z = (
                        0.00133 * sin(u * pi)
                        + 0.0057 * u * u * cos(k * 2.42)
                        + 0.000128 * u * sin(k * 72.0)
                        - 0.00087 * j
                    )
                    if j:
                        z -= 0.0033 * u
                    verts.append(b(side * x, y, z))
                    if a and r:
                        h = r * (cols + 1) + a
                        f = (h - cols - 2, h - cols - 1, h, h - 1)
                        faces.append(f[::-1] if side > 0 else f)
            o = piece(("Fore" if j == 0 else "Hind") + label, verts, faces, uv)
            objs.append(o)
            for frame in range(91):
                phase = frame * 2.0 * pi / 12.0 - 0.477 * j
                angle = (0.42 + 0.728 * sin(phase) + 0.079 * sin(phase * 2.0)) if frame else 0.0
                o.rotation_euler.z = -side * angle
                o.keyframe_insert(data_path="rotation_euler", frame=frame)
            o.animation_data.action.name = "Copper flight " + o.name
    # Thorax wrapping with the centre strip of the same atlas.
    body = []
    uv = []
    faces = []
    widths = [
        (355, 4),
        (382, 32),
        (411, 48),
        (439, 33),
        (465, 46),
        (536, 51),
        (565, 42),
        (598, 31),
        (640, 43),
        (721, 34),
        (826, 28),
        (890, 17),
        (928, 2),
    ]
    for i in range(53):
        x, r = sample(widths, i / 52)
        for k in range(18):
            theta = k * 2 * pi / 18
            body.append(
                b(
                    r * 0.000063 * sin(theta),
                    (0.52 - x / 1000) * 0.062,
                    0.0006 + r * 0.000064 * cos(theta),
                )
            )
            uv.append((768.0 + r * 0.91 * sin(theta), x))
            if i:
                q = i * 18 + k
                h = i * 18 + (k + 1) % 18
                faces.append((q, h, h - 18, q - 18))
    bodyobj = piece("Copper body", body, faces, uv)
    objs.append(bodyobj)
    chitin = surface("Chestnut chitin", (0.152, 0.058, 0.027), 0.078, 0.30)
    filaments = []
    for side in [-1, 1]:
        for a in range(4):
            if a == 3:
                path = [
                    (0.001, 0.006, 0),
                    (0.004, 0.016, 0.001),
                    (0.011, 0.026, 0.003),
                    (0.017, 0.031, 0.004),
                ]
                radius = 0.000215
            else:
                y = -0.0044 + 0.0031 * a
                path = [
                    (0.001, y, -0.0014),
                    (0.0033, y + 0.0014, -0.0034),
                    (0.0058, y - 0.0005, -0.0043),
                    (0.0064, y - 0.001, -0.0077),
                ]
                radius = 0.000146
            curve = bpy.data.curves.new("Filament", "CURVE")
            curve.dimensions = "3D"
            curve.bevel_depth = radius
            curve.bevel_resolution = 1
            curve.resolution_u = 4
            spline = curve.splines.new("BEZIER")
            spline.bezier_points.add(3)
            for i, (x, y, z) in enumerate(path):
                p = spline.bezier_points[i]
                p.co = b(x * side, y, z)
                p.handle_left_type = p.handle_right_type = "AUTO"
                p.radius = 1.14 if i < 3 else (2.26 if a == 3 else 0.47)
            ob = bpy.data.objects.new("Filament", curve)
            sc.collection.objects.link(ob)
            ob.data.materials.append(chitin)
            active(ob)
            bpy.ops.object.convert(target="MESH")
            filaments.append(ob)
    active(filaments[0])
    for o in filaments:
        o.select_set(True)
    bpy.ops.object.join()
    filaments[0].name = "Antennae and feet"
    objs.append(filaments[0])
    export("Copper", objs)
    return objs


if __name__ == "__main__":
    tasks = sys.argv[sys.argv.index("--") + 1 :]
    for task in tasks:
        if task != "save":
            globals()["build_" + task]()
    if "save" in tasks:
        # Place unparented studies side by side. The glass is in the
        # right hand when the grip closes. These offsets are workshop
        # layout only, never exported into the runtime bindings.
        for ob in bpy.data.objects:
            if ob.parent:
                continue
            if ob.name == "Right hand":
                placement = json.loads((BASE / "assets/encounters/first-catch/grip.json").read_text())
                ob.location = b(0.497, 0.633, -0.022) + b(*placement["translation"])
                x, y, z, w = placement["rotation"]
                ob.rotation_mode = "QUATERNION"
                ob.rotation_quaternion = Quaternion((w, x, -z, y))
            if any(c.name == "Copper" for c in ob.users_collection):
                ob.location += b(0.497, 0.639, -0.022)
                ob.scale *= 0.79
            if ob.name in ("Glass", "Heirloom trim", "Bezel"):
                ob.location = b(0.497, 0.633, -0.022)
        if "vessel" in tasks:
            sys.path.insert(0, str(Path(__file__).parent))
            import silk

            pair = bpy.data.collections.new("Mint · the empty reward")
            sc.collection.children.link(pair)
            for label in ("Glass", "Heirloom trim", "Bezel"):
                ob = bpy.data.objects[label]
                reward = ob.copy()
                reward.data = ob.data.copy()
                reward.name = label + " · mint"
                reward.location = b(-0.497, 0.633, -0.022)
                pair.objects.link(reward)
                if label == "Heirloom trim":
                    silk.bow(ob, False)
                    silk.bow(reward, True)
        for fr, title in [
            (0, "Bind"),
            (9, "Rest"),
            (15, "Open"),
            (25, "Grip"),
            (53, "Lift"),
            (65, "Release"),
            (75, "Settle"),
        ]:
            sc.timeline_markers.new(title, frame=fr)
        sc.frame_set(31)
        bpy.ops.object.select_all(action="DESELECT")
        bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(ART / "First Catch.blend"), compress=True)
