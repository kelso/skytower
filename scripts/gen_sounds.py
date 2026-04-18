import wave
import struct
import math
import os

SR = 44100
ASSETS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'assets')
os.makedirs(ASSETS, exist_ok=True)

def write_wav(path, samples):
    with wave.open(path, 'w') as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        frames = b''.join(struct.pack('<h', max(-32767, min(32767, int(s * 32767)))) for s in samples)
        w.writeframes(frames)

def jump_sound():
    dur = 0.12
    n = int(SR * dur)
    samples = []
    for i in range(n):
        t = i / SR
        freq = 440 + 600 * (t / dur)
        env = math.exp(-6 * t)
        s = 0.5 * math.sin(2 * math.pi * freq * t) * env
        samples.append(s)
    return samples

def gameover_sound():
    dur = 0.8
    n = int(SR * dur)
    samples = []
    for i in range(n):
        t = i / SR
        freq = 400 * math.pow(0.35, t / dur)
        env = math.exp(-2.0 * t)
        s = 0.45 * (math.sin(2 * math.pi * freq * t) + 0.3 * math.sin(2 * math.pi * freq * 0.5 * t)) * env
        samples.append(s)
    return samples

write_wav(os.path.join(ASSETS, 'jump.wav'), jump_sound())
write_wav(os.path.join(ASSETS, 'gameover.wav'), gameover_sound())
print("done")
