import { describe, expect, it } from 'vitest'
import { createSessionTracker, END_MS, PAUSE_MS, type Keystroke } from './session'

/** A tracker on a fake clock; `at(ms, k)` records a keystroke at that time. */
function setup() {
  let t = 0
  const tracker = createSessionTracker(() => t)
  const at = (ms: number, k: Keystroke = 'correct') => ((t = ms), tracker.record(k))
  return { tracker, at }
}

describe('session stats', () => {
  it('reports live WPM and accuracy', () => {
    const { tracker, at } = setup()
    // 10 keystrokes a second apart over 9 s: 8 correct, 1 typo, 1 backspace.
    const keys: Keystroke[] = ['correct', 'correct', 'typo', 'backspace', 'correct', 'correct', 'correct', 'correct', 'correct', 'correct']
    keys.forEach((k, i) => at(i * 1000, k))
    const s = tracker.stats()!
    expect(s.activeMs).toBe(9000)
    expect(s.wpm).toBeCloseTo(8 / 5 / (9 / 60))
    expect(s.accuracy).toBeCloseTo(8 / 10)
    expect([s.chars, s.correct, s.keystrokes]).toEqual([9, 8, 10])
  })

  it('excludes an idle pause from active time', () => {
    const { tracker, at } = setup()
    at(0)
    at(2000)
    at(2000 + PAUSE_MS + 1) // paused: gap not counted
    at(2000 + PAUSE_MS + 3001)
    expect(tracker.stats()!.activeMs).toBe(5000)
  })

  it('ends after long idleness, the next keystroke starting a new Session', () => {
    const { tracker, at } = setup()
    at(0)
    expect(at(1000)).toBeNull()
    const ended = at(1000 + END_MS + 1)!
    expect([ended.startedAt, ended.endedAt, ended.activeMs, ended.keystrokes]).toEqual([0, 1000, 1000, 2])
    const s = tracker.stats()!
    expect([s.startedAt, s.activeMs, s.keystrokes]).toEqual([1000 + END_MS + 1, 0, 1])
  })

  it('ends on leaving the reader', () => {
    const { tracker, at } = setup()
    expect(tracker.end()).toBeNull()
    at(0)
    at(500)
    expect(tracker.end()!.endedAt).toBe(500)
    expect(tracker.stats()).toBeNull()
  })
})
