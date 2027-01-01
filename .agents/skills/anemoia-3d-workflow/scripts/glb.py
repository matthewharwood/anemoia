"""Preflight an Anemoia binary glTF delivery without opening a scene or fetching URIs."""
import argparse
import hashlib
import json
import struct
import sys
from pathlib import Path


def read_glb(path):
    with path.open("rb") as file:
        header = file.read(20)
        magic, version, length, json_size, tag = struct.unpack("<4sIII4s", header)
        if magic != b"glTF" or version != 2 or tag != b"JSON" or length != path.stat().st_size:
            raise ValueError("Expected a complete binary glTF 2.0 file.")
        if json_size % 4 or json_size > length - 20:
            raise ValueError("Invalid JSON chunk length.")
        g = json.loads(file.read(json_size))
        if g["asset"]["version"] != "2.0" or not g.get("scenes"):
            raise ValueError("Missing glTF 2.0 scene 0.")
        for item in g.get("buffers", []) + g.get("images", []):
            if "uri" in item and not item["uri"].startswith("data:"):
                raise ValueError("External buffer or image. Embed all resources.")
        if g.get("buffers") and "uri" not in g["buffers"][0]:
            count, kind = struct.unpack("<I4s", file.read(8))
            if kind != b"BIN\0" or count % 4 or count < g["buffers"][0]["byteLength"] or file.tell() + count > length:
                raise ValueError("Invalid or truncated binary buffer.")
        file.seek(0)
        return g, hashlib.file_digest(file, "sha256").hexdigest()


def inspect(g):
    def get(table, index):
        if type(index) is not int or index < 0 or index >= len(g.get(table, [])):
            raise ValueError(f"Invalid {table} index {index!r}.")
        return g[table][index]

    pending = list(g["scenes"][0].get("nodes", []))
    visited, mats, skins, cameras = set(), set(), set(), set()
    triangles = instances = uv_primitives = primitives = weighted = 0
    while pending:
        i = pending.pop()
        node = get("nodes", i)
        if i in visited:
            raise ValueError("Repeated or cyclic node in scene 0.")
        visited.add(i)
        pending.extend(node.get("children", []))
        if "camera" in node:
            get("cameras", node["camera"])
            cameras.add(node["camera"])
        if "mesh" not in node:
            continue
        instances += 1
        if "skin" in node:
            skin = get("skins", node["skin"])
            if not skin.get("joints"):
                raise ValueError("Empty skin.")
            for joint in skin["joints"]:
                get("nodes", joint)
            skins.add(node["skin"])
        for part in get("meshes", node["mesh"])["primitives"]:
            primitives += 1
            a = part["attributes"]
            positions = get("accessors", a["POSITION"])["count"]
            if positions < 1:
                raise ValueError("Empty position accessor.")
            n = get("accessors", part["indices"])["count"] if "indices" in part else positions
            mode = part.get("mode", 4)
            triangles += n // 3 if mode == 4 else max(n - 2, 0) if mode in (5, 6) else 0
            if "TEXCOORD_0" in a and get("accessors", a["TEXCOORD_0"])["count"] == positions:
                uv_primitives += 1
            if "skin" in node and all(k in a and get("accessors", a[k])["count"] == positions
                                      for k in ("JOINTS_0", "WEIGHTS_0")):
                weighted += 1
            if "material" in part:
                get("materials", part["material"])
                mats.add(part["material"])
    joints = {j for s in skins for j in get("skins", s)["joints"]}
    if joints - visited:
        raise ValueError("Skin joint outside scene 0.")
    textures = set()
    for m in mats:
        mat = get("materials", m)
        for block in (mat, mat.get("pbrMetallicRoughness", {})):
            for k, v in block.items():
                if k.endswith("Texture") and isinstance(v, dict) and "index" in v:
                    tex = get("textures", v["index"])
                    if "source" not in tex:
                        continue  # No core fallback, for example an extension-only GPU texture.
                    image = get("images", tex["source"])
                    if "bufferView" in image:
                        view = get("bufferViews", image["bufferView"])
                        buf = get("buffers", view["buffer"])
                        start, length = view.get("byteOffset", 0), view["byteLength"]
                        if start < 0 or length < 1 or start + length > buf["byteLength"]:
                            raise ValueError("Image outside its declared buffer.")
                    elif not image.get("uri", "").startswith("data:image/"):
                        raise ValueError("No embedded image for a referenced texture.")
                    textures.add(v["index"])
    clips = []
    for i, clip in enumerate(g.get("animations", [])):
        targets = {c["target"].get("node") for c in clip["channels"]} & visited
        if targets:
            clips.append({"name": clip.get("name", f"Animation{i}"), "targets": len(targets),
                          "joint_targets": len(targets & joints)})
    required = set(g.get("extensionsRequired", []))
    used = required | set(g.get("extensionsUsed", []))
    compression = used & {"EXT_meshopt_compression", "KHR_meshopt_compression", "KHR_draco_mesh_compression"}
    return {"scene": 0, "default_scene": g.get("scene"), "instances": instances, "triangles": triangles,
            "primitives": primitives, "uv0_primitives": uv_primitives, "materials": len(mats),
            "core_textures": len(textures), "skins": len(skins), "weighted_primitives": weighted,
            "joints": len(joints), "clips": clips, "cameras": len(cameras),
            "required_extensions": sorted(required), "compression": sorted(compression)}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("file", type=Path)
    p.add_argument("--need", nargs="+", default=[], choices=("uv", "texture", "skin", "motion", "bones", "camera"))
    args = p.parse_args()
    try:
        data, digest = read_glb(args.file)
        r = inspect(data)
        ok = {"uv": r["primitives"] == r["uv0_primitives"] > 0,
              "texture": r["core_textures"] > 0, "skin": r["weighted_primitives"] > 0,
              "motion": bool(r["clips"]), "bones": any(c["joint_targets"] for c in r["clips"]),
              "camera": r["cameras"] > 0}
        issues = [f"Missing {k}" for k in args.need if not ok[k]]
        if not r["triangles"]:
            issues.append("No triangle geometry in scene 0")
        if r["compression"]:
            issues.append("Use a separate uncompressed native export. Preserve any web copy.")
        print(json.dumps(dict(sha256=digest, **r, issues=issues), indent=2))
        if issues:
            sys.exit(1)
    except (OSError, ValueError, KeyError, TypeError, AttributeError, IndexError, struct.error) as e:
        sys.exit(f"Cannot inspect GLB: {e}")


if __name__ == "__main__":
    main()
