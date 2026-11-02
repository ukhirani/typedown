# 02: Type-over core

**What to build:** Opening a chapter shows its text ghosted, and it fills in solid as I type. I type only Typeable characters (letters, digits, space, `. , ' ? !`); every other character Auto-fills as the Caret reaches it. A wrong character is marked as a Typo and I carry on. Backspace reaches all the way back through the chapter. Typing over already-typed text replaces it. Space or Enter both move me from the end of one paragraph to the next. The caret line stays centred while the text scrolls smoothly up, with nearby lines visible and the rest faded. This ticket builds the pure TypeScript typing engine (`createChapterSession(content, settings, savedState?)` exposing `input`, `state`, `serialize`), which is the typing-engine test seam.

**Blocked by:** 01 (Walking skeleton)

**Status:** ready-for-agent

- [ ] The typing engine is pure TypeScript with no DOM dependency, and its tests go through `createChapterSession` only
- [ ] Non-typeable characters auto-fill as the caret reaches them (tested with `: ; _ + { } ( ) "`, dashes and maths symbols)
- [ ] A wrong key marks a typo and the caret still advances
- [ ] Backspace works back to the start of the chapter
- [ ] Typing over typed text replaces its status
- [ ] Space and Enter are both accepted at a paragraph end
- [ ] The reader renders per-character status (untyped, typed, typo, auto-filled) and keeps the caret line vertically centred with smooth scrolling
