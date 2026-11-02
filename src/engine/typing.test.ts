import { describe, expect, it } from 'vitest'
import type { Node } from '../content'
import { createChapterSession, statusAt, type ChapterSession } from './typing'

const p = (text: string): Node => ({ type: 'paragraph', text })
const type = (s: ChapterSession, text: string) => {
  for (const key of text) s.input({ type: 'key', key })
}
const statusesOf = (s: ChapterSession) => {
  const { statuses } = s.state()
  return statuses.split('').map((_, i) => statusAt(statuses, i))
}

describe('type-over', () => {
  it('fills characters in as they are typed correctly', () => {
    const s = createChapterSession([p('Hi there.')])
    type(s, 'Hi')
    expect(s.state().caret).toBe(2)
    expect(statusesOf(s).slice(0, 2)).toEqual(['correct', 'correct'])
  })

  it('auto-fills non-typeable characters as the caret reaches them', () => {
    const s = createChapterSession([p('(a) b: c_d {e} "f" g—h + ∑')])
    type(s, 'a b c d e f gh ')
    const st = s.state()
    expect(st.caret).toBe(st.target.length)
    expect(st.complete).toBe(true)
    for (const ch of '():_{}"—+∑') {
      expect(statusAt(st.statuses, st.target.indexOf(ch))).toBe('auto')
    }
  })

  it('auto-fills leading non-typeable characters immediately', () => {
    const s = createChapterSession([p('"Quote"')])
    expect(s.state().caret).toBe(1)
  })

  it('marks a wrong key as a typo and still advances', () => {
    const s = createChapterSession([p('cat')])
    type(s, 'cut')
    expect(statusesOf(s)).toEqual(['correct', 'typo', 'correct'])
    expect(s.state().caret).toBe(3)
  })

  it('requires the basic punctuation to be typed', () => {
    const s = createChapterSession([p("Yes, it's ok? No!")])
    type(s, "Yes, it's ok? No!")
    expect(statusesOf(s).every((x) => x === 'correct')).toBe(true)
  })

  it('backspaces all the way back through the chapter, past auto-filled characters', () => {
    const s = createChapterSession([p('ab'), p('(c)')])
    type(s, 'ab c')
    expect(s.state().caret).toBe(s.state().target.length)
    for (let i = 0; i < 10; i++) s.input({ type: 'backspace' })
    expect(s.state().caret).toBe(0)
    expect(statusesOf(s).every((x) => x === 'untyped')).toBe(true)
  })

  it('backspace then retyping replaces a typo', () => {
    const s = createChapterSession([p('ab')])
    type(s, 'ax')
    s.input({ type: 'backspace' })
    type(s, 'b')
    expect(statusesOf(s)).toEqual(['correct', 'correct'])
  })

  it('accepts Space or Enter at the end of a paragraph', () => {
    for (const key of [' ', 'Enter']) {
      const s = createChapterSession([p('a'), p('b')])
      type(s, 'a')
      s.input({ type: 'key', key })
      type(s, 'b')
      expect(statusesOf(s)).toEqual(['correct', 'correct', 'correct'])
    }
  })

  it('types headings and ignores blocks and page markers', () => {
    const s = createChapterSession([
      { type: 'pageMarker', page: 1 },
      { type: 'heading', level: 1, text: 'One' },
      { type: 'block', block: { kind: 'code', text: 'x = 1' } },
      p('two'),
    ])
    const st = s.state()
    expect(st.target).toBe('One\ntwo')
    expect(st.segments).toEqual([
      { nodeIndex: 1, start: 0, end: 3 },
      { nodeIndex: 3, start: 4, end: 7 },
    ])
  })

  it('passes every block and footnote: they never count toward typeable characters', () => {
    const s = createChapterSession([
      p('Go.'),
      { type: 'footnote', marker: '1', at: 3, text: 'A note that is never typed.' },
      { type: 'block', block: { kind: 'figure', image: 'p1-1.png', caption: 'Figure 1. A dot.' } },
      { type: 'block', block: { kind: 'table', markdown: '| a | b |\n|---|---|\n| 1 | 2 |' } },
      { type: 'block', block: { kind: 'equation', latex: 'x^2' } },
      p('On'),
    ])
    expect(s.state().total).toBe('Go.\nOn'.length)
    type(s, 'Go. On')
    expect(s.state().complete).toBe(true)
    expect(s.state().caret).toBe(s.state().target.length)
  })

  it('reports progress over typeable characters, counting typos', () => {
    const s = createChapterSession([p('ab-cd')])
    type(s, 'ax')
    expect(s.state().progress).toBeCloseTo(2 / 4)
    expect(s.state().complete).toBe(false)
  })

  it('serializes and resumes at the exact caret', () => {
    const nodes = [p('hello world')]
    const a = createChapterSession(nodes)
    type(a, 'hellx w')
    const b = createChapterSession(nodes, undefined, a.serialize())
    expect(b.state()).toEqual(a.state())
  })

  it('resumes from a stored (JSON) save across nodes, then types on identically', () => {
    const nodes: Node[] = [{ type: 'heading', level: 1, text: 'One' }, p('"Hi," she said — twice.')]
    const a = createChapterSession(nodes)
    type(a, 'One "Hx,')
    const b = createChapterSession(nodes, undefined, JSON.parse(JSON.stringify(a.serialize())))
    expect(b.state()).toEqual(a.state())
    type(a, ' she')
    type(b, ' she')
    expect(b.state()).toEqual(a.state())
    expect(b.state().typed).toBe(a.state().typed)
  })

  it('ignores saved state that does not fit the chapter', () => {
    const s = createChapterSession([p('abc')], undefined, { caret: 9, statuses: 'cc' })
    expect(s.state().caret).toBe(0)
  })
})

describe('character rules', () => {
  it("accepts a straight ' for curly apostrophes", () => {
    const s = createChapterSession([p('it’s ‘so’')])
    type(s, "it's 'so'")
    expect(statusesOf(s).every((x) => x === 'correct')).toBe(true)
  })

  it('accepts the base letter for an accented letter', () => {
    const s = createChapterSession([p('café façade naïve')])
    type(s, 'cafe facade naive')
    expect(statusesOf(s).every((x) => x === 'correct')).toBe(true)
  })

  it('still accepts the accented letter itself', () => {
    const s = createChapterSession([p('é')])
    type(s, 'é')
    expect(statusesOf(s)).toEqual(['correct'])
  })

  it('types ligatures as their component letters', () => {
    const s = createChapterSession([p('ﬁne ﬂow oﬀ oﬃce baﬄe ﬆ')])
    expect(s.state().target).toBe('fine flow off office baffle st')
    type(s, 'fine flow off office baffle st')
    expect(s.state().complete).toBe(true)
    expect(statusesOf(s).every((x) => x === 'correct')).toBe(true)
  })

  it('is case-sensitive by default', () => {
    const s = createChapterSession([p('Ab')])
    type(s, 'aB')
    expect(statusesOf(s)).toEqual(['typo', 'typo'])
  })

  it('never marks case as a typo when case sensitivity is off', () => {
    const s = createChapterSession([p('Ab É')], { caseSensitive: false })
    type(s, 'aB e')
    expect(statusesOf(s).every((x) => x === 'correct')).toBe(true)
  })
})

describe('moving the caret', () => {
  const move = (s: ChapterSession, to: number) => s.input({ type: 'moveCaret', to })

  it('marks untyped prose jumped past as skipped, keeping typed characters', () => {
    const s = createChapterSession([p('abcdef')])
    type(s, 'ax')
    move(s, 5)
    expect(s.state().caret).toBe(5)
    expect(statusesOf(s)).toEqual(['correct', 'typo', 'skipped', 'skipped', 'skipped', 'untyped'])
  })

  it('excludes skipped prose from progress', () => {
    const s = createChapterSession([p('abcd')])
    type(s, 'a')
    move(s, 3)
    type(s, 'd')
    const st = s.state()
    expect(st.typed).toBe(2)
    expect(st.total).toBe(4)
    expect(st.progress).toBeCloseTo(2 / 4)
    expect(st.complete).toBe(false)
  })

  it('moves back without changing any status, then overwrites in place', () => {
    const s = createChapterSession([p('abcd')])
    type(s, 'axcd')
    move(s, 1)
    expect(s.state().caret).toBe(1)
    expect(statusesOf(s)).toEqual(['correct', 'typo', 'correct', 'correct'])
    type(s, 'b')
    expect(statusesOf(s)).toEqual(['correct', 'correct', 'correct', 'correct'])
    expect(s.state().complete).toBe(true)
  })

  it('turns skipped text into typed text when typed over', () => {
    const s = createChapterSession([p('abcd')])
    move(s, 4)
    move(s, 0)
    type(s, 'ab')
    expect(statusesOf(s)).toEqual(['correct', 'correct', 'skipped', 'skipped'])
    expect(s.state().typed).toBe(2)
  })

  it('auto-advances when landing on a non-typeable character', () => {
    const s = createChapterSession([p('a (b)')])
    move(s, 2)
    expect(s.state().caret).toBe(3)
    expect(statusAt(s.state().statuses, 2)).toBe('auto')
  })

  it('clamps the target to the chapter', () => {
    const s = createChapterSession([p('ab')])
    move(s, 99)
    expect(s.state().caret).toBe(2)
    move(s, -5)
    expect(s.state().caret).toBe(0)
  })

  it('backspace after a jump steps back to the previous character and makes it untyped', () => {
    const s = createChapterSession([p('ab cd')])
    move(s, 3)
    s.input({ type: 'backspace' })
    expect(s.state().caret).toBe(2)
    expect(statusesOf(s)).toEqual(['skipped', 'skipped', 'untyped', 'untyped', 'untyped'])
  })

  it('survives serialize/resume with skipped prose', () => {
    const nodes = [p('hello world')]
    const a = createChapterSession(nodes)
    type(a, 'he')
    move(a, 6)
    const b = createChapterSession(nodes, undefined, a.serialize())
    expect(b.state()).toEqual(a.state())
  })
})
