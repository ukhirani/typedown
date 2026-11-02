import { invoke } from '@tauri-apps/api/core'
import type { BookSummary, ChapterContent, ChapterSummary } from './content'

export const api = {
  importPdf: (path: string) => invoke<number>('import_pdf', { path }),
  listBooks: () => invoke<BookSummary[]>('list_books'),
  listChapters: (bookId: number) => invoke<ChapterSummary[]>('list_chapters', { bookId }),
  getChapter: (chapterId: number) => invoke<ChapterContent>('get_chapter', { chapterId }),
}
