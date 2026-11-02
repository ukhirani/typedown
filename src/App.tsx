import { useEffect, useState } from 'react'
import { open } from '@tauri-apps/plugin-dialog'
import { api } from './api'
import type { BookSummary, ChapterContent, ChapterSummary } from './content'
import { Reader } from './reader/Reader'
import { SettingsScreen } from './settings/SettingsScreen'
import './App.css'

type View = { name: 'library' } | { name: 'settings' } | { name: 'book'; book: BookSummary } | { name: 'chapter'; book: BookSummary; chapterId: number }

export default function App() {
  const [view, setView] = useState<View>({ name: 'library' })
  if (view.name === 'book') return <BookView book={view.book} onBack={() => setView({ name: 'library' })} onOpen={(chapterId) => setView({ name: 'chapter', book: view.book, chapterId })} />
  if (view.name === 'chapter') return <ChapterView chapterId={view.chapterId} onBack={() => setView({ name: 'book', book: view.book })} />
  if (view.name === 'settings') return <SettingsScreen onBack={() => setView({ name: 'library' })} />
  return <Library onOpen={(book) => setView({ name: 'book', book })} onSettings={() => setView({ name: 'settings' })} />
}

function Library({ onOpen, onSettings }: { onOpen: (b: BookSummary) => void; onSettings: () => void }) {
  const [books, setBooks] = useState<BookSummary[]>([])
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
  useEffect(() => void api.listChapters(book.id).then(setChapters), [book.id])
  return (
    <main className="page">
      <header className="bar">
        <button className="link" onClick={onBack}>← Library</button>
        <h1>{book.title}</h1>
      </header>
      <ol className="list">
        {chapters.map((c) => (
          <li key={c.id}><button className="link" onClick={() => onOpen(c.id)}>{c.title}</button></li>
        ))}
      </ol>
    </main>
  )
}

function ChapterView({ chapterId, onBack }: { chapterId: number; onBack: () => void }) {
  const [chapter, setChapter] = useState<ChapterContent | null>(null)
  useEffect(() => void api.getChapter(chapterId).then(setChapter), [chapterId])
  if (!chapter) return null
  return (
    <>
      <button className="link back-floating" onClick={onBack}>← Chapters</button>
      <div className="reader-scroll">
        <main className="page">
          <Reader chapter={chapter} />
        </main>
      </div>
    </>
  )
}
