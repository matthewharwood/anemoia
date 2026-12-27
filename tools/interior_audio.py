"""Filter the existing ElevenLabs wind and footstep takes for the interiors."""
from pathlib import Path

import numpy as np
import soundfile as sf
from scipy.signal import butter, sosfilt, resample_poly

folder = Path(__file__).resolve().parents[1] / 'assets' / 'sounds'
for source, target, rate, band in [
    ('canopy', 'window', 32_000, (80, 625)),
    ('leaves', 'height', 25_400, (170, 1600)),
]:
    original, hz = sf.read(folder / f'{source}.ogg', always_2d=True)
    slow = resample_poly(original.mean(axis=1), hz, rate, padtype="wrap")
    # Warm the filter with the tail to preserve the field recording's loop.
    filtered = sosfilt(butter(3, band, 'bandpass', fs=hz, output='sos'),
                       np.r_[slow[-hz:], slow])[hz:]
    sf.write(folder / f'{target}.ogg', .53 * filtered / np.max(np.abs(filtered)), hz, subtype='VORBIS')
for j in range(4):
    original, hz = sf.read(folder / f'step{j}.ogg', always_2d=True)
    dry = sosfilt(butter(2, 1400, fs=hz, output='sos'), original.mean(axis=1))
    room = np.zeros(len(dry) + hz//8)
    for t, gain in [(0, .85), (.042, .21), (.096, .12)]:
        offset = round(t*hz)
        room[offset:offset+len(dry)] += dry*gain
    sf.write(folder / f'room{j}.ogg', room, hz, subtype='VORBIS')
