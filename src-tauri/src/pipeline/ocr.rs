//! OCR fallback: flagged pages are rendered with PDFium and read by the [Ocr] client.

use std::path::Path;

use super::Ocr;
use super::parse::{pdfium, render_page};
use crate::content::{Chapter, Node};

/// OCRs the chapter's flagged pages, splicing each page's text into `raw_nodes` after its
/// page marker, so the OCR text becomes the source for Cleanup and the word check. Pages
/// done are removed from `ocr_pages` even if a later page fails, so they are never paid twice.
pub fn ocr_chapter(pdf: &Path, ch: &mut Chapter, ocr: &dyn Ocr) -> Result<(), String> {
  if ch.ocr_pages.is_empty() {
    return Ok(());
  }
  let doc = pdfium().load_pdf_from_file(pdf, None).map_err(|e| format!("Cannot reopen the PDF for OCR: {e}"))?;
  while let Some(&page) = ch.ocr_pages.first() {
    let image = render_page(&doc, page).map_err(|e| format!("Cannot render page {page} for OCR: {e}"))?;
    let markdown = ocr.ocr(&image).map_err(|e| format!("OCR failed on page {page}: {e}"))?;
    let at = ch.raw_nodes.iter().position(|n| *n == Node::PageMarker { page }).map_or(ch.raw_nodes.len(), |i| i + 1);
    ch.raw_nodes.splice(at..at, markdown_nodes(&markdown));
    ch.ocr_pages.remove(0);
  }
  Ok(())
}

/// OCR Markdown as raw source nodes: `#` lines become headings, other blocks paragraphs.
/// Image references are dropped.
// ponytail: tables and LaTeX stay as paragraph text until blocks are tagged from OCR output.
pub fn markdown_nodes(md: &str) -> Vec<Node> {
  md.split("\n\n")
    .map(str::trim)
    .filter(|p| !p.is_empty() && !(p.starts_with("![") && p.ends_with(')')))
    .map(|p| {
      let level = p.chars().take_while(|&c| c == '#').count();
      let text = p[level..].split_whitespace().collect::<Vec<_>>().join(" ");
      if (1..=6).contains(&level) && p[level..].starts_with(' ') {
        Node::Heading { level: level as u8, text }
      } else {
        Node::Paragraph { text: p.split_whitespace().collect::<Vec<_>>().join(" ") }
      }
    })
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn markdown_becomes_headings_and_paragraphs() {
    let md = "# Chapter 3\n\nIt was a\nbright day.\n\n![img-0.jpeg](img-0.jpeg)\n\n#hashtag here";
    assert_eq!(
      markdown_nodes(md),
      [
        Node::Heading { level: 1, text: "Chapter 3".into() },
        Node::Paragraph { text: "It was a bright day.".into() },
        Node::Paragraph { text: "#hashtag here".into() },
      ]
    );
  }
}
