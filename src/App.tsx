import { useEffect, useState } from 'react'
import { listen } from '@tauri-apps/api/event'
import { Check, LoaderCircle } from 'lucide-react'
import { PageHeader } from './ui/controls'
import { api } from './api'
import type { BookSummary, ChapterSummary } from './content'
import { isComplete, loadBookProgress, ratio, type ChapterProgress } from './progress/progress'
import { Library } from './library/Library'
import { ChapterView } from './reader/ChapterView'
import { SettingsScreen } from './settings/SettingsScreen'
import { HistoryView } from './history/HistoryView'
import { RoughTag, SharedRoughNotices, sharedReasons } from './RoughTag'
import { useLook } from './theme/theme'
import './App.css'

type View = { name: 'library' } | { name: 'settings' } | { name: 'history' } | { name: 'book'; book: BookSummary } | { name: 'chapter'; book: BookSummary; chapterId: number }

export default function App() {
  const [view, setView] = useState<View>({ name: 'library' })
  useLook()
  if (view.name === 'book') return <BookView book={view.book} onBack={() => setView({ name: 'library' })} onOpen={(chapterId) => setView({ name: 'chapter', book: view.book, chapterId })} />
  if (view.name === 'chapter') return <ChapterView chapterId={view.chapterId} onBack={() => setView({ name: 'book', book: view.book })} />
  if (view.name === 'settings') return <SettingsScreen onBack={() => setView({ name: 'library' })} />
  if (view.name === 'history') return <HistoryView onBack={() => setView({ name: 'library' })} />
  return (
    <Library
      onOpen={(book) => setView({ name: 'book', book })}
      onSettings={() => setView({ name: 'settings' })}
      onHistory={() => setView({ name: 'history' })}
      onContinue={(t) => setView({ name: 'chapter', book: { id: t.bookId, title: t.bookTitle }, chapterId: t.chapterId })}
    />
  )
}

function BookView({ book, onBack, onOpen }: { book: BookSummary; onBack: () => void; onOpen: (chapterId: number) => void }) {
  const [chapters, setChapters] = useState<ChapterSummary[]>([])
  const [progress, setProgress] = useState<Map<number, ChapterProgress>>(new Map())
  const refresh = () => api.listChapters(book.id).then(setChapters)
  useEffect(() => void refresh(), [book.id])
  // The background Import emits the book id whenever a chapter's status changes.
  useEffect(() => {
    const off = listen<number>('import-progress', (e) => e.payload === book.id && void refresh())
    return () => void off.then((f) => f())
  }, [book.id])
  useEffect(() => void loadBookProgress(book.id).then((rows) => setProgress(new Map(rows.map((p) => [p.chapterId, p])))), [book.id])
  const shared = sharedReasons(chapters)
  return (
    <main className="page">
      <PageHeader title={book.title} onBack={onBack} backLabel="Library" />
      <SharedRoughNotices chapters={chapters} shared={shared} onRetried={refresh} />
      <ol className="chapters">
        {chapters.map((c, i) => (
          <li key={c.id}>
            {importing(c) ? (
              <div className="chapter waiting" title="Still importing">
                <span className="chapter-no">{i + 1}</span>
                <span className="chapter-title">{c.title}</span>
                <span className="pill plain">{c.status === 'cleaning' ? <><LoaderCircle className="icon spin" /> Importing</> : 'Waiting'}</span>
              </div>
            ) : (
              <button type="button" className="chapter" onClick={() => onOpen(c.id)}>
                <span className="chapter-no">{i + 1}</span>
                <span className="chapter-title">{c.title}</span>
                <span className="chapter-side">
                  {c.kind !== 'body' && <span className="pill plain">{c.kind === 'front' ? 'Front matter' : 'Back matter'}</span>}
                  {c.rough && <span className="pill warn" title={c.roughReason ?? undefined}>Rough</span>}
                  <ChapterMark p={progress.get(c.id)} />
                </span>
              </button>
            )}
            <RoughTag chapter={c} shared={shared} onRetried={refresh} />
          </li>
        ))}
      </ol>
    </main>
  )
}

const importing = (c: ChapterSummary) => c.status === 'pending' || c.status === 'cleaning'

/** Subtle per-chapter Progress: a check when complete, a percentage once started. */
function ChapterMark({ p }: { p?: ChapterProgress }) {
  if (!p || p.total === null || p.typed === 0) return null
  if (isComplete(p)) return <span className="chapter-done" aria-label="Complete"><Check className="icon" /></span>
  return <span className="chapter-percent">{Math.floor(ratio({ typed: p.typed, total: p.total }) * 100)}%</span>
}
