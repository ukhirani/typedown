import { useEffect, useLayoutEffect, useRef } from 'react'

const BLINK_AFTER_MS = 500

/** Smooth caret: an absolute bar that glides to the `.caret` span, measured once per caret move. Blinks when idle. */
export function Caret({ position }: { position: number }) {
  const ref = useRef<HTMLDivElement>(null)
  const placed = useRef(false)
  const blinkTimer = useRef<ReturnType<typeof setTimeout>>(undefined)

  const place = () => {
    const el = ref.current
    const target = el?.parentElement?.querySelector<HTMLElement>('.caret')
    if (!el || !target) return
    el.style.transform = `translate(${target.offsetLeft}px, ${target.offsetTop}px)`
    el.style.height = `${target.offsetHeight}px`
  }

  useLayoutEffect(() => {
    const el = ref.current!
    // Jump into place on first paint; glide afterwards.
    if (!placed.current) {
      el.style.transition = 'none'
      place()
      requestAnimationFrame(() => (el.style.transition = ''))
      placed.current = true
      return
    }
    place()
    el.classList.add('moving')
    clearTimeout(blinkTimer.current)
    blinkTimer.current = setTimeout(() => el.classList.remove('moving'), BLINK_AFTER_MS)
  }, [position])

  useEffect(() => {
    window.addEventListener('resize', place)
    return () => (window.removeEventListener('resize', place), clearTimeout(blinkTimer.current))
  }, [])

  return <div ref={ref} className="caret-glide" aria-hidden />
}
