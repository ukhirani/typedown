//! Recorded Sessions, the unit of history. Timing and stats are computed by the frontend (src/engine/session.ts).
//!
//! No foreign key to books: history and the Streak outlive a removed book.

use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::store::Store;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS sessions (
  id INTEGER PRIMARY KEY,
  book_id INTEGER NOT NULL,
  chapter_id INTEGER NOT NULL,
  started_at INTEGER NOT NULL,
  ended_at INTEGER NOT NULL,
  active_ms INTEGER NOT NULL,
  chars INTEGER NOT NULL,
  correct INTEGER NOT NULL,
  keystrokes INTEGER NOT NULL,
  wpm REAL NOT NULL,
  accuracy REAL NOT NULL
);";

type R<T> = Result<T, String>;

fn e(err: rusqlite::Error) -> String {
  err.to_string()
}

/// Times are Unix milliseconds.
#[derive(Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStats {
  pub started_at: i64,
  pub ended_at: i64,
  pub active_ms: i64,
  pub chars: i64,
  pub correct: i64,
  pub keystrokes: i64,
  pub wpm: f64,
  pub accuracy: f64,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionRecord {
  pub book_id: i64,
  pub book_title: Option<String>,
  pub chapter_id: i64,
  #[serde(flatten)]
  pub stats: SessionStats,
}

impl Store {
  pub fn record_session(&self, book_id: i64, chapter_id: i64, s: &SessionStats) -> R<()> {
    self
      .conn()
      .execute(
        "INSERT INTO sessions (book_id, chapter_id, started_at, ended_at, active_ms, chars, correct, keystrokes, wpm, accuracy)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![book_id, chapter_id, s.started_at, s.ended_at, s.active_ms, s.chars, s.correct, s.keystrokes, s.wpm, s.accuracy],
      )
      .map_err(e)?;
    Ok(())
  }

  /// Every Session, oldest first. ponytail: loads all rows; add a date range if history grows large.
  pub fn list_sessions(&self) -> R<Vec<SessionRecord>> {
    let conn = self.conn();
    let mut stmt = conn
      .prepare(
        "SELECT s.book_id, b.title, s.chapter_id, s.started_at, s.ended_at, s.active_ms, s.chars, s.correct, s.keystrokes, s.wpm, s.accuracy
         FROM sessions s LEFT JOIN books b ON b.id = s.book_id ORDER BY s.started_at",
      )
      .map_err(e)?;
    let rows = stmt
      .query_map([], |r| {
        Ok(SessionRecord {
          book_id: r.get(0)?,
          book_title: r.get(1)?,
          chapter_id: r.get(2)?,
          stats: SessionStats {
            started_at: r.get(3)?,
            ended_at: r.get(4)?,
            active_ms: r.get(5)?,
            chars: r.get(6)?,
            correct: r.get(7)?,
            keystrokes: r.get(8)?,
            wpm: r.get(9)?,
            accuracy: r.get(10)?,
          },
        })
      })
      .map_err(e)?;
    rows.collect::<Result<_, _>>().map_err(e)
  }
}

#[tauri::command]
pub fn record_session(book_id: i64, chapter_id: i64, session: SessionStats, store: State<'_, Store>) -> R<()> {
  store.record_session(book_id, chapter_id, &session)
}

#[tauri::command]
pub fn list_sessions(store: State<'_, Store>) -> R<Vec<SessionRecord>> {
  store.list_sessions()
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::content::{Book, Chapter, ChapterKind};

  #[test]
  fn records_and_lists_sessions_with_book_titles() {
    let store = Store::in_memory().unwrap();
    let ch = Chapter { title: "One".into(), kind: ChapterKind::Body, rough: false, rough_reason: None, nodes: vec![], raw_nodes: vec![], ocr_pages: vec![] };
    let book_id = store.insert_book(&Book { title: "B".into(), chapters: vec![ch], images: vec![] }, "b.pdf").unwrap();
    let s = |started_at| SessionStats { started_at, ended_at: started_at + 60_000, active_ms: 50_000, chars: 300, correct: 290, keystrokes: 310, wpm: 69.6, accuracy: 0.935 };
    store.record_session(book_id, 7, &s(2_000)).unwrap();
    store.record_session(999, 8, &s(1_000)).unwrap();
    let rows = store.list_sessions().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!((rows[0].book_id, rows[0].book_title.as_deref(), &rows[0].stats), (999, None, &s(1_000)));
    assert_eq!((rows[1].book_title.as_deref(), rows[1].chapter_id), (Some("B"), 7));
  }
}
