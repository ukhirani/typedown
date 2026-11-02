import { useState } from 'react'
import { api } from './api'
import type { ChapterSummary } from './content'

/** Marks a rough chapter in the chapter list, says why, and offers Retry. */
export function RoughTag({ chapter, onRetried }: { chapter: ChapterSummary; onRetried: () => void }) {
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  if (!chapter.rough) return null

  async function retry() {
    setBusy(true)
    setError(null)
    try {
      await api.retryCleanup(chapter.id)
      onRetried()
    } catch (e) {
      setError(String(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <span className="rough">
      <span className="rough-tag" title={chapter.roughReason ?? undefined}>rough</span>
      <button className="link" onClick={retry} disabled={busy}>{busy ? 'Retrying…' : 'Retry'}</button>
      {chapter.roughReason && <span className="rough-reason">{chapter.roughReason}</span>}
      {error && <span className="error">{error}</span>}
    </span>
  )
}
