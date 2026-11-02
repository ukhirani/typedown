// Ambience: typing sounds and soundscapes over one AudioContext. Samples are synthesised once (synth.ts) and
// cached as AudioBuffers, so a keystroke only starts a buffer source: no decoding or synthesis on the hot path.
// Soundscapes play while the reader is open (useAmbience is called by Reader), fading in and out.

import { useEffect } from 'react'
import { keySample, scapeLoop, type KeyKind, type SoundPack, type Soundscape } from './synth'

export type { KeyKind, SoundPack }

export interface AmbienceSettings {
  typingSounds: boolean
  typingSoundPack: SoundPack
  typingVolume: number
  rain: boolean
  rainVolume: number
  cafe: boolean
  cafeVolume: number
  fire: boolean
  fireVolume: number
}

export const defaultAmbience: AmbienceSettings = {
  typingSounds: false,
  typingSoundPack: 'soft',
  typingVolume: 0.5,
  rain: false,
  rainVolume: 0.5,
  cafe: false,
  cafeVolume: 0.5,
  fire: false,
  fireVolume: 0.5,
}

export const SOUND_PACKS: SoundPack[] = ['soft', 'typewriter']
export const SOUNDSCAPES: Soundscape[] = ['rain', 'cafe', 'fire']
const VARIANTS = 4

let ctx: AudioContext | undefined
let current: AmbienceSettings = defaultAmbience
const packs = new Map<SoundPack, Record<KeyKind, AudioBuffer[]>>()
const loops = new Map<Soundscape, AudioBuffer>()
const playing = new Map<Soundscape, { src: AudioBufferSourceNode; gain: GainNode }>()

const audio = () => (ctx ??= new AudioContext({ latencyHint: 'interactive' }))

function toBuffer(c: AudioContext, data: Float32Array<ArrayBuffer>) {
  const buf = c.createBuffer(1, data.length, c.sampleRate)
  buf.copyToChannel(data, 0)
  return buf
}

function pack(c: AudioContext, name: SoundPack) {
  let p = packs.get(name)
  if (!p) {
    const render = (kind: KeyKind) => Array.from({ length: VARIANTS }, () => toBuffer(c, keySample(name, kind, c.sampleRate)))
    packs.set(name, (p = { key: render('key'), space: render('space'), back: render('back') }))
  }
  return p
}

/** Plays one keystroke sound, if typing sounds are on. Call from the key handler before rendering. */
export function playKey(kind: KeyKind) {
  if (!ctx) return
  if (ctx.state === 'suspended') void ctx.resume()
  if (!current.typingSounds) return
  const variants = pack(ctx, current.typingSoundPack)[kind]
  const src = ctx.createBufferSource()
  src.buffer = variants[Math.floor(Math.random() * variants.length)]
  src.playbackRate.value = 0.94 + Math.random() * 0.12
  const gain = ctx.createGain()
  gain.gain.value = current.typingVolume * (0.8 + Math.random() * 0.2)
  src.connect(gain).connect(ctx.destination)
  src.start()
}

/** Fades a soundscape towards `volume`; 0 fades it out and stops it. */
function setScape(c: AudioContext, scape: Soundscape, volume: number) {
  let p = playing.get(scape)
  if (!volume) {
    if (!p) return
    p.gain.gain.setTargetAtTime(0, c.currentTime, 0.4)
    p.src.stop(c.currentTime + 3)
    playing.delete(scape)
    return
  }
  if (!p) {
    let buf = loops.get(scape)
    if (!buf) loops.set(scape, (buf = toBuffer(c, scapeLoop(scape, c.sampleRate))))
    const src = c.createBufferSource()
    src.buffer = buf
    src.loop = true
    const gain = c.createGain()
    gain.gain.value = 0
    src.connect(gain).connect(c.destination)
    src.start(0, Math.random() * buf.duration)
    playing.set(scape, (p = { src, gain }))
  }
  p.gain.gain.setTargetAtTime(volume, c.currentTime, 0.6)
}

/** Keeps the audio in line with settings while mounted; soundscapes fade out on unmount. */
export function useAmbience(settings: AmbienceSettings) {
  useEffect(() => {
    const c = audio()
    if (c.state === 'suspended') void c.resume()
    current = settings
    if (settings.typingSounds) pack(c, settings.typingSoundPack)
    for (const s of SOUNDSCAPES) setScape(c, s, settings[s] ? settings[`${s}Volume`] : 0)
  }, [settings])
  useEffect(() => () => {
    current = { ...current, typingSounds: false }
    if (ctx) for (const s of SOUNDSCAPES) setScape(ctx, s, 0)
  }, [])
}
