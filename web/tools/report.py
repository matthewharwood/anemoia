"""Summarize saved production checks and bind them to the delivered builds."""
from pathlib import Path
from hashlib import file_digest
import json
import subprocess
import numpy as np

ROOT = Path(__file__).resolve().parents[2]
QA = ROOT / "web/playtest"
OUT = ROOT / "output/last-stop"


def load(name):
    return json.loads((QA / (name + ".json")).read_text())


def distribution(values):
    return {f"p{p}": round(float(np.percentile(values, p)), 3) for p in [50, 95, 99, 100]}


def route(w):
    run, gpu = load(f"final-{w}"), load(f"final-gpu-{w}")
    meta, frames = run["meta"], run["frames"]
    assert run["gl"] == 0 and run["end"]["entries"] == 1 and run["end"]["phase"] == "greeting"
    sizes = {tuple(frame[5]) for frame in frames}
    assert len(sizes) == 1 and next(iter(sizes))[0] == w
    intervals = np.array([frame[1] for frame in frames])
    timer = [float(r["timer"]) for r in gpu]
    return {
        "pixels": list(next(iter(sizes))), "count": len(frames),
        "fps": round(1000/float(np.mean(intervals)), 3),
        "wallFPS": round(1000*len(frames)/meta["wallMs"], 3),
        "intervalMs": distribution(intervals),
        "ticksPerFrame": sorted(set(int(round(t*120)) for t in np.diff([f[0] for f in frames]))),
        "maxDraws": max(f[3] for f in frames),
        "gpuMs": {str(g["t"]): ms for g, ms in zip(gpu, timer)},
        "entries": run["end"]["entries"], "phase": run["end"]["phase"],
    }


def standalone(key):
    run = load("offline-" + key)
    end = run["samples"][-1]
    assert run["network"] == [] and run["errors"] == [] and run["remaining"] == 0
    assert end["entries"] == 1 and end["phase"] == "greeting" and end["sound"]
    return {"version": run["version"], "sampleCount": len(run["samples"]),
            "httpRequests": len(run["network"]), "errors": run["errors"],
            "phase": end["phase"], "sound": end["sound"]}


def check_file(file):
    with file.open("rb") as handle:
        checksum = file_digest(handle, "sha256").hexdigest()
    item = {"bytes": file.stat().st_size, "sha256": checksum}
    if file.suffix == ".mp4":
        info = json.loads(subprocess.check_output([
            "ffprobe", "-v", "error", "-show_entries",
            "stream=codec_name,width,height,avg_frame_rate,pix_fmt,color_space,color_transfer,"
            "color_primaries,duration,nb_frames,channels,sample_rate", "-of", "json", str(file)]))
        v, a = info["streams"]
        assert v["nb_frames"] == "2700" and v["avg_frame_rate"] == "60/1"
        assert v["color_transfer"] == "iec61966-2-1" and v["color_space"] == "bt709"
        assert a["channels"] == 2 and a["sample_rate"] == "48000"
        assert all(float(s["duration"]) == 45 for s in (v, a))
        item.update(info)
    return item


def contact(actor):
    samples = actor["samples"]
    soles = [abs(s[leg]["sole"]) for s in samples for leg in ("0", "1") if s[leg]["stance"]]
    return {"poses": len(samples), "plantedFeet": len(soles), "maxErrorRoundedMm": max(soles)}


def main():
    data = np.load(QA / "final-grade/measurement.npz")
    e, rgb = data["errors"], data["differences"]
    assert e.shape == (19, 32, 18)
    peaks = np.percentile(e, [50, 95], axis=(1, 2)).max(axis=1)
    meta = load("final-1920")["meta"]
    visits, tests = load("revisit"), load("controls/results")
    assert len(visits) == 8 and not tests["errors"]
    assert tests["touchGreeting"]["entries"] == tests["keyboard"]["arrived"]["entries"] == 1
    counts = {k: sorted({v["retreat"][k] for v in visits}) for k in ("programs", "geometries", "textures")}
    assert all(len(v) == 1 for v in counts.values())
    assert load("stage/grove") == json.loads((ROOT / "assets/encounters/grove.json").read_text())
    files = [OUT/n for n in ("Anemoia.html", "Anemoia-Grove-Mac.mp4", "Anemoia-The-Last-Stop.mp4")]
    files += [ROOT / "art/encounter/motion" / n for n in ("LastStop.blend", "Venn.glb", "Nella.glb")]
    report = {
        "title": "Anemoia · The Last Stop",
        "browser": meta["agent"], "renderer": meta["gpu"],
        "scope": "Headless Chrome on this Mac, post-warm-up until t=46 s, full-size drawing buffers",
        "gpuMethod": "WebGL2 elapsed time per frame over 52 draws at each listed route second in a separate run",
        "route": [route(w) for w in (1920, 2560, 3456)],
        "offline": {key: standalone(key) for key in ("chrome", "webkit", "firefox")},
        "input": {"keyboard": tests["keyboard"]["arrived"]["phase"],
                  "emulatedTwoThumb": tests["touchGreeting"]["phase"], "errors": tests["errors"]},
        "returnTrips": len(visits), "rendererCountsAfterReturning": counts,
        "plantedSoles": {a["name"]: contact(a) for a in load("rig")},
        "blenderVolumeRoundTrip": "Matches assets/encounters/grove.json",
        "nativeComparison": {
            "frames": len(e), "patchSizePx": [40, 40], "patches": e.size,
            "deltaE00": distribution(e), "worstFrameP50": round(float(peaks[0]), 3),
            "worstFrameP95": round(float(peaks[1]), 3),
            "meanRGBDelta255": rgb.mean((0, 1, 2)).round(3).tolist(),
            "meetsNativeToNativeThresholds": bool(peaks[0] <= 1 and peaks[1] <= 3)},
        "files": {str(f.relative_to(ROOT)): check_file(f) for f in files},
    }
    (OUT / "verification.json").write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n")
    print("Verified", len(files), "files,", sum(r["count"] for r in report["route"]), "frame intervals")


if __name__ == "__main__":
    main()
