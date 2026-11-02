# 08: Background import

**What to build:** Chapter one is imported first, so I can start typing within about a minute while the remaining chapters finish in the background. The chapter list shows which chapters are still importing. If I close the app mid-import, it resumes on the next launch without redoing finished chapters or calling the OCR or LLM again for them.

**Blocked by:** 05 (Gemini Cleanup with the word check)

**Status:** ready-for-agent

- [ ] Chapter one becomes available before the others (pipeline test)
- [ ] Remaining chapters process in the background without blocking the UI
- [ ] The chapter list shows per-chapter import status
- [ ] Pipeline state is persisted; an interrupted import resumes, and the fake clients are not called again for finished chapters (pipeline test)
