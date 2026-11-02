//! Import-pipeline seam: PDF in, Book out.

mod support;

use support::{build_pdf, page};
use typedown_lib::content::{ChapterKind, Node};
use typedown_lib::pipeline::{self, Clients, Llm, Ocr};

struct Unused;
impl Ocr for Unused {
  fn ocr(&self, _: &[u8]) -> Result<String, String> {
    panic!("OCR must not be called")
  }
}
impl Llm for Unused {
  fn cleanup(&self, _: &str) -> Result<String, String> {
    Err("no llm".into())
  }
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
