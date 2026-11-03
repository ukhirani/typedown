// Typed state persistence and chapter/book Progress. Mirrors src-tauri/src/progress.rs.

import { invoke } from '@tauri-apps/api/core'
import type { ChapterKind } from '../content'
import { api } from '../api'
import { createChapterSession, type ChapterSession, type SavedState } from '../engine/typing'

export interface ChapterProgress {
  chapterId: number
  kind: ChapterKind
  typed: number
  /** null until the chapter's typeable characters have been counted. */
  total: number | null
}

export interface ContinueTarget {
  bookId: number
  bookTitle: string
  chapterId: number
  chapterTitle: string
}

export interface Counts {
  typed: number
  total: number
}

export const progressApi = {
  save: (chapterId: number, saved: SavedState, { typed, total }: Counts) =>
    invoke<void>('save_typed_state', { chapterId, caret: saved.caret, statuses: saved.statuses, typed, total }),
  load: (chapterId: number) => invoke<SavedState | null>('get_typed_state', { chapterId }),
  list: (bookId: number) => invoke<ChapterProgress[]>('list_progress', { bookId }),
  continueTarget: () => invoke<ContinueTarget | null>('continue_target'),
}

export const saveSession = (chapterId: number, s: ChapterSession) => progressApi.save(chapterId, s.serialize(), s.state())

/** Clears a chapter's typed state, keeping its total. */
export const resetChapter = (chapterId: number, total: number) => progressApi.save(chapterId, { caret: 0, statuses: '' }, { typed: 0, total })

export const ratio = ({ typed, total }: Counts) => (total === 0 ? 1 : typed / total)

export const isComplete = (p: ChapterProgress) => p.total !== null && p.typed >= p.total

/** Which chapters count toward book progress: body chapters, plus front and back matter if `includeMatter`. */
export const inBookProgress = (includeMatter: boolean) => (p: { kind: ChapterKind }) => includeMatter || p.kind === 'body'

/** Sums chapter counts into book progress, over the chapters `include` accepts. */
export function bookCounts(rows: ChapterProgress[], include: (p: ChapterProgress) => boolean = () => true): Counts {
  return rows.filter(include).reduce((acc, p) => ({ typed: acc.typed + p.typed, total: acc.total + (p.total ?? 0) }), { typed: 0, total: 0 })
}

/** Lists a book's chapter progress, first counting (once, via the engine) any chapter never opened. */
export async function loadBookProgress(bookId: number): Promise<ChapterProgress[]> {
  const rows = await progressApi.list(bookId)
  return Promise.all(
    rows.map(async (p) => {
      if (p.total !== null) return p
      const total = createChapterSession((await api.getChapter(p.chapterId)).nodes).state().total
      await resetChapter(p.chapterId, total)
      return { ...p, total }
    }),
  )
}
