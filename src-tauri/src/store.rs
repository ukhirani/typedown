//! SQLite storage in the app data folder.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::{Connection, params};
use serde::Serialize;

use crate::content::{Book, Chapter, ChapterKind, Node};

pub struct Store(Mutex<Connection>);

impl Store {
  pub(crate) fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
    self.0.lock().unwrap()
  }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookSummary {
  pub id: i64,
  pub title: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterSummary {
  pub id: i64,
  pub idx: i64,
  pub title: String,
  pub kind: ChapterKind,
  pub rough: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterContent {
  pub id: i64,
  pub book_id: i64,
  pub title: String,
  pub kind: ChapterKind,
  pub rough: bool,
  pub nodes: Vec<Node>,
}

type R<T> = Result<T, String>;

fn e(err: rusqlite::Error) -> String {
  err.to_string()
}

impl Store {
  pub fn open(path: &Path) -> R<Self> {
    let conn = Connection::open(path).map_err(e)?;
    Self::init(conn)
  }

  pub fn in_memory() -> R<Self> {
    Self::init(Connection::open_in_memory().map_err(e)?)
  }

  fn init(conn: Connection) -> R<Self> {
    conn
      .execute_batch(
        "PRAGMA foreign_keys = ON;
         CREATE TABLE IF NOT EXISTS books (
           id INTEGER PRIMARY KEY,
           title TEXT NOT NULL,
           source_path TEXT NOT NULL,
           created_at INTEGER NOT NULL DEFAULT (unixepoch())
         );
         CREATE TABLE IF NOT EXISTS chapters (
           id INTEGER PRIMARY KEY,
           book_id INTEGER NOT NULL REFERENCES books(id) ON DELETE CASCADE,
           idx INTEGER NOT NULL,
           title TEXT NOT NULL,
           kind TEXT NOT NULL,
           rough INTEGER NOT NULL,
           nodes TEXT NOT NULL
         );",
      )
      .map_err(e)?;
    conn.execute_batch(crate::progress::SCHEMA).map_err(e)?;
    Ok(Store(Mutex::new(conn)))
  }

  pub fn insert_book(&self, book: &Book, source_path: &str) -> R<i64> {
    let mut conn = self.0.lock().unwrap();
    let tx = conn.transaction().map_err(e)?;
    tx.execute("INSERT INTO books (title, source_path) VALUES (?1, ?2)", params![book.title, source_path]).map_err(e)?;
    let book_id = tx.last_insert_rowid();
    for (idx, ch) in book.chapters.iter().enumerate() {
      insert_chapter(&tx, book_id, idx as i64, ch)?;
    }
    tx.commit().map_err(e)?;
    Ok(book_id)
  }

  pub fn list_books(&self) -> R<Vec<BookSummary>> {
    let conn = self.0.lock().unwrap();
    let mut stmt = conn.prepare("SELECT id, title FROM books ORDER BY created_at DESC, id DESC").map_err(e)?;
    let rows = stmt.query_map([], |r| Ok(BookSummary { id: r.get(0)?, title: r.get(1)? })).map_err(e)?;
    rows.collect::<Result<_, _>>().map_err(e)
  }

  pub fn list_chapters(&self, book_id: i64) -> R<Vec<ChapterSummary>> {
    let conn = self.0.lock().unwrap();
    let mut stmt = conn.prepare("SELECT id, idx, title, kind, rough FROM chapters WHERE book_id = ?1 ORDER BY idx").map_err(e)?;
    let rows = stmt
      .query_map([book_id], |r| {
        Ok(ChapterSummary {
          id: r.get(0)?,
          idx: r.get(1)?,
          title: r.get(2)?,
          kind: ChapterKind::parse(&r.get::<_, String>(3)?),
          rough: r.get(4)?,
        })
      })
      .map_err(e)?;
    rows.collect::<Result<_, _>>().map_err(e)
  }

  pub fn get_chapter(&self, chapter_id: i64) -> R<ChapterContent> {
    let conn = self.0.lock().unwrap();
    let (book_id, title, kind, rough, nodes): (i64, String, String, bool, String) = conn
      .query_row("SELECT book_id, title, kind, rough, nodes FROM chapters WHERE id = ?1", [chapter_id], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
      })
      .map_err(e)?;
    Ok(ChapterContent {
      id: chapter_id,
      book_id,
      title,
      kind: ChapterKind::parse(&kind),
      rough,
      nodes: serde_json::from_str(&nodes).map_err(|err| err.to_string())?,
    })
  }
}

fn insert_chapter(conn: &Connection, book_id: i64, idx: i64, ch: &Chapter) -> R<()> {
  let nodes = serde_json::to_string(&ch.nodes).map_err(|err| err.to_string())?;
  conn
    .execute(
      "INSERT INTO chapters (book_id, idx, title, kind, rough, nodes) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
      params![book_id, idx, ch.title, ch.kind.as_str(), ch.rough, nodes],
    )
    .map_err(e)?;
  Ok(())
}
