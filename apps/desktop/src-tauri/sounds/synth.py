"""Render Outerwordy's notification sounds to WAV: one synth voice per pack, one short phrase per alert."""
import math, struct, sys, wave, os
SR = 44100
PHRASE = {  # semitones from A3, step between notes (s), note length (s), level
    "hands-needed": ([-12, -12, 12], .1, .1, .9),
    "ready-to-try": ([0, 4, 7, 12, 16], .055, .13, .9),
    "stuck-or-stopped": ([3, -1, -9], .12, .2, .9),
    "getting-long": ([19], 0, .08, .3),
    "from-alina": ([4, 11], .14, .26, .5),
}
def env(i, n, vel):
    t = i / SR
    a = min(1.0, t / .004)
    return vel * a * math.exp(-t * 9.2 / (n / SR))
def lowpass(sig, cut, q):
    low = band = 0.0; out = []
    for i, x in enumerate(sig):
        f = 2 * math.sin(math.pi * min(cut(i), 7000) / SR)
        low += f * band; high = x - low - band / q; band += f * high
        out.append(low)
    return out
def saw(ph): return 2 * (ph % 1) - 1
def tri(ph): return 4 * abs((ph % 1) - .5) - 1
def acid(f, dur, vel):
    n = int(dur * SR); raw = [saw(f * i / SR) for i in range(n)]
    k = math.log(1.4 / 9) / n
    y = lowpass(raw, lambda i: f * 9 * math.exp(k * i), 9)
    return [y[i] * env(i, n, vel * .8) for i in range(n)]
def fm(f, dur, vel):
    n = int(dur * 2.2 * SR); m = int(dur * 1.6 * SR); out = []; ph = 0.0
    for i in range(n):
        idx = 5 * math.exp(-i * 3.9 / m)
        out.append(math.sin(2 * math.pi * f * 2 * i / SR + idx * math.sin(2 * math.pi * f * 3.5 * i / SR)) * env(i, n, vel * .8))
    return out
def chip(f, dur, vel):
    n = int(dur * .8 * SR); out = []; ph = 0.0
    for i in range(n):
        ph += (f * 2 if i < .018 * SR else f) / SR
        out.append((1 if ph % 1 < .5 else -1) * env(i, n, vel * .35))
    return out
def pluck(f, dur, vel):
    n = int(dur * 1.8 * SR); d = 2 ** (7 / 1200)
    raw = [.5 * tri(f / d * i / SR) + .5 * saw(f * d * i / SR) for i in range(n)]
    k = math.log(1 / 6) / (dur * 1.5 * SR)
    y = lowpass(raw, lambda i: f * 6 * math.exp(k * min(i, dur * 1.5 * SR)), 3)
    return [y[i] * env(i, n, vel * .7) for i in range(n)]
# A session that needs the person plays the "ready" phrase backwards: the same bell, swelling in
# instead of ringing out, so it is recognisably related yet impossible to mistake for "done".
REVERSED = {"permission-needed": "ready-to-try", "question-for-you": "ready-to-try"}
def reverse(data):
    data = data[::-1]
    start = next(i for i, x in enumerate(data) if abs(x) > .002)
    data = data[start:]
    fade = int(.01 * SR)
    for i in range(fade): data[len(data) - 1 - i] *= i / fade
    return data
VOICE = {"acid": acid, "fm-bell": fm, "chip": chip, "analog-pluck": pluck}
def render(voice, name):
    notes, step, dur, vel = PHRASE[name]
    total = int((step * len(notes) + dur * 2.3 + .55) * SR); buf = [0.0] * total
    for j, st in enumerate(notes):
        note = VOICE[voice](220 * 2 ** (st / 12), dur, vel); o = int(j * step * SR)
        for i, v in enumerate(note):
            if o + i < total: buf[o + i] += v
    d = int(.11 * SR); wet = [0.0] * total
    for i in range(d, total): wet[i] = buf[i - d] + .25 * wet[i - d]
    mix = [buf[i] + .28 * wet[i] for i in range(total)]
    peak = max(abs(x) for x in mix) or 1; gain = .8 * min(1, vel / .9 + .1) / peak
    fade = int(.03 * SR)
    for i in range(fade): mix[total - 1 - i] *= i / fade
    return [x * gain for x in mix]
out = sys.argv[1]
for voice in VOICE:
    os.makedirs(os.path.join(out, voice), exist_ok=True)
    for name in [*PHRASE, *REVERSED]:
        data = reverse(render(voice, REVERSED[name])) if name in REVERSED else render(voice, name)
        with wave.open(os.path.join(out, voice, name + ".wav"), "wb") as w:
            w.setnchannels(1); w.setsampwidth(2); w.setframerate(SR)
            w.writeframes(b"".join(struct.pack("<h", int(max(-1, min(1, x)) * 32767)) for x in data))
print("ok")
