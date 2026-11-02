import { ApiKeys } from './ApiKeys'
import { useSettings } from './settings'

export function SettingsScreen({ onBack }: { onBack: () => void }) {
  const { settings, update } = useSettings()
  return (
    <main className="page">
      <header className="bar">
        <button className="link" onClick={onBack}>← Library</button>
        <h1>Settings</h1>
      </header>
      <label className="setting">
        <input type="checkbox" checked={settings.caseSensitive} onChange={(e) => update({ caseSensitive: e.target.checked })} />
        Letter case matters
      </label>
      <ApiKeys />
    </main>
  )
}
