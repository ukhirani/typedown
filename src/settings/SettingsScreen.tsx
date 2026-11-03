import { CaseSensitive, CloudRain, Coffee, Flame, Gauge, Keyboard, Library, TextCursor } from 'lucide-react'
import { SOUND_PACKS, type SoundPack } from '../ambience/ambience'
import { READING_FONTS, THEMES, type ReadingFont, type ThemeName } from '../theme/theme'
import { Group, PageHeader, Row, Segmented, Slider, Switch } from '../ui/controls'
import { ApiKeys } from './ApiKeys'
import { useSettings } from './settings'
import './settings.css'

const SCAPES = [
  { key: 'rain', label: 'Rain', icon: <CloudRain className="icon" /> },
  { key: 'cafe', label: 'Café', icon: <Coffee className="icon" /> },
  { key: 'fire', label: 'Fire', icon: <Flame className="icon" /> },
] as const

export function SettingsScreen({ onBack }: { onBack: () => void }) {
  const { settings, update } = useSettings()
  return (
    <main className="page settings">
      <PageHeader title="Settings" onBack={onBack} backLabel="Library" />

      <Group title="Look">
        <div className="look-block">
          <span className="row-label">Theme</span>
          <div className="themes" role="radiogroup" aria-label="Theme">
            {(Object.keys(THEMES) as ThemeName[]).map((t) => (
              <button key={t} type="button" role="radio" aria-checked={settings.theme === t} className="theme-choice" onClick={() => update({ theme: t })}>
                <ThemeSwatch theme={t} />
                <span>{THEMES[t]}</span>
              </button>
            ))}
          </div>
        </div>
        <div className="look-block">
          <span className="row-label">Reading font</span>
          <div className="fonts" role="radiogroup" aria-label="Reading font">
            {(Object.keys(READING_FONTS) as ReadingFont[]).map((f) => (
              <button key={f} type="button" role="radio" aria-checked={settings.readingFont === f} className="font-choice" onClick={() => update({ readingFont: f })}>
                <span className="font-sample" data-font={f}>Aa</span>
                <span>{READING_FONTS[f]}</span>
              </button>
            ))}
          </div>
          {/* Live preview: typed, one mistake, caret, then ghosted text. */}
          <p className={'reader-text look-preview' + (settings.smoothCaret ? '' : ' plain')}>
            <span className="c">The quiet hour </span>
            <span className="x">b</span>
            <span className="c">efore dawn belongs to </span>
            <span className="u caret">r</span>
            <span className="u">eaders and to birds.</span>
          </p>
        </div>
        <Row label="Smooth caret" hint="The caret glides between letters instead of jumping." icon={<TextCursor className="icon" />} htmlFor="smooth-caret">
          <Switch id="smooth-caret" label="Smooth caret" checked={settings.smoothCaret} onChange={(v) => update({ smoothCaret: v })} />
        </Row>
      </Group>

      <Group title="Typing">
        <Row label="Letter case matters" hint="When off, typing “the” for “The” is never a typo." icon={<CaseSensitive className="icon" />} htmlFor="case">
          <Switch id="case" label="Letter case matters" checked={settings.caseSensitive} onChange={(v) => update({ caseSensitive: v })} />
        </Row>
        <Row label="Live speed and accuracy" hint="A faint words-per-minute counter in the corner while you type." icon={<Gauge className="icon" />} htmlFor="live">
          <Switch id="live" label="Live speed and accuracy" checked={settings.liveStats} onChange={(v) => update({ liveStats: v })} />
        </Row>
        <Row label="Count front and back matter" hint="Include contents, notes, index and the like in book progress." icon={<Library className="icon" />} htmlFor="matter">
          <Switch id="matter" label="Count front and back matter" checked={settings.matterInProgress} onChange={(v) => update({ matterInProgress: v })} />
        </Row>
      </Group>

      <Group title="Sound" note="Soundscapes play while a chapter is open.">
        <Row label="Typing sounds" hint="A soft keystroke for every letter." icon={<Keyboard className="icon" />} htmlFor="typing-sounds">
          <Switch id="typing-sounds" label="Typing sounds" checked={settings.typingSounds} onChange={(v) => update({ typingSounds: v })} />
        </Row>
        <div className={'row sub-row' + (settings.typingSounds ? '' : ' off')}>
          <Segmented<SoundPack>
            label="Sound pack"
            value={settings.typingSoundPack}
            onChange={(v) => update({ typingSoundPack: v })}
            options={SOUND_PACKS.map((p) => ({ value: p, label: p[0].toUpperCase() + p.slice(1) }))}
          />
          <Slider label="Typing volume" value={settings.typingVolume} disabled={!settings.typingSounds} onChange={(v) => update({ typingVolume: v })} />
        </div>
        {SCAPES.map((s) => (
          <Row key={s.key} label={s.label} icon={s.icon} htmlFor={`scape-${s.key}`}>
            <Slider label={`${s.label} volume`} value={settings[`${s.key}Volume`]} disabled={!settings[s.key]} onChange={(v) => update({ [`${s.key}Volume`]: v })} />
            <Switch id={`scape-${s.key}`} label={s.label} checked={settings[s.key]} onChange={(v) => update({ [s.key]: v })} />
          </Row>
        ))}
      </Group>

      <ApiKeys />
    </main>
  )
}

/** A tiny page in the theme's own colours; System shows paper and night side by side. */
function ThemeSwatch({ theme }: { theme: ThemeName }) {
  if (theme === 'system') {
    return (
      <span className="swatch split">
        <SwatchPage theme="paper" />
        <SwatchPage theme="night" />
      </span>
    )
  }
  return (
    <span className="swatch">
      <SwatchPage theme={theme} />
    </span>
  )
}

function SwatchPage({ theme }: { theme: Exclude<ThemeName, 'system'> }) {
  return (
    <span className="swatch-page" data-theme={theme}>
      <i className="ln typed" />
      <i className="ln typed short" />
      <i className="ln ghost" />
      <i className="caret-mark" />
    </span>
  )
}
