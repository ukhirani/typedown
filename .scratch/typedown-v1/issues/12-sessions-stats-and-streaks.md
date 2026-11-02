# 12: Sessions, stats and streaks

**What to build:** Optional live WPM and accuracy appear while typing (toggleable, off by default). A Session pauses after about 10 seconds without typing (idle time not counted) and ends when I leave the book or after about 5 minutes idle. Sessions are recorded with time, characters, WPM and accuracy. A history view shows totals per book and per day, plus my Streak: consecutive days with any typing at all.

**Blocked by:** 03 (Resume and progress), 04 (Settings screen and character rules)

**Status:** ready-for-agent

- [ ] The engine reports live WPM and accuracy; tests use an injected clock
- [ ] Idle pause after ~10 s is excluded from session time (engine test)
- [ ] A session ends on leaving the book or ~5 min idle (engine test)
- [ ] Sessions are persisted in SQLite
- [ ] Pure `summarizeHistory(sessions, today)` returns the streak and per-day and per-book totals (tested across a missed day, today and timezone day boundaries)
- [ ] Live stats toggle in settings, off by default; the history view is reachable from the library
