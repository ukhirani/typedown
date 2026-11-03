//! Chapter structure: detecting chapters when a PDF has no outline, and tagging front and back matter.

use crate::content::{Book, Chapter, ChapterKind, Node};

use super::Llm;

#[derive(Clone, Copy, PartialEq)]
enum Class {
  Front,
  Back,
  /// Front before the body, back after it (acknowledgements, "also by").
  Either,
  Body,
}

fn class(title: &str) -> Class {
  let t: String = title.to_lowercase().chars().filter(|c| c.is_alphabetic() || *c == ' ').collect();
  let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
  let starts = |words: &[&str]| words.iter().any(|w| t == *w || t.starts_with(&format!("{w} ")));
  if starts(&["front matter", "cover", "title page", "half title", "copyright", "dedication", "contents", "table of contents", "epigraph", "praise for"]) {
    Class::Front
  } else if starts(&["index", "bibliography", "references", "notes", "endnotes", "about the author", "about the authors", "colophon", "further reading"]) {
    Class::Back
  } else if starts(&["acknowledgements", "acknowledgments", "also by"]) {
    Class::Either
  } else {
    Class::Body
  }
}

/// Tags chapters before the first body chapter as front matter and after the last as back matter,
/// by their titles. A book with no body-looking chapter is left all body.
pub fn tag_matter(chapters: &mut [Chapter]) {
  let classes: Vec<Class> = chapters.iter().map(|c| class(&c.title)).collect();
  let (Some(first), Some(last)) = (classes.iter().position(|c| *c == Class::Body), classes.iter().rposition(|c| *c == Class::Body)) else {
    return;
  };
  for (i, (ch, cl)) in chapters.iter_mut().zip(&classes).enumerate() {
    ch.kind = match cl {
      Class::Front | Class::Either if i < first => ChapterKind::Front,
      Class::Back | Class::Either if i > last => ChapterKind::Back,
      _ => ChapterKind::Body,
    };
  }
}

/// The start of each page, as `[page N] text`, for chapter detection.
fn page_heads(nodes: &[Node]) -> String {
  let mut out = String::new();
  let mut taken = 0;
  for n in nodes {
    match n {
      Node::PageMarker { page } => {
        out.push_str(&format!("\n[page {page}]"));
        taken = 0;
      }
      Node::Heading { text, .. } | Node::Paragraph { text } if taken < 2 => {
        out.push(' ');
        out.extend(text.chars().take(160));
        taken += 1;
      }
      _ => {}
    }
  }
  out
}

/// When the PDF had no outline (one chapter), asks the LLM where chapters start and splits the
/// book there. Any failure keeps the single chapter. Front and back matter are re-tagged.
pub fn detect_chapters(book: &mut Book, llm: &dyn Llm) {
  if book.chapters.len() != 1 {
    return;
  }
  let whole = &book.chapters[0];
  let pages: Vec<u32> = whole.raw_nodes.iter().filter_map(|n| if let Node::PageMarker { page } = n { Some(*page) } else { None }).collect();
  let Ok(mut starts) = llm.detect_chapters(&page_heads(&whole.raw_nodes)) else { return };
  starts.retain(|(_, p)| pages.contains(p));
  starts.sort_by_key(|(_, p)| *p);
  starts.dedup_by_key(|(_, p)| *p);
  if starts.len() < 2 {
    return;
  }
  if let Some(&first) = pages.first() {
    if starts[0].1 > first {
      starts.insert(0, ("Front matter".into(), first));
    }
  }

  let mut chapters: Vec<Chapter> = Vec::new();
  let mut next = starts.iter().peekable();
  for node in &whole.raw_nodes {
    if let Node::PageMarker { page } = node {
      if let Some((title, _)) = next.next_if(|(_, p)| p == page) {
        chapters.push(Chapter { title: title.trim().to_string(), kind: ChapterKind::Body, rough: false, rough_reason: None, nodes: vec![], raw_nodes: vec![], ocr_pages: vec![] });
      }
    }
    if let Some(ch) = chapters.last_mut() {
      ch.raw_nodes.push(node.clone());
    }
  }
  for (i, ch) in chapters.iter_mut().enumerate() {
    let (from, to) = (starts[i].1, starts.get(i + 1).map_or(u32::MAX, |s| s.1));
    ch.ocr_pages = whole.ocr_pages.iter().copied().filter(|p| (from..to).contains(p)).collect();
    ch.nodes = ch.raw_nodes.clone();
  }
  tag_matter(&mut chapters);
  book.chapters = chapters;
}

#[cfg(test)]
mod tests {
  use super::*;

  fn ch(title: &str) -> Chapter {
    Chapter { title: title.into(), kind: ChapterKind::Body, rough: false, rough_reason: None, nodes: vec![], raw_nodes: vec![], ocr_pages: vec![] }
  }

  #[test]
  fn matter_is_tagged_only_outside_the_body() {
    let mut chs: Vec<Chapter> = ["Copyright", "Contents", "Acknowledgements", "1. Beginnings", "Notes on Method", "2. Endings", "Notes", "Acknowledgments", "Index"]
      .into_iter()
      .map(ch)
      .collect();
    tag_matter(&mut chs);
    use ChapterKind::*;
    let kinds: Vec<_> = chs.iter().map(|c| c.kind).collect();
    assert_eq!(kinds, [Front, Front, Front, Body, Body, Body, Back, Back, Back]);
  }

  #[test]
  fn a_book_of_only_matter_titles_stays_body() {
    let mut chs = vec![ch("Index")];
    tag_matter(&mut chs);
    assert_eq!(chs[0].kind, ChapterKind::Body);
  }
}
