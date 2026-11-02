import type { Node } from '../content'
import type { Segment } from '../engine/typing'

/** Mini-outline of the chapter's section headings; the caret's section is highlighted.
 * Clicking scrolls to a heading without moving the caret (click the text to move it). */
export function Outline({ nodes, segments, caret }: { nodes: Node[]; segments: Segment[]; caret: number }) {
  const headings = segments.filter((s) => nodes[s.nodeIndex].type === 'heading')
  if (headings.length === 0) return null
  const current = headings.findLast((s) => s.start <= caret)
  return (
    <nav className="outline">
      {headings.map((s) => {
        const node = nodes[s.nodeIndex] as Extract<Node, { type: 'heading' }>
        return (
          <button
            key={s.nodeIndex}
            className={'link' + (s === current ? ' current' : '')}
            style={{ paddingLeft: `${Math.max(0, node.level - 1) * 0.75}rem` }}
            // Don't take focus, so Space and Enter keep typing.
            onMouseDown={(e) => e.preventDefault()}
            onClick={() => document.querySelector(`.reader-text [data-node="${s.nodeIndex}"]`)?.scrollIntoView({ block: 'center', behavior: 'smooth' })}
          >
            {node.text}
          </button>
        )
      })}
    </nav>
  )
}
