// App settings: one JSON document in SQLite. To add a setting, add a key to AppSettings and
// defaultAppSettings, then a control on the Settings screen; stored documents missing it get the default.

import { createContext, useContext, useEffect, useState, type ReactNode } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { defaultSettings as defaultTyping } from '../engine/typing'
import { defaultAmbience, type AmbienceSettings } from '../ambience/ambience'
import type { ReadingFont, ThemeName } from '../theme/theme'

export interface AppSettings extends AmbienceSettings {
  caseSensitive: boolean
  theme: ThemeName
  readingFont: ReadingFont
  smoothCaret: boolean
  /** Live WPM and accuracy in the reader. */
  liveStats: boolean
  /** Count front and back matter toward book progress. */
  matterInProgress: boolean
}

export const defaultAppSettings: AppSettings = { ...defaultTyping, ...defaultAmbience, theme: 'system', readingFont: 'serif', smoothCaret: true, liveStats: false, matterInProgress: false }

/** Defaults overlaid with whatever was stored, so new keys pick up their default. */
export const mergeSettings = (stored: unknown): AppSettings => ({ ...defaultAppSettings, ...(stored && typeof stored === 'object' ? stored : {}) })

interface SettingsContextValue {
  settings: AppSettings
  update(patch: Partial<AppSettings>): void
}

const SettingsContext = createContext<SettingsContextValue>({ settings: defaultAppSettings, update: () => {} })

export function SettingsProvider({ children }: { children: ReactNode }) {
  const [settings, setSettings] = useState<AppSettings | null>(null)
  useEffect(() => {
    invoke('get_settings').then(mergeSettings, () => defaultAppSettings).then(setSettings)
  }, [])
  if (!settings) return null

  const update = (patch: Partial<AppSettings>) => {
    const next = { ...settings, ...patch }
    setSettings(next)
    invoke('set_settings', { settings: next }).catch((e) => console.error('Saving settings failed', e))
  }
  return <SettingsContext.Provider value={{ settings, update }}>{children}</SettingsContext.Provider>
}

export const useSettings = () => useContext(SettingsContext)
