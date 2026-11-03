//! Typed state and Progress per chapter, and the Library's Continue target.
//!
//! Typed/total counts come from the frontend typing engine, so the Library never loads chapter content.

use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::content::ChapterKind;
use crate::store::Store;

pub const SCHEMA: &str = "CREATE TABLE IF NOT EXISTS chapter_progress (
  chapter_id INTEGER PRIMARY KEY REFERENCES chapters(id) ON DELETE CASCADE,
  caret INTEGER NOT NULL,
  statuses TEXT NOT NULL,
  typed INTEGER NOT NULL,
  total INTEGER NOT NULL,
  last_typed_at INTEGER
);";

type R<T> = Result<T, String>;

fn e(err: rusqlite::Error) -> String {
  err.to_string()
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedState {
  pub caret: i64,
  pub statuses: String,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterProgress {
  pub chapter_id: i64,
  pub kind: ChapterKind,
  pub typed: i64,
  /// None until the chapter's typeable characters have been counted.
  pub total: Option<i64>,
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContinueTarget {
  pub book_id: i64,
  pub book_title: String,
  pub chapter_id: i64,
  pub chapter_title: String,
}

impl Store {
  /// Upserts a chapter's typed state. Saving with nothing typed (a reset, or just counting the total)
  /// clears last_typed_at, so the chapter stops being a Continue candidate.
  pub fn save_typed_state(&self, chapter_id: i64, state: &SavedState, typed: i64, total: i64) -> R<()> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    let last = (typed > 0).then_some(now);
    self
      .conn()
      .execute(
        "INSERT INTO chapter_progress (chapter_id, caret, statuses, typed, total, last_typed_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(chapter_id) DO UPDATE SET caret = ?2, statuses = ?3, typed = ?4, total = ?5, last_typed_at = ?6",
        params![chapter_id, state.caret, state.statuses, typed, total, last],
      )
      .map_err(e)?;
    Ok(())
  }

  pub fn typed_state(&self, chapter_id: i64) -> R<Option<SavedState>> {
    self
      .conn()
      .query_row("SELECT caret, statuses FROM chapter_progress WHERE chapter_id = ?1", [chapter_id], |r| {
        Ok(SavedState { caret: r.get(0)?, statuses: r.get(1)? })
      })
      .optional()
      .map_err(e)
  }

  pub fn list_progress(&self, book_id: i64) -> R<Vec<ChapterProgress>> {
    let conn = self.conn();
    let mut stmt = conn
      .prepare(
        "SELECT c.id, c.kind, COALESCE(p.typed, 0), p.total FROM chapters c
         LEFT JOIN chapter_progress p ON p.chapter_id = c.id WHERE c.book_id = ?1 ORDER BY c.idx",
      )
      .map_err(e)?;
    let rows = stmt
      .query_map([book_id], |r| {
        Ok(ChapterProgress { chapter_id: r.get(0)?, kind: ChapterKind::parse(&r.get::<_, String>(1)?), typed: r.get(2)?, total: r.get(3)? })
      })
      .map_err(e)?;
    rows.collect::<Result<_, _>>().map_err(e)
  }

  /// The most recently typed chapter across the Library.
  pub fn continue_target(&self) -> R<Option<ContinueTarget>> {
    self
      .conn()
      .query_row(
        "SELECT b.id, b.title, c.id, c.title FROM chapter_progress p
         JOIN chapters c ON c.id = p.chapter_id JOIN books b ON b.id = c.book_id
         WHERE p.last_typed_at IS NOT NULL ORDER BY p.last_typed_at DESC LIMIT 1",
        [],
        |r| Ok(ContinueTarget { book_id: r.get(0)?, book_title: r.get(1)?, chapter_id: r.get(2)?, chapter_title: r.get(3)? }),
      )
      .optional()
      .map_err(e)
  }
}

#[tauri::command]
pub fn save_typed_state(chapter_id: i64, caret: i64, statuses: String, typed: i64, total: i64, store: State<'_, Store>) -> R<()> {
  store.save_typed_state(chapter_id, &SavedState { caret, statuses }, typed, total)
}

#[tauri::command]
pub fn get_typed_state(chapter_id: i64, store: State<'_, Store>) -> R<Option<SavedState>> {
  store.typed_state(chapter_id)
}

#[tauri::command]
pub fn list_progress(book_id: i64, store: State<'_, Store>) -> R<Vec<ChapterProgress>> {
  store.list_progress(book_id)
}

#[tauri::command]
pub fn continue_target(store: State<'_, Store>) -> R<Option<ContinueTarget>> {
  store.continue_target()
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::content::{Book, Chapter};

  fn book(title: &str) -> Book {
    let ch = |t: &str| Chapter { title: t.into(), kind: ChapterKind::Body, rough: false, rough_reason: None, nodes: vec![], raw_nodes: vec![], ocr_pages: vec![] };
    Book { title: title.into(), chapters: vec![ch("One"), ch("Two")], images: Vec::new() }
  }

  #[test]
  fn saves_loads_and_resets_typed_state() {
    let store = Store::in_memory().unwrap();
    let book_id = store.insert_book(&book("B"), "b.pdf").unwrap();
    let ids: Vec<i64> = store.list_progress(book_id).unwrap().iter().map(|p| p.chapter_id).collect();
    assert_eq!(store.typed_state(ids[0]).unwrap(), None);
    assert_eq!(store.continue_target().unwrap(), None);

    let saved = SavedState { caret: 3, statuses: "cxc..".into() };
    store.save_typed_state(ids[0], &saved, 3, 5).unwrap();
    store.save_typed_state(ids[1], &SavedState { caret: 0, statuses: String::new() }, 0, 7).unwrap();
    assert_eq!(store.typed_state(ids[0]).unwrap(), Some(saved));
    let progress = store.list_progress(book_id).unwrap();
    assert_eq!((progress[0].typed, progress[0].total), (3, Some(5)));
    assert_eq!((progress[1].typed, progress[1].total), (0, Some(7)));
    assert_eq!(store.continue_target().unwrap().unwrap().chapter_id, ids[0]);

    // Reset: nothing typed, total kept, no longer a Continue candidate.
    store.save_typed_state(ids[0], &SavedState { caret: 0, statuses: String::new() }, 0, 5).unwrap();
    assert_eq!(store.list_progress(book_id).unwrap()[0].typed, 0);
    assert_eq!(store.continue_target().unwrap(), None);
  }

  #[test]
  fn continue_picks_most_recently_typed_chapter() {
    let store = Store::in_memory().unwrap();
    let a = store.insert_book(&book("A"), "a.pdf").unwrap();
    let b = store.insert_book(&book("B"), "b.pdf").unwrap();
    let typed = SavedState { caret: 1, statuses: "c".into() };
    store.save_typed_state(store.list_progress(a).unwrap()[1].chapter_id, &typed, 1, 1).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let b0 = store.list_progress(b).unwrap()[0].chapter_id;
    store.save_typed_state(b0, &typed, 1, 1).unwrap();
    let t = store.continue_target().unwrap().unwrap();
    assert_eq!((t.book_title.as_str(), t.chapter_id, t.chapter_title.as_str()), ("B", b0, "One"));
  }
}
