import { memo, useEffect, useLayoutEffect, useMemo, useReducer, useRef } from 'react'
import type { ChapterContent, Node } from '../content'
import { createChapterSession, type ChapterSession, type SavedState, type Segment, type TypingState } from '../engine/typing'
import { useSettings } from '../settings/settings'
import { BlockView, FootnoteMarker, notesByNode, type Note } from './blocks'
import './reader.css'

const STATUS_CLASS: Record<string, string> = { '.': 'u', c: 'c', x: 'x', a: 'a', s: 's' }

/** Type-over reader: renders a chapter and feeds keystrokes to the typing engine, resuming from `saved`. */
export function Reader({ chapter, saved, onChange }: { chapter: ChapterContent; saved?: SavedState; onChange?: (s: ChapterSession) => void }) {
  const { settings } = useSettings()
  const session = useMemo(() => createChapterSession(chapter.nodes, settings, saved), [chapter, settings, saved])
  const [, rerender] = useReducer((n: number) => n + 1, 0)
  const state = session.state()

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return
      if (e.key === 'Backspace') session.input({ type: 'backspace' })
      else if (e.key === 'Enter' || e.key.length === 1) session.input({ type: 'key', key: e.key })
      else return
      e.preventDefault()
      rerender()
      onChange?.(session)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [session, onChange])

  // Keep the caret line vertically centred; only scroll when the caret changes line.
  const lastTop = useRef<number | null>(null)
  useLayoutEffect(() => {
    const caret = document.querySelector<HTMLElement>('.reader-text .caret')
    if (!caret || caret.offsetTop === lastTop.current) return
    const smooth = lastTop.current !== null
    lastTop.current = caret.offsetTop
    caret.scrollIntoView({ block: 'center', behavior: smooth ? 'smooth' : 'instant' })
  })

  const segmentByNode = new Map(state.segments.map((s) => [s.nodeIndex, s]))
  const notes = useMemo(() => notesByNode(chapter.nodes), [chapter])

  return (
    <article className="reader-text">
      <h2 className="chapter-title">{chapter.title}</h2>
      {chapter.nodes.map((node, i) => (
        <NodeView key={i} node={node} segment={segmentByNode.get(i)} state={state} notes={notes.get(i)} bookId={chapter.bookId} />
      ))}
    </article>
  )
}

function NodeView({ node, segment, state, notes, bookId }: { node: Node; segment?: Segment; state: TypingState; notes?: Note[]; bookId: number }) {
  if (node.type === 'pageMarker') return <div className="page-marker">{node.page}</div>
  if (node.type === 'block') return <BlockView block={node.block} bookId={bookId} />
  if (node.type === 'footnote' || !segment) return null
  const caret = state.caret >= segment.start && state.caret <= segment.end ? state.caret - segment.start : -1
  const Tag = node.type === 'heading' ? 'h3' : 'p'
  return (
    <Tag>
      <TypedText
        text={state.target.slice(segment.start, segment.end)}
        statuses={state.statuses.slice(segment.start, segment.end)}
        caret={caret}
        // The separator after this segment is typed too; show its status as a trailing space.
        tail={state.statuses[segment.end]}
        notes={notes}
      />
    </Tag>
  )
}

/** Memoised on its slice of statuses, so a keystroke only re-renders the paragraph it touched. */
const TypedText = memo(function TypedText({ text, statuses, caret, tail, notes }: { text: string; statuses: string; caret: number; tail?: string; notes?: Note[] }) {
  const spans = []
  const notesAt = (pos: number) => notes?.filter((n) => n.pos === pos).forEach((n, j) => spans.push(<FootnoteMarker key={`n${pos}-${j}`} note={n} />))
  for (let i = 0; i < text.length; i++) {
    notesAt(i)
    spans.push(
      <span key={i} className={STATUS_CLASS[statuses[i]] + (i === caret ? ' caret' : '')}>
        {text[i]}
      </span>,
    )
  }
  notesAt(text.length)
  if (caret === text.length) spans.push(<span key="end" className={'caret end' + (tail === 'x' ? ' x' : '')}>{' '}</span>)
  return <>{spans}</>
})
