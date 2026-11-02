# 06: Blocks and footnotes

**What to build:** Figures, photos and diagrams appear inline where they occur in the book, each on a soft paper-tone card that is slightly dimmed and brightens on hover, with its caption shown alongside. Tables render as tables, code blocks in monospace, and equations as typeset maths. The caret flows straight past every Block without stopping. Footnote markers in the prose show the note on hover, and footnotes are never typed. PDFium extracts embedded images, which are stored as files beside the database. Cleanup tags blocks, captions and footnotes.

**Blocked by:** 02 (Type-over core), 05 (Gemini Cleanup with the word check)

**Status:** ready-for-agent

- [ ] Embedded images are extracted at import and stored as files beside the database
- [ ] Cleanup tags figure+caption, table, code, equation and footnote nodes (pipeline test with a fake LLM and a fixture page containing a figure and a table)
- [ ] The word-level check excludes block and footnote text that is not prose, without rejecting valid chapters
- [ ] The caret passes blocks automatically, and they don't count toward typeable characters (engine test)
- [ ] Figures render on a dimmed card that brightens on hover; tables, code and maths render faithfully
- [ ] Footnote markers show their note on hover
