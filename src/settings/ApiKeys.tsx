import { useEffect, useState } from 'react'
import { ScanText, Sparkles } from 'lucide-react'
import { api, type ApiKeyStatus } from '../api'
import { Group } from '../ui/controls'

type Service = keyof ApiKeyStatus

const SERVICES = [
  { service: 'gemini', label: 'Gemini', icon: <Sparkles className="icon" />, use: 'Cleans up every chapter. Without it, chapters import rough.' },
  { service: 'mistral', label: 'Mistral', icon: <ScanText className="icon" />, use: 'Reads scanned pages. Without it, chapters with scans import rough.' },
] as const

/** Gemini (Cleanup) and Mistral (OCR) API keys. Keys go to the OS keychain and are never read back. */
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
      setError(`Couldn't save the key: ${e}`)
      return false
    }
  }

  return (
    <Group title="API keys" note="Keys are kept in Windows Credential Manager, never in a file.">
      {SERVICES.map((s) => (
        <KeyRow key={s.service} {...s} saved={status?.[s.service]} onSave={(v) => save(s.service, v)} />
      ))}
      {error && <p className="keys-error">{error}</p>}
    </Group>
  )
}

function KeyRow({ service, label, icon, use, saved, onSave }: { service: Service; label: string; icon: React.ReactNode; use: string; saved?: boolean; onSave: (key: string) => Promise<boolean> }) {
  const [key, setKey] = useState('')
  const [editing, setEditing] = useState(false)
  const showForm = saved === false || editing
  return (
    <div className="row key-row">
      <span className="row-icon">{icon}</span>
      <label className="row-text" htmlFor={`${service}-key`}>
        <span className="row-label">{label}</span>
        <span className="row-hint">{use}</span>
      </label>
      <div className="row-control">
        {saved !== undefined && <span className={'pill ' + (saved ? 'ok' : 'warn')}>{saved ? 'Saved' : 'Not set'}</span>}
        {saved && !editing && (
          <>
            <button type="button" className="btn btn-ghost btn-sm" onClick={() => setEditing(true)}>Replace</button>
            <button type="button" className="btn btn-ghost btn-sm" onClick={() => void onSave('')}>Remove</button>
          </>
        )}
      </div>
      {showForm && (
        <form
          className="key-form"
          onSubmit={(e) => {
            e.preventDefault()
            void onSave(key).then((ok) => ok && (setKey(''), setEditing(false)))
          }}
        >
          <input id={`${service}-key`} className="field" type="password" autoComplete="off" spellCheck={false} value={key} onChange={(e) => setKey(e.target.value)} placeholder={`Paste your ${label} API key`} />
          <button type="submit" className="btn btn-primary" disabled={!key.trim()}>Save key</button>
          {editing && <button type="button" className="btn btn-ghost" onClick={() => (setEditing(false), setKey(''))}>Cancel</button>}
        </form>
      )}
    </div>
  )
}
