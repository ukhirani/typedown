//! Background Import: cleans a stored book's chapters one by one, chapter one first.

use std::path::PathBuf;

use super::{Clients, clean};
use crate::store::Store;

/// Cleans every `pending` or interrupted `cleaning` chapter of a stored book, in book order,
/// saving each result as it lands. Finished chapters are never touched again, so calling this
/// after an interruption resumes the Import without re-calling OCR or the LLM for them.
/// `on_update` gets the chapter id whenever a chapter's status changes.
pub fn run(store: &Store, book_id: i64, clients: &Clients, mut on_update: impl FnMut(i64)) -> Result<(), String> {
  let pdf = PathBuf::from(store.source_path(book_id)?);
  for id in store.unfinished_chapters(book_id)? {
    store.set_status(id, "cleaning")?;
    on_update(id);
    let mut ch = store.load_chapter(id)?;
    clean(&pdf, &mut ch, clients);
    store.save_cleaned(id, &ch)?;
    on_update(id);
  }
  Ok(())
}
