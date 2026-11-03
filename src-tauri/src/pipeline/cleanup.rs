//! Cleanup stage: one [Llm] pass per chapter, accepted only if the word check passes.

use std::collections::{HashMap, HashSet};

use super::Llm;
use crate::content::{Block, Node};

/// Outcome of Cleanup for one chapter.
pub struct Cleaned {
  pub nodes: Vec<Node>,
  /// Why the chapter is rough; `None` when Cleanup was accepted.
  pub rough_reason: Option<String>,
}

/// Runs Cleanup on a chapter's raw parsed nodes. Falls back to the raw nodes on an
/// LLM error or a failed word check, so it never blocks reading.
pub fn clean_chapter(raw: &[Node], llm: &dyn Llm) -> Cleaned {
  let rough = |reason: String| Cleaned { nodes: raw.to_vec(), rough_reason: Some(reason) };
  match llm.cleanup(&source_text(raw)) {
    Err(err) => rough(err),
    Ok(nodes) if !faithful(raw, &nodes) => rough("Cleanup changed the wording, so the raw text is shown.".into()),
    Ok(nodes) => Cleaned { nodes: sane_figures(raw, sane_page_markers(raw, nodes)), rough_reason: None },
  }
}

/// The chapter source sent to the LLM: one node per paragraph, page markers as `[page N]`,
/// embedded images as `[figure ID]`.
pub fn source_text(raw: &[Node]) -> String {
  let parts: Vec<String> = raw
    .iter()
    .filter_map(|n| match n {
      Node::PageMarker { page } => Some(format!("[page {page}]")),
      Node::Paragraph { text } => Some(text.clone()),
      Node::Heading { text, .. } => Some(format!("# {text}")),
      Node::Block { block: Block::Figure { image, .. } } => Some(format!("[figure {image}]")),
      Node::Block { .. } | Node::Footnote { .. } => None,
    })
    .collect();
  parts.join("\n\n")
}

fn figure_image(n: &Node) -> Option<&str> {
  match n {
    Node::Block { block: Block::Figure { image, .. } } => Some(image),
    _ => None,
  }
}

/// Keeps each source figure once, with its width from the source, and drops invented ones. Figures
/// the LLM lost go back in before the first page marker after their page, so no image is ever lost.
fn sane_figures(raw: &[Node], nodes: Vec<Node>) -> Vec<Node> {
  let mut lost: Vec<(u32, &Node)> = Vec::new();
  let mut page = 0;
  for n in raw {
    match n {
      Node::PageMarker { page: p } => page = *p,
      _ if figure_image(n).is_some() => lost.push((page, n)),
      _ => {}
    }
  }
  let mut out = Vec::new();
  for mut n in nodes {
    if let Some(image) = figure_image(&n) {
      let Some(i) = lost.iter().position(|(_, f)| figure_image(f) == Some(image)) else { continue };
      if let (Node::Block { block: Block::Figure { width, .. } }, (_, Node::Block { block: Block::Figure { width: source, .. } })) = (&mut n, lost.remove(i)) {
        *width = *source;
      }
    }
    if let Node::PageMarker { page } = n {
      out.extend(lost.extract_if(.., |(p, _)| *p < page).map(|(_, f)| f.clone()));
    }
    out.push(n);
  }
  out.extend(lost.into_iter().map(|(_, f)| f.clone()));
  out
}

/// Keeps only page markers that exist in the source and appear in increasing order.
fn sane_page_markers(raw: &[Node], nodes: Vec<Node>) -> Vec<Node> {
  let pages: HashSet<u32> = raw.iter().filter_map(|n| if let Node::PageMarker { page } = n { Some(*page) } else { None }).collect();
  let mut last = 0;
  nodes
    .into_iter()
    .filter(|n| match n {
      Node::PageMarker { page } if pages.contains(page) && *page > last => {
        last = *page;
        true
      }
      Node::PageMarker { .. } => false,
      _ => true,
    })
    .collect()
}

/// A source word plus the droppable paragraph it belongs to, if any.
struct Word<'a> {
  text: &'a str,
  /// Set on the first word of a droppable paragraph: index of the word after it.
  drop_to: Option<usize>,
}

/// The word check. The cleaned chapter's word sequence must equal the source's, except:
/// - whitespace (words are compared after splitting on any whitespace);
/// - hyphenation: a source word ending in `-` (or soft/Unicode hyphen) may be joined to the
///   next source word, with or without the hyphen (`won- derful` -> `wonderful`,
///   `well- known` -> `well-known`), even across a dropped header or page number;
/// - running headers, footers and page numbers may be deleted, but only whole paragraphs
///   that sit first or last on their page, are at most 10 words, and are either a page
///   number (digits or roman numerals only) or repeat, ignoring digits and case, as the
///   first/last paragraph of another page in the same chapter;
/// - a whole source paragraph may move out of the prose into a block or footnote, but only if its
///   letters and digits appear, in order, in that block's or footnote's text (captions, tables,
///   code, equations and notes are not compared word by word);
/// - footnote markers (from the cleaned footnotes) may be removed from the prose, standing alone
///   or stuck to the end of a word (`began.3` -> `began.`).
///
/// Page markers are ignored. Nothing else may be added, removed or changed.
pub fn faithful(raw: &[Node], cleaned: &[Node]) -> bool {
  let side: Vec<String> = cleaned.iter().filter_map(side_key).collect();
  let markers: HashSet<&str> =
    cleaned.iter().filter_map(|n| if let Node::Footnote { marker, .. } = n { Some(marker.as_str()) } else { None }).filter(|m| !m.is_empty()).collect();
  let source = source_words(raw, &side);
  let target: Vec<&str> = cleaned
    .iter()
    .filter_map(|n| match n {
      Node::Paragraph { text } | Node::Heading { text, .. } => Some(text.split_whitespace()),
      _ => None,
    })
    .flatten()
    .collect();

  // Search over (source word, cleaned word, byte offset into cleaned word).
  let mut seen = HashSet::new();
  let mut stack = vec![(0usize, 0usize, 0usize)];
  while let Some(state @ (i, j, k)) = stack.pop() {
    if !seen.insert(state) {
      continue;
    }
    if i == source.len() {
      if j == target.len() && k == 0 {
        return true;
      }
      continue;
    }
    let w = &source[i];
    if let Some(next) = w.drop_to {
      stack.push((next, j, k));
    }
    if markers.contains(w.text) {
      stack.push((i + 1, j, k));
    }
    let Some(t) = target.get(j).map(|t| &t[k..]) else { continue };
    if t == w.text || markers.iter().any(|m| w.text.strip_suffix(m) == Some(t)) {
      stack.push((i + 1, j + 1, 0));
    }
    if let Some(stem) = strip_hyphen(w.text) {
      // Joined without the hyphen, or with it kept inside a compound word.
      for part in [stem, w.text] {
        if t.len() > part.len() && t.starts_with(part) {
          stack.push((i + 1, j, k + part.len()));
        }
      }
    }
  }
  false
}

fn strip_hyphen(word: &str) -> Option<&str> {
  let stem = word.strip_suffix(['-', '\u{00AD}', '\u{2010}'])?;
  (!stem.is_empty()).then_some(stem)
}

/// Letters and digits only, lowercased: how block and footnote text is compared.
fn alnum_key(s: &str) -> String {
  s.chars().filter(char::is_ascii_alphanumeric).map(|c| c.to_ascii_lowercase()).collect()
}

/// The comparable text of a block or footnote. LaTeX commands (`\frac`, `\alpha`) are dropped.
fn side_key(n: &Node) -> Option<String> {
  let text = match n {
    Node::Block { block: Block::Figure { caption, .. } } => caption.clone()?,
    Node::Block { block: Block::Table { markdown } } => markdown.clone(),
    Node::Block { block: Block::Code { text } } => text.clone(),
    Node::Block { block: Block::Equation { latex } } => {
      let mut out = String::new();
      let mut chars = latex.chars().peekable();
      while let Some(c) = chars.next() {
        if c == '\\' {
          while chars.next_if(char::is_ascii_alphabetic).is_some() {}
        } else {
          out.push(c);
        }
      }
      out
    }
    Node::Footnote { marker, text, .. } => format!("{marker} {text}"),
    _ => return None,
  };
  Some(alnum_key(&text))
}

/// Source words; `side` holds the [side_key]s of the cleaned blocks and footnotes.
fn source_words<'a>(raw: &'a [Node], side: &[String]) -> Vec<Word<'a>> {
  // Group paragraphs by page to find each page's first and last paragraph.
  let mut pages: Vec<Vec<&str>> = vec![Vec::new()];
  for n in raw {
    match n {
      Node::PageMarker { .. } => pages.push(Vec::new()),
      Node::Paragraph { text } | Node::Heading { text, .. } => pages.last_mut().unwrap().push(text),
      Node::Block { .. } | Node::Footnote { .. } => {}
    }
  }
  let is_edge = |p: &Vec<&str>, i: usize| i == 0 || i + 1 == p.len();
  let key = |s: &str| s.chars().filter(|c| !c.is_ascii_digit()).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
  let mut edge_counts: HashMap<String, usize> = HashMap::new();
  for p in &pages {
    for (_, s) in p.iter().enumerate().filter(|(i, _)| is_edge(p, *i)) {
      *edge_counts.entry(key(s)).or_default() += 1;
    }
  }
  let header = |s: &str| {
    let words = s.split_whitespace().count();
    words <= 10 && (is_page_number(s) || (!key(s).is_empty() && edge_counts.get(&key(s)).copied().unwrap_or(0) >= 2))
  };
  let moved = |s: &str| side.iter().any(|k| k.contains(&alnum_key(s)));

  let mut out = Vec::new();
  for p in &pages {
    for (i, s) in p.iter().enumerate() {
      let start = out.len();
      let drop = (is_edge(p, i) && header(s)) || moved(s);
      out.extend(s.split_whitespace().map(|text| Word { text, drop_to: None }));
      if drop && out.len() > start {
        out[start].drop_to = Some(out.len());
      }
    }
  }
  out
}

fn is_page_number(s: &str) -> bool {
  let s = s.trim();
  !s.is_empty() && (s.chars().all(|c| c.is_ascii_digit()) || s.chars().all(|c| "ivxlcdmIVXLCDM".contains(c)))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn p(text: &str) -> Node {
    Node::Paragraph { text: text.into() }
  }
  fn m(page: u32) -> Node {
    Node::PageMarker { page }
  }
  fn b(block: Block) -> Node {
    Node::Block { block }
  }
  fn fig(image: &str, caption: Option<&str>) -> Node {
    b(Block::Figure { image: image.into(), caption: caption.map(Into::into), width: None })
  }
  fn note(marker: &str, text: &str) -> Node {
    Node::Footnote { marker: marker.into(), at: 0, text: text.into() }
  }

  #[test]
  fn captions_tables_code_and_equations_may_take_their_source_paragraphs() {
    let raw = [m(1), p("Some prose."), fig("p1-1.png", None), p("Figure 1. A map of the"), p("Name Age"), p("Ann 30"), p("x2 + y2 = z2"), p("let x = 1;"), p("More prose.")];
    let cleaned = [
      p("Some prose."),
      fig("p1-1.png", Some("Figure 1. A map of the")),
      b(Block::Table { markdown: "| Name | Age |\n|---|---|\n| Ann | 30 |".into() }),
      b(Block::Equation { latex: "x^{2} + y^2 = \\mathrm{z}^2".into() }),
      b(Block::Code { text: "let x = 1;".into() }),
      p("More prose."),
    ];
    assert!(faithful(&raw, &cleaned));
  }

  #[test]
  fn prose_may_not_vanish_into_blocks_or_be_dropped_beside_them() {
    let raw = [m(1), p("Real prose here."), p("Figure 1. A map"), p("More prose.")];
    // The caption does not contain the prose paragraph.
    assert!(!faithful(&raw, &[fig("p1-1.png", Some("Figure 1. A map")), p("More prose.")]));
    // Part of a paragraph cannot move; only whole paragraphs.
    assert!(!faithful(&raw, &[p("Real"), b(Block::Code { text: "prose here.".into() }), fig("x", Some("Figure 1. A map")), p("More prose.")]));
    // A caption that rewrites the source does not cover it.
    assert!(!faithful(&raw, &[p("Real prose here."), fig("x", Some("Figure 2. A map")), p("More prose.")]));
  }

  #[test]
  fn footnotes_take_their_markers_and_note_text() {
    let raw = [m(1), p("The war began.3 It ended."), p("3 See Smith, 1999."), m(2), p("Then peace 4 came."), p("4 Briefly.")];
    let cleaned = [p("The war began. It ended."), note("3", "See Smith, 1999."), p("Then peace came."), note("4", "Briefly.")];
    assert!(faithful(&raw, &cleaned));
    // Without the footnotes, the markers and notes are missing prose.
    assert!(!faithful(&raw, &[p("The war began. It ended."), p("Then peace came.")]));
    // A note cannot swallow a different paragraph.
    assert!(!faithful(&raw, &[p("The war began. It ended."), note("3", "See Jones."), p("Then peace came."), note("4", "Briefly.")]));
  }

  #[test]
  fn lost_figures_are_put_back_and_invented_ones_dropped() {
    let raw = [m(1), p("A"), fig("p1-1.png", None), m(2), p("B")];
    let out = sane_figures(&raw, vec![m(1), p("A"), fig("made-up.png", None), m(2), p("B")]);
    assert_eq!(out, [m(1), p("A"), fig("p1-1.png", None), m(2), p("B")]);
    // A figure the LLM kept gets its width back from the source.
    let sized = b(Block::Figure { image: "p1-1.png".into(), caption: Some("A dot.".into()), width: Some(0.05) });
    let raw = [m(1), b(Block::Figure { image: "p1-1.png".into(), caption: None, width: Some(0.05) })];
    assert_eq!(sane_figures(&raw, vec![m(1), fig("p1-1.png", Some("A dot."))]), [m(1), sized]);
  }

  #[test]
  fn identical_and_whitespace_only_changes_pass() {
    let raw = [m(1), p("It was  a bright"), p("cold day.")];
    assert!(faithful(&raw, &[p("It was a bright cold day.")]));
    assert!(faithful(&raw, &[p("It was a"), p("bright cold day.")]));
  }

  #[test]
  fn hyphenated_words_may_be_rejoined() {
    let raw = [p("a won- derful and well- known tale")];
    assert!(faithful(&raw, &[p("a wonderful and well-known tale")]));
    assert!(faithful(&raw, &[p("a won- derful and well- known tale")]));
  }

  #[test]
  fn rewording_dropping_or_adding_words_fails() {
    let raw = [p("It was a bright cold day.")];
    assert!(!faithful(&raw, &[p("It was a sunny cold day.")]));
    assert!(!faithful(&raw, &[p("It was a cold day.")]));
    assert!(!faithful(&raw, &[p("It was a bright cold day. Indeed.")]));
    assert!(!faithful(&raw, &[p("It was a brightcold day.")]));
  }

  #[test]
  fn running_headers_and_page_numbers_may_be_dropped_across_a_hyphen() {
    let raw = [m(1), p("THE BOOK"), p("A won-"), p("1"), m(2), p("The Book"), p("derful day."), p("2")];
    assert!(faithful(&raw, &[p("A wonderful day.")]));
    assert!(faithful(&raw, &[p("THE BOOK"), p("A wonderful day.")]));
  }

  #[test]
  fn only_short_repeated_edge_paragraphs_may_be_dropped() {
    // "Hello there." is first on its page but never repeats: it is prose.
    let raw = [m(1), p("Hello there."), p("Body text."), m(2), p("More text.")];
    assert!(!faithful(&raw, &[p("Body text. More text.")]));
    // A repeated line in the middle of a page is not a header.
    let raw = [m(1), p("A"), p("Note well"), p("B"), m(2), p("C"), p("Note well"), p("D")];
    assert!(!faithful(&raw, &[p("A B C D")]));
  }
}
