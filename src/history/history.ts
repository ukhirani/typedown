// Recorded Sessions and their summary: Streak, per-day and per-book totals. Mirrors src-tauri/src/sessions.rs.

import { invoke } from '@tauri-apps/api/core'
import { wpm, type SessionStats } from '../engine/session'

export interface SessionRecord extends SessionStats {
  bookId: number
  /** null if the book has since gone. */
  bookTitle: string | null
  chapterId: number
}

export const sessionsApi = {
  record: (bookId: number, chapterId: number, s: SessionStats) => invoke<void>('record_session', { bookId, chapterId, session: s }),
  list: () => invoke<SessionRecord[]>('list_sessions'),
}

export interface Totals {
  sessions: number
  activeMs: number
  chars: number
  correct: number
  wpm: number
}

export interface History {
  streak: number
  /** Local calendar days with typing, newest first. */
  days: (Totals & { day: string })[]
  books: (Totals & { bookId: number; bookTitle: string | null })[]
}

/** The local calendar day of a time, as YYYY-MM-DD. */
export function dayKey(d: Date | number): string {
  const x = new Date(d)
  return `${x.getFullYear()}-${String(x.getMonth() + 1).padStart(2, '0')}-${String(x.getDate()).padStart(2, '0')}`
}

const empty = (): Totals => ({ sessions: 0, activeMs: 0, chars: 0, correct: 0, wpm: 0 })
const add = (t: Totals, s: SessionStats) => {
  t.sessions++
  t.activeMs += s.activeMs
  t.chars += s.chars
  t.correct += s.correct
  t.wpm = wpm(t.correct, t.activeMs)
}

/** Sessions count on the local day they started. Today without typing yet doesn't break a Streak through yesterday. */
export function summarizeHistory(sessions: SessionRecord[], today: Date): History {
  const days = new Map<string, Totals & { day: string }>()
  const books = new Map<number, Totals & { bookId: number; bookTitle: string | null }>()
  for (const s of sessions) {
    const day = dayKey(s.startedAt)
    if (!days.has(day)) days.set(day, { day, ...empty() })
    add(days.get(day)!, s)
    if (!books.has(s.bookId)) books.set(s.bookId, { bookId: s.bookId, bookTitle: s.bookTitle, ...empty() })
    add(books.get(s.bookId)!, s)
  }
  // Walk back day by day via the local calendar (DST-safe).
  const back = (n: number) => dayKey(new Date(today.getFullYear(), today.getMonth(), today.getDate() - n))
  let n = days.has(back(0)) ? 0 : 1
  let streak = 0
  while (days.has(back(n++))) streak++
  return {
    streak,
    days: [...days.values()].sort((a, b) => b.day.localeCompare(a.day)),
    books: [...books.values()].sort((a, b) => b.activeMs - a.activeMs),
  }
}
