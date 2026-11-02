//! Import pipeline: a PDF goes in, a Book comes out. See docs/adr/0001.
//!
//! This is the import-pipeline test seam. External services sit behind [Ocr] and [Llm]
//! so tests can fake them.

mod parse;

use std::path::Path;

use crate::content::Book;

pub use parse::pdfium;

/// Reads a page image that has no usable text layer.
pub trait Ocr: Send + Sync {
  fn ocr(&self, page_png: &[u8]) -> Result<String, String>;
}

/// Runs Cleanup on one chapter's parsed source.
pub trait Llm: Send + Sync {
  fn cleanup(&self, chapter_source: &str) -> Result<String, String>;
}

pub struct Clients<'a> {
  pub ocr: &'a dyn Ocr,
  pub llm: &'a dyn Llm,
}

pub fn import(pdf: &Path, _clients: &Clients) -> Result<Book, String> {
  parse::parse(pdf)
}
