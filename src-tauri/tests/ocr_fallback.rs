//! OCR fallback: only pages without a usable text layer go to OCR, and its text feeds Cleanup.

mod support;

use std::sync::Mutex;

use support::{build_pdf, page, scanned_page};
use typedown_lib::content::Node;
use typedown_lib::pipeline::{self, Clients, Llm, Ocr};

/// A counting fake OCR client.
struct FakeOcr {
  result: Result<String, String>,
  images: Mutex<Vec<Vec<u8>>>,
}
impl FakeOcr {
  fn new(result: Result<String, String>) -> Self {
    FakeOcr { result, images: Mutex::new(Vec::new()) }
  }
}
impl Ocr for FakeOcr {
  fn ocr(&self, page_jpeg: &[u8]) -> Result<String, String> {
    self.images.lock().unwrap().push(page_jpeg.to_vec());
    self.result.clone()
  }
}

/// Records the Cleanup source and returns it unchanged as paragraphs.
struct Echo(Mutex<Vec<String>>);
impl Llm for Echo {
  fn cleanup(&self, source: &str) -> Result<Vec<Node>, String> {
    self.0.lock().unwrap().push(source.to_string());
    Ok(source.split("\n\n").filter(|p| !p.starts_with("[page")).map(|p| Node::Paragraph { text: p.trim_start_matches("# ").into() }).collect())
  }
}

/// Chapter one: a text page then a scanned page. Chapter two: a text page.
fn scanned_pdf(name: &str) -> std::path::PathBuf {
  build_pdf(
    name,
    Some("Scanned"),
    &[page(vec![vec!["Typed text page."]]), scanned_page(), page(vec![vec!["Chapter two text."]])],
    &[("One", 0), ("Two", 2)],
  )
}

#[test]
fn scanned_pages_are_flagged_at_parse_time() {
  let book = pipeline::parse_book(&scanned_pdf("ocr-flag")).unwrap();
  assert_eq!(book.chapters[0].ocr_pages, [2]);
  assert!(book.chapters[1].ocr_pages.is_empty());
}

#[test]
fn only_the_scanned_page_calls_ocr_and_its_text_feeds_cleanup() {
  let ocr = FakeOcr::new(Ok("# Scanned Heading\n\nScanned page\ntext.".into()));
  let llm = Echo(Mutex::new(Vec::new()));
  let book = pipeline::import(&scanned_pdf("ocr-only"), &Clients { ocr: &ocr, llm: &llm }).unwrap();

  let images = ocr.images.lock().unwrap();
  assert_eq!(images.len(), 1);
  assert!(images[0].starts_with(&[0xFF, 0xD8]), "page image is a JPEG");

  let ch = &book.chapters[0];
  assert!(!ch.rough, "{:?}", ch.rough_reason);
  assert!(ch.ocr_pages.is_empty());
  // The OCR text is the page's source, after its page marker, for Cleanup and the word check.
  let at = ch.raw_nodes.iter().position(|n| *n == Node::PageMarker { page: 2 }).unwrap();
  assert_eq!(
    ch.raw_nodes[at + 1..],
    [Node::Heading { level: 1, text: "Scanned Heading".into() }, Node::Paragraph { text: "Scanned page text.".into() }]
  );
  assert!(llm.0.lock().unwrap()[0].contains("[page 2]\n\n# Scanned Heading\n\nScanned page text."));
  assert!(ch.nodes.contains(&Node::Paragraph { text: "Scanned page text.".into() }));
}

#[test]
fn an_ocr_failure_leaves_that_chapter_rough_and_the_import_continues() {
  let ocr = FakeOcr::new(Err("The Mistral API key is invalid.".into()));
  let llm = Echo(Mutex::new(Vec::new()));
  let book = pipeline::import(&scanned_pdf("ocr-fail"), &Clients { ocr: &ocr, llm: &llm }).unwrap();

  let ch = &book.chapters[0];
  assert!(ch.rough);
  assert_eq!(ch.rough_reason.as_deref(), Some("OCR failed on page 2: The Mistral API key is invalid."));
  assert_eq!(ch.ocr_pages, [2], "kept for a Retry");
  assert!(!book.chapters[1].rough);
  assert_eq!(llm.0.lock().unwrap().len(), 1, "only chapter two reached Cleanup");
}
