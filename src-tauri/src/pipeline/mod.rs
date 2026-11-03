//! Import pipeline: a PDF goes in, a Book comes out. See docs/adr/0001.
//!
//! This is the import-pipeline test seam. [parse_book] is fast and gives raw chapters;
//! [clean] runs the slow, paid stages on one chapter; [run] drives them for a stored book in
//! the background. External services sit behind [Ocr] and [Llm] so tests can fake them.

mod chapters;
mod cleanup;
mod images;
mod ocr;
mod orchestrate;
mod parse;

use std::path::Path;

use crate::content::{Book, Chapter, Node};

pub use chapters::{detect_chapters, tag_matter};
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

  /// Given each page's start as `[page N] text`, returns (title, first page) per chapter.
  fn detect_chapters(&self, _page_heads: &str) -> Result<Vec<(String, u32)>, String> {
    Err("chapter detection is not available".into())
  }
}

pub struct Clients<'a> {
  pub ocr: &'a dyn Ocr,
  pub llm: &'a dyn Llm,
}

/// Parse stage only: every chapter comes back uncleaned, showing its raw nodes, with front and
/// back matter tagged. Call [detect_chapters] next when the PDF had no outline.
pub fn parse_book(pdf: &Path) -> Result<Book, String> {
  let mut book = parse::parse(pdf)?;
  tag_matter(&mut book.chapters);
  Ok(book)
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
  detect_chapters(&mut book, clients.llm);
  for ch in &mut book.chapters {
    clean(pdf, ch, clients);
  }
  Ok(book)
}
