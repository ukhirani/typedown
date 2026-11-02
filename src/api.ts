import { invoke } from '@tauri-apps/api/core'
import type { BookSummary, ChapterContent, ChapterSummary } from './content'

export interface ApiKeyStatus {
  gemini: boolean
  mistral: boolean
}

export const api = {
  setApiKey: (service: 'gemini' | 'mistral', key: string) => invoke<void>('set_api_key', { service, key }),
  apiKeyStatus: () => invoke<ApiKeyStatus>('api_key_status'),
  retryCleanup: (chapterId: number) => invoke<void>('retry_cleanup', { chapterId }),
  importPdf: (path: string) => invoke<number>('import_pdf', { path }),
  listBooks: () => invoke<BookSummary[]>('list_books'),
  listChapters: (bookId: number) => invoke<ChapterSummary[]>('list_chapters', { bookId }),
  getChapter: (chapterId: number) => invoke<ChapterContent>('get_chapter', { chapterId }),
}
