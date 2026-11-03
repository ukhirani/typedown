import { SOUND_PACKS, SOUNDSCAPES, type SoundPack } from '../ambience/ambience'
import { READING_FONTS, THEMES, type ReadingFont, type ThemeName } from '../theme/theme'
import { ApiKeys } from './ApiKeys'
import { useSettings } from './settings'

const SCAPE_LABEL = { rain: 'Rain', cafe: 'Café', fire: 'Fire' }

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
      <label className="setting">
        <input type="checkbox" checked={settings.liveStats} onChange={(e) => update({ liveStats: e.target.checked })} />
        Show live WPM and accuracy
      </label>
      <label className="setting">
        <input type="checkbox" checked={settings.matterInProgress} onChange={(e) => update({ matterInProgress: e.target.checked })} />
        Count front and back matter in book progress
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
      <section className="sound">
        <h2>Sound</h2>
        <div className="setting">
          <label className="setting">
            <input type="checkbox" checked={settings.typingSounds} onChange={(e) => update({ typingSounds: e.target.checked })} />
            Typing sounds
          </label>
          <select value={settings.typingSoundPack} onChange={(e) => update({ typingSoundPack: e.target.value as SoundPack })} aria-label="Sound pack">
            {SOUND_PACKS.map((p) => <option key={p} value={p}>{p}</option>)}
          </select>
          <input type="range" min={0} max={1} step={0.05} value={settings.typingVolume} onChange={(e) => update({ typingVolume: +e.target.value })} aria-label="Typing volume" />
        </div>
        {SOUNDSCAPES.map((s) => (
          <div className="setting" key={s}>
            <label className="setting">
              <input type="checkbox" checked={settings[s]} onChange={(e) => update({ [s]: e.target.checked })} />
              {SCAPE_LABEL[s]}
            </label>
            <input type="range" min={0} max={1} step={0.05} value={settings[`${s}Volume`]} onChange={(e) => update({ [`${s}Volume`]: +e.target.value })} aria-label={`${SCAPE_LABEL[s]} volume`} />
          </div>
        ))}
        <p className="muted">Soundscapes play while you read.</p>
      </section>
      <ApiKeys />
    </main>
  )
}
