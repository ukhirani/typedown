import { useCallback, useEffect, useRef, useState } from 'react'
import { api } from '../api'
import type { ChapterContent } from '../content'
import { createChapterSession, type ChapterSession, type SavedState } from '../engine/typing'
import { createSessionTracker, END_MS, type Keystroke, type SessionStats } from '../engine/session'
import { sessionsApi } from '../history/history'
import { ChevronLeft, RotateCcw } from 'lucide-react'
import { useSettings } from '../settings/settings'
import { bookCounts, inBookProgress, loadBookProgress, progressApi, ratio, resetChapter, saveSession, type Counts } from '../progress/progress'
import { useFocusMode } from './focus'
import { Reader } from './Reader'

const SAVE_DELAY_MS = 500

/** A chapter in Type-over, with its typed state saved (debounced, and on leaving) and resumed. */
export function ChapterView({ chapterId, onBack }: { chapterId: number; onBack: () => void }) {
  const [loaded, setLoaded] = useState<{ chapter: ChapterContent; saved?: SavedState } | null>(null)
  const [mine, setMine] = useState<Counts>({ typed: 0, total: 0 })
  const [others, setOthers] = useState<Counts>({ typed: 0, total: 0 })
  // Whether this chapter counts toward book progress (front/back matter may not).
  const [counted, setCounted] = useState(true)
  const [resets, setResets] = useState(0)
  const { settings } = useSettings()
  useFocusMode()

  useEffect(() => {
    let live = true
    Promise.all([api.getChapter(chapterId), progressApi.load(chapterId)]).then(([chapter, saved]) => {
      if (!live) return
      setLoaded({ chapter, saved: saved ?? undefined })
      setMine(createChapterSession(chapter.nodes, undefined, saved ?? undefined).state())
      const counts = inBookProgress(settings.matterInProgress)
      setCounted(counts(chapter))
      loadBookProgress(chapter.bookId).then((rows) => live && setOthers(bookCounts(rows, (p) => p.chapterId !== chapterId && counts(p))))
    })
    return () => void (live = false)
  }, [chapterId, settings.matterInProgress])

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

  // Session: recorded when it ends by idleness or on leaving the chapter.
  const tracker = useRef(createSessionTracker())
  const idle = useRef<number | undefined>(undefined)
  const [live, setLive] = useState<SessionStats | null>(null)
  const bookId = loaded?.chapter.bookId
  const persist = useCallback(
    (s: SessionStats | null) => s && bookId !== undefined && sessionsApi.record(bookId, chapterId, s).catch((e) => console.error('Recording session failed', e)),
    [bookId, chapterId],
  )
  useEffect(() => () => (clearTimeout(idle.current), void persist(tracker.current.end())), [persist])
  const onKeystroke = useCallback(
    (k: Keystroke) => {
      persist(tracker.current.record(k))
      setLive(tracker.current.stats())
      clearTimeout(idle.current)
      idle.current = window.setTimeout(() => persist(tracker.current.end()), END_MS)
    },
    [persist],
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
  const book = counted ? { typed: others.typed + mine.typed, total: others.total + mine.total } : others
  const complete = mine.typed >= mine.total
  return (
    <>
      <div className="progress-bars chrome" title={`Chapter ${pct(mine)} · Book ${pct(book)}`}>
        <div className="progress-bar"><div style={{ transform: `scaleX(${ratio(mine)})` }} /></div>
        <div className="progress-bar book"><div style={{ transform: `scaleX(${ratio(book)})` }} /></div>
      </div>
      <div className="float-bar left chrome">
        <button type="button" className="btn btn-ghost btn-sm" onClick={onBack}><ChevronLeft className="icon" /> Chapters</button>
      </div>
      <div className="float-bar right chrome">
        {complete && <span className="pill ok">Complete</span>}
        <button type="button" className="btn btn-ghost btn-sm" onClick={(e) => (e.currentTarget.blur(), reset())}><RotateCcw className="icon" /> Reset</button>
      </div>
      {/* Not chrome: live stats stay (faintly) visible while typing. */}
      {settings.liveStats && live && <div className="live-stats">{Math.round(live.wpm)} wpm · {Math.round(live.accuracy * 100)}%</div>}
      <div className="reader-scroll">
        <main className="page">
          <Reader key={resets} chapter={loaded.chapter} saved={loaded.saved} onChange={onChange} onKeystroke={onKeystroke} />
        </main>
      </div>
    </>
  )
}

const pct = (c: Counts) => `${Math.floor(ratio(c) * 100)}%`
