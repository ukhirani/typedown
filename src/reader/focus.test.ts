import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { startFocusMode } from './focus'

const ev = (type: string, props: object) => Object.assign(new Event(type), props)

let target: EventTarget
let focused: boolean
let stop: () => void
beforeEach(() => {
  vi.useFakeTimers()
  target = new EventTarget()
  focused = false
  stop = startFocusMode(target, (on) => (focused = on), 1000)
})
afterEach(() => (stop(), vi.useRealTimers()))

test('a typing key enters focus; modifier shortcuts and non-typing keys do not', () => {
  target.dispatchEvent(ev('keydown', { key: 'ArrowDown' }))
  target.dispatchEvent(ev('keydown', { key: 'r', ctrlKey: true }))
  expect(focused).toBe(false)
  target.dispatchEvent(ev('keydown', { key: 'a' }))
  expect(focused).toBe(true)
})

test('focus ends after idle, each keystroke extending it', () => {
  target.dispatchEvent(ev('keydown', { key: 'a' }))
  vi.advanceTimersByTime(800)
  target.dispatchEvent(ev('keydown', { key: 'Backspace' }))
  vi.advanceTimersByTime(800)
  expect(focused).toBe(true)
  vi.advanceTimersByTime(300)
  expect(focused).toBe(false)
})

test('real mouse movement ends focus; a still pointer does not', () => {
  target.dispatchEvent(ev('mousemove', { screenX: 10, screenY: 10 }))
  target.dispatchEvent(ev('keydown', { key: 'a' }))
  target.dispatchEvent(ev('mousemove', { screenX: 10, screenY: 10 }))
  expect(focused).toBe(true)
  target.dispatchEvent(ev('mousemove', { screenX: 12, screenY: 10 }))
  expect(focused).toBe(false)
})
