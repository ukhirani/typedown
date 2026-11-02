import { useEffect } from 'react'
import { useSettings } from '../settings/settings'
import './themes.css'

/** 'system' follows the OS light/dark preference (paper or night). */
export const THEMES = { system: 'System', paper: 'Paper', night: 'Night', sepia: 'Sepia', nord: 'Nord' } as const
export const READING_FONTS = { serif: 'Serif', sans: 'Sans', mono: 'Mono' } as const
export type ThemeName = keyof typeof THEMES
export type ReadingFont = keyof typeof READING_FONTS

/** Applies the theme and reading font app-wide as data attributes on <html>; see themes.css. */
export function useLook() {
  const { settings } = useSettings()
  useEffect(() => {
    const root = document.documentElement
    if (settings.theme === 'system') delete root.dataset.theme
    else root.dataset.theme = settings.theme
    root.dataset.font = settings.readingFont
  }, [settings.theme, settings.readingFont])
}
