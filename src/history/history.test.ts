import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest'
import { summarizeHistory, type SessionRecord } from './history'

/** A session of 1 minute's active typing, 50 correct characters. */
const at = (startedAt: number, bookId = 1): SessionRecord => ({
  bookId, bookTitle: `Book ${bookId}`, chapterId: 1, startedAt, endedAt: startedAt + 60_000,
  activeMs: 60_000, chars: 50, correct: 50, keystrokes: 50, wpm: 10, accuracy: 1,
})
const local = (d: number, h = 12) => new Date(2026, 10, d, h).getTime()
const today = new Date(2026, 10, 10, 9)

describe('summarizeHistory', () => {
  it('counts consecutive days back from today', () => {
    expect(summarizeHistory([at(local(8)), at(local(9)), at(local(10, 8))], today).streak).toBe(3)
  })

  it('keeps a Streak through yesterday when today has no typing yet', () => {
    expect(summarizeHistory([at(local(8)), at(local(9))], today).streak).toBe(2)
  })

  it('breaks the Streak on a missed day', () => {
    expect(summarizeHistory([at(local(6)), at(local(7)), at(local(9)), at(local(10))], today).streak).toBe(2)
    expect(summarizeHistory([at(local(7)), at(local(8))], today).streak).toBe(0)
    expect(summarizeHistory([], today).streak).toBe(0)
  })

  it('totals per day (newest first) and per book', () => {
    const h = summarizeHistory([at(local(9, 8), 1), at(local(9, 20), 2), at(local(10, 7), 2)], today)
    expect(h.days.map((d) => [d.day, d.sessions, d.chars])).toEqual([['2026-11-10', 1, 50], ['2026-11-09', 2, 100]])
    expect(h.books.map((b) => [b.bookId, b.sessions, b.activeMs, b.wpm])).toEqual([[2, 2, 120_000, 10], [1, 1, 60_000, 10]])
  })

  describe('in a timezone far from UTC', () => {
    beforeAll(() => void vi.stubEnv('TZ', 'Pacific/Auckland')) // UTC+13 in November
    afterAll(() => void vi.unstubAllEnvs())

    it('splits days at local midnight, not UTC', () => {
      // 23:30 and 00:30 Auckland time: the same UTC day, two local days.
      const h = summarizeHistory([at(Date.UTC(2026, 10, 2, 10, 30)), at(Date.UTC(2026, 10, 2, 11, 30))], new Date(Date.UTC(2026, 10, 2, 20)))
      expect(h.days.map((d) => d.day)).toEqual(['2026-11-03', '2026-11-02'])
      expect(h.streak).toBe(2)
    })
  })
})
