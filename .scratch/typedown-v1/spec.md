# Typedown v1

Status: ready-for-agent

## Problem Statement

I want to actually read the books I own as PDFs, but when I read on a screen I skim, drift, and half-doze through pages without taking anything in. Typing tools like Monkeytype make me focused and leave me feeling productive, but they make me type random words, not books. Nothing lets me go through a real book by typing it out in a calm, distraction-free space, with figures, tables and chapters intact and my progress remembered.

## Solution

Typedown is a calm desktop app for one person. I import a PDF, and Typedown turns it into a reflowed **Book**: one quiet column in reading order, split into **Chapters**, with page decoration stripped away and every figure, table, code block and equation kept where it belongs. I open a chapter and read it by **type-over**: the text sits ghosted in place and fills in solid as I type it. Once I start typing, **focus mode** fades everything else away, so only the book and I are left. I type only letters, digits, spaces and basic punctuation; everything else **auto-fills**, and **blocks** and **footnotes** never interrupt the flow. Typedown remembers my exact **caret** in every chapter, tracks **progress**, keeps a **history** of **sessions** and a **streak**, and can show live WPM and accuracy if I want them. Themes, a smooth caret, typing sounds, ambient soundscapes and reading fonts are all toggleable.

## User Stories

### Library

1. As a reader, I want a library shelf showing all my books with their covers and progress, so that I can see what I'm reading at a glance.
2. As a reader, I want a prominent "Continue <book>, <chapter>" action on the home screen, so that I can drop straight back into focus mode where I left off.
3. As a reader, I want to import a PDF from my computer into the library, so that I can start typing it.
4. As a reader, I want to remove a book from my library, so that the shelf only holds what I care about.
5. As a reader, I want each book's cover taken from its first page, so that the shelf looks like a real bookshelf.
6. As a reader, I want book progress shown on each cover, so that I know how far through each book I am.

### Import

7. As a reader, I want chapter one ready to type within about a minute of importing, so that I don't wait for the whole book.
8. As a reader, I want the remaining chapters to finish importing in the background while I type, so that the rest of the book is ready when I get there.
9. As a reader, I want to see which chapters are still importing, so that I know what's available.
10. As a reader, I want PDFs with a real text layer parsed directly, so that the text is exact and the import is fast and cheap.
11. As a reader, I want scanned or image-only pages read by OCR, so that books without a text layer still work.
12. As a reader, I want chapters taken from the PDF's bookmarks, so that the chapter list matches the book's own structure.
13. As a reader, I want chapters detected automatically when the PDF has no bookmarks, so that every book still gets a chapter list.
14. As a reader, I want running headers, footers and page numbers removed, so that they don't break up the prose.
15. As a reader, I want words hyphenated across lines rejoined, and paragraphs split across pages merged, so that the text reads naturally.
16. As a reader, I want page colours, borders, watermarks and ornaments stripped, so that only text and figures sit on my theme background.
17. As a reader, I want multi-column pages put back into correct reading order, so that the reflowed text makes sense.
18. As a reader, I want the cleanup never to change the book's wording, so that I am typing the author's words and not an AI's paraphrase.
19. As a reader, I want a chapter whose cleanup failed or was rejected to still be typeable from the raw parsed text, marked as a **rough chapter**, so that a processing failure never blocks my reading.
20. As a reader, I want a Retry action on a rough chapter, so that I can try the cleanup again later.
21. As a reader, I want imports to resume after I close the app mid-import, so that I don't lose work or pay for processing twice.
22. As a reader, I want to enter my Gemini and Mistral API keys once in settings and have them stored securely, so that they aren't in a plain file.
23. As a reader, I want a clear message when an API key is missing or invalid, so that I know why a chapter came out rough.

### Book structure

24. As a reader, I want a flat chapter list I can open in any order, so that I can jump to the chapter I care about.
25. As a reader, I want section headings shown inside a chapter, with a mini-outline, so that I can see where I am within it.
26. As a reader, I want headings to be typed like prose, so that typing them anchors me in the structure.
27. As a reader, I want front matter and back matter kept as chapters but left out of book progress by default, so that the copyright page and index don't drag my percentage down.
28. As a reader, I want to be able to type front or back matter if I choose, so that nothing in the book is off-limits.
29. As a reader, I want a setting to include front and back matter in book progress, so that I can count them if I type them.
30. As a reader, I want faint page markers in the reflowed text, so that I can relate my position to the original PDF.

### Blocks and footnotes

31. As a reader, I want figures, photos and diagrams shown inline where they appear in the book, so that I don't miss anything the author showed.
32. As a reader, I want the caret to flow straight past figures, tables, code blocks and equations, so that they never stop my typing.
33. As a reader, I want a figure's caption shown with the figure and passed along with it, so that captions don't interrupt the prose.
34. As a reader, I want tables rendered faithfully as tables, so that I can read them as the author laid them out.
35. As a reader, I want code blocks rendered in a monospaced style, so that they stay legible.
36. As a reader, I want equations rendered as typeset maths, so that they look like they do in the book.
37. As a reader, I want figures on a soft paper-tone card, slightly dimmed and brightening on hover, so that white diagrams don't glare on dark themes.
38. As a reader, I want footnote markers in the prose that show the note on hover, so that I can read notes without typing them.

### Type-over

39. As a reader, I want the chapter text shown ghosted, filling in solid as I type each character, so that my reading and my typing happen in the same place.
40. As a reader, I want to type only letters, digits, spaces and `. , ' ? !`, so that typing stays a breeze.
41. As a reader, I want every other character (`: ; _ + { } ( ) "`, dashes, maths symbols and the like) to auto-fill as the caret reaches it, so that I'm never tested on symbols.
42. As a reader, I want curly apostrophes to accept a straight `'`, so that I can type them on a normal keyboard.
43. As a reader, I want accented letters to accept their plain letter (e for é), so that foreign words don't trip me up.
44. As a reader, I want ligatures (ﬁ, ﬂ) to accept their separate letters, so that they type naturally.
45. As a reader, I want a setting for whether letter case matters, defaulting to case-sensitive, so that I can choose how strict to be.
46. As a reader, I want a wrong character marked as a **typo** while I carry on, so that mistakes never break my flow.
47. As a reader, I want unlimited backspace back through the chapter, so that I can fix anything.
48. As a reader, I want either Space or Enter to take me from the end of one paragraph to the next, so that I don't have to remember which.
49. As a reader, I want the caret line kept centred while the text scrolls smoothly up, with nearby lines visible and the rest faded, so that my eyes stay in one place.
50. As a reader, I want to scroll freely to re-read any part of the chapter without moving my caret, so that I can look back.
51. As a reader, I want to click anywhere in the chapter to move my caret there, so that I can jump ahead or back.
52. As a reader, I want prose I jump past without typing marked as **skipped** and not counted as progress, so that my progress stays honest.
53. As a reader, I want typing over text I've already typed to replace what was there, so that a chapter has one typed state.
54. As a reader, I want a Reset chapter action that clears all typed text, so that I can start a chapter fresh.
55. As a reader, I want my exact caret position saved per chapter, so that I resume at the very character I stopped at.

### Focus mode and feel

56. As a reader, I want all interface except the book text to fade away as soon as I start typing, so that it's only me and the book.
57. As a reader, I want the interface to return when I stop typing or move the mouse, so that I can navigate.
58. As a reader, I want a smooth, animated caret, so that typing feels fluid.
59. As a reader, I want to choose from several themes, so that the app matches my mood and lighting.
60. As a reader, I want toggleable soft typing sounds with a choice of sound packs, so that typing feels tactile.
61. As a reader, I want toggleable ambient soundscapes (rain, café, fire), so that I can set a calm atmosphere.
62. As a reader, I want a choice of reading fonts (serif, sans, mono), so that the book text feels right to me.

### Progress, stats and history

63. As a reader, I want a subtle chapter and book progress bar, so that I feel the book moving without being distracted.
64. As a reader, I want optional live WPM and accuracy while typing, off by default, so that I can see my pace when I want it.
65. As a reader, I want a session to pause after about 10 seconds without typing, without counting the idle time, so that my stats reflect real typing.
66. As a reader, I want a session to end when I leave the book or after about 5 minutes idle, so that history groups my real reading sittings.
67. As a reader, I want a history of my sessions per book and per day (time, characters, WPM, accuracy), so that I can look back on my reading.
68. As a reader, I want a streak counting consecutive days with any typing at all, so that I'm nudged to come back without pressure.
69. As a reader, I want a chapter to show as complete once all its typeable characters are typed, so that I get a sense of finishing.

### Settings

70. As a reader, I want a single settings screen for API keys, case sensitivity, front/back-matter progress, live stats, caret, theme, sounds, soundscape and font, so that I can tune everything in one place.
71. As a reader, I want my settings remembered between launches, so that I set things once.

## Implementation Decisions

### Platform and stack

- Single-user, local-first desktop app built with Tauri: a Rust backend with a React + TypeScript frontend. No accounts, no server, no sync.
- PDF parsing uses PDFium through the `pdfium-render` Rust crate (BSD-licensed): text with positions, embedded images, outline/bookmarks, and page rasters for the OCR fallback. PyMuPDF was rejected because of its AGPL licence and a bundled Python runtime.
- Monkeytype's mechanics (caret, focus mode, live stats, themes, sounds) are reimplemented from scratch, not copied, to avoid GPL-3.0 obligations.

### Modules

**Import pipeline (Rust, deep module).** A single entry point takes a PDF and produces a Book incrementally, reporting per-chapter progress. Its stages are internal:
- *Parse*: PDFium extracts text runs with positions, images and the outline for each page, and flags a page as needing OCR when it has no usable text layer.
- *OCR fallback*: flagged pages are sent to Mistral OCR, which returns Markdown with tables, LaTeX and images.
- *Chapter split*: chapters come from the PDF outline; when there is none, cleanup detects chapter headings. Front and back matter are tagged.
- *Cleanup*: Gemini runs one pass per chapter to restore reading order, rejoin hyphenated words and split paragraphs, drop running headers/footers/page numbers, and tag blocks (figure with caption, table, code, equation), headings and footnotes. Its output is structured content, not free text.
- *Faithfulness check*: the word sequence of the cleaned chapter is compared with the word sequence of the parsed source, allowing only hyphenation and whitespace differences. If the check fails, the chapter falls back to raw parsed text and is flagged rough.
- *Ordering*: chapter one is processed first; the rest run in the background. Pipeline state is persisted so an interrupted import resumes without redoing finished chapters.
- The OCR and LLM clients sit behind narrow Rust traits (`ocr(page image) -> markdown`, `cleanup(chapter source) -> structured chapter`) so tests can fake them. These are the only two external boundaries.

**Typing engine (TypeScript, deep module, pure, no DOM).** Takes a chapter's content and a stream of input events and exposes the chapter's typed state. It owns:
- Character classification: typeable (letters, digits, space, `. , ' ? !`) or auto-fill (everything else). Typeable equivalence: curly apostrophe ↔ `'`, accented letter ↔ base letter, ligature ↔ its letters, and case-insensitive matching when the setting is off.
- Caret movement, auto-fill advancing, typos, unlimited backspace, overwrite-in-place, Space/Enter at paragraph ends, clicking to move the caret (marking jumped-over prose as skipped), and reset.
- Blocks and footnotes take no part in typing; the caret passes blocks automatically.
- Progress: typed typeable characters ÷ total typeable characters per chapter, and book progress over body chapters (front/back matter included only when the setting is on).
- Stats and sessions: live WPM and accuracy, a pause after ~10 s idle (not counted), a session ending on leaving the book or ~5 min idle, and streaks computed from session days.
- Suggested interface shape: `createChapterSession(content, settings, savedState?)` returning an object with `input(event)`, `state()` (caret, per-character status of typed/typo/skipped/untyped/auto-filled, progress, live stats) and `serialize()`. A separate pure `summarizeHistory(sessions, today)` returns streaks and per-day and per-book totals.

**Storage (Rust).** SQLite in the app data folder holds books, chapters and their structured content, per-chapter typed state, sessions and settings. Extracted images are stored as files beside the database. API keys live in the Windows Credential Manager via the OS keychain, never in the database or config files.

**Reader UI (React).** Renders reflowed chapter content: prose spans styled by per-character status, a centred caret line with smooth scrolling and faded distant lines, inline blocks (figure cards with dimming, tables, monospaced code, typeset maths), footnote hovers, faint page markers, and the mini-outline. Focus mode fades all chrome on the first keystroke and restores it on idle or mouse movement.

**Library, Settings, Ambience (React).** Library shelf with covers, progress and Continue; import trigger and per-chapter import status; Retry on rough chapters. The settings screen covers every toggle listed in the stories. Ambience plays toggleable typing-sound packs and soundscapes.

### Content model

A chapter's content is an ordered list of nodes: `heading` (typed), `paragraph` (typed prose with inline footnote markers), `block` (figure+caption, table, code or equation; auto-passed) and `pageMarker` (display only). Each chapter carries flags for body, front or back matter, and for rough.

## Testing Decisions

- Good tests exercise external behaviour only, through the two agreed seams, and never internal stages, private helpers or how state is stored. A test should still pass after any refactor that keeps behaviour the same.
- **Seam 1 – Typing engine.** Feed chapter content and an input event sequence into `createChapterSession`, then assert on `state()`. Cover: auto-fill of symbols; apostrophe, accent and ligature equivalence; the case-sensitivity setting; typo marking without blocking; unlimited backspace; overwrite; Space and Enter at paragraph end; the caret passing blocks; click-jump marking skipped prose; progress excluding skipped prose; book progress with and without front/back matter; serialize/resume round-trips to the exact caret; idle pause and session end using an injected clock; and streak calculation through `summarizeHistory`.
- **Seam 2 – Import pipeline.** Feed small fixture PDFs (a clean text-layer book with an outline, one without an outline, a scanned page, a two-column page, a page with a figure and a table) through the pipeline with faked OCR and LLM clients, then assert on the resulting Book. Cover: chapters from the outline; the fallback chapter detection path; OCR invoked only for flagged pages; headers, footers and page numbers removed; hyphen rejoining; blocks tagged; a fake LLM that rewords text triggering the faithfulness check, giving a rough chapter with raw text; a fake LLM error giving a rough chapter; chapter one becoming available before the rest; and an interrupted import resuming without re-calling the clients for finished chapters.
- UI, sounds, themes and storage get no automated tests in v1; they are verified by hand.
- Prior art: none. The repository has no code yet, so these tests set the pattern.

## Out of Scope

- Multiple users, accounts, cloud sync, or any server component.
- Non-PDF formats (EPUB, MOBI, web articles).
- Page-faithful layout (columns and page geometry as in the PDF); v1 reflows only.
- Typing figures, captions, tables, code, equations or footnotes.
- Multiple passes of the same chapter with separate progress; one typed state per chapter.
- A per-session results screen.
- Daily goals, notifications and reminders.
- Local or offline OCR (PaddleOCR-VL); the machine has no CUDA GPU.
- Making figure backgrounds transparent or inverting diagrams.
- Mobile apps and the web version.
- Distribution, auto-update and code signing.

## Further Notes

- The user explicitly chose to ship every feature in v1. The import pipeline is the riskiest part (messy PDFs, LLM faithfulness), so build and validate it against real books early, before polishing the ambience features.
- Both API calls cost money per book: Mistral only for OCR-flagged pages, Gemini once per chapter. Persisting pipeline state avoids paying twice.
- Vocabulary follows `GLOSSARY.md` (Book, Chapter, Type-over, Typo, Typeable character, Auto-fill, Block, Footnote, Caret, Skipped, Progress, Session, Streak, Focus mode, Import, Cleanup, Rough chapter).
- The import pipeline design (native parse → OCR fallback → LLM cleanup with a word-level faithfulness check) is a candidate for an ADR.
