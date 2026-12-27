"""Join First Catch test evidence, proving that the package, film and rig agree.

Run after the playtests, benchmarks, full film decode and Blender proof. This
is a local read-only audit of the deliverables, apart from its own JSON file.
No media generation, Drive access, campaign writes or account access.
"""

import hashlib
import json
import math
import struct
from itertools import groupby
from pathlib import Path
from zipfile import ZipFile

BASE = Path(__file__).resolve().parents[2]
BOX = BASE / "output/first-catch"
FILM = BASE / "output/reels/112/first-catch"
QA = FILM / "checks"
SOURCE = BASE / "assets/encounters/first-catch"
LAB = BASE / "web/playtest"
TEST = LAB / "lesson"
MEDIA = BASE / "art/jar"
STATES = [
    "waiting",
    "offered",
    "receiving",
    "borrowed",
    "equipped",
    "catching",
    "filled",
    "returning",
    "reward",
    "taking",
    "complete",
]
POCKET = [
    "clear",
    "clear",
    "clear",
    "rose",
    "selected",
    "selected",
    "occupied",
    "occupied",
    "clear",
    "clear",
    "mint",
]
ACTIONS = [
    "greet",
    "jar",
    "settled",
    "pocket",
    "butterfly",
    "settled",
    "collector",
    "settled",
    "gift",
    "settled",
]


def load(path):
    return json.loads(path.read_text())


def digest(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "md5").hexdigest()


def fingerprint(path):
    return {"path": str(path.relative_to(BASE)), "bytes": path.stat().st_size, "md5": digest(path)}


def check_inputs():
    checks = {}
    for label in ("mouse", "phone"):
        log = load(TEST / (label + ".json"))
        proof = {s["name"]: s for s in log}
        assert proof["feet"]["pitch"] < -1.48
        assert proof["ready"]["item"] == "rose"
        assert proof["active"]["item"] == "selected" and not proof["active"]["rose"]
        assert proof["kept"]["item"] == "occupied" and proof["kept"]["inside"] < 0.03
        assert proof["both"]["mint"] and proof["both"]["rose"] and proof["both"]["item"] == "clear"
        assert proof["mine"]["mint"] and proof["mine"]["item"] == "mint"
        assert not log[-1]["mint"] and log[-1]["item"] == "mint"
        assert [s["event"] for s in log[-1]["record"]] == ACTIONS
        assert not log[-1]["tracking"] and log[-1]["stage"] == "complete"
        checks[label] = {"samples": len(log), "items": [i for i, _ in groupby(s["item"] for s in log)]}
    # The touch run lets the guide land before attempting the catch.
    # Waiting longer than a minute must not consume a jar or start a swipe.
    delayed = {s["name"]: s for s in load(TEST / "phone.json")}
    held, later = delayed["active"], delayed["free"]
    assert later["t"] - held["t"] > 90 and later["record"] == held["record"]
    assert later["stage"] == "equipped" and later["item"] == "selected" and not later["rose"]
    checks["phone"]["selected_wait_seconds"] = round(later["t"] - held["t"], 2)
    native = load(BASE / "captures/first-catch-play/visit.json")
    assert native["clicks"] == 6 and native["phase"] == "complete" and native["pocket"] == "jar.empty"
    for folder, count in (("first-catch", 14), ("first-catch-play", 13)):
        targets = list((BASE / "captures" / folder).glob("[0-9][0-9]*.png"))
        assert len(targets) == count and all(f.stat().st_size > 10000 for f in targets)
    checks["bevy"] = native
    return checks


def check_return(take):
    """Check the native actor keys independently from the WebGL rig."""
    poses = (SOURCE / "FirstCatch.bin").read_bytes()
    tracks = {(t["id"], t["key"]): t for t in take["tracks"]}

    def samples(actor, bone, start):
        track = tracks[(actor, bone)]
        assert track["start"] <= start and track["last"] == take["frames"] - 1
        for number in range(start, take["frames"]):
            index = track["first"] + 11 * (number - track["start"])
            yield struct.unpack_from("<11f", poses, 4 * index)

    guide = list(samples("Copper", "@", 0))
    assert all(p[10] > 0.5 for p in guide)
    # Each rotation is decomposed back to a scale in single precision.
    span = max(abs(v - guide[0][7]) for pose in guide for v in pose[7:10])
    assert span < 0.0001
    turns = {}
    for name in ("Venn", "Nella"):
        prev = None
        fastest = 0
        for p in samples(name, "Head", 79 * take["fps"]):
            q = p[3:7]
            if prev is not None:
                cos_half = abs(sum(a * b for a, b in zip(prev, q))) / (
                    math.hypot(*q) * math.hypot(*prev)
                )
                fastest = max(fastest, 2 * math.acos(min(1.0, cos_half)) * take["fps"])
            prev = q
        assert 0 < fastest < 1.5
        turns[name] = round(fastest, 4)
    return {
        "butterfly_visible_keys": len(guide),
        "butterfly_scale_deviation": round(span, 7),
        "peak_local_head_radians_per_second_after_79s": turns,
    }


def check_bake(take):
    assert take["frames"] == 2821 and take["fps"] == 30
    assert [s["event"] for s in take["record"]] == ACTIONS
    assert [s["stage"] for s in take["record"]] == STATES[1:]
    assert len(take["tracks"]) == 167
    assert (SOURCE / "FirstCatch.bin").stat().st_size == sum(
        (t["last"] - t["start"] + 1) * 44 for t in take["tracks"]
    )
    for idx in range(1, 8):
        path = "line" + str(idx) + ".ogg"
        assert digest(SOURCE / path) == digest(BASE / "web/public/stop" / path)
    result = {"channels": len(take["tracks"]), "hz": take["fps"], "samples": take["frames"]}
    blender = load(BASE / "tmp/first-catch/blender/report.json")
    assert blender["tested"] >= 90 and blender["max_error"] < 0.002
    assert len(blender["armatures"]) == 5 and blender["strips"] == 17
    assert blender["inside"] < 0.034
    result["rehearsal"] = blender
    result["cast"] = check_return(take)
    return result


def check_path(take, width, fit_width):
    s = load(TEST / f"continuity-{width}.json")
    assert s["frames"] == 5640 and not (s["missing"] or s["jumps"] or s["clips"])
    assert [i["stage"] for i in s["items"]] == STATES
    assert [i["item"] for i in s["items"]] == POCKET
    assert len(s["record"]) == len(take["record"])
    for a, b in zip(s["record"], take["record"]):
        assert a["stage"] == b["stage"] and abs(a["at"] - b["at"]) < 1 / 120
    assert len(s["soles"]) == 100
    for side, name in (("L", "Left_shin"), ("R", "Right_shin")):
        rays = [r for r in s["soles"] if r["side"] == side]
        assert len({r["t"] for r in rays}) == 50
        assert all(r["mesh"] == name and r["seen"] and r["lift"] < 0.0001 for r in rays)
    assert s["high"]["inside"]["n"] < 0.022 and s["high"]["palm"]["n"] < 16
    assert s["high"]["size"]["n"] == 0
    reaction = {}
    for who in ("Venn", "Nella"):
        offset, glance, speed = [s["high"][who + key]["n"] for key in ("Offset", "Glance", "Head")]
        face = s["high"][who + "Face"]["n"]
        assert offset < 0.13 and glance < 0.02 and max(speed, face) < 1.5
        reaction[who] = {
            "max_gaze_socket_radii": offset,
            "max_gaze_step_socket_radii": glance,
            "max_head_radians_per_second": speed,
            "max_forward_axis_radians_per_second": face,
        }
    fits = load(TEST / f"fit-{fit_width}.json")
    assert fits["clashed"] == 0 and fits["worst"]["gap"] > 0 and fits["minFloor"] > 0
    return {
        "frames": s["frames"],
        "jumps": len(s["jumps"]),
        "return_from_79_seconds": reaction,
        "max_butterfly_scale_change": s["high"]["size"]["n"],
        "stance_rays": len(s["soles"]),
        "off_screen_intervals": s["lost"],
        "jar_visible_while_selected": len(s["clips"]),
        "peak_camera_metres_per_second": s["high"]["eye"]["n"],
        "peak_camera_radians_per_second": s["high"]["axis"]["n"],
        "peak_palm_radians_per_second": s["high"]["palm"]["n"],
        "points": fits["n"],
        "min_clearance_mm": round(fits["worst"]["gap"], 4),
        "collisions": fits["clashed"],
        "at_rim_seconds": round(fits["crosses"], 4),
    }


def timing(name, size):
    bench = load(LAB / f"catch-{name}.json")
    assert bench["gl"] == 0 and bench["end"]["lesson"] == "complete"
    assert bench["end"]["entries"] == 1 and bench["end"]["pocket"] == "mint"
    assert all(f[-1] == size for f in bench["frames"])
    times = sorted(f[1] for f in bench["frames"])
    assert len(times) > 5000
    return {
        "size": size,
        "gpu": bench["meta"]["gpu"],
        "samples": len(times),
        "wall_fps": round(1000 * len(times) / bench["meta"]["wallMs"], 2),
        "frame_ms": {p: round(times[int((len(times) - 1) * p / 100)], 2) for p in (50, 95, 99, 100)},
    }


def films(speech, take):
    data = {}
    for name in ("MacBook", "Portrait", "Bevy"):
        size = [1080, 1920] if name == "Portrait" else [1920, 1200]
        label = f"First Catch - {name}"
        if name != "Bevy":
            src = load(FILM / f"Anemoia - {label}.frames.json")
            events = src["receipt"]
            assert [src["w"], src["h"]] == size
            assert events[0]["i"] == 0 and events[-1]["i"] == 5639
            assert events[-1]["entries"] == 1 and events[-1]["pocket"] == "mint"
            phases = [next(rows) for _, rows in groupby(events, lambda r: r["lesson"])]
            assert [i["lesson"] for i in phases] == STATES
            assert [i["pocket"] for i in phases] == POCKET
            for c, f in zip(take["record"], phases[1:]):
                assert abs(c["at"] - f["i"] / 60) <= 1.01 / 60
            lines = [s for s, _ in groupby(i["line"] for i in events) if s]
            assert lines == [s["text"] for s in speech]
        for stem in ("Anemoia - " + label, label):
            proof = load(QA / (stem + ".json"))
            path = FILM / (stem + ".mp4")
            assert proof["md5"] == digest(path) and proof["bytes"] == path.stat().st_size
            assert proof["frames"] == 5640 and proof["fps"] == 60 and proof["duration"] == 94
            assert proof["resolution"] == size and proof["worst_pts_error_seconds"] < 0.00001
            assert proof["adjacent_identical"] == 0 and proof["color_transfer"] == "iec61966-2-1"
            assert proof["color_space"] == proof["color_primaries"] == "bt709"
            assert len(proof["dialogue_windows_dbfs"]) == 7 and proof["audio_peak_dbfs"] < -0.25
            assert proof["sample_rate"] == 48000 and proof["channels"] == 2
            if stem == label:
                assert proof["bytes"] < 103500000
                assert proof["pcm_md5"] == data["Anemoia - " + label]["pcm_md5"]
            data[stem] = {
                k: proof[k]
                for k in (
                    "file",
                    "bytes",
                    "md5",
                    "frames",
                    "duration",
                    "resolution",
                    "fps",
                    "pcm_md5",
                    "color_transfer",
                    "adjacent_identical",
                    "audio_peak_dbfs",
                    "worst_pts_error_seconds",
                )
            }
    assert data["First Catch - Bevy"]["pcm_md5"] == data["First Catch - MacBook"]["pcm_md5"]
    return data


def packages():
    web = BOX / "First Catch - Play.zip"
    figma = BOX / "First Catch - Figma.zip"
    with ZipFile(web) as archive:
        assert archive.testzip() is None
        assert archive.read("Anemoia.html") == (BOX / "Anemoia.html").read_bytes()
        assert (
            archive.read("Start here.txt") == (BASE / "tools/first-catch/Start here.txt").read_bytes()
        )
    with ZipFile(figma) as archive:
        assert archive.testzip() is None
        for name in ["code.js", "import.js", "layout.json", "manifest.json", "Start here.txt"]:
            assert archive.read("First Catch/" + name) == (FILM / "figma" / name).read_bytes()
        pages = json.loads(archive.read("First Catch/layout.json"))["pages"]
        links = [link["to"] for page in pages for link in page["links"]]
        assert {x for x in links if type(x) is int} == set(range(1, 15))
        assert len({x for x in links if type(x) is str}) == 4
        assert len(pages) == 14 and len(links) == 71
    return [
        fingerprint(p)
        for p in (
            web,
            BOX / "Anemoia.html",
            figma,
            BASE / "output/pdf/Anemoia-First-Catch.pdf",
            MEDIA / "rig/The Lesson.blend",
            SOURCE / "FirstCatch.bin",
            FILM / "First Catch.srt",
        )
    ]


def sources(speech):
    motion = load(MEDIA / "tests/motion.json")
    voices = load(MEDIA / "tests/voice.json")
    assert len(motion) == 8 and len(voices) == 16
    assert len({r["id"] for r in motion + voices}) == 24
    for r in motion + voices:
        assert (MEDIA / "tests" / r["file"]).stat().st_size > 10000
    assert {s["file"] for s in speech}.issubset({v["file"] for v in voices})
    for name in ("elf", "vessel", "hand", "foot"):
        r = load(MEDIA / "source" / (name + ".json"))
        src = r["multiview_to_model" if name == "elf" else "image_to_model"]
        assert r["export_model"]["status"] == src["status"] == "success"
        assert (MEDIA / "source" / (name + ".glb")).read_bytes()[:4] == b"glTF"
    return {
        "minimax_h3_studies": len(motion),
        "eleven_v3_takes": len(voices),
        "spoken_lines": len(speech),
        "elevenlabs_credits": round(sum(r["credits"] for r in motion + voices), 2),
        "tripo_models": 4,
    }


def main():
    if not __debug__:
        raise RuntimeError("Verification requires Python assertions")
    speech = load(SOURCE / "speech.json")
    take = load(SOURCE / "FirstCatch.json")
    assert len(speech) == 7 and [s["actor"] for s in speech].count("Venn") == 3
    report = {
        "inputs": check_inputs(),
        "bake": check_bake(take),
        "portrait": check_path(take, 540, 540),
        "wide": check_path(take, 1080, 1280),
        "sources": sources(speech),
        "packages": packages(),
        "films": films(speech, take),
        "web_performance": [timing("wide", [1920, 1200]), timing("tall", [1080, 1920])],
    }
    target = QA / "verification.json"
    target.write_text(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    print("Six films, two point-and-click paths, Bevy, Blender and deliverable files agree.")
    print(target.relative_to(BASE))


if __name__ == "__main__":
    main()
