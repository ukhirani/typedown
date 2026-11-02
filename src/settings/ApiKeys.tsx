import { useEffect, useState } from 'react'
import { api, type ApiKeyStatus } from '../api'

type Service = keyof ApiKeyStatus

const SERVICES: { service: Service; label: string; missing: string }[] = [
  { service: 'gemini', label: 'Gemini', missing: 'No Gemini key. Without one, chapters are imported rough (raw text, no cleanup).' },
  { service: 'mistral', label: 'Mistral', missing: 'No Mistral key. Without one, chapters with scanned pages are imported rough.' },
]

/** Gemini (Cleanup) and Mistral (OCR) API key fields. Keys go to the OS keychain and are never read back. */
export function ApiKeys() {
  const [status, setStatus] = useState<ApiKeyStatus | null>(null)
  const [error, setError] = useState<string | null>(null)
  const refresh = () => api.apiKeyStatus().then(setStatus, (e) => setError(String(e)))
  useEffect(() => void refresh(), [])

  async function save(service: Service, value: string) {
    setError(null)
    try {
      await api.setApiKey(service, value)
      await refresh()
      return true
    } catch (e) {
      setError(String(e))
      return false
    }
  }

  return (
    <section className="api-keys">
      <h2>API keys</h2>
      {SERVICES.map((s) => (
        <KeyField key={s.service} {...s} saved={status?.[s.service]} onSave={(v) => save(s.service, v)} />
      ))}
      {error && <p className="error">{error}</p>}
    </section>
  )
}

function KeyField({ service, label, missing, saved, onSave }: { service: Service; label: string; missing: string; saved?: boolean; onSave: (key: string) => Promise<boolean> }) {
  const [key, setKey] = useState('')
  return (
    <>
      <form onSubmit={(e) => { e.preventDefault(); void onSave(key).then((ok) => ok && setKey('')) }}>
        <label htmlFor={`${service}-key`}>{label}</label>
        <input id={`${service}-key`} type="password" autoComplete="off" value={key} onChange={(e) => setKey(e.target.value)} placeholder={saved ? 'Saved. Enter a new key to replace it.' : `Paste your ${label} API key`} />
        <button type="submit" disabled={!key.trim()}>Save</button>
        {saved && <button type="button" className="link" onClick={() => void onSave('')}>Remove</button>}
      </form>
      {saved !== undefined && <p className="muted">{saved ? `${label} key saved in Windows Credential Manager.` : missing}</p>}
    </>
  )
}
