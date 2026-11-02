// Procedural audio: every sound is synthesised here as raw samples, so no audio files (or licences) are bundled.
// Pure functions of sample rate and a random source; ambience.ts turns them into AudioBuffers.

export type KeyKind = 'key' | 'space' | 'back'
export type SoundPack = 'soft' | 'typewriter'
export type Soundscape = 'rain' | 'cafe' | 'fire'

type Rand = () => number
type Samples = Float32Array<ArrayBuffer>

/** RBJ biquad filter, applied in place. */
function biquad(x: Samples, type: 'lowpass' | 'highpass' | 'bandpass', freq: number, q: number, sr: number) {
  const w = (2 * Math.PI * freq) / sr
  const alpha = Math.sin(w) / (2 * q)
  const cos = Math.cos(w)
  let b0: number, b1: number, b2: number
  if (type === 'lowpass') (b1 = 1 - cos), (b0 = b2 = b1 / 2)
  else if (type === 'highpass') (b1 = -(1 + cos)), (b0 = b2 = (1 + cos) / 2)
  else (b0 = alpha), (b1 = 0), (b2 = -alpha)
  const a0 = 1 + alpha, a1 = -2 * cos, a2 = 1 - alpha
  let x1 = 0, x2 = 0, y1 = 0, y2 = 0
  for (let i = 0; i < x.length; i++) {
    const y = (b0 * x[i] + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2) / a0
    x2 = x1, x1 = x[i], y2 = y1, y1 = y
    x[i] = y
  }
  return x
}

const noise = (n: number, rand: Rand) => Float32Array.from({ length: n }, () => rand() * 2 - 1)

function scale(x: Samples, k: number) {
  for (let i = 0; i < x.length; i++) x[i] *= k
  return x
}

/** Adds `src` into `dst` at `at`, shaped by an exponential decay with time constant `tau` seconds. */
function addDecaying(dst: Samples, src: Samples, at: number, tau: number, amp: number, sr: number) {
  for (let i = 0; i < src.length && at + i < dst.length; i++) dst[at + i] += src[i] * amp * Math.exp(-i / sr / tau)
}

function sine(n: number, freq: number, sr: number) {
  return Float32Array.from({ length: n }, (_, i) => Math.sin((2 * Math.PI * freq * i) / sr))
}

function normalizePeak(x: Samples, peak: number) {
  let max = 0
  for (const v of x) max = Math.max(max, Math.abs(v))
  return max ? scale(x, peak / max) : x
}

/** One keystroke. Call several times per kind for variants; `rand` makes each slightly different. */
export function keySample(pack: SoundPack, kind: KeyKind, sr: number, rand: Rand = Math.random) {
  const jitter = () => 0.95 + rand() * 0.1
  if (pack === 'soft') {
    // Muffled thock: lowpassed noise tap over a short low body.
    const n = Math.round(sr * 0.07)
    const out = new Float32Array(n)
    const cutoff = { key: 1800, space: 1100, back: 1500 }[kind] * jitter()
    addDecaying(out, biquad(noise(n, rand), 'lowpass', cutoff, 0.8, sr), 0, 0.008, 1, sr)
    addDecaying(out, sine(n, { key: 190, space: 120, back: 160 }[kind] * jitter(), sr), 0, 0.014, 0.6, sr)
    return normalizePeak(out, 0.8)
  }
  // Typewriter: sharp strike, a faint metallic ring, a dull thud; backspace strikes twice.
  const n = Math.round(sr * 0.14)
  const out = new Float32Array(n)
  const strikes = kind === 'back' ? [0, Math.round(sr * 0.028)] : [0]
  for (const at of strikes) addDecaying(out, biquad(noise(n, rand), 'highpass', 2500 * jitter(), 0.7, sr), at, 0.004, 1, sr)
  const ring = kind === 'space' ? 0.05 : 0.15
  addDecaying(out, sine(n, 2900 * jitter(), sr), 0, 0.03, ring, sr)
  addDecaying(out, sine(n, 4300 * jitter(), sr), 0, 0.02, ring * 0.6, sr)
  addDecaying(out, sine(n, (kind === 'space' ? 70 : 95) * jitter(), sr), 0, 0.02, kind === 'space' ? 0.8 : 0.4, sr)
  return normalizePeak(out, 0.8)
}

/** Smoothly interpolated random values, `rate` new targets per second, in [0, 1]. */
function drift(n: number, rate: number, sr: number, rand: Rand) {
  const out = new Float32Array(n)
  const step = Math.max(1, Math.round(sr / rate))
  let from = rand(), to = rand()
  for (let i = 0; i < n; i++) {
    if (i % step === 0) (from = to), (to = rand())
    const t = (i % step) / step
    out[i] = from + (to - from) * (0.5 - Math.cos(Math.PI * t) / 2)
  }
  return out
}

/** Leaky-integrated noise: a deep rumble. */
function brown(n: number, rand: Rand) {
  const out = new Float32Array(n)
  let b = 0
  for (let i = 0; i < n; i++) out[i] = b = 0.995 * b + 0.05 * (rand() * 2 - 1)
  return out
}

/** Folds the last `fade` samples into the start with an equal-power crossfade, so the result loops without a seam. */
export function seamless(x: Samples, fade: number) {
  const n = x.length - fade
  const out = x.slice(0, n)
  for (let i = 0; i < fade; i++) {
    const t = i / fade
    out[i] = x[i] * Math.sqrt(t) + x[n + i] * Math.sqrt(1 - t)
  }
  return out
}

/** A seamless `seconds`-long loop of a soundscape. */
export function scapeLoop(scape: Soundscape, sr: number, seconds = 24, rand: Rand = Math.random) {
  const fade = sr * 2
  const n = sr * seconds + fade
  const out = new Float32Array(n)
  const at = () => Math.floor(rand() * n)

  if (scape === 'rain') {
    // Steady wash plus many tiny bright droplet ticks.
    const wash = biquad(biquad(noise(n, rand), 'lowpass', 3000, 0.7, sr), 'highpass', 300, 0.7, sr)
    const swell = drift(n, 0.2, sr, rand)
    for (let i = 0; i < n; i++) out[i] = wash[i] * (0.25 + 0.1 * swell[i])
    const drop = biquad(noise(Math.round(sr * 0.02), rand), 'highpass', 3000, 0.7, sr)
    for (let k = 0; k < (n / sr) * 60; k++) addDecaying(out, drop, at(), 0.003, 0.05 + 0.4 * rand() ** 2, sr)
  } else if (scape === 'fire') {
    // Low rumble that flickers, a faint hiss, and sparse crackles that sometimes cluster.
    const rumble = biquad(brown(n, rand), 'lowpass', 400, 0.7, sr)
    const flicker = drift(n, 3, sr, rand)
    const hiss = biquad(noise(n, rand), 'highpass', 4000, 0.7, sr)
    for (let i = 0; i < n; i++) out[i] = rumble[i] * (0.6 + 0.4 * flicker[i]) + hiss[i] * 0.015
    const pop = biquad(noise(Math.round(sr * 0.012), rand), 'highpass', 1500, 0.7, sr)
    for (let k = 0; k < (n / sr) * 6; k++) {
      const start = at()
      const cluster = rand() < 0.3 ? 2 + Math.floor(rand() * 4) : 1
      for (let c = 0; c < cluster; c++) addDecaying(out, pop, start + Math.floor(rand() * sr * 0.15), 0.002 + rand() * 0.003, 0.1 + 0.9 * rand() ** 3, sr)
    }
  } else {
    // Café: a few murmuring "voices" (band-passed noise with syllable and phrase envelopes), room tone, occasional clinks.
    for (let v = 0; v < 4; v++) {
      const voice = biquad(noise(n, rand), 'bandpass', 350 + rand() * 500, 1.5, sr)
      const syllables = drift(n, 4 + rand() * 2, sr, rand)
      const phrases = drift(n, 0.3, sr, rand)
      for (let i = 0; i < n; i++) out[i] += voice[i] * syllables[i] ** 2 * Math.max(0, phrases[i] * 1.6 - 0.4) * 0.5
    }
    const room = biquad(brown(n, rand), 'lowpass', 250, 0.7, sr)
    for (let i = 0; i < n; i++) out[i] += room[i] * 0.3
    for (let k = 0; k < (n / sr) / 4; k++) {
      const start = at(), f = 2500 + rand() * 2500, amp = 0.02 + 0.06 * rand(), len = Math.round(sr * 0.4)
      addDecaying(out, sine(len, f, sr), start, 0.08, amp, sr)
      addDecaying(out, sine(len, f * 2.76, sr), start, 0.04, amp * 0.5, sr)
    }
  }
  return normalizePeak(seamless(out, fade), 0.9)
}
