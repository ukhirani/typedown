//! Cleanup stage: one [Llm] pass per chapter, accepted only if the word check passes.

use std::collections::{HashMap, HashSet};

use super::Llm;
use crate::content::Node;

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
    Ok(nodes) => Cleaned { nodes: sane_page_markers(raw, nodes), rough_reason: None },
  }
}

/// The chapter source sent to the LLM: one node per paragraph, page markers as `[page N]`.
pub fn source_text(raw: &[Node]) -> String {
  let parts: Vec<String> = raw
    .iter()
    .filter_map(|n| match n {
      Node::PageMarker { page } => Some(format!("[page {page}]")),
      Node::Paragraph { text } => Some(text.clone()),
      Node::Heading { text, .. } => Some(format!("# {text}")),
      Node::Block { .. } => None,
    })
    .collect();
  parts.join("\n\n")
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
///   first/last paragraph of another page in the same chapter.
///
/// Page markers and blocks are ignored. Nothing else may be added, removed or changed.
pub fn faithful(raw: &[Node], cleaned: &[Node]) -> bool {
  let source = source_words(raw);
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
    let Some(t) = target.get(j).map(|t| &t[k..]) else { continue };
    if t == w.text {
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

fn source_words(raw: &[Node]) -> Vec<Word<'_>> {
  // Group paragraphs by page to find each page's first and last paragraph.
  let mut pages: Vec<Vec<&str>> = vec![Vec::new()];
  for n in raw {
    match n {
      Node::PageMarker { .. } => pages.push(Vec::new()),
      Node::Paragraph { text } | Node::Heading { text, .. } => pages.last_mut().unwrap().push(text),
      Node::Block { .. } => {}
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
  let droppable = |s: &str| {
    let words = s.split_whitespace().count();
    words <= 10 && (is_page_number(s) || (!key(s).is_empty() && edge_counts.get(&key(s)).copied().unwrap_or(0) >= 2))
  };

  let mut out = Vec::new();
  for p in &pages {
    for (i, s) in p.iter().enumerate() {
      let start = out.len();
      let drop = is_edge(p, i) && droppable(s);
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
