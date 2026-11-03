//! Import-pipeline seam: PDF in, Book out.

mod support;

use std::sync::Mutex;

use support::{build_pdf, page, page_with_image};
use typedown_lib::content::{Block, ChapterKind, Node};
use typedown_lib::pipeline::{self, Clients, Llm, Ocr};

struct Unused;
impl Ocr for Unused {
  fn ocr(&self, _: &[u8]) -> Result<String, String> {
    panic!("OCR must not be called")
  }
}
impl Llm for Unused {
  fn cleanup(&self, _: &str) -> Result<Vec<Node>, String> {
    Err("no llm".into())
  }
}

/// A fake LLM that returns fixed nodes and records the sources it was given.
struct Fake {
  result: Result<Vec<Node>, String>,
  seen: Mutex<Vec<String>>,
}
impl Fake {
  fn new(result: Result<Vec<Node>, String>) -> Self {
    Fake { result, seen: Mutex::new(Vec::new()) }
  }
}
impl Llm for Fake {
  fn cleanup(&self, source: &str) -> Result<Vec<Node>, String> {
    self.seen.lock().unwrap().push(source.to_string());
    self.result.clone()
  }
}

fn para(text: &str) -> Node {
  Node::Paragraph { text: text.into() }
}

/// Two pages with a running header, a page number, and a word hyphenated across lines and pages.
fn messy_pdf(name: &str) -> std::path::PathBuf {
  build_pdf(
    name,
    Some("Messy"),
    &[
      page(vec![vec!["THE MESSY BOOK"], vec!["It was a won-", "derful day, and the long-"], vec!["1"]]),
      page(vec![vec!["The Messy Book"], vec!["awaited end came."], vec!["2"]]),
    ],
    &[],
  )
}

#[test]
fn cleanup_removes_headers_and_page_numbers_and_rejoins_hyphens() {
  let llm = Fake::new(Ok(vec![
    Node::PageMarker { page: 1 },
    para("It was a wonderful day, and the long-awaited end came."),
    Node::PageMarker { page: 2 },
  ]));
  let book = pipeline::import(&messy_pdf("clean"), &Clients { ocr: &Unused, llm: &llm }).unwrap();

  let ch = &book.chapters[0];
  assert!(!ch.rough, "{:?}", ch.rough_reason);
  assert_eq!(paragraphs(&ch.nodes), ["It was a wonderful day, and the long-awaited end came."]);
  assert!(ch.nodes.contains(&Node::PageMarker { page: 2 }));
  // Cleanup ran once for the chapter, on its parsed source with page breaks marked.
  let seen = llm.seen.lock().unwrap();
  assert_eq!(seen.len(), 1);
  assert!(seen[0].contains("[page 2]") && seen[0].contains("wonderful"));
}

#[test]
fn rewording_cleanup_gives_a_rough_chapter_with_raw_text() {
  let llm = Fake::new(Ok(vec![para("It was a marvellous day, and the long-awaited end came.")]));
  let book = pipeline::import(&messy_pdf("reword"), &Clients { ocr: &Unused, llm: &llm }).unwrap();

  let ch = &book.chapters[0];
  assert!(ch.rough && ch.rough_reason.is_some());
  assert_eq!(ch.nodes, ch.raw_nodes);
  assert!(paragraphs(&ch.nodes).contains(&"It was a wonderful day, and the long-".to_string()));
}

#[test]
fn cleanup_error_gives_a_rough_chapter_with_the_reason() {
  let llm = Fake::new(Err("The Gemini API key is invalid.".into()));
  let book = pipeline::import(&messy_pdf("error"), &Clients { ocr: &Unused, llm: &llm }).unwrap();

  let ch = &book.chapters[0];
  assert!(ch.rough);
  assert_eq!(ch.rough_reason.as_deref(), Some("The Gemini API key is invalid."));
  assert_eq!(ch.nodes, ch.raw_nodes);
}

#[test]
fn embedded_images_become_figures_and_cleanup_tags_blocks() {
  let pdf = build_pdf(
    "blocks",
    None,
    &[page_with_image(vec![vec!["Intro text."], vec!["Figure 1. A dot."], vec!["Name Age"], vec!["Ann 30"], vec!["After the table."]], 1)],
    &[],
  );
  // The image is wider than this page's short lines, so it spans the column.
  let figure = |caption: Option<&str>| Node::Block { block: Block::Figure { image: "p1-1.png".into(), caption: caption.map(Into::into), width: Some(1.0) } };
  let table = Node::Block { block: Block::Table { markdown: "| Name | Age |\n|---|---|\n| Ann | 30 |".into() } };
  let llm = Fake::new(Ok(vec![
    Node::PageMarker { page: 1 },
    para("Intro text."),
    figure(Some("Figure 1. A dot.")),
    table.clone(),
    para("After the table."),
  ]));
  let book = pipeline::import(&pdf, &Clients { ocr: &Unused, llm: &llm }).unwrap();

  // The image is extracted as a PNG and placed in reading order in the parsed source.
  assert_eq!(book.images.len(), 1);
  assert_eq!(book.images[0].0, "p1-1.png");
  assert!(book.images[0].1.starts_with(b"\x89PNG"));
  let ch = &book.chapters[0];
  assert_eq!(ch.raw_nodes[1..3], [para("Intro text."), figure(None)]);
  assert!(llm.seen.lock().unwrap()[0].contains("Intro text.\n\n[figure p1-1.png]\n\nFigure 1. A dot."));

  // Caption and table text moved into blocks without making the chapter rough.
  assert!(!ch.rough, "{:?}", ch.rough_reason);
  assert!(ch.nodes.contains(&figure(Some("Figure 1. A dot."))) && ch.nodes.contains(&table));
  assert_eq!(paragraphs(&ch.nodes), ["Intro text.", "After the table."]);
}

#[test]
fn figures_keep_their_width_on_the_page() {
  let pdf = build_pdf("width", None, &[page_with_image(vec![vec!["A line of prose long enough to set the width of the text column."], vec!["After."]], 1)], &[]);
  let book = pipeline::parse_book(&pdf).unwrap();
  let width = book.chapters[0].raw_nodes.iter().find_map(|n| match n {
    Node::Block { block: Block::Figure { width, .. } } => *width,
    _ => None,
  });
  // A 100pt image beside a column of about 350pt.
  assert!(width.is_some_and(|w| (0.2..0.4).contains(&w)), "{width:?}");
}

fn paragraphs(nodes: &[Node]) -> Vec<String> {
  nodes
    .iter()
    .filter_map(|n| match n {
      Node::Paragraph { text } => Some(text.clone()),
      _ => None,
    })
    .collect()
}

#[test]
fn chapters_come_from_the_outline() {
  let pdf = build_pdf(
    "outline",
    Some("The Test Book"),
    &[
      page(vec![vec!["It was a bright cold day in April,", "and the clocks were striking."], vec!["A second paragraph."]]),
      page(vec![vec!["Still chapter one."]]),
      page(vec![vec!["Chapter two begins here."]]),
    ],
    &[("One", 0), ("Two", 2)],
  );

  let book = pipeline::import(&pdf, &Clients { ocr: &Unused, llm: &Unused }).unwrap();

  assert_eq!(book.title, "The Test Book");
  let titles: Vec<_> = book.chapters.iter().map(|c| c.title.as_str()).collect();
  assert_eq!(titles, ["One", "Two"]);
  assert!(book.chapters.iter().all(|c| c.kind == ChapterKind::Body));

  assert_eq!(
    paragraphs(&book.chapters[0].nodes),
    ["It was a bright cold day in April, and the clocks were striking.", "A second paragraph.", "Still chapter one."]
  );
  assert_eq!(paragraphs(&book.chapters[1].nodes), ["Chapter two begins here."]);
  assert_eq!(book.chapters[0].nodes[0], Node::PageMarker { page: 1 });
  assert!(book.chapters[1].nodes.contains(&Node::PageMarker { page: 3 }));
}

#[test]
fn no_outline_gives_one_chapter_titled_after_the_file() {
  let pdf = build_pdf("no-outline", None, &[page(vec![vec!["Only text."]])], &[]);
  let book = pipeline::import(&pdf, &Clients { ocr: &Unused, llm: &Unused }).unwrap();
  assert_eq!(book.chapters.len(), 1);
  assert!(book.title.starts_with("typedown-fixture-no-outline"));
  assert_eq!(paragraphs(&book.chapters[0].nodes), ["Only text."]);
}

#[test]
fn pages_before_the_first_bookmark_become_a_leading_chapter() {
  let pdf = build_pdf("leading", Some("B"), &[page(vec![vec!["Copyright."]]), page(vec![vec!["Body."]])], &[("Start", 1)]);
  let book = pipeline::import(&pdf, &Clients { ocr: &Unused, llm: &Unused }).unwrap();
  let titles: Vec<_> = book.chapters.iter().map(|c| c.title.as_str()).collect();
  assert_eq!(titles, ["Front matter", "Start"]);
}

/// Detects chapters from page heads and echoes each chapter's raw text back as its cleanup.
struct Detects(Vec<(String, u32)>, Mutex<Option<String>>);
impl Llm for Detects {
  fn cleanup(&self, source: &str) -> Result<Vec<Node>, String> {
    Ok(source.split("\n\n").filter(|p| !p.starts_with("[page")).map(|t| Node::Paragraph { text: t.into() }).collect())
  }
  fn detect_chapters(&self, heads: &str) -> Result<Vec<(String, u32)>, String> {
    *self.1.lock().unwrap() = Some(heads.into());
    Ok(self.0.clone())
  }
}

#[test]
fn without_an_outline_chapters_are_detected_and_matter_tagged() {
  let pdf = build_pdf(
    "detect",
    Some("Untitled"),
    &[
      page(vec![vec!["Copyright 2026."]]),
      page(vec![vec!["Chapter One"], vec!["It begins."]]),
      page(vec![vec!["Still one."]]),
      page(vec![vec!["Chapter Two"], vec!["It ends."]]),
      page(vec![vec!["Index"], vec!["apples, 2"]]),
    ],
    &[],
  );
  let llm = Detects(
    vec![("Copyright".into(), 1), ("Chapter One".into(), 2), ("Chapter Two".into(), 4), ("Index".into(), 5), ("Bogus".into(), 99)],
    Mutex::new(None),
  );
  let book = pipeline::import(&pdf, &Clients { ocr: &Unused, llm: &llm }).unwrap();

  let got: Vec<_> = book.chapters.iter().map(|c| (c.title.as_str(), c.kind)).collect();
  use ChapterKind::*;
  assert_eq!(got, [("Copyright", Front), ("Chapter One", Body), ("Chapter Two", Body), ("Index", Back)]);
  assert_eq!(paragraphs(&book.chapters[1].nodes), ["Chapter One", "It begins.", "Still one."]);
  let heads = llm.1.lock().unwrap().clone().unwrap();
  assert!(heads.contains("[page 4] Chapter Two"), "{heads}");
}

#[test]
fn outline_chapters_get_front_and_back_matter_tagged() {
  let pdf = build_pdf("matter", Some("B"), &[page(vec![vec!["c"]]), page(vec![vec!["b"]]), page(vec![vec!["i"]])], &[("Contents", 0), ("1. Start", 1), ("Bibliography", 2)]);
  let book = pipeline::parse_book(&pdf).unwrap();
  let kinds: Vec<_> = book.chapters.iter().map(|c| c.kind).collect();
  assert_eq!(kinds, [ChapterKind::Front, ChapterKind::Body, ChapterKind::Back]);
}
