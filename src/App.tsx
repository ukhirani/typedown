import { useEffect, useState } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import { listen } from '@tauri-apps/api/event'
import { api } from './api'
import type { BookSummary, ChapterSummary } from './content'
import { isComplete, loadBookProgress, progressApi, ratio, type ChapterProgress, type ContinueTarget } from './progress/progress'
import { ChapterView } from './reader/ChapterView'
import { SettingsScreen } from './settings/SettingsScreen'
import { RoughTag } from './RoughTag'
import './App.css'

type View = { name: 'library' } | { name: 'settings' } | { name: 'book'; book: BookSummary } | { name: 'chapter'; book: BookSummary; chapterId: number }

export default function App() {
  const [view, setView] = useState<View>({ name: 'library' })
  if (view.name === 'book') return <BookView book={view.book} onBack={() => setView({ name: 'library' })} onOpen={(chapterId) => setView({ name: 'chapter', book: view.book, chapterId })} />
  if (view.name === 'chapter') return <ChapterView chapterId={view.chapterId} onBack={() => setView({ name: 'book', book: view.book })} />
  if (view.name === 'settings') return <SettingsScreen onBack={() => setView({ name: 'library' })} />
  return (
    <Library
      onOpen={(book) => setView({ name: 'book', book })}
      onSettings={() => setView({ name: 'settings' })}
      onContinue={(t) => setView({ name: 'chapter', book: { id: t.bookId, title: t.bookTitle }, chapterId: t.chapterId })}
    />
  )
}

function Library({ onOpen, onSettings, onContinue }: { onOpen: (b: BookSummary) => void; onSettings: () => void; onContinue: (t: ContinueTarget) => void }) {
  const [books, setBooks] = useState<BookSummary[]>([])
  const [resume, setResume] = useState<ContinueTarget | null>(null)
  useEffect(() => void progressApi.continueTarget().then(setResume), [])
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const refresh = () => api.listBooks().then(setBooks, (e) => setError(String(e)))
  useEffect(() => void refresh(), [])

  async function importBook() {
    const path = await open({ filters: [{ name: 'PDF', extensions: ['pdf'] }] })
    if (typeof path !== 'string') return
    setBusy(true)
    setError(null)
    try {
      await api.importPdf(path)
      await refresh()
    } catch (e) {
      setError(String(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <main className="page">
      <header className="bar">
        <h1>Library</h1>
        <span className="actions">
          <button className="link muted" onClick={onSettings}>Settings</button>
          <button onClick={importBook} disabled={busy}>{busy ? 'Importing…' : 'Import PDF'}</button>
        </span>
      </header>
      {resume && (
        <button className="continue" onClick={() => onContinue(resume)}>
          Continue <em>{resume.bookTitle}</em>, {resume.chapterTitle}
        </button>
      )}
      {error && <p className="error">{error}</p>}
      {books.length === 0 && !busy && <p className="muted">No books yet. Import a PDF to begin.</p>}
      <ul className="list">
        {books.map((b) => (
          <li key={b.id}><button className="link" onClick={() => onOpen(b)}>{b.title}</button></li>
        ))}
      </ul>
    </main>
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
  return (
    <main className="page">
      <header className="bar">
        <button className="link" onClick={onBack}>← Library</button>
        <h1>{book.title}</h1>
      </header>
      <ol className="list">
        {chapters.map((c) => (
          <li key={c.id}>
            {importing(c) ? (
              <span className="muted" title="Still importing">{c.title} <span className="importing">{c.status === 'cleaning' ? 'importing…' : 'waiting to import'}</span></span>
            ) : (
              <button className="link" onClick={() => onOpen(c.id)}>{c.title}</button>
            )}
            <ChapterMark p={progress.get(c.id)} />
            <RoughTag chapter={c} onRetried={refresh} />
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
  return <span className="muted chapter-mark">{isComplete(p) ? '✓' : `${Math.floor(ratio({ typed: p.typed, total: p.total }) * 100)}%`}</span>
}
