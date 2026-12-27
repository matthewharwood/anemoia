"""Prepare ElevenLabs dialogue and the three existing foley recordings.
Use a small amount of diffusion for the tree line and amber glass.
Analyse the dry voice, never the passing birds, to drive each jaw.
"""

import json
import shutil
import subprocess as sp
from pathlib import Path

import numpy as np
import soundfile as sf

BASE = Path(__file__).resolve().parents[2]
FOLEY = BASE / "output/reels/112/porchlight/foley"
VOICES = BASE / "art/jar/tests"
WEB = BASE / "web/public/stop"
BEVY = BASE / "assets/encounters/first-catch"
BEVY.mkdir(exist_ok=True)
rate = 48000


def read(p):
    return np.frombuffer(
        sp.check_output(
            ["ffmpeg", "-v", "error", "-i", str(p), "-ar", str(rate), "-ac", "1", "-f", "f32le", "-"]
        ),
        np.float32,
    ).copy()


def write(k, x):
    src = WEB / (k + ".ogg")
    sf.write(src, x, rate, format="OGG", subtype="VORBIS", compression_level=0.4)
    shutil.copyfile(src, BEVY / src.name)


def fade(samples, attack=0.008, release=0.031):
    a = int(rate * attack)
    r = int(rate * release)
    samples[:a] *= np.linspace(0, 1, a)
    samples[-r:] *= np.linspace(1, 0, r)
    return samples


def diffusion(x):
    y = np.pad(x, (0, int(rate * 0.251)))
    for dt, g in [
        (0.031, 0.046),
        (0.055, 0.062),
        (0.081, 0.037),
        (0.124, 0.029),
        (0.142, 0.021),
        (0.164, 0.015),
        (0.193, 0.009),
        (0.236, 0.007),
    ]:
        k = int(dt * rate)
        y[k : k + len(x)] += x * g
    return y


lines = [
    ("Venn", 1, 4.93, "Oh, there she is. One of our butterflies got out."),
    ("Nella", 2, 3.28, "Want to try? Click the jar to take it."),
    ("Nella", 2, 5.68, "Select the jar in your pocket. Then click the butterfly."),
    ("Venn", 2, 2.72, "Take your time. She likes that fern."),
    ("Nella", 1, 4.67, "You caught her! Come back and click Venn to give her the jar."),
    ("Venn", 2, 1.92, "There. Back with the others."),
    ("Nella", 2, 3.93, "And this empty one’s yours. For your next catch."),
]
data = []
for i, (actor, take, end, text) in enumerate(lines, 1):
    name = "line" + str(i)
    file = name + ("b" if i == 5 else "") + "-" + str(take) + ".mp3"
    x = read(VOICES / file)[: round(end * rate)]
    if i == 1:
        x = np.concatenate((fade(x[: int(1.94 * rate)]), fade(x[int(2.48 * rate) :])))
    rms = np.sqrt(np.mean(np.square(x[: len(x) // 1200 * 1200].reshape(-1, 1200)), axis=1))
    level = min(0.139 / rms[rms > 0.017].mean(), 0.937 / abs(x).max())
    x = fade(x * level)
    jaw = []
    shape = []
    for j in range(0, len(x), rate // 30):
        y = x[max(j - 300, 0) : j + 2200]
        rms = np.sqrt(np.mean(y * y))

        def q(a):
            return round(float(np.clip(a, 0, 1)) * 255)

        jaw.append(q(((max(0.0, rms - 0.008)) / 0.235) ** 0.66))
        shape.append(q(rms * 13 * np.clip(np.mean(np.abs(np.diff(y))) * 73, 0, 1)))
    # Smooth consonant peaks over just under 100 milliseconds.
    jaw = [round((a + 2 * b + c) / 4) for a, b, c in zip([0] + jaw, jaw, jaw[1:] + [0])]
    data.append(
        {
            "actor": actor,
            "file": file,
            "text": text,
            "duration": round(len(x) / rate, 4),
            "jaw": jaw,
            "shape": shape,
        }
    )
    write(name, diffusion(x))
    print(actor, name, round(len(x) / rate, 3))
(BEVY / "speech.json").write_text(json.dumps(data, ensure_ascii=False, indent=None) + "\n")
for name, source, start, end in [
    ("rim", "glass-1", 0.26, 1.46),
    ("wing", "wing-4", 0.02, 1.78),
    ("fold", "wing-2", 0.04, 0.54),
    ("chime", "glass-2", 0.7, 1.91),
    ("catch", "seal-1", 0, 0.65),
]:
    y = read(FOLEY / (source + ".mp3"))[int(rate * start) : int(rate * end)]
    y = fade(y, 0.018, 0.07)
    write(name, diffusion(y * 0.727 / max(0.052, abs(y).max())))
