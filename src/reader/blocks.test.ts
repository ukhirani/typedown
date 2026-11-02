import { describe, expect, it } from 'vitest'
import { notesByNode } from './blocks'

describe('footnote markers', () => {
  it('sit after `at` non-whitespace characters, in flattened coordinates', () => {
    const notes = notesByNode([
      { type: 'paragraph', text: '  The  war began. It ended.' },
      { type: 'footnote', marker: '3', at: 12, text: 'See Smith.' },
      { type: 'block', block: { kind: 'code', text: 'x' } },
      { type: 'footnote', marker: '4', at: 0, text: 'Start.' },
    ])
    // Flattened: "The war began. It ended."; 12 non-space characters end at "began." (index 14).
    expect(notes.get(0)).toEqual([
      { pos: 14, marker: '3', text: 'See Smith.' },
      { pos: 0, marker: '4', text: 'Start.' },
    ])
  })
})
