# Typedown

A calm desktop app for reading a book by typing it out, character by character, over the book's own text.

## Language

**Book**:
A single PDF the user has imported, together with everything derived from it.
_Avoid_: Document, file, upload

**Library**:
The user's collection of books, shown as a shelf with progress.
_Avoid_: Shelf, collection

**Import**:
Turning a PDF into a reflowed book: parsing, OCR where needed, and cleanup. Chapter one is ready first; the rest follow in the background.
_Avoid_: Upload, conversion, ingestion

**Cleanup**:
The AI pass that restores reading order, joins split words and paragraphs, drops running headers and page numbers, and tags blocks, without changing the book's wording.
_Avoid_: AI layer, enhancement, rewrite

**Rough chapter**:
A chapter whose cleanup failed or was rejected, shown from raw parsed text and retryable.
_Avoid_: Broken chapter, failed chapter

**Type-over**:
The reading mode where the book's text is shown ghosted in place and fills in solid as the user types it.
_Avoid_: Copy mode, typing test

**Typo**:
A typed character that doesn't match the expected one; it is marked but never blocks progress.
_Avoid_: Error, mistake

**Reflow**:
Presenting a book as one continuous column in reading order, discarding page geometry but keeping all content.
_Avoid_: Layout, rendering

**Typeable character**:
A letter, digit, space, or one of `. , ' ? !` — the only characters the user must type.
_Avoid_: Key, input char

**Auto-fill**:
Filling in a non-typeable character automatically as the cursor passes it.
_Avoid_: Skip

## Book structure

**Chapter**:
A top-level section of a book that the user can open, type, and track independently.
_Avoid_: Section, part

**Front matter / Back matter**:
Chapters outside the main body (copyright, contents, index, bibliography); typeable but excluded from book progress by default.
_Avoid_: Extras, appendix

**Prose**:
Running text the user types.
_Avoid_: Body, content

**Block**:
Non-prose content shown in the reflowed book but auto-passed: a figure (with its caption), table, code block, or equation.
_Avoid_: Asset, media, element

**Footnote**:
A note attached to prose by a marker, shown on hover and never typed.
_Avoid_: Endnote, annotation

**Heading**:
A chapter or section title; typed like prose. Sections are headings inside a chapter, not separately tracked.
_Avoid_: Title, subchapter

## Progress

**Caret**:
The position of the next character to type in a chapter.
_Avoid_: Cursor, pointer

**Skipped**:
Prose the caret was moved past without typing; not counted as progress.
_Avoid_: Ignored, unread

**Progress**:
The share of a chapter's typeable characters that have been typed (correctly or as typos). Book progress excludes front and back matter by default.
_Avoid_: Completion, score

**Session**:
A continuous stretch of typing, ended by leaving the book or prolonged idleness; the unit of history.
_Avoid_: Sitting, run

**Streak**:
Consecutive calendar days with any typing.
_Avoid_: Chain, habit

**Focus mode**:
The state while typing in which all interface except the book text fades away.
_Avoid_: Zen mode, fullscreen
