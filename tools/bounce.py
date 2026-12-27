"""Bake Bevy ambient cubes with Blender's CPU BVH.

Run from the repository after exporting the tree kit:
blender --background --factory-startup --python-exit-code 1 --python tools/bounce.py
No scene import, external Python packages or GPU backend are required.
"""
from functools import lru_cache
from pathlib import Path
from math import cos, sin, pi, sqrt
import json
import struct

import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "assets/textures/bounce.bin"
NX, NY, NZ = 40, 16, 40
RAYS = 96
SUN = Vector((6, 8, -4)).normalized()


@lru_cache(None)
def primitive(name):
    """Use the same primitive, indices and Y-up positions consumed by Mesh3d."""
    glb = (ROOT / "assets/trees" / (name + ".glb")).read_bytes()
    assert glb[:4] == b"glTF"
    json_size, = struct.unpack_from("<I", glb, 12)
    doc = json.loads(glb[20:20 + json_size])
    prim = doc["meshes"][0]["primitives"][0]

    def attribute(index, columns):
        acc = doc["accessors"][index]
        view = doc["bufferViews"][acc["bufferView"]]
        dtype = {5126: "<f4", 5123: "<u2", 5125: "<u4"}[acc["componentType"]]
        stride = view.get("byteStride", np.dtype(dtype).itemsize * columns)
        offset = 28 + json_size + view.get("byteOffset", 0) + acc.get("byteOffset", 0)
        return np.ndarray((acc["count"], columns), dtype, buffer=glb, offset=offset,
                          strides=(stride, np.dtype(dtype).itemsize))

    return attribute(prim["attributes"]["POSITION"], 3), attribute(prim["indices"], 1).reshape(-1, 3)


def instances():
    scene = json.loads((ROOT / "assets/cards/grove.json").read_text())
    roots = scene["trunks"]
    variants = {int(i): name for i, name in scene["variants"].items()}
    for i, (x, z, r) in enumerate(roots):
        # Approximate the soft grass bank by its mean height at the trunk foot.
        yield variants.get(i, "cedar"), (x, 0.045 if i < 2 else 0.22, z), (r, max(r, 0.85), r), 0.0 if i < 2 else i * 2.39996
    for x, y, z, r, yaw in scene["suspended"]:
        yield "islet", (x, y, z), (r, r, r), yaw
    yield "bough", (0, 0, 0), (1, 1, 1), 0.0


def scene_bvh():
    positions = [[-70., 0.15, -70.], [-70., 0.15, 70.], [70., 0.15, 70.], [70., 0.15, -70.]]
    faces = [[0, 1, 2], [0, 2, 3]]
    for kind in ("wood", "leaves"):
        first = len(faces)
        for variant, offset, scale, angle in instances():
            vertices, indices = primitive(variant + "_" + kind)
            ca, sa = cos(angle), sin(angle)
            rotation = np.array([[ca, 0., -sa], [0., 1., 0.], [sa, 0., ca]])
            faces.extend((indices.astype(np.int32) + len(positions)).tolist())
            positions.extend(((vertices * scale) @ rotation + offset).tolist())
        print(f"{kind}: {len(faces) - first:,} triangles", flush=True)
    return BVHTree.FromPolygons(positions, faces, all_triangles=True), first


def bake():
    tree, leaves = scene_bvh()
    # Fibonacci sphere and cosine convolution onto the six axial lobes.
    directions = []
    for i in range(RAYS):
        h = 1. - (i + .5) * 2. / RAYS
        a = i * pi * (3. - sqrt(5.))
        r = sqrt(1. - h*h)
        directions.append(Vector((cos(a)*r, h, sin(a)*r)))
    weights = np.maximum(np.stack((directions, -np.asarray(directions)), axis=1), 0.).reshape(RAYS, 6)
    weights /= weights.sum(axis=0)
    # Sky and fog radiance, followed by approximate linear diffuse reflectance
    # for the mossy floor, trunk bark and translucent canopy respectively.
    palette = np.array([[.12, .41, .13], [.12, .18, .075], [.14, .32, .08]])
    radiance = np.empty((RAYS, 3))
    cube = np.empty((NZ, NY, NX, 2, 3, 3), dtype=np.float32)
    for iz in range(NZ):
        for iy in range(NY):
            for ix in range(NX):
                eye = Vector((ix - NX/2 + .5, max(iy - .5, .28), iz - NZ/2 + .5))
                for i, ray in enumerate(directions):
                    p, n, face, depth = tree.ray_cast(eye, ray, 30.)
                    if p is None:
                        radiance[i] = (1270., 1350., 1590.)
                        continue
                    if n.dot(ray) > 0:
                        n.negate()
                    material = 0 if face < 2 else 1 if face < leaves else 2
                    cosine = n.dot(SUN)
                    if material == 2:
                        cosine = max(cosine, -cosine*.3)
                    if cosine > 0 and tree.ray_cast(p + SUN*.008, SUN, 28.)[0] is not None:
                        cosine = 0.
                    # One Lambertian reflection under the scene's 14 klux sun.
                    reflected = palette[material] * (1250. + 14000./pi * max(cosine, 0.))
                    scatter = min(depth * .037, .63)
                    radiance[i] = reflected*(1.-scatter) + np.array([1140., 1010., 1300.])*scatter
                cube[iz, iy, ix] = (weights.T @ radiance).reshape(2, 3, 3)
        if iz % 10 == 9:
            print(f"traced {iz+1}/{NZ} slices", flush=True)

    # Normalize walkable-region luminance, leaving headroom for open skylight.
    luma = np.array([.2126, .7152, .0722])
    interior = cube[5:-5, 1:5, 5:-5]
    cube *= 925. / (interior @ luma).mean()
    # Ease illumination out beyond the playable boundary and above the canopy.
    for axis in range(3):
        n = cube.shape[axis]
        edge = np.minimum(np.arange(n), np.arange(n)[::-1])
        if axis == 1:
            edge[:n//2] = 3
        cube.swapaxes(0, axis)[:] *= (edge/3.).clip(0, 1)[:,None,None,None,None,None]
    print(f"{NX*NY*NZ:,} probes, {RAYS*NX*NY*NZ:,} primary rays")
    print("Interior mean by direction (+XYZ, -XYZ):", (interior @ luma).mean(axis=(0,1,2)).round(1))
    # Match Bevy's irradiance_volume.wesl. Sign is stacked in Y, axis in Z.
    # The positive half comes first, as selected by the shader's N < 0 branch.
    atlas = cube.transpose(4, 0, 3, 1, 2, 5).reshape(3*NZ, 2*NY, NX, 3)
    rgba = np.full((*atlas.shape[:-1], 4), 255, dtype=np.uint8)
    rgba[..., :3] = np.rint(atlas * (255./3072.)).clip(0, 255).astype(np.uint8)
    OUTPUT.write_bytes(rgba.tobytes())


if __name__ == "__main__":
    bake()
