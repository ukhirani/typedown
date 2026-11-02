# 10: Moving around a chapter

**What to build:** I can scroll freely to re-read any part of a chapter without moving my Caret. Clicking anywhere moves the caret there. Prose I jump past without typing is marked Skipped and doesn't count as progress. Faint page markers show where the original PDF pages began, and a mini-outline of section headings shows where I am within the chapter and lets me jump.

**Blocked by:** 03 (Resume and progress)

**Status:** ready-for-agent

- [ ] Scrolling doesn't move the caret, and typing snaps the view back to the caret
- [ ] Clicking a character moves the caret there (engine: a move-caret input event)
- [ ] Prose jumped past is marked skipped and excluded from progress (engine test)
- [ ] Typing over skipped text turns it into typed text
- [ ] Faint page markers render between pages
- [ ] A mini-outline lists the section headings, highlights the current one, and jumps on click
