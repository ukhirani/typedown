import { useEffect, useState } from 'react'
import { convertFileSrc } from '@tauri-apps/api/core'
import { appDataDir, join, sep } from '@tauri-apps/api/path'
import { ask, open } from '@tauri-apps/plugin-dialog'
import { api, type BookProgress } from '../api'
import type { BookSummary } from '../content'
import { useSettings } from '../settings/settings'
import { bookCounts, inBookProgress, loadBookProgress, progressApi, ratio, type ContinueTarget, type Counts } from '../progress/progress'

/** Book progress per book; books with never-counted chapters are counted once via the engine. */
async function shelfProgress(includeMatter: boolean): Promise<Map<number, Counts>> {
  const rows = await api.listBookProgress(includeMatter)
  const counted = await Promise.all(
    rows.map(async (p: BookProgress) => [p.bookId, p.uncounted > 0 ? bookCounts(await loadBookProgress(p.bookId), inBookProgress(includeMatter)) : p] as const),
  )
  return new Map(counted)
}

export function Library({ onOpen, onSettings, onHistory, onContinue }: { onOpen: (b: BookSummary) => void; onSettings: () => void; onHistory: () => void; onContinue: (t: ContinueTarget) => void }) {
  const [books, setBooks] = useState<BookSummary[]>([])
  const { settings } = useSettings()
  const [progress, setProgress] = useState<Map<number, Counts>>(new Map())
  const [coverDir, setCoverDir] = useState<string | null>(null)
  const [resume, setResume] = useState<ContinueTarget | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const refresh = () =>
    Promise.all([api.listBooks().then(setBooks), shelfProgress(settings.matterInProgress).then(setProgress), progressApi.continueTarget().then(setResume)]).catch((e) => setError(String(e)))
  useEffect(() => void refresh(), [settings.matterInProgress])
  useEffect(() => void appDataDir().then((d) => join(d, 'covers')).then(setCoverDir), [])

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

  async function remove(b: BookSummary) {
    if (!(await ask(`Remove “${b.title}”? Its text, images and typed progress will be deleted.`, { title: 'Remove book', kind: 'warning', okLabel: 'Remove' }))) return
    try {
      await api.deleteBook(b.id)
      await refresh()
    } catch (e) {
      setError(String(e))
    }
  }

  return (
    <main className="page">
      <header className="bar">
        <h1>Library</h1>
        <span className="actions">
          <button className="link muted" onClick={onHistory}>History</button>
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
      <ul className="shelf">
        {books.map((b) => {
          const p = progress.get(b.id)
          return (
            <li key={b.id} className="book">
              <button className="cover" onClick={() => onOpen(b)} title={b.title}>
                {coverDir && <Cover src={convertFileSrc(`${coverDir}${sep()}${b.id}.jpg`)} title={b.title} />}
              </button>
              <div className="book-progress" aria-label="Book progress">
                <span style={{ width: `${p && p.total > 0 ? ratio(p) * 100 : 0}%` }} />
              </div>
              <span className="book-title">{b.title}</span>
              <button className="link muted book-remove" onClick={() => remove(b)}>Remove</button>
            </li>
          )
        })}
      </ul>
    </main>
  )
}

/** The rendered cover, or the title on a plain card when there is none. */
function Cover({ src, title }: { src: string; title: string }) {
  const [missing, setMissing] = useState(false)
  return missing ? <span className="cover-blank">{title}</span> : <img src={src} alt="" onError={() => setMissing(true)} />
}
