pub mod content;
pub mod gemini;
pub mod keys;
pub mod library;
pub mod pipeline;
pub mod progress;
pub mod sessions;
pub mod store;

use std::path::{Path, PathBuf};

use serde::Serialize;
use tauri::{Manager, State};

use content::Node;
use pipeline::{Clients, Llm, Ocr};
use store::{BookSummary, ChapterContent, ChapterSummary, Store};

/// Placeholder OCR until ticket 09.
struct Unconfigured;

impl Ocr for Unconfigured {
  fn ocr(&self, _: &[u8]) -> Result<String, String> {
    Err("OCR is not configured".into())
  }
}

/// Stands in for Gemini when no key is stored, so chapters come out rough with a reason.
struct NoKey;

impl Llm for NoKey {
  fn cleanup(&self, _: &str) -> Result<Vec<Node>, String> {
    Err("No Gemini API key is set. Add one in Settings, then Retry.".into())
  }
}

fn llm() -> Box<dyn Llm> {
  match keys::get("gemini") {
    Some(key) => Box::new(gemini::Gemini::new(key)),
    None => Box::new(NoKey),
  }
}

#[tauri::command]
async fn import_pdf(path: String, app: tauri::AppHandle, store: State<'_, Store>) -> Result<i64, String> {
  let pdf = PathBuf::from(&path);
  let book = tauri::async_runtime::spawn_blocking(move || pipeline::import(&pdf, &Clients { ocr: &Unconfigured, llm: llm().as_ref() }))
    .await
    .map_err(|e| e.to_string())??;
  let id = store.insert_book(&book, &path)?;
  save_images(&app, id, &book.images)?;
  // A missing cover only costs the shelf its picture.
  if let Err(err) = library::render_cover(Path::new(&path), &library::cover_path(&library::data_dir(&app)?, id)) {
    log::warn!("cover for book {id}: {err}");
  }
  Ok(id)
}

/// Writes a book's embedded images to `<app data>/images/<book id>/`, where Figure blocks point.
fn save_images(app: &tauri::AppHandle, book_id: i64, images: &[(String, Vec<u8>)]) -> Result<(), String> {
  let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("images").join(book_id.to_string());
  std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
  images.iter().try_for_each(|(name, png)| std::fs::write(dir.join(name), png)).map_err(|e| format!("cannot save images: {e}"))
}

/// Re-runs Cleanup for one chapter from its stored parsed source.
#[tauri::command]
async fn retry_cleanup(chapter_id: i64, store: State<'_, Store>) -> Result<(), String> {
  let raw = store.raw_nodes(chapter_id)?;
  let cleaned = tauri::async_runtime::spawn_blocking(move || pipeline::clean_chapter(&raw, llm().as_ref())).await.map_err(|e| e.to_string())?;
  store.set_cleanup(chapter_id, &cleaned.nodes, cleaned.rough_reason.as_deref())
}

#[tauri::command]
fn set_api_key(service: String, key: String) -> Result<(), String> {
  keys::set(&service, &key)
}

#[derive(Serialize)]
struct ApiKeyStatus {
  gemini: bool,
  mistral: bool,
}

#[tauri::command]
fn api_key_status() -> ApiKeyStatus {
  ApiKeyStatus { gemini: keys::get("gemini").is_some(), mistral: keys::get("mistral").is_some() }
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
      import_pdf, retry_cleanup, set_api_key, api_key_status, list_books, list_chapters, get_chapter, get_settings, set_settings,
      progress::save_typed_state,
      progress::get_typed_state,
      progress::list_progress,
      progress::continue_target,
      library::list_book_progress,
      library::delete_book,
      sessions::record_session,
      sessions::list_sessions,
    ])
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
