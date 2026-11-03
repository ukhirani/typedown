//! Import pipeline: a PDF goes in, a Book comes out. See docs/adr/0001.
//!
//! This is the import-pipeline test seam. [parse_book] is fast and gives raw chapters;
//! [clean] runs the slow, paid stages on one chapter; [run] drives them for a stored book in
//! the background. External services sit behind [Ocr] and [Llm] so tests can fake them.

mod cleanup;
mod images;
mod ocr;
mod orchestrate;
mod parse;

use std::path::Path;

use crate::content::{Book, Chapter, Node};

pub use cleanup::{Cleaned, clean_chapter, faithful};
pub use orchestrate::run;
pub use parse::pdfium;

/// Reads a page image (JPEG) that has no usable text layer and returns its text as Markdown.
/// Errors are user-facing.
pub trait Ocr: Send + Sync {
  fn ocr(&self, page_jpeg: &[u8]) -> Result<String, String>;
}

/// Runs Cleanup on one chapter's parsed source (paragraphs separated by blank lines,
/// page breaks as `[page N]`) and returns structured nodes. Errors are user-facing.
pub trait Llm: Send + Sync {
  fn cleanup(&self, chapter_source: &str) -> Result<Vec<Node>, String>;
}

pub struct Clients<'a> {
  pub ocr: &'a dyn Ocr,
  pub llm: &'a dyn Llm,
}

/// Parse stage only: every chapter comes back uncleaned, showing its raw nodes.
pub fn parse_book(pdf: &Path) -> Result<Book, String> {
  parse::parse(pdf)
}

/// OCRs the chapter's flagged pages, then runs Cleanup, setting its nodes and rough state.
/// An OCR failure leaves the chapter rough, keeping the pages still to OCR for a Retry.
pub fn clean(pdf: &Path, ch: &mut Chapter, clients: &Clients) {
  if let Err(reason) = ocr::ocr_chapter(pdf, ch, clients.ocr) {
    ch.nodes = ch.raw_nodes.clone();
    ch.rough = true;
    ch.rough_reason = Some(reason);
    return;
  }
  let Cleaned { nodes, rough_reason } = clean_chapter(&ch.raw_nodes, clients.llm);
  ch.nodes = nodes;
  ch.rough = rough_reason.is_some();
  ch.rough_reason = rough_reason;
}

/// The whole Import in one go, without persistence.
pub fn import(pdf: &Path, clients: &Clients) -> Result<Book, String> {
  let mut book = parse_book(pdf)?;
  for ch in &mut book.chapters {
    clean(pdf, ch, clients);
  }
  Ok(book)
}
