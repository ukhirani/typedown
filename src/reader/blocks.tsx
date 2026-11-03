// Blocks and Footnotes in the reader: shown in the reflowed chapter, never typed.

import { useEffect, useState } from 'react'
import { convertFileSrc } from '@tauri-apps/api/core'
import { appDataDir, join } from '@tauri-apps/api/path'
import katex from 'katex'
import 'katex/dist/katex.min.css'
import type { Block, Node } from '../content'
import { flatten } from '../engine/typing'

/** A footnote marker placed before character `pos` of its paragraph's flattened text. */
export interface Note {
  pos: number
  marker: string
  text: string
}

/** Footnotes by the node index of the paragraph they follow. */
export function notesByNode(nodes: Node[]): Map<number, Note[]> {
  const out = new Map<number, Note[]>()
  let para = -1
  nodes.forEach((node, i) => {
    if (node.type === 'paragraph') para = i
    if (node.type !== 'footnote' || para < 0) return
    const text = (nodes[para] as { text: string }).text
    // Cut the paragraph after `at` non-whitespace characters, then measure that prefix as the engine flattens it.
    let seen = 0
    let cut = 0
    while (cut < text.length && seen < node.at) if (!/\s/.test(text[cut++])) seen++
    const pos = flatten([{ type: 'paragraph', text: text.slice(0, cut) }]).target.length
    out.set(para, [...(out.get(para) ?? []), { pos, marker: node.marker, text: node.text }])
  })
  return out
}

export function FootnoteMarker({ note }: { note: Note }) {
  return (
    <sup className="footnote">
      {note.marker}
      <span className="footnote-text">{note.text}</span>
    </sup>
  )
}

export function BlockView({ block, bookId }: { block: Block; bookId: number }) {
  switch (block.kind) {
    case 'figure':
      return (
        <figure className="block figure">
          <FigureImage bookId={bookId} image={block.image} width={block.width} />
          {block.caption && <figcaption>{block.caption}</figcaption>}
        </figure>
      )
    case 'table':
      return <TableView markdown={block.markdown} />
    case 'code':
      return (
        <pre className="block code">
          <code>{block.text}</code>
        </pre>
      )
    case 'equation':
      return (
        <div
          className="block equation"
          dangerouslySetInnerHTML={{ __html: katex.renderToString(block.latex, { displayMode: true, throwOnError: false }) }}
        />
      )
  }
}

let dataDir: Promise<string> | undefined

/** Images live in `<app data>/images/<book id>/`, served over Tauri's asset protocol. `width` is
 * the image's share of the text column on the page; books imported before it fill the column. */
function FigureImage({ bookId, image, width }: { bookId: number; image: string; width?: number }) {
  const [src, setSrc] = useState<string>()
  useEffect(() => {
    let live = true
    dataDir ??= appDataDir()
    dataDir
      .then((dir) => join(dir, 'images', String(bookId), image))
      .then((path) => live && setSrc(convertFileSrc(path)))
      .catch(() => {})
    return () => void (live = false)
  }, [bookId, image])
  return src ? <img src={src} alt="" style={width ? { width: `${width * 100}%` } : undefined} /> : null
}

/** Splits a markdown pipe-table row into cells. */
const cells = (row: string) =>
  row
    .trim()
    .replace(/^\|/, '')
    .replace(/\|$/, '')
    .split('|')
    .map((c) => c.trim())

const isDivider = (row: string) => /^\s*\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?\s*$/.test(row)

/** A GitHub-style pipe table; the first row is the header when a divider row follows it. */
export function TableView({ markdown }: { markdown: string }) {
  const rows = markdown.split('\n').filter((r) => r.trim())
  const hasHeader = rows.length > 1 && isDivider(rows[1])
  const head = hasHeader ? cells(rows[0]) : null
  const body = rows.slice(hasHeader ? 2 : 0).filter((r) => !isDivider(r)).map(cells)
  return (
    <div className="block table">
      <table>
        {head && (
          <thead>
            <tr>{head.map((c, i) => <th key={i}>{c}</th>)}</tr>
          </thead>
        )}
        <tbody>
          {body.map((r, i) => (
            <tr key={i}>{r.map((c, j) => <td key={j}>{c}</td>)}</tr>
          ))}
        </tbody>
      </table>
    </div>
  )
}
