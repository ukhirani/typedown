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
  let pages: Vec<Vec<Node>> = doc
    .pages()
    .iter()
    .enumerate()
    .zip(&scanned)
    .map(|((i, page), &scan)| if scan { Vec::new() } else { page_nodes(&page, i + 1, &mut images) })
    .collect();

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
fn page_nodes(page: &PdfPage, page_no: usize, images: &mut Vec<(String, Vec<u8>)>) -> Vec<Node> {
  let mut figures: Vec<(f32, Node)> = page_images(page)
    .into_iter()
    .enumerate()
    .map(|(n, (top, png))| {
      let name = format!("p{page_no}-{}.png", n + 1);
      images.push((name.clone(), png));
      (top, Node::Block { block: Block::Figure { image: name, caption: None } })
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

/// Groups a page's text segments into lines, then lines into paragraphs by vertical gap.
/// Each paragraph comes with the top of its first line.
fn page_paragraphs(page: &PdfPage) -> Vec<(f32, String)> {
  let Ok(text) = page.text() else { return Vec::new() };

  // (top, bottom, text) per line, top-down.
  let mut lines: Vec<(f32, f32, String)> = Vec::new();
  for seg in text.segments().iter() {
    let b = seg.bounds();
    let (top, bottom) = (b.top().value, b.bottom().value);
    // PDFium reports a line-end hyphen as U+0002.
    let s = seg.text().replace('\u{2}', "-");
    let s = s.trim();
    if s.is_empty() {
      continue;
    }
    match lines.last_mut() {
      Some(line) if (line.0 + line.1) / 2.0 <= top && (line.0 + line.1) / 2.0 >= bottom => {
        line.2.push(' ');
        line.2.push_str(s);
      }
      _ => lines.push((top, bottom, s.to_string())),
    }
  }
  if lines.is_empty() {
    return Vec::new();
  }

  let mut heights: Vec<f32> = lines.iter().map(|l| l.0 - l.1).collect();
  heights.sort_by(|a, b| a.total_cmp(b));
  let line_height = heights[heights.len() / 2].max(1.0);

  let mut paragraphs: Vec<(f32, String)> = Vec::new();
  let mut prev_bottom: Option<f32> = None;
  for (top, bottom, s) in lines {
    let new_para = prev_bottom.is_none_or(|pb| pb - top > line_height * 0.8);
    if new_para {
      paragraphs.push((top, s));
    } else {
      let p = &mut paragraphs.last_mut().unwrap().1;
      p.push(' ');
      p.push_str(&s);
    }
    prev_bottom = Some(bottom);
  }
  paragraphs
}
