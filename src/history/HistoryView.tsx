import { useEffect, useState } from 'react'
import { PageHeader } from '../ui/controls'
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
      <PageHeader title="History" onBack={onBack} backLabel="Library" />
      {error && <p className="notice">{error}</p>}
      {history && (
        <>
          <div className="history-top">
            <div className="streak">
              <strong>{history.streak}</strong>
              <span>day{history.streak === 1 ? '' : 's'} in a row</span>
            </div>
            <div className="day-chart-wrap">
              <span className="day-chart-label">Last {CHART_DAYS} days</span>
              <div className="day-chart" role="img" aria-label="Minutes typed per day">
                {chart.map((d) => (
                  <div key={d.day} className={d.ms > 0 ? 'on' : undefined} title={`${d.day}: ${minutes(d.ms)}`} style={{ height: `${Math.max(4, (d.ms / max) * 100)}%` }} />
                ))}
              </div>
            </div>
          </div>
          {history.days.length === 0 ? (
            <div className="empty">
              <h2 className="empty-title">Nothing typed yet</h2>
              <p>Open a chapter and start typing. Every sitting shows up here.</p>
            </div>
          ) : (
            <>
              <section>
                <h2>Books</h2>
                <ul className="stat-list">
                  {history.books.map((b) => (
                    <li key={b.bookId}>
                      <span className="stat-name">{b.bookTitle ?? <span className="muted">Removed book</span>}</span>
                      <Nums ms={b.activeMs} chars={b.chars} wpm={b.wpm} />
                    </li>
                  ))}
                </ul>
              </section>
              <section>
                <h2>Days</h2>
                <ul className="stat-list">
                  {history.days.map((d) => (
                    <li key={d.day}>
                      <span className="stat-name">{d.day}</span>
                      <Nums ms={d.activeMs} chars={d.chars} wpm={d.wpm} />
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

function Nums({ ms, chars, wpm }: { ms: number; chars: number; wpm: number }) {
  return (
    <span className="stat-nums">
      <span>{minutes(ms)}</span>
      <span>{chars.toLocaleString()} chars</span>
      <span>{Math.round(wpm)} wpm</span>
    </span>
  )
}

const minutes = (ms: number) => (ms < 60_000 ? `${Math.round(ms / 1000)} s` : `${Math.round(ms / 60_000)} min`)
