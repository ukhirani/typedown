# 07: Chapter detection and front/back matter

**What to build:** When a PDF has no bookmarks, Cleanup detects chapter headings so every book still gets a chapter list. Front matter and back matter (copyright, contents, acknowledgements, index, bibliography) are tagged. They stay typeable but are left out of book progress by default, and a setting includes them.

**Blocked by:** 03 (Resume and progress), 05 (Gemini Cleanup with the word check)

**Status:** ready-for-agent

- [ ] Pipeline test: a fixture PDF without an outline plus a fake LLM produces the detected chapters
- [ ] Front and back matter chapters are tagged and visibly distinguished in the chapter list
- [ ] Book progress excludes front and back matter by default (engine test)
- [ ] A settings toggle includes front and back matter in book progress
