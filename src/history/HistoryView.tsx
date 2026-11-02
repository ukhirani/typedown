import { useEffect, useState } from 'react'
import { dayKey, sessionsApi, summarizeHistory, type History } from './history'

const CHART_DAYS = 30

/** Streak, the last month of typing per day, and totals per book. */
export function HistoryView({ onBack }: { onBack: () => void }) {
  const [{ history, today }, setLoaded] = useState<{ history: History | null; today: Date }>({ history: null, today: new Date(0) })
  const [error, setError] = useState<string | null>(null)
  useEffect(() => {
    const today = new Date()
    sessionsApi.list().then((s) => setLoaded({ history: summarizeHistory(s, today), today }), (e) => setError(String(e)))
  }, [])

  const byDay = new Map(history?.days.map((d) => [d.day, d]))
  const chart = Array.from({ length: CHART_DAYS }, (_, i) => {
    const day = dayKey(new Date(today.getFullYear(), today.getMonth(), today.getDate() - (CHART_DAYS - 1 - i)))
    return { day, ms: byDay.get(day)?.activeMs ?? 0 }
  })
  const max = Math.max(1, ...chart.map((d) => d.ms))

  return (
    <main className="page history">
      <header className="bar">
        <button className="link" onClick={onBack}>← Library</button>
        <h1>History</h1>
      </header>
      {error && <p className="error">{error}</p>}
      {history && (
        <>
          <p className="streak">
            <strong>{history.streak}</strong> day{history.streak === 1 ? '' : 's'} streak
          </p>
          <section>
            <h2>Last {CHART_DAYS} days</h2>
            <div className="day-chart" role="img" aria-label="Minutes typed per day">
              {chart.map((d) => (
                <div key={d.day} title={`${d.day}: ${minutes(d.ms)}`} style={{ height: `${(d.ms / max) * 100}%` }} />
              ))}
            </div>
          </section>
          {history.days.length === 0 ? (
            <p className="muted">No sessions yet. Open a chapter and start typing.</p>
          ) : (
            <>
              <section>
                <h2>Books</h2>
                <ul className="list">
                  {history.books.map((b) => (
                    <li key={b.bookId}>
                      {b.bookTitle ?? <span className="muted">Removed book</span>}
                      <span className="muted"> · {minutes(b.activeMs)} · {b.chars.toLocaleString()} chars · {Math.round(b.wpm)} wpm</span>
                    </li>
                  ))}
                </ul>
              </section>
              <section>
                <h2>Days</h2>
                <ul className="list">
                  {history.days.map((d) => (
                    <li key={d.day}>
                      {d.day}
                      <span className="muted"> · {minutes(d.activeMs)} · {d.chars.toLocaleString()} chars · {Math.round(d.wpm)} wpm</span>
                    </li>
                  ))}
                </ul>
              </section>
            </>
          )}
        </>
      )}
    </main>
  )
}

const minutes = (ms: number) => (ms < 60_000 ? `${Math.round(ms / 1000)} s` : `${Math.round(ms / 60_000)} min`)
