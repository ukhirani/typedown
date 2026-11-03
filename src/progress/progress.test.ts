import { describe, expect, it } from 'vitest'
import { bookCounts, inBookProgress, isComplete, ratio, type ChapterProgress } from './progress'

const row = (chapterId: number, typed: number, total: number | null, kind: ChapterProgress['kind'] = 'body'): ChapterProgress => ({ chapterId, kind, typed, total })

describe('book progress', () => {
  it('sums typed over total typeable characters across chapters', () => {
    const rows = [row(1, 10, 10), row(2, 5, 30), row(3, 0, null)]
    expect(bookCounts(rows)).toEqual({ typed: 15, total: 40 })
    expect(ratio(bookCounts(rows))).toBeCloseTo(15 / 40)
  })

  it('leaves front and back matter out by default, and counts them when asked', () => {
    const rows = [row(1, 4, 4, 'front'), row(2, 1, 10), row(3, 2, 6, 'back')]
    expect(bookCounts(rows, inBookProgress(false))).toEqual({ typed: 1, total: 10 })
    expect(bookCounts(rows, inBookProgress(true))).toEqual({ typed: 7, total: 20 })
  })

  it('marks a chapter complete only once every typeable character is typed', () => {
    expect(isComplete(row(1, 10, 10))).toBe(true)
    expect(isComplete(row(1, 9, 10))).toBe(false)
    expect(isComplete(row(1, 0, null))).toBe(false)
  })
})
