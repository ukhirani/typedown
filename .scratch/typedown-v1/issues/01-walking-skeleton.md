# 01: Walking skeleton: import a PDF and read it

**What to build:** A Tauri desktop app (Rust backend, React + TypeScript frontend) where I can import a PDF that has a text layer and bookmarks, see the resulting Book in my Library, open any Chapter, and read its raw parsed text in a single reflowed column. PDFium (`pdfium-render`) reads the text layer and the outline; chapters come from the outline. Books and chapter content are stored in SQLite in the app data folder. No Cleanup, typing or styling yet. This ticket sets up the import-pipeline test seam: PDF in, Book out, with the OCR and LLM client traits defined but unused. See spec `.scratch/typedown-v1/spec.md` and ADR 0001.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] The app launches on Windows via Tauri with a React + TypeScript frontend
- [ ] Importing a text-layer PDF with an outline creates a Book with one Chapter per top-level outline entry
- [ ] Chapter content uses the content model (heading / paragraph / block / pageMarker nodes), even though only paragraphs are produced so far
- [ ] The Library lists imported books; opening a book lists its chapters in a flat list; opening a chapter shows its text in one column
- [ ] Books persist across app restarts (SQLite)
- [ ] An import-pipeline test with a small fixture PDF asserts the chapter list and the text of each chapter
- [ ] OCR and LLM client traits exist so later tickets and tests can fake them
