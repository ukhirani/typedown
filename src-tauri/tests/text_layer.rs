//! Reading the PDF text layer: glyph-level layouts seen in real books come out as plain words.

mod support;

use lopdf::Object;
use lopdf::content::Operation;
use support::{build_pdf, page, page_with_ops};
use typedown_lib::content::Node;
use typedown_lib::pipeline;

fn op(name: &str, args: Vec<Object>) -> Operation {
  Operation::new(name, args)
}

/// Moves to the start of a line at height `y`.
fn at(y: f32) -> Operation {
  op("Tm", vec![1.into(), 0.into(), 0.into(), 1.into(), 72.into(), Object::Real(y)])
}

fn tj(s: &str) -> Operation {
  op("Tj", vec![Object::string_literal(s)])
}

fn size(pt: f32) -> Operation {
  op("Tf", vec!["F1".into(), Object::Real(pt)])
}

fn raw_paragraphs(pdf: &std::path::Path) -> Vec<String> {
  let book = pipeline::parse_book(pdf).unwrap();
  book.chapters[0]
    .raw_nodes
    .iter()
    .filter_map(|n| match n {
      Node::Paragraph { text } => Some(text.clone()),
      _ => None,
    })
    .collect()
}

#[test]
fn glyphs_join_into_words_whatever_the_layout() {
  let ops = vec![
    // Glyphs placed one by one, so tightly that their boxes overlap; none is read twice.
    at(700.0),
    tj("T"),
    op("Tm", vec![1.into(), 0.into(), 0.into(), 1.into(), Object::Real(78.0), 700.into()]),
    tj("h"),
    op("Tm", vec![1.into(), 0.into(), 0.into(), 1.into(), Object::Real(84.5), 700.into()]),
    tj("e cat sat, then slept."),
    // A size change mid-word, and a period set smaller than the word before it. (The comma
    // above hangs below the line; both stay on it.)
    at(660.0),
    tj("pap"),
    size(12.5),
    tj("er in chapter 6"),
    size(7.0),
    tj("."),
    size(12.0),
    // A letter-spaced heading: character spacing set apart, no space characters.
    at(620.0),
    op("Tc", vec![3.into()]),
    tj("CHAPTER"),
    op("Tc", vec![0.into()]),
  ];
  let pdf = build_pdf("glyphs", None, &[page_with_ops(ops)], &[]);

  assert_eq!(raw_paragraphs(&pdf), ["The cat sat, then slept.", "paper in chapter 6.", "CHAPTER"]);
}

#[test]
fn line_end_hyphens_join_words_but_keep_compounds_the_book_uses() {
  let pdf = build_pdf(
    "hyphens",
    None,
    &[page(vec![
      vec!["Low frequen-", "cies pass, and plug-", "ins load."],
      vec!["All plug-ins pass frequencies."],
      vec!["The word goes on over the page break, as in long-"],
    ])],
    &[],
  );

  assert_eq!(
    raw_paragraphs(&pdf),
    ["Low frequencies pass, and plug-ins load.", "All plug-ins pass frequencies.", "The word goes on over the page break, as in long-"]
  );
}
