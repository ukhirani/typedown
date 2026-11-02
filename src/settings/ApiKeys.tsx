import { useEffect, useState } from 'react'
import { api, type ApiKeyStatus } from '../api'

/** Gemini API key field. The key goes to the OS keychain and is never read back. */
export function ApiKeys() {
  const [status, setStatus] = useState<ApiKeyStatus | null>(null)
  const [key, setKey] = useState('')
  const [error, setError] = useState<string | null>(null)
  const refresh = () => api.apiKeyStatus().then(setStatus, (e) => setError(String(e)))
  useEffect(() => void refresh(), [])

  async function save(value: string) {
    setError(null)
    try {
      await api.setApiKey('gemini', value)
      setKey('')
      await refresh()
    } catch (e) {
      setError(String(e))
    }
  }

  return (
    <section className="api-keys">
      <h2>API keys</h2>
      <form onSubmit={(e) => { e.preventDefault(); void save(key) }}>
        <label htmlFor="gemini-key">Gemini</label>
        <input id="gemini-key" type="password" autoComplete="off" value={key} onChange={(e) => setKey(e.target.value)} placeholder={status?.gemini ? 'Saved. Enter a new key to replace it.' : 'Paste your Gemini API key'} />
        <button type="submit" disabled={!key.trim()}>Save</button>
        {status?.gemini && <button type="button" className="link" onClick={() => void save('')}>Remove</button>}
      </form>
      {status && (
        <p className="muted">
          {status.gemini ? 'Gemini key saved in Windows Credential Manager.' : 'No Gemini key. Without one, chapters are imported rough (raw text, no cleanup).'}
        </p>
      )}
      {error && <p className="error">{error}</p>}
    </section>
  )
}
