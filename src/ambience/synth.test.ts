import { describe, expect, it } from 'vitest'
import { keySample, scapeLoop, seamless } from './synth'

const bounded = (x: Float32Array) => x.every((v) => Number.isFinite(v) && Math.abs(v) <= 1)

describe('synth', () => {
  it('seamless loops end where they begin', () => {
    const ramp = Float32Array.from({ length: 100 }, (_, i) => i)
    const loop = seamless(ramp, 20)
    expect(loop.length).toBe(80)
    expect(loop[0]).toBe(80) // continues straight on from loop[79]
    expect(loop[79]).toBe(79)
  })

  it('produces bounded, non-silent samples', () => {
    for (const pack of ['soft', 'typewriter'] as const)
      for (const kind of ['key', 'space', 'back'] as const) {
        const x = keySample(pack, kind, 8000)
        expect(bounded(x) && x.some((v) => v !== 0)).toBe(true)
      }
    for (const scape of ['rain', 'cafe', 'fire'] as const) {
      const x = scapeLoop(scape, 8000, 4)
      expect(x.length).toBe(8000 * 4)
      expect(bounded(x) && x.some((v) => v !== 0)).toBe(true)
    }
  })
})
