//! Background Import: chapter one first, persisted per-chapter state, resume after interruption.

mod support;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;

use support::{build_pdf, page};
use typedown_lib::content::Node;
use typedown_lib::pipeline::{self, Clients, Llm, Ocr};
use typedown_lib::store::Store;

struct NoOcr;
impl Ocr for NoOcr {
  fn ocr(&self, _: &[u8]) -> Result<String, String> {
    panic!("OCR must not be called")
  }
}

/// A faithful fake Cleanup: echoes the source back as nodes, recording each call.
/// Panics on call number `crash_on` to simulate the app closing mid-import.
struct Echo {
  seen: Mutex<Vec<String>>,
  crash_on: Option<usize>,
}
impl Echo {
  fn new(crash_on: Option<usize>) -> Self {
    Echo { seen: Mutex::new(Vec::new()), crash_on }
  }
  fn calls(&self) -> usize {
    self.seen.lock().unwrap().len()
  }
}
impl Llm for Echo {
  fn cleanup(&self, source: &str) -> Result<Vec<Node>, String> {
    let mut seen = self.seen.lock().unwrap();
    seen.push(source.to_string());
    if Some(seen.len()) == self.crash_on {
      drop(seen);
      panic!("app closed");
    }
    Ok(
      source
        .split("\n\n")
        .map(|p| match p.strip_prefix("[page ").and_then(|n| n.strip_suffix(']')) {
          Some(n) => Node::PageMarker { page: n.parse().unwrap() },
          None => Node::Paragraph { text: p.to_string() },
        })
        .collect(),
    )
  }
}

/// A stored, freshly parsed three-chapter book.
fn stored_book(store: &Store, name: &str) -> i64 {
  let pdf = build_pdf(
    name,
    Some("Three"),
    &[page(vec![vec!["Chapter one text."]]), page(vec![vec!["Chapter two text."]]), page(vec![vec!["Chapter three text."]])],
    &[("One", 0), ("Two", 1), ("Three", 2)],
  );
  let book = pipeline::parse_book(&pdf).unwrap();
  store.insert_book(&book, pdf.to_str().unwrap()).unwrap()
}

fn statuses(store: &Store, book_id: i64) -> Vec<String> {
  store.list_chapters(book_id).unwrap().into_iter().map(|c| c.status).collect()
}

#[test]
fn a_parsed_book_is_stored_with_every_chapter_pending() {
  let store = Store::in_memory().unwrap();
  let book_id = stored_book(&store, "bg-pending");
  assert_eq!(statuses(&store, book_id), ["pending", "pending", "pending"]);
}

#[test]
fn chapter_one_is_done_before_the_others_start() {
  let store = Store::in_memory().unwrap();
  let book_id = stored_book(&store, "bg-order");
  let llm = Echo::new(None);
  let mut snapshots = Vec::new();
  pipeline::run(&store, book_id, &Clients { ocr: &NoOcr, llm: &llm }, |_| snapshots.push(statuses(&store, book_id))).unwrap();

  assert_eq!(snapshots[0], ["cleaning", "pending", "pending"]);
  assert_eq!(snapshots[1], ["done", "pending", "pending"]);
  assert_eq!(snapshots.last().unwrap(), &["done", "done", "done"]);
  let ch = store.get_chapter(store.list_chapters(book_id).unwrap()[0].id).unwrap();
  assert!(ch.nodes.contains(&Node::Paragraph { text: "Chapter one text.".into() }));
}

#[test]
fn an_interrupted_import_resumes_without_redoing_finished_chapters() {
  let store = Store::in_memory().unwrap();
  let book_id = stored_book(&store, "bg-resume");

  // The app closes while Cleanup runs on chapter two.
  let crashing = Echo::new(Some(2));
  let crashed = catch_unwind(AssertUnwindSafe(|| pipeline::run(&store, book_id, &Clients { ocr: &NoOcr, llm: &crashing }, |_| {})));
  assert!(crashed.is_err());
  assert_eq!(statuses(&store, book_id), ["done", "cleaning", "pending"]);
  assert_eq!(store.unfinished_books().unwrap(), [book_id]);

  // Next launch: only chapters two and three reach the LLM.
  let llm = Echo::new(None);
  pipeline::run(&store, book_id, &Clients { ocr: &NoOcr, llm: &llm }, |_| {}).unwrap();
  assert_eq!(llm.calls(), 2);
  assert!(llm.seen.lock().unwrap().iter().all(|s| !s.contains("Chapter one")));
  assert_eq!(statuses(&store, book_id), ["done", "done", "done"]);
  assert!(store.unfinished_books().unwrap().is_empty());
}
