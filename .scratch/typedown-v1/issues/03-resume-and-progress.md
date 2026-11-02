# 03: Resume and progress

**What to build:** Typedown remembers my exact Caret and typed state in every chapter, so reopening a chapter resumes at the very character I stopped at. A subtle progress bar shows chapter Progress and book progress (typed typeable characters ÷ total typeable characters). A chapter shows as complete once every typeable character is typed. A Reset chapter action clears all typed text. The Library's home screen has a prominent "Continue <book>, <chapter>" action that drops me straight into that chapter.

**Blocked by:** 02 (Type-over core)

**Status:** ready-for-agent

- [ ] `serialize()` → save → reload → `createChapterSession(..., savedState)` resumes at the exact caret with identical per-character status (engine test)
- [ ] Typed state is saved to SQLite on every change, debounced, and survives an app restart
- [ ] Chapter and book progress are computed by the engine and shown as a subtle bar
- [ ] A chapter is marked complete when all its typeable characters are typed
- [ ] Reset chapter clears its typed state and its progress
- [ ] "Continue" on the library opens the most recently typed chapter at its caret
