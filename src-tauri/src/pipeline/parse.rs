//! Parse stage: PDFium text layer + outline into raw chapters.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pdfium_render::prelude::*;

use super::images::page_images;
use crate::content::{Block, Book, Chapter, ChapterKind, Node};

/// Process-wide PDFium binding. Looks for the library in `PDFIUM_DIR`, next to the
/// executable, in its `pdfium/` resource dir, then in `src-tauri/pdfium/` (dev and tests).
pub fn pdfium() -> &'static Pdfium {
  static PDFIUM: OnceLock<Pdfium> = OnceLock::new();
  PDFIUM.get_or_init(|| {
    let mut dirs: Vec<PathBuf> = Vec::new();
    if let Ok(dir) = std::env::var("PDFIUM_DIR") {
      dirs.push(dir.into());
    }
    if let Some(exe_dir) = std::env::current_exe().ok().and_then(|p| p.parent().map(Path::to_path_buf)) {
      dirs.push(exe_dir.join("pdfium"));
      dirs.push(exe_dir);
    }
    dirs.push(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/pdfium")));
    for dir in &dirs {
      if let Ok(bindings) = Pdfium::bind_to_library(Pdfium::pdfium_platform_library_name_at_path(dir)) {
        return Pdfium::new(bindings);
      }
    }
    panic!("pdfium library not found in {dirs:?}");
  })
}

pub fn parse(path: &Path) -> Result<Book, String> {
  let doc = pdfium().load_pdf_from_file(path, None).map_err(|e| format!("cannot open PDF: {e}"))?;

  let title = doc
    .metadata()
    .get(PdfDocumentMetadataTagType::Title)
    .map(|t| t.value().trim().to_string())
    .filter(|t| !t.is_empty())
    .unwrap_or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default());

  let page_count = doc.pages().len() as usize;
  // Pages without a usable text layer get no nodes here; [super::clean] OCRs them.
  let scanned: Vec<bool> = doc.pages().iter().map(|page| needs_ocr(&page)).collect();
  let mut images = Vec::new();
  let mut pages: Vec<Vec<Node>> = doc
    .pages()
    .iter()
    .enumerate()
    .zip(&scanned)
    .map(|((i, page), &scan)| if scan { Vec::new() } else { page_nodes(&doc, &page, i + 1, &mut images) })
    .collect();
  resolve_hyphens(&mut pages);

  // Top-level outline entries become chapters: (title, first page index).
  let mut starts: Vec<(String, usize)> = Vec::new();
  for bm in std::iter::successors(doc.bookmarks().root(), |bm| bm.next_sibling()) {
    let page = bm
      .destination()
      .and_then(|d| d.page_index().ok())
      .or_else(|| bm.action().and_then(|a| a.as_local_destination_action().and_then(|l| l.destination().ok()).and_then(|d| d.page_index().ok())));
    if let Some(page) = page {
      starts.push((bm.title().unwrap_or_default().trim().to_string(), page as usize));
    }
  }
  starts.sort_by_key(|(_, p)| *p);
  starts.dedup_by_key(|(_, p)| *p);

  if starts.is_empty() {
    starts.push((title.clone(), 0));
  } else if starts[0].1 > 0 {
    starts.insert(0, ("Front matter".to_string(), 0));
  }

  let chapters = starts
    .iter()
    .enumerate()
    .map(|(i, (ch_title, first))| {
      let end = starts.get(i + 1).map_or(page_count, |(_, p)| *p);
      let mut nodes = Vec::new();
      for page in *first..end {
        nodes.push(Node::PageMarker { page: page as u32 + 1 });
        nodes.extend(pages[page].iter().cloned());
      }
      let ocr_pages = (*first..end).filter(|&p| scanned[p]).map(|p| p as u32 + 1).collect();
      Chapter { title: ch_title.clone(), kind: ChapterKind::Body, rough: false, rough_reason: None, nodes: nodes.clone(), raw_nodes: nodes, ocr_pages }
    })
    .collect();

  Ok(Book { title, chapters, images })
}

/// A page's paragraphs, with a Figure block for each embedded image placed before the first
/// paragraph that starts below it. Image bytes go to `images` as `p<page>-<n>.png`.
fn page_nodes(doc: &PdfDocument, page: &PdfPage, page_no: usize, images: &mut Vec<(String, Vec<u8>)>) -> Vec<Node> {
  let mut figures: Vec<(f32, Node)> = page_images(doc, page)
    .into_iter()
    .enumerate()
    .map(|(n, (top, width, png))| {
      let name = format!("p{page_no}-{}.png", n + 1);
      images.push((name.clone(), png));
      (top, Node::Block { block: Block::Figure { image: name, caption: None, width: Some(width) } })
    })
    .collect();
  figures.sort_by(|a, b| b.0.total_cmp(&a.0));
  let mut figures = figures.into_iter().peekable();
  let mut nodes = Vec::new();
  for (top, text) in page_paragraphs(page) {
    while let Some((_, fig)) = figures.next_if(|(t, _)| *t > top) {
      nodes.push(fig);
    }
    nodes.push(Node::Paragraph { text });
  }
  nodes.extend(figures.map(|(_, fig)| fig));
  nodes
}

/// A page has no usable text layer when it shows an image but has (almost) no text: a scan.
fn needs_ocr(page: &PdfPage) -> bool {
  let chars = page.text().map(|t| t.all().chars().filter(|c| !c.is_whitespace()).count()).unwrap_or(0);
  chars < 16 && page.objects().iter().any(|o| o.object_type() == PdfPageObjectType::Image)
}

/// Renders a page as a JPEG for OCR.
pub fn render_page(doc: &PdfDocument, page: u32) -> Result<Vec<u8>, String> {
  let page = doc.pages().get(page as i32 - 1).map_err(|e| e.to_string())?;
  let image = page.render_with_config(&PdfRenderConfig::new().set_target_width(1600)).and_then(|b| b.as_image()).map_err(|e| e.to_string())?;
  let mut jpeg = std::io::Cursor::new(Vec::new());
  image::DynamicImage::ImageRgb8(image.to_rgb8()).write_to(&mut jpeg, image::ImageFormat::Jpeg).map_err(|e| e.to_string())?;
  Ok(jpeg.into_inner())
}

/// PDFium marks every line-end hyphen as U+0002, whether it splits a word ("frequen-cies") or
/// sits in a compound ("plug-ins"). Keeps the hyphen when the book spells that word with one
/// elsewhere, otherwise joins the halves. A mark ending a paragraph (the word goes on over a
/// page break) stays a hyphen.
fn resolve_hyphens(pages: &mut [Vec<Node>]) {
  let key = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
  let mut compounds = std::collections::HashSet::new();
  for node in pages.iter().flatten() {
    if let Node::Paragraph { text } = node {
      compounds.extend(text.split_whitespace().filter(|w| w.contains('-')).map(key));
    }
  }
  for node in pages.iter_mut().flatten() {
    let Node::Paragraph { text } = node else { continue };
    if !text.contains('\u{2}') {
      continue;
    }
    let words: Vec<String> = text
      .split(' ')
      .map(|w| {
        let hyphenated = w.replace('\u{2}', "-");
        if w.ends_with('\u{2}') || compounds.contains(&key(&hyphenated)) { hyphenated } else { w.replace('\u{2}', "") }
      })
      .collect();
    *text = words.join(" ");
  }
}

struct Line {
  baseline: f32,
  top: f32,
  bottom: f32,
  right: f32,
  text: String,
}

impl Line {
  /// A glyph belongs to this line when it sits on about the same baseline: boxes alone mislead,
  /// since a comma hangs below the line and a period is tiny. A superscript is raised less than
  /// half the line's height.
  fn holds(&self, baseline: f32, top: f32, bottom: f32) -> bool {
    (baseline - self.baseline).abs() < 0.5 * (self.top - self.bottom).max(top - bottom)
  }
}

/// Groups a page's glyphs into lines, then lines into paragraphs by vertical gap.
/// Each paragraph comes with the top of its first line.
fn page_paragraphs(page: &PdfPage) -> Vec<(f32, String)> {
  let Ok(text) = page.text() else { return Vec::new() };

  // Glyph by glyph, not by PDFium's segments: a segment's text is whatever falls inside its
  // box, so kerned neighbours bleed in ("Th Th e"), and a font change splits a word into two
  // segments ("pap er"). PDFium already gives word spaces as characters; only a bare gap wider
  // than the line is tall (a tab stop) adds one.
  let mut lines: Vec<Line> = Vec::new();
  for c in text.chars().iter() {
    let Some(ch) = c.unicode_char() else { continue };
    let bounds = c.tight_bounds().ok().filter(|b| b.top() > b.bottom());
    let (Some(b), false) = (bounds, ch.is_whitespace()) else {
      // Spaces, line breaks and the U+0002 hyphen mark have no useful box.
      if let Some(line) = lines.last_mut() {
        let ch = if ch.is_whitespace() { ' ' } else { ch };
        if !(ch == ' ' && line.text.ends_with(' ')) {
          line.text.push(ch);
        }
      }
      continue;
    };
    let (top, bottom, left, right) = (b.top().value, b.bottom().value, b.left().value, b.right().value);
    let baseline = c.origin_y().map_or(bottom, |y| y.value);
    match lines.last_mut() {
      Some(line) if line.holds(baseline, top, bottom) => {
        if left - line.right > line.top - line.bottom && !line.text.ends_with(' ') {
          line.text.push(' ');
        }
        line.text.push(ch);
        line.top = line.top.max(top);
        line.bottom = line.bottom.min(bottom);
        line.right = right;
      }
      _ => lines.push(Line { baseline, top, bottom, right, text: ch.to_string() }),
    }
  }
  if lines.is_empty() {
    return Vec::new();
  }

  let mut heights: Vec<f32> = lines.iter().map(|l| l.top - l.bottom).collect();
  heights.sort_by(|a, b| a.total_cmp(b));
  let line_height = heights[heights.len() / 2].max(1.0);

  let mut paragraphs: Vec<(f32, String)> = Vec::new();
  let mut prev_bottom: Option<f32> = None;
  for line in lines {
    let s = line.text.trim();
    let new_para = prev_bottom.is_none_or(|pb| pb - line.top > line_height * 0.8);
    if new_para {
      paragraphs.push((line.top, s.to_string()));
    } else {
      let p = &mut paragraphs.last_mut().unwrap().1;
      // A line-end hyphen mark joins the next line directly; [resolve_hyphens] settles it.
      if !p.ends_with('\u{2}') {
        p.push(' ');
      }
      p.push_str(s);
    }
    prev_bottom = Some(line.bottom);
  }
  paragraphs
}
