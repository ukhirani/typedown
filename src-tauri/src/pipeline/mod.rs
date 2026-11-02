//! Import pipeline: a PDF goes in, a Book comes out. See docs/adr/0001.
//!
//! This is the import-pipeline test seam. External services sit behind [Ocr] and [Llm]
//! so tests can fake them.

mod cleanup;
mod images;
mod parse;

use std::path::Path;

use crate::content::{Book, Node};

pub use cleanup::{Cleaned, clean_chapter, faithful};
pub use parse::pdfium;

/// Reads a page image that has no usable text layer.
pub trait Ocr: Send + Sync {
  fn ocr(&self, page_png: &[u8]) -> Result<String, String>;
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

pub fn import(pdf: &Path, clients: &Clients) -> Result<Book, String> {
  let mut book = parse::parse(pdf)?;
  for ch in &mut book.chapters {
    let Cleaned { nodes, rough_reason } = clean_chapter(&ch.raw_nodes, clients.llm);
    ch.nodes = nodes;
    ch.rough = rough_reason.is_some();
    ch.rough_reason = rough_reason;
  }
  Ok(book)
}
