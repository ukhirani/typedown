# 04: Settings screen and character rules

**What to build:** A single settings screen, persisted across launches, that later tickets add to. In this ticket it carries the case-sensitivity toggle (default case-sensitive). The typing engine also accepts keyboard equivalents: a straight `'` for curly apostrophes, the plain letter for accented letters (e for é), and the separate letters for ligatures (ﬁ, ﬂ).

**Blocked by:** 02 (Type-over core)

**Status:** done

- [x] A settings screen exists and settings persist in SQLite
- [x] A case-sensitivity toggle, default on; with it off, case never causes a typo (engine test)
- [x] `'` is accepted for `’` and `‘` (engine test)
- [x] The base letter is accepted for an accented letter (engine test)
- [x] Ligature characters are typed as their component letters (engine test)
