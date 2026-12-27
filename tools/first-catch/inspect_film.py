"""Verify every presented video frame. Write timing, audio and motion evidence.

The continuity proof in web/tools/first-catch/continuity.mjs checks transforms.
A low-res luminance scan complements it by flagging abrupt lighting or UI changes
in the actual encoded files. The scan alone cannot prove the absence of edits.
"""

import hashlib
import json
import subprocess as sp
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[2]
DIR = ROOT / "output/reels/112/first-catch"
ASSETS = ROOT / "assets/encounters/first-catch"
PROOF = DIR / "checks"
PROOF.mkdir(parents=True, exist_ok=True)
speech = json.loads((ASSETS / "speech.json").read_text())
cues = [
    c
    for c in json.loads((ASSETS / "FirstCatch.json").read_text())["cues"]
    if c["name"].startswith("line")
]


def stamp(sec):
    ms = round(1000 * sec)
    return f"{ms // 60000:02d}:{ms // 1000 % 60:02d},{ms % 1000:03d}"


def sidecar():
    assert len(cues) == len(speech) == 7
    srt = []
    for i, (cue, line) in enumerate(zip(cues, speech), 1):
        end = cue["at"] + line["duration"]
        assert i == 7 or end < cues[i]["at"]
        text = line["text"]
        if len(text) > 33:
            text = text.replace(". ", ".\n", 1).replace("! ", "!\n", 1).replace("? ", "?\n", 1)
        srt.append(f"{i}\n00:{stamp(cue['at'])} --> 00:{stamp(end)}\n{line['actor']} — {text}\n")
    (DIR / "First Catch.srt").write_text("\n".join(srt))


def movie(path):
    def read(args):
        return sp.check_output(args)

    stem = path.stem
    probe = json.loads(
        read(["ffprobe", "-v", "error", "-show_streams", "-show_format", "-of", "json", str(path)])
    )
    v, a = probe["streams"]
    assert v["codec_name"] == "h264" and v["avg_frame_rate"] == "60/1" and v["nb_frames"] == "5640"
    assert v["color_space"] == "bt709" and a["sample_rate"] == "48000" and a["channels"] == 2
    assert v["color_primaries"] == "bt709" and v["color_transfer"] == "iec61966-2-1"
    resolution = [v["width"], v["height"]]
    assert resolution == ([1080, 1920] if "Portrait" in stem else [1920, 1200])
    assert max(abs(float(c["duration"]) - 94) for c in (v, a)) < 1 / 60
    times = read(
        [
            "ffprobe",
            "-v",
            "error",
            "-select_streams",
            "v:0",
            "-show_entries",
            "packet=pts_time",
            "-of",
            "csv=p=0",
            str(path),
        ]
    )
    pts = np.sort(np.fromstring(times.decode().strip(), sep="\n"))
    assert len(pts) == 5640 and np.max(np.abs(pts - np.arange(5640) / 60)) < 0.00001
    decode = ["ffmpeg", "-nostdin", "-xerror", "-v", "error", "-threads", "5", "-i", str(path)]
    thumb = "108:192" if "Portrait" in stem else "192:120"
    video = sp.Popen(
        decode
        + [
            "-an",
            "-vf",
            "scale=" + thumb + ":flags=fast_bilinear,format=gray",
            "-fps_mode",
            "passthrough",
            "-f",
            "rawvideo",
            "pipe:1",
        ],
        stdout=sp.PIPE,
    )
    n = int(np.prod([int(a) for a in thumb.split(":")]))
    diff, avg, spread = [], [], []
    prev = None
    while True:
        chunk = video.stdout.read(n)
        if not chunk:
            break
        assert len(chunk) == n
        f = np.frombuffer(chunk, np.uint8).astype(np.float32)
        if prev is not None:
            diff.append(float(np.abs(f - prev).mean()))
        prev = f
        avg.append(float(f.mean()))
        spread.append(float(f.std()))
    assert video.wait() == 0 and len(avg) == 5640
    assert min(spread) > 8 and 26 < min(avg) and max(avg) < 244
    assert max(diff) < 38
    peaks = []
    for i in np.argsort(diff)[::-1]:
        if all(abs(t["frame"] - (i + 1)) > 25 for t in peaks):
            peaks.append(
                {
                    "frame": int(i + 1),
                    "at": round(float(i + 1) / 60, 4),
                    "luma_difference": round(diff[i], 3),
                }
            )
            if len(peaks) == 10:
                break
    pcm = read(decode + ["-vn", "-f", "f32le", "-ac", "2", "-ar", "48000", "pipe:1"])
    x = np.frombuffer(pcm, np.float32).reshape(-1, 2)
    assert abs(len(x) - 48000 * 94) <= 1024 and np.isfinite(x).all()

    def db(v):
        return round(20 * float(np.log10(max(1e-8, v))), 2)

    def rms(at, duration):
        return db(np.sqrt(np.mean(x[round(at * 48000) : round((at + duration) * 48000)] ** 2)))

    voice_db = [rms(c["at"], t["duration"]) for c, t in zip(cues, speech)]
    assert min(voice_db) > -40
    with path.open("rb") as f:
        digest = hashlib.file_digest(f, "md5").hexdigest()
    proof = {
        "file": path.name,
        "bytes": path.stat().st_size,
        "md5": digest,
        "codec": "H264",
        "resolution": resolution,
        "color_space": v["color_space"],
        "color_transfer": v["color_transfer"],
        "color_primaries": v["color_primaries"],
        "duration": float(v["duration"]),
        "frames": len(avg),
        "fps": 60,
        "worst_pts_error_seconds": float(np.max(np.abs(pts - np.arange(5640) / 60))),
        "adjacent_identical": diff.count(0.0),
        "p99_luma_difference": round(float(np.percentile(diff, 99)), 3),
        "peaks": peaks,
        "luma": [round(min(avg), 2), round(max(avg), 2)],
        "sample_rate": 48000,
        "channels": 2,
        "audio_peak_dbfs": db(abs(x).max()),
        "mix_rms_dbfs": rms(0, 94),
        "dialogue_windows_dbfs": voice_db,
        "pcm_md5": hashlib.md5(pcm).hexdigest(),
    }
    (PROOF / (stem + ".json")).write_text(json.dumps(proof, indent=2) + "\n")
    print(
        stem,
        len(pts),
        "frames,",
        peaks[0],
        "audio",
        proof["audio_peak_dbfs"],
        "dBFS,",
        proof["pcm_md5"],
        "equal pairs",
        proof["adjacent_identical"],
        flush=True,
    )


if __name__ == "__main__":
    sidecar()
    for f in sys.argv[1:] or sorted(DIR.glob("*First Catch - *.mp4")):
        movie(Path(f))
