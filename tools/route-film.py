"""Record a genuine input-driven trip and sync the local field takes to its footfalls."""
import os
from pathlib import Path
import subprocess
import tempfile
import numpy as np
from soundtrack import FPS, RATE, encode, mono, pan


def stereo_mix(data):
    """Columns are frame, visit, x, z and fade, one row for each frame."""
    mix = np.zeros((round(len(data) * RATE / FPS), 2))

    def play(name, start, duration, gain, position=0., loop=False, speed=1.):
        samples, rate = mono(name)
        begin = round(start * RATE)
        end = min(len(mix), begin + round(duration * RATE))
        if begin >= end:
            return
        time = np.arange(end - begin) / RATE
        at = time * speed * rate
        if loop:
            at %= len(samples)
        envelope = np.minimum(1., np.minimum(time, duration - time) * (4.5 if loop else 50.))
        clip = np.interp(at, np.arange(len(samples)), samples, left=0, right=0) * envelope
        mix[begin:end] += pan(clip * gain, position)

    for visit in range(1, 8):
        segment = data[data[:, 1] == visit]
        start = segment[0, 0] / FPS
        duration = len(segment) / FPS
        grove = visit in (2, 4, 6)
        if grove:
            play('canopy', start, duration, .42, -.1, True)
            play('leaves', start, duration, .17, .45, True, .94)
            play('leaves', start, duration, .12, -.67, True, 1.12)
            play('bird' if visit == 2 else 'drop', start + .58, duration - .6, .068, .38)
        else:
            play('window' if visit in (1, 7) else 'height', start, duration, .24, -.33, True)
        path = segment[:, 2:4]
        distance = np.linalg.norm(np.diff(path, axis=0, prepend=path[:1]), axis=1).cumsum()
        for i, at in enumerate(np.arange(.66, distance[-1], .66)):
            t = (np.searchsorted(distance, at) + segment[0, 0]) / FPS
            step = ('step' if grove else 'room') + str(i % 4)
            play(step, t, .7, .31, (-1)**i * .14, speed=1. + .06 * np.cos(i))
    return mix * (.81 / max(.01, np.max(np.abs(mix))))


if __name__ == '__main__':
    os.chdir(Path(__file__).resolve().parents[1])
    out = Path('captures')
    out.mkdir(exist_ok=True)
    app = os.getenv('APP', 'target/Anemoia.app/Contents/MacOS/Anemoia')
    with tempfile.TemporaryDirectory(prefix='anemoia-frames-') as tmp:
        frames = Path(tmp)
        log = out / 'film-route.log'
        with log.open('w') as stream:
            subprocess.run([app, '--film-route', '--world', 'tests/first-route.ron'],
                           env={**os.environ, 'ANEMOIA_FRAMES': tmp}, stdout=stream, stderr=subprocess.STDOUT, check=True)
        lines = log.read_text().splitlines()
        data = np.array([[float(v) for v in line.split(',')[1:]] for line in lines if line.startswith('FRAME,')])
        assert any(line.startswith('PASS ·') for line in lines)
        assert all((frames / f'{i:04}.png').is_file() for i in range(len(data)))
        encode(frames / '%04d.png', stereo_mix(data), frames / 'audio.wav', out / 'First-passage.mp4', 16,
               '-metadata', 'title=Anemoia · First passage')
        print(f'Recorded {len(data)} frames, {len(data) / FPS:.2f} seconds')
