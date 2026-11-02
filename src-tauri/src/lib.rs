pub mod content;
pub mod pipeline;
pub mod progress;
pub mod store;

use std::path::PathBuf;

use tauri::{Manager, State};

use pipeline::{Clients, Llm, Ocr};
use store::{BookSummary, ChapterContent, ChapterSummary, Store};

/// Placeholder clients until Cleanup (ticket 05) and OCR (ticket 09) exist.
struct Unconfigured;

impl Ocr for Unconfigured {
  fn ocr(&self, _: &[u8]) -> Result<String, String> {
    Err("OCR is not configured".into())
  }
}

impl Llm for Unconfigured {
  fn cleanup(&self, _: &str) -> Result<String, String> {
    Err("Cleanup is not configured".into())
  }
}

#[tauri::command]
async fn import_pdf(path: String, store: State<'_, Store>) -> Result<i64, String> {
  let pdf = PathBuf::from(&path);
  let book = tauri::async_runtime::spawn_blocking(move || pipeline::import(&pdf, &Clients { ocr: &Unconfigured, llm: &Unconfigured }))
    .await
    .map_err(|e| e.to_string())??;
  store.insert_book(&book, &path)
}

#[tauri::command]
fn list_books(store: State<'_, Store>) -> Result<Vec<BookSummary>, String> {
  store.list_books()
}

#[tauri::command]
fn list_chapters(book_id: i64, store: State<'_, Store>) -> Result<Vec<ChapterSummary>, String> {
  store.list_chapters(book_id)
}

#[tauri::command]
fn get_chapter(chapter_id: i64, store: State<'_, Store>) -> Result<ChapterContent, String> {
  store.get_chapter(chapter_id)
}

#[tauri::command]
fn get_settings(store: State<'_, Store>) -> Result<serde_json::Value, String> {
  store.get_settings()
}

#[tauri::command]
fn set_settings(settings: serde_json::Value, store: State<'_, Store>) -> Result<(), String> {
  store.set_settings(&settings)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_dialog::init())
    .setup(|app| {
      if cfg!(debug_assertions) {
        app.handle().plugin(tauri_plugin_log::Builder::default().level(log::LevelFilter::Info).build())?;
      }
      let data_dir = app.path().app_data_dir()?;
      std::fs::create_dir_all(&data_dir)?;
      if let Ok(res) = app.path().resource_dir() {
        if std::env::var_os("PDFIUM_DIR").is_none() && res.join("pdfium").exists() {
          // SAFETY: set once during single-threaded setup, before PDFium is first bound.
          unsafe { std::env::set_var("PDFIUM_DIR", res.join("pdfium")) };
        }
      }
      app.manage(Store::open(&data_dir.join("typedown.db"))?);
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      import_pdf, list_books, list_chapters, get_chapter, get_settings, set_settings,
      progress::save_typed_state,
      progress::get_typed_state,
      progress::list_progress,
      progress::continue_target,
    ])
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
