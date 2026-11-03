import { memo, useEffect, useLayoutEffect, useMemo, useReducer, useRef } from 'react'
import type { ChapterContent, Node } from '../content'
import type { Keystroke } from '../engine/session'
import { createChapterSession, type ChapterSession, type SavedState, type Segment, type TypingState } from '../engine/typing'
import { useSettings } from '../settings/settings'
import { Outline } from './Outline'
import { playKey, useAmbience } from '../ambience/ambience'
import { Caret } from './Caret'
import { BlockView, FootnoteMarker, notesByNode, type Note } from './blocks'
import './reader.css'

const STATUS_CLASS: Record<string, string> = { '.': 'u', c: 'c', x: 'x', a: 'a', s: 's' }

/** Type-over reader: renders a chapter and feeds keystrokes to the typing engine, resuming from `saved`. */
export function Reader({ chapter, saved, onChange, onKeystroke }: {
  chapter: ChapterContent
  saved?: SavedState
  onChange?: (s: ChapterSession) => void
  /** Each keystroke that reached the text, for Session stats. */
  onKeystroke?: (k: Keystroke) => void
}) {
  const { settings } = useSettings()
  const session = useMemo(() => createChapterSession(chapter.nodes, settings, saved), [chapter, settings, saved])
  const [, rerender] = useReducer((n: number) => n + 1, 0)
  const state = session.state()
  useAmbience(settings)

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.metaKey || e.altKey) return
      if (e.key === 'Backspace') {
        session.input({ type: 'backspace' })
        onKeystroke?.('backspace')
      } else if (e.key === 'Enter' || e.key.length === 1) {
        const status = session.input({ type: 'key', key: e.key })
        if (status === 'correct' || status === 'typo') onKeystroke?.(status)
      } else return
      playKey(e.key === 'Backspace' ? 'back' : e.key === ' ' || e.key === 'Enter' ? 'space' : 'key')
      e.preventDefault()
      snap.current = 'smooth'
      rerender()
      onChange?.(session)
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [session, onChange, onKeystroke])

  // Centre the caret line on open and after typing (snapping back if the reader scrolled away);
  // free scrolling and clicks never re-centre.
  const snap = useRef<ScrollBehavior | null>('instant')
  useLayoutEffect(() => {
    const behavior = snap.current
    snap.current = null
    const caret = document.querySelector<HTMLElement>('.reader-text .caret')
    if (!behavior || !caret) return
    const r = caret.getBoundingClientRect()
    if (behavior === 'smooth' && Math.abs(r.top + r.height / 2 - window.innerHeight / 2) < r.height / 2) return
    caret.scrollIntoView({ block: 'center', behavior })
  })

  // Clicking a character moves the caret there; each span carries its target index.
  const onClick = (e: { target: EventTarget }) => {
    if (!window.getSelection()?.isCollapsed) return
    const i = (e.target as HTMLElement).closest<HTMLElement>('[data-i]')?.dataset.i
    if (i === undefined) return
    session.input({ type: 'moveCaret', to: Number(i) })
    rerender()
    onChange?.(session)
  }

  const segmentByNode = new Map(state.segments.map((s) => [s.nodeIndex, s]))
  const notes = useMemo(() => notesByNode(chapter.nodes), [chapter])
  // The chapter's own first line usually repeats its title; don't show it twice.
  const firstLine = state.segments.length ? state.target.slice(state.segments[0].start, state.segments[0].end) : ''
  const showTitle = squash(firstLine) !== squash(chapter.title)

  return (
    <>
      <Outline nodes={chapter.nodes} segments={state.segments} caret={state.caret} />
      <article className={'reader-text' + (settings.smoothCaret ? ' glide' : '')} onClick={onClick}>
        {settings.smoothCaret && <Caret position={state.caret} />}
        {showTitle && <h2 className="chapter-title">{chapter.title}</h2>}
        {chapter.nodes.map((node, i) => (
          <NodeView key={i} node={node} segment={segmentByNode.get(i)} state={state} notes={notes.get(i)} bookId={chapter.bookId} />
        ))}
      </article>
    </>
  )
}

const squash = (s: string) => s.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '')

function NodeView({ node, segment, state, notes, bookId }: { node: Node; segment?: Segment; state: TypingState; notes?: Note[]; bookId: number }) {
  if (node.type === 'pageMarker') return <div className="page-marker" aria-label={`Page ${node.page}`}>{node.page}</div>
  if (node.type === 'block') return <BlockView block={node.block} bookId={bookId} />
  if (node.type === 'footnote' || !segment) return null
  const caret = state.caret >= segment.start && state.caret <= segment.end ? state.caret - segment.start : -1
  const Tag = node.type === 'heading' ? 'h3' : 'p'
  return (
    <Tag data-node={segment.nodeIndex}>
      <TypedText
        start={segment.start}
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
const TypedText = memo(function TypedText({ start, text, statuses, caret, tail, notes }: { start: number; text: string; statuses: string; caret: number; tail?: string; notes?: Note[] }) {
  const spans = []
  const notesAt = (pos: number) => notes?.filter((n) => n.pos === pos).forEach((n, j) => spans.push(<FootnoteMarker key={`n${pos}-${j}`} note={n} />))
  for (let i = 0; i < text.length; i++) {
    notesAt(i)
    spans.push(
      <span key={i} data-i={start + i} className={STATUS_CLASS[statuses[i]] + (i === caret ? ' caret' : '')}>
        {text[i]}
      </span>,
    )
  }
  notesAt(text.length)
  if (caret === text.length) spans.push(<span key="end" data-i={start + text.length} className={'caret end' + (tail === 'x' ? ' x' : '')}>{' '}</span>)
  return <>{spans}</>
})
