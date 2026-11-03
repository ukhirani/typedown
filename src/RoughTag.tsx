import { useState } from 'react'
import { AlertTriangle, RotateCw } from 'lucide-react'
import { api } from './api'
import type { ChapterSummary } from './content'

/** Marks a rough chapter in the chapter list, says why, and offers Retry. */
export function RoughTag({ chapter, shared, onRetried }: { chapter: ChapterSummary; shared: Set<string>; onRetried: () => void }) {
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)
  if (!chapter.rough || (chapter.roughReason && shared.has(chapter.roughReason))) return null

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
    <div className="rough-detail">
      <span>{chapter.roughReason ?? 'Cleanup did not run, so this chapter shows the raw text.'}</span>
      <button type="button" className="btn btn-tonal btn-sm" onClick={retry} disabled={busy}>
        <RotateCw className={'icon' + (busy ? ' spin' : '')} /> {busy ? 'Retrying' : 'Retry cleanup'}
      </button>
      {error && <span className="error">{error}</span>}
    </div>
  )
}

/** Rough reasons shared by several chapters (a missing API key, say): shown once, not on every row. */
export function sharedReasons(chapters: ChapterSummary[]): Set<string> {
  const counts = new Map<string, number>()
  for (const c of chapters) if (c.rough && c.roughReason) counts.set(c.roughReason, (counts.get(c.roughReason) ?? 0) + 1)
  return new Set([...counts].filter(([, n]) => n > 1).map(([r]) => r))
}

/** One notice per shared reason, retrying every chapter it affects. */
export function SharedRoughNotices({ chapters, shared, onRetried }: { chapters: ChapterSummary[]; shared: Set<string>; onRetried: () => void }) {
  const [busy, setBusy] = useState<string | null>(null)
  async function retryAll(reason: string) {
    setBusy(reason)
    try {
      for (const c of chapters.filter((c) => c.rough && c.roughReason === reason)) await api.retryCleanup(c.id).catch(() => {})
    } finally {
      setBusy(null)
      onRetried()
    }
  }
  return [...shared].map((reason) => {
    const n = chapters.filter((c) => c.rough && c.roughReason === reason).length
    return (
      <div key={reason} className="rough-notice">
        <AlertTriangle className="icon" />
        <span className="rough-notice-text">
          <strong>{n} chapters are rough.</strong> {reason}
        </span>
        <button type="button" className="btn btn-tonal btn-sm" onClick={() => retryAll(reason)} disabled={busy !== null}>
          <RotateCw className={'icon' + (busy === reason ? ' spin' : '')} /> {busy === reason ? 'Retrying' : 'Retry all'}
        </button>
      </div>
    )
  })
}
