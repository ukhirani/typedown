# 05: Gemini Cleanup with the word check

**What to build:** After parsing, each chapter goes through a Gemini Cleanup pass that restores reading order (including multi-column pages), rejoins words hyphenated across lines and paragraphs split across pages, drops running headers, footers and page numbers, and strips page decoration. Cleanup returns structured content in the content model, never free text. A word-level check compares the cleaned chapter's word sequence with the parsed source, allowing only hyphenation and whitespace differences. If it fails, or Gemini errors, the chapter falls back to raw parsed text as a Rough chapter, shown as rough with a Retry action. I enter my Gemini API key in settings; it is stored in the Windows Credential Manager via the OS keychain, never in a file. A missing or invalid key gives a clear message and rough chapters. See ADR 0001.

**Blocked by:** 01 (Walking skeleton), 04 (Settings screen and character rules)

**Status:** ready-for-agent

- [ ] Gemini API key field in settings, stored via the OS keychain
- [ ] Cleanup runs once per chapter and produces structured nodes
- [ ] A pipeline test with a fake LLM shows headers, footers and page numbers removed and hyphens rejoined
- [ ] A pipeline test with a fake LLM that rewords text produces a rough chapter containing the raw parsed text
- [ ] A pipeline test with a fake LLM error produces a rough chapter
- [ ] Rough chapters are marked in the chapter list and offer a Retry that re-runs cleanup
- [ ] A missing or invalid key shows a clear message explaining why chapters are rough
