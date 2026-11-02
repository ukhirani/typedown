import { READING_FONTS, THEMES, type ReadingFont, type ThemeName } from '../theme/theme'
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
      <section className="look">
        <h2>Look</h2>
        <label className="setting">
          Theme
          <select value={settings.theme} onChange={(e) => update({ theme: e.target.value as ThemeName })}>
            {Object.entries(THEMES).map(([k, label]) => <option key={k} value={k}>{label}</option>)}
          </select>
        </label>
        <label className="setting">
          Reading font
          <select value={settings.readingFont} onChange={(e) => update({ readingFont: e.target.value as ReadingFont })}>
            {Object.entries(READING_FONTS).map(([k, label]) => <option key={k} value={k}>{label}</option>)}
          </select>
        </label>
        <label className="setting">
          <input type="checkbox" checked={settings.smoothCaret} onChange={(e) => update({ smoothCaret: e.target.checked })} />
          Smooth caret
        </label>
        {/* Live preview: typed, one mistake, caret, then ghosted text. */}
        <p className="reader-text look-preview">
          <span className="c">The quiet hour </span>
          <span className="x">b</span>
          <span className="c">efore dawn belongs to </span>
          <span className="u caret">r</span>
          <span className="u">eaders and to birds.</span>
        </p>
      </section>
      <ApiKeys />
    </main>
  )
}
