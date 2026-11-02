pub mod content;
pub mod gemini;
pub mod keys;
pub mod pipeline;
pub mod progress;
pub mod store;

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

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

/// Parses the PDF and stores the book with every chapter pending, then cleans the chapters in
/// the background. Returns as soon as the book is in the library.
#[tauri::command]
async fn import_pdf(path: String, app: AppHandle, store: State<'_, Store>) -> Result<i64, String> {
  let pdf = PathBuf::from(&path);
  let book = tauri::async_runtime::spawn_blocking(move || pipeline::parse_book(&pdf)).await.map_err(|e| e.to_string())??;
  let book_id = store.insert_book(&book, &path)?;
  spawn_import(app, vec![book_id]);
  Ok(book_id)
}

/// Cleans the books' unfinished chapters on a background thread, chapter one first, emitting
/// `import-progress` with the book id whenever a chapter's status changes.
fn spawn_import(app: AppHandle, book_ids: Vec<i64>) {
  std::thread::spawn(move || {
    let llm = llm();
    let clients = Clients { ocr: &Unconfigured, llm: llm.as_ref() };
    let store = app.state::<Store>();
    for book_id in book_ids {
      let emit = |_| {
        let _ = app.emit("import-progress", book_id);
      };
      if let Err(err) = pipeline::run(&store, book_id, &clients, emit) {
        log::error!("import of book {book_id} stopped: {err}");
      }
    }
  });
}

/// Re-runs Cleanup for one chapter from its stored parsed source.
#[tauri::command]
async fn retry_cleanup(chapter_id: i64, store: State<'_, Store>) -> Result<(), String> {
  let mut ch = store.load_chapter(chapter_id)?;
  let ch = tauri::async_runtime::spawn_blocking(move || {
    let llm = llm();
    pipeline::clean(&mut ch, &Clients { ocr: &Unconfigured, llm: llm.as_ref() });
    ch
  })
  .await
  .map_err(|e| e.to_string())?;
  store.save_cleaned(chapter_id, &ch)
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
      let store = Store::open(&data_dir.join("typedown.db"))?;
      // Resume any Import the app was closed in the middle of.
      let unfinished = store.unfinished_books()?;
      app.manage(store);
      if !unfinished.is_empty() {
        spawn_import(app.handle().clone(), unfinished);
      }
      Ok(())
    })
    .invoke_handler(tauri::generate_handler![
      import_pdf, retry_cleanup, set_api_key, api_key_status, list_books, list_chapters, get_chapter, get_settings, set_settings,
      progress::save_typed_state,
      progress::get_typed_state,
      progress::list_progress,
      progress::continue_target,
    ])
    .run(tauri::generate_context!())
    .expect("error while building tauri application");
}
