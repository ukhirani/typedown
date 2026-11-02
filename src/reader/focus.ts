// Focus mode: typing fades every `.chrome` element out (via `html.focus`); it returns on mouse movement or idle.

import { useEffect } from 'react'

export const FOCUS_IDLE_MS = 3000

/** Wires focus mode to `target`'s key and mouse events; returns a cleanup. */
export function startFocusMode(target: EventTarget, setFocused: (on: boolean) => void, idleMs = FOCUS_IDLE_MS) {
  let timer: ReturnType<typeof setTimeout> | undefined
  let last: { x: number; y: number } | null = null
  const exit = () => (clearTimeout(timer), setFocused(false))
  const onKey = (e: Event) => {
    const k = e as KeyboardEvent
    if (k.ctrlKey || k.metaKey || k.altKey || !(k.key.length === 1 || k.key === 'Backspace' || k.key === 'Enter')) return
    setFocused(true)
    clearTimeout(timer)
    timer = setTimeout(exit, idleMs)
  }
  const onMouse = (e: Event) => {
    const { screenX: x, screenY: y } = e as MouseEvent
    // Browsers send synthetic mousemoves when the page scrolls under a still pointer; ignore those.
    const moved = last !== null && (x !== last.x || y !== last.y)
    last = { x, y }
    if (moved) exit()
  }
  target.addEventListener('keydown', onKey)
  target.addEventListener('mousemove', onMouse)
  return () => {
    target.removeEventListener('keydown', onKey)
    target.removeEventListener('mousemove', onMouse)
    exit()
  }
}

/** Focus mode while mounted (the reader). */
export function useFocusMode() {
  useEffect(() => startFocusMode(window, (on) => document.documentElement.classList.toggle('focus', on)), [])
}
