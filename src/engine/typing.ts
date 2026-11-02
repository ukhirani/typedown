// Typing engine: the pure core of Type-over. No DOM. This is the typing-engine test seam.
//
// A chapter's typed nodes (headings, paragraphs) are flattened into one target string,
// joined by '\n' separators that accept Space or Enter. Every target character has a status.

import type { Node } from '../content'

export type CharStatus = 'untyped' | 'correct' | 'typo' | 'auto' | 'skipped'

export interface TypingSettings {
  caseSensitive: boolean
}

export const defaultSettings: TypingSettings = { caseSensitive: true }

/** `moveCaret` jumps to a target index (e.g. a click); untyped characters jumped forward past become skipped. */
export type InputEvent = { type: 'key'; key: string } | { type: 'backspace' } | { type: 'moveCaret'; to: number }

/** Where a typed node's text sits in the flat target: [start, end). */
export interface Segment {
  nodeIndex: number
  start: number
  end: number
}

export interface TypingState {
  target: string
  /** One status code per target character; see STATUS_CODES. */
  statuses: string
  caret: number
  segments: Segment[]
  /** Typeable characters typed (correctly or as typos), out of the chapter's total. */
  typed: number
  total: number
  progress: number
  complete: boolean
}

export interface SavedState {
  caret: number
  statuses: string
}

export interface ChapterSession {
  /** Returns the status a key event gave its character ('correct' or 'typo'); undefined for other events. */
  input(event: InputEvent): CharStatus | undefined
  state(): TypingState
  serialize(): SavedState
}

export const STATUS_CODES: Record<CharStatus, string> = { untyped: '.', correct: 'c', typo: 'x', auto: 'a', skipped: 's' }
const CODE_STATUS = Object.fromEntries(Object.entries(STATUS_CODES).map(([k, v]) => [v, k])) as Record<string, CharStatus>

export const statusAt = (statuses: string, i: number): CharStatus => CODE_STATUS[statuses[i]]

const SEPARATOR = '\n'
const TYPEABLE_PUNCTUATION = new Set(['.', ',', "'", '?', '!', '’', '‘', ' ', SEPARATOR])

/** Typeable characters: letters, digits, space, `. , ' ? !` (curly apostrophes count as '). */
export function isTypeable(ch: string): boolean {
  return TYPEABLE_PUNCTUATION.has(ch) || /[\p{L}\p{N}]/u.test(ch)
}

/** Strips combining marks: é → e, ç → c. */
const baseLetter = (ch: string) => ch.normalize('NFD').replace(/\p{M}/gu, '')

/** Whether a typed key satisfies the expected target character. */
export function matches(expected: string, key: string, settings: TypingSettings): boolean {
  if (expected === SEPARATOR) return key === ' ' || key === 'Enter'
  if (expected === key) return true
  if (key === "'" && (expected === '’' || expected === '‘')) return true
  const base = baseLetter(expected)
  if (base === key) return true
  return !settings.caseSensitive && base.toLowerCase() === key.toLowerCase()
}

/** Flattens typed nodes into the target string and its segments. Whitespace runs collapse to one space;
 * ligatures (U+FB00–FB06, e.g. ﬁ) expand to their letters so each target character is one keystroke. */
export function flatten(nodes: Node[]): { target: string; segments: Segment[] } {
  let target = ''
  const segments: Segment[] = []
  nodes.forEach((node, nodeIndex) => {
    if (node.type !== 'paragraph' && node.type !== 'heading') return
    const text = node.text.replace(/[ﬀ-ﬆ]/g, (c) => c.normalize('NFKC')).replace(/\s+/g, ' ').trim()
    if (!text) return
    if (target) target += SEPARATOR
    segments.push({ nodeIndex, start: target.length, end: target.length + text.length })
    target += text
  })
  return { target, segments }
}

export function createChapterSession(nodes: Node[], settings: TypingSettings = defaultSettings, saved?: SavedState): ChapterSession {
  // Indexed by UTF-16 unit; astral characters (e.g. maths alphanumerics) are never typeable, so they auto-fill.
  const { target, segments } = flatten(nodes)
  let statuses: string[]
  let caret: number
  if (saved && saved.statuses.length === target.length && saved.caret >= 0 && saved.caret <= target.length) {
    statuses = saved.statuses.split('')
    caret = saved.caret
  } else {
    statuses = Array(target.length).fill(STATUS_CODES.untyped)
    caret = 0
  }
  const totalTypeable = target.split('').filter(isTypeable).length

  const autoFill = () => {
    while (caret < target.length && !isTypeable(target[caret])) {
      statuses[caret] = STATUS_CODES.auto
      caret++
    }
  }
  autoFill()

  return {
    input(event) {
      if (event.type === 'backspace') {
        // Step back over auto-filled characters to the previous typeable one.
        let i = caret - 1
        while (i >= 0 && !isTypeable(target[i])) i--
        if (i < 0) return
        for (let j = i; j < caret; j++) statuses[j] = STATUS_CODES.untyped
        caret = i
        return
      }
      if (event.type === 'moveCaret') {
        const to = Math.max(0, Math.min(target.length, event.to))
        for (; caret < to; caret++) if (statuses[caret] === STATUS_CODES.untyped) statuses[caret] = STATUS_CODES.skipped
        caret = to
        autoFill()
        return
      }
      if (caret >= target.length) return
      const status = matches(target[caret], event.key, settings) ? 'correct' : 'typo'
      statuses[caret] = STATUS_CODES[status]
      caret++
      autoFill()
      return status
    },
    state() {
      const s = statuses.join('')
      let typed = 0
      for (let i = 0; i < target.length; i++) {
        if ((s[i] === STATUS_CODES.correct || s[i] === STATUS_CODES.typo) && isTypeable(target[i])) typed++
      }
      const progress = totalTypeable === 0 ? 1 : typed / totalTypeable
      return { target, statuses: s, caret, segments, typed, total: totalTypeable, progress, complete: typed === totalTypeable }
    },
    serialize() {
      return { caret, statuses: statuses.join('') }
    },
  }
}
