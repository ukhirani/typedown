//! The Library shelf: covers rendered from page one, book progress, removing a book.
//!
//! Covers live at `<app_data>/covers/<book_id>.jpg`; the webview loads them through the asset protocol.

use std::path::{Path, PathBuf};

use image::ImageFormat;
use pdfium_render::prelude::*;
use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::pipeline::pdfium;
use crate::store::Store;

type R<T> = Result<T, String>;

const COVER_HEIGHT: i32 = 400;

pub fn cover_path(data_dir: &Path, book_id: i64) -> PathBuf {
  data_dir.join("covers").join(format!("{book_id}.jpg"))
}

/// Renders the PDF's first page to a JPEG thumbnail at `out`.
pub fn render_cover(pdf: &Path, out: &Path) -> R<()> {
  let doc = pdfium().load_pdf_from_file(pdf, None).map_err(|e| format!("cannot open PDF: {e}"))?;
  let page = doc.pages().first().map_err(|e| e.to_string())?;
  let bitmap = page.render_with_config(&PdfRenderConfig::new().set_target_height(COVER_HEIGHT)).map_err(|e| e.to_string())?;
  let img = bitmap.as_image().map_err(|e| e.to_string())?.to_rgb8();
  std::fs::create_dir_all(out.parent().unwrap()).map_err(|e| e.to_string())?;
  img.save_with_format(out, ImageFormat::Jpeg).map_err(|e| e.to_string())
}

#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookProgress {
  pub book_id: i64,
  pub typed: i64,
  pub total: i64,
  /// Chapters whose total has never been counted; their typeable characters are missing from `total`.
  pub uncounted: i64,
}

impl Store {
  /// Typed/total summed per book, so the Library needn't load chapters.
  /// Per-book progress; front and back matter count only when `include_matter`.
  pub fn book_progress(&self, include_matter: bool) -> R<Vec<BookProgress>> {
    let conn = self.conn();
    let mut stmt = conn
      .prepare(
        "SELECT c.book_id, COALESCE(SUM(p.typed), 0), COALESCE(SUM(p.total), 0), SUM(p.total IS NULL) FROM chapters c
         LEFT JOIN chapter_progress p ON p.chapter_id = c.id WHERE ?1 OR c.kind = 'body' GROUP BY c.book_id",
      )
      .map_err(|e| e.to_string())?;
    let rows = stmt
      .query_map([include_matter], |r| Ok(BookProgress { book_id: r.get(0)?, typed: r.get(1)?, total: r.get(2)?, uncounted: r.get(3)? }))
      .map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
  }

  /// Deletes a book; chapters and their typed state cascade.
  pub fn delete_book(&self, book_id: i64) -> R<()> {
    self.conn().execute("DELETE FROM books WHERE id = ?1", [book_id]).map_err(|e| e.to_string())?;
    Ok(())
  }
}

/// Removes a book's rows, cover and extracted images.
pub fn remove_book(store: &Store, data_dir: &Path, book_id: i64) -> R<()> {
  store.delete_book(book_id)?;
  let gone = |r: std::io::Result<()>| match r {
    Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
    _ => Ok(()),
  };
  gone(std::fs::remove_file(cover_path(data_dir, book_id)))?;
  gone(std::fs::remove_dir_all(data_dir.join("images").join(book_id.to_string())))
}

pub fn data_dir(app: &AppHandle) -> R<PathBuf> {
  app.path().app_data_dir().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_book_progress(include_matter: bool, store: State<'_, Store>) -> R<Vec<BookProgress>> {
  store.book_progress(include_matter)
}

#[tauri::command]
pub fn delete_book(book_id: i64, app: AppHandle, store: State<'_, Store>) -> R<()> {
  remove_book(&store, &data_dir(&app)?, book_id)
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::content::{Book, Chapter, ChapterKind};
  use crate::progress::SavedState;

  #[test]
  fn removing_a_book_deletes_its_rows_and_files() {
    let store = Store::in_memory().unwrap();
    let ch = |t: &str| Chapter { title: t.into(), kind: ChapterKind::Body, rough: false, rough_reason: None, nodes: vec![], raw_nodes: vec![], ocr_pages: vec![] };
    let keep = store.insert_book(&Book { title: "Keep".into(), chapters: vec![ch("K")], images: vec![] }, "k.pdf").unwrap();
    let id = store.insert_book(&Book { title: "Gone".into(), chapters: vec![ch("One"), ch("Two")], images: vec![] }, "g.pdf").unwrap();
    let first = store.list_progress(id).unwrap()[0].chapter_id;
    store.save_typed_state(first, &SavedState { caret: 2, statuses: "cc".into() }, 2, 9).unwrap();
    assert_eq!(store.book_progress(true).unwrap().iter().find(|p| p.book_id == id), Some(&BookProgress { book_id: id, typed: 2, total: 9, uncounted: 1 }));

    let dir = std::env::temp_dir().join(format!("typedown-remove-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("covers")).unwrap();
    std::fs::write(cover_path(&dir, id), b"jpg").unwrap();
    std::fs::create_dir_all(dir.join("images").join(id.to_string())).unwrap();
    std::fs::write(dir.join("images").join(id.to_string()).join("a.png"), b"png").unwrap();

    remove_book(&store, &dir, id).unwrap();
    let count = |sql: &str| store.conn().query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!(count(&format!("SELECT COUNT(*) FROM books WHERE id = {id}")), 0);
    assert_eq!(count(&format!("SELECT COUNT(*) FROM chapters WHERE book_id = {id}")), 0);
    assert_eq!(count(&format!("SELECT COUNT(*) FROM chapter_progress WHERE chapter_id = {first}")), 0);
    assert_eq!(store.list_books().unwrap().iter().map(|b| b.id).collect::<Vec<_>>(), vec![keep]);
    assert!(!cover_path(&dir, id).exists());
    assert!(!dir.join("images").join(id.to_string()).exists());
    // Removing a book with no files still succeeds.
    remove_book(&store, &dir, keep).unwrap();
    std::fs::remove_dir_all(dir).ok();
  }
}
