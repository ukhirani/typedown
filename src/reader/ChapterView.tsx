import { useCallback, useEffect, useRef, useState } from 'react'
import { api } from '../api'
import type { ChapterContent } from '../content'
import { createChapterSession, type ChapterSession, type SavedState } from '../engine/typing'
import { bookCounts, loadBookProgress, progressApi, ratio, resetChapter, saveSession, type Counts } from '../progress/progress'
import { useFocusMode } from './focus'
import { Reader } from './Reader'

const SAVE_DELAY_MS = 500

/** A chapter in Type-over, with its typed state saved (debounced, and on leaving) and resumed. */
export function ChapterView({ chapterId, onBack }: { chapterId: number; onBack: () => void }) {
  const [loaded, setLoaded] = useState<{ chapter: ChapterContent; saved?: SavedState } | null>(null)
  const [mine, setMine] = useState<Counts>({ typed: 0, total: 0 })
  const [others, setOthers] = useState<Counts>({ typed: 0, total: 0 })
  const [resets, setResets] = useState(0)
  useFocusMode()

  useEffect(() => {
    let live = true
    Promise.all([api.getChapter(chapterId), progressApi.load(chapterId)]).then(([chapter, saved]) => {
      if (!live) return
      setLoaded({ chapter, saved: saved ?? undefined })
      setMine(createChapterSession(chapter.nodes, undefined, saved ?? undefined).state())
      loadBookProgress(chapter.bookId).then((rows) => live && setOthers(bookCounts(rows, (p) => p.chapterId !== chapterId)))
    })
    return () => void (live = false)
  }, [chapterId])

  // Debounced save; flushed when leaving the chapter.
  const pending = useRef<ChapterSession | null>(null)
  const timer = useRef<number | undefined>(undefined)
  const flush = useCallback(() => {
    clearTimeout(timer.current)
    if (pending.current) saveSession(chapterId, pending.current)
    pending.current = null
  }, [chapterId])
  useEffect(() => flush, [flush])

  const onChange = useCallback(
    (s: ChapterSession) => {
      pending.current = s
      setMine(s.state())
      clearTimeout(timer.current)
      timer.current = window.setTimeout(flush, SAVE_DELAY_MS)
    },
    [flush],
  )

  async function reset() {
    if (!window.confirm('Reset this chapter? All typed text in it will be cleared.')) return
    clearTimeout(timer.current)
    pending.current = null
    await resetChapter(chapterId, mine.total)
    setLoaded((l) => l && { chapter: l.chapter })
    setMine({ typed: 0, total: mine.total })
    setResets((n) => n + 1)
  }

  if (!loaded) return null
  const book = { typed: others.typed + mine.typed, total: others.total + mine.total }
  const complete = mine.typed >= mine.total
  return (
    <>
      <div className="progress-bars chrome" title={`Chapter ${pct(mine)} · Book ${pct(book)}`}>
        <div className="progress-bar"><div style={{ width: pct(mine) }} /></div>
        <div className="progress-bar book"><div style={{ width: pct(book) }} /></div>
      </div>
      <button className="link back-floating chrome" onClick={onBack}>← Chapters</button>
      <div className="reader-tools chrome">
        {complete && <span className="muted">Complete</span>}
        <button className="link" onClick={(e) => (e.currentTarget.blur(), reset())}>Reset chapter</button>
      </div>
      <div className="reader-scroll">
        <main className="page">
          <Reader key={resets} chapter={loaded.chapter} saved={loaded.saved} onChange={onChange} />
        </main>
      </div>
    </>
  )
}

const pct = (c: Counts) => `${Math.floor(ratio(c) * 100)}%`
