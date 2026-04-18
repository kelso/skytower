import wave
import struct
import math
import random
import os

SR = 44100
DUR = 32.0
N = int(SR * DUR)
ASSETS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'assets')
os.makedirs(ASSETS, exist_ok=True)

def sine(freq, t, phase=0):
    return math.sin(2 * math.pi * freq * t + phase)

def saw(freq, t):
    x = (freq * t) % 1.0
    return 2 * x - 1

def note_freq(semitones_from_a4):
    return 440.0 * (2 ** (semitones_from_a4 / 12.0))

A_MINOR_PENTATONIC = [0, 3, 5, 7, 10]

def render():
    out = [0.0] * N

    drone_root = note_freq(-24)
    drone_fifth = note_freq(-24 + 7)
    for i in range(N):
        t = i / SR
        lfo = 0.5 + 0.5 * math.sin(2 * math.pi * 0.07 * t)
        s = 0.0
        s += 0.25 * sine(drone_root, t)
        s += 0.18 * sine(drone_root * 1.005, t)
        s += 0.15 * sine(drone_fifth, t)
        s += 0.08 * saw(drone_root * 0.5, t)
        out[i] += s * (0.3 + 0.4 * lfo)

    step_dur = 0.25
    steps = int(DUR / step_dur)
    seq = []
    random.seed(42)
    base_pattern = [0, 3, 5, 7, 10, 7, 5, 3]
    for k in range(steps):
        semi = base_pattern[k % len(base_pattern)] - 12
        if k % 16 == 15:
            semi += 12
        seq.append(semi)

    for k, semi in enumerate(seq):
        freq = note_freq(semi)
        start = int(k * step_dur * SR)
        length = int(step_dur * SR)
        for j in range(length):
            t = j / SR
            env = math.exp(-5.0 * t) * (1 - math.exp(-80 * t))
            s = 0.35 * (sine(freq, t) + 0.5 * sine(freq * 2.01, t) + 0.3 * saw(freq, t))
            idx = start + j
            if idx < N:
                out[idx] += s * env * 0.6

    delay_samples = int(0.375 * SR)
    echoed = list(out)
    for i in range(delay_samples, N):
        echoed[i] += 0.35 * out[i - delay_samples]
    delay2 = int(0.75 * SR)
    for i in range(delay2, N):
        echoed[i] += 0.18 * out[i - delay2]
    out = echoed

    fade = int(0.5 * SR)
    for i in range(fade):
        g = i / fade
        out[i] *= g
        out[N - 1 - i] *= g

    peak = max(abs(x) for x in out)
    if peak > 0:
        norm = 0.85 / peak
        out = [x * norm for x in out]
    return out

def write_wav(path, samples):
    with wave.open(path, 'w') as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        frames = b''.join(struct.pack('<h', max(-32767, min(32767, int(s * 32767)))) for s in samples)
        w.writeframes(frames)

write_wav(os.path.join(ASSETS, 'music.wav'), render())
print("done")
