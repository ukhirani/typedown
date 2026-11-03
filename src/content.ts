// Mirrors src-tauri/src/content.rs and store.rs (JSON over Tauri IPC).

export type ChapterKind = 'body' | 'front' | 'back'

export type Block =
  | { kind: 'figure'; image: string; caption: string | null; width?: number }
  | { kind: 'table'; markdown: string }
  | { kind: 'code'; text: string }
  | { kind: 'equation'; latex: string }

export type Node =
  | { type: 'heading'; level: number; text: string }
  | { type: 'paragraph'; text: string }
  | { type: 'block'; block: Block }
  /** A note on the preceding paragraph; its marker sits after `at` non-whitespace characters of it. Never typed. */
  | { type: 'footnote'; marker: string; at: number; text: string }
  | { type: 'pageMarker'; page: number }

export interface BookSummary {
  id: number
  title: string
}

export interface ChapterSummary {
  id: number
  idx: number
  title: string
  kind: ChapterKind
  rough: boolean
  roughReason: string | null
  /** Import status; pending and cleaning chapters can't be opened yet. */
  status: 'pending' | 'cleaning' | 'done' | 'rough'
}

export interface ChapterContent {
  id: number
  bookId: number
  title: string
  kind: ChapterKind
  rough: boolean
  roughReason: string | null
  nodes: Node[]
}
