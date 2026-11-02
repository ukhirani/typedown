// Session timing and live stats: pure, fed keystrokes by the reader, with an injected clock.
//
// Gaps over PAUSE_MS between keystrokes are a pause and not counted as active time; a gap over
// END_MS ends the Session (the next keystroke starts a new one). Leaving the reader ends it too.

export const PAUSE_MS = 10_000
export const END_MS = 5 * 60_000

export type Keystroke = 'correct' | 'typo' | 'backspace'

export interface SessionStats {
  startedAt: number
  /** The last keystroke; the idle tail is never counted. */
  endedAt: number
  activeMs: number
  /** Character keystrokes (correct or typo). */
  chars: number
  correct: number
  /** All keystrokes, backspaces included. */
  keystrokes: number
  /** Correct characters / 5 per minute of active time. */
  wpm: number
  /** Correct keystrokes / all keystrokes, 0–1. */
  accuracy: number
}

export interface SessionTracker {
  /** Records a keystroke; returns the previous Session if it had ended by idleness. */
  record(k: Keystroke): SessionStats | null
  /** The current Session so far, or null if none. */
  stats(): SessionStats | null
  /** Ends the current Session, returning it (null if nothing was typed). */
  end(): SessionStats | null
}

export const wpm = (correct: number, activeMs: number) => (activeMs > 0 ? correct / 5 / (activeMs / 60_000) : 0)

export function createSessionTracker(now: () => number = Date.now): SessionTracker {
  let s: Omit<SessionStats, 'wpm' | 'accuracy'> | null = null
  const stats = () => s && { ...s, wpm: wpm(s.correct, s.activeMs), accuracy: s.keystrokes ? s.correct / s.keystrokes : 1 }
  const end = () => {
    const done = stats()
    s = null
    return done
  }
  return {
    record(k) {
      const t = now()
      const ended = s && t - s.endedAt > END_MS ? end() : null
      if (!s) s = { startedAt: t, endedAt: t, activeMs: 0, chars: 0, correct: 0, keystrokes: 0 }
      const gap = t - s.endedAt
      if (gap <= PAUSE_MS) s.activeMs += gap
      s.endedAt = t
      s.keystrokes++
      if (k !== 'backspace') s.chars++
      if (k === 'correct') s.correct++
      return ended
    },
    stats,
    end,
  }
}
