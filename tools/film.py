"""Encode 24 Hz Bevy frames and an offline stereo mix of the in-game foley."""
from pathlib import Path
import numpy as np
from soundtrack import FPS, RATE, encode, mono, pan

folder = Path('captures')
t = np.arange(RATE * 15) / RATE
for mode, title in (('movie', 'Anemoia'), ('tour', 'Walkthrough')):
    assert all((folder / f'{mode}-{i:03}.png').is_file() for i in range(15 * FPS))
    mix = np.zeros((len(t), 2))

    def play(name, start, gain, position=0, loop=False, speed=1):
        samples, rate = mono(name)
        assert rate == RATE
        at = (t - start) * RATE * speed
        if loop:
            at %= len(samples)
        mix[:] += pan(gain * np.interp(at, np.arange(len(samples)), samples, left=0, right=0), position)

    play('canopy', 0, .45, .08 * np.sin(t), True)
    play('leaves', 0, .12, .52 * np.sin(t * .56), True, .91)
    play('leaves', 0, .11, -.67 * np.cos(t * .61), True, 1.14)
    play('bird', 1.7, .038, -.6)
    play('drop', 5., .085, .46)
    play('drop', 12.6, .12, -.26)
    if mode == 'movie':
        steps = [1.4, 2.9, 4.46, 5.89, 7.14]
        play('fern', 7.75, .29, .21)
        play('fern', 11.7, .17, .09, speed=.82)
    else:
        steps = np.arange(.8, 15., 1.21)
        play('fern', 6.68, .21, -.61)
        play('bird', 10.5, .041, .69, speed=.92)
    for i, start in enumerate(steps):
        play(f'step{i % 4}', start, .31, .14 * (-1)**i, speed=.98 + .04 * np.cos(i))
    mix *= np.clip(np.minimum(t * 4, (15. - t) * 1.4), 0, 1)[:, None]
    encode(folder / f'{mode}-%03d.png', mix * .86 / np.max(np.abs(mix)), folder / f'{mode}.wav', folder / f'{title}.mp4', 15)
