"""Shared by the film recorders. Paths are relative to the project."""
import subprocess
import numpy as np
import soundfile as sf

RATE = 44100
FPS = 24


def mono(name):
    samples, rate = sf.read(f'assets/sounds/{name}.ogg', always_2d=True)
    return samples.mean(axis=1), rate


def pan(clip, position):
    """Equal-power stereo. The position is one value, or one for every sample."""
    left, right = np.sqrt(.5 - .5 * position), np.sqrt(.5 + .5 * position)
    return np.stack([clip * left, clip * right], axis=1)


def encode(frames, mix, track, movie, crf, *options):
    """Pair a numbered PNG sequence with its stereo mix."""
    sf.write(track, mix, RATE, subtype='PCM_24')
    subprocess.run(['ffmpeg', '-y', '-v', 'error', '-framerate', str(FPS), '-i', str(frames), '-i', str(track),
                    '-vf', 'scale=out_color_matrix=bt709:out_range=tv,format=yuv420p',
                    '-colorspace', 'bt709', '-color_trc', 'bt709', '-color_primaries', 'bt709',
                    '-c:v', 'libx264', '-preset', 'fast', '-crf', str(crf), '-threads', '8',
                    '-c:a', 'aac', '-b:a', '224k', *options, '-movflags', '+faststart', str(movie)], check=True)
