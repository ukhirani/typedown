import { SOUND_PACKS, SOUNDSCAPES, type SoundPack } from '../ambience/ambience'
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
