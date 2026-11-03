//! Builds small fixture PDFs on the fly so tests need no binary files.

#![allow(dead_code)]

use std::path::PathBuf;

use lopdf::content::{Content, Operation};
use lopdf::{Bookmark, Document, Object, Stream, dictionary};

pub struct Page {
  /// Paragraphs; each is a list of lines.
  pub paragraphs: Vec<Vec<&'static str>>,
  /// Draws a small embedded image before this paragraph.
  pub image_before: Option<usize>,
  /// An image-only page, like a scan: no text layer.
  pub scanned: bool,
  /// Text operations drawn after the paragraphs, for layouts down to the glyph.
  pub ops: Vec<Operation>,
}

pub fn page(paragraphs: Vec<Vec<&'static str>>) -> Page {
  Page { paragraphs, image_before: None, scanned: false, ops: vec![] }
}

pub fn page_with_image(paragraphs: Vec<Vec<&'static str>>, image_before: usize) -> Page {
  Page { paragraphs, image_before: Some(image_before), scanned: false, ops: vec![] }
}

pub fn page_with_ops(ops: Vec<Operation>) -> Page {
  Page { paragraphs: vec![], image_before: None, scanned: false, ops }
}

pub fn scanned_page() -> Page {
  Page { paragraphs: vec![], image_before: None, scanned: true, ops: vec![] }
}

/// Writes a PDF with the given pages and outline (title, page index) to a temp file.
pub fn build_pdf(name: &str, title: Option<&str>, pages: &[Page], outline: &[(&str, usize)]) -> PathBuf {
  let mut doc = Document::with_version("1.5");
  let pages_id = doc.new_object_id();
  let font_id = doc.add_object(dictionary! {
    "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
  });
  // A 2x2 RGB image.
  let image_id = doc.add_object(Stream::new(
    dictionary! {
      "Type" => "XObject", "Subtype" => "Image", "Width" => 2, "Height" => 2,
      "ColorSpace" => "DeviceRGB", "BitsPerComponent" => 8,
    },
    vec![255, 0, 0, 0, 255, 0, 0, 0, 255, 255, 255, 255],
  ));
  let resources_id = doc.add_object(dictionary! {
    "Font" => dictionary! { "F1" => font_id },
    "XObject" => dictionary! { "Im1" => image_id },
  });

  let mut page_ids = Vec::new();
  for p in pages {
    let scan = || vec![
      Operation::new("q", vec![]),
      Operation::new("cm", vec![468.into(), 0.into(), 0.into(), 648.into(), 72.into(), 72.into()]),
      Operation::new("Do", vec!["Im1".into()]),
      Operation::new("Q", vec![]),
    ];
    let mut ops = if p.scanned { scan() } else { vec![] };
    ops.extend([Operation::new("BT", vec![]), Operation::new("Tf", vec!["F1".into(), 12.into()])]);
    let mut y = 750.0;
    for (i, para) in p.paragraphs.iter().enumerate() {
      if p.image_before == Some(i) {
        ops.push(Operation::new("ET", vec![]));
        ops.push(Operation::new("q", vec![]));
        ops.push(Operation::new("cm", vec![100.into(), 0.into(), 0.into(), 50.into(), 72.into(), Object::Real(y - 50.0)]));
        ops.push(Operation::new("Do", vec!["Im1".into()]));
        ops.push(Operation::new("Q", vec![]));
        ops.push(Operation::new("BT", vec![]));
        y -= 64.0;
      }
      for line in para {
        ops.push(Operation::new("Tm", vec![1.into(), 0.into(), 0.into(), 1.into(), 72.into(), Object::Real(y)]));
        ops.push(Operation::new("Tj", vec![Object::string_literal(*line)]));
        y -= 14.0;
      }
      y -= 14.0; // blank line between paragraphs
    }
    ops.extend(p.ops.iter().cloned());
    ops.push(Operation::new("ET", vec![]));
    let content_id = doc.add_object(Stream::new(dictionary! {}, Content { operations: ops }.encode().unwrap()));
    let page_id = doc.add_object(dictionary! {
      "Type" => "Page", "Parent" => pages_id, "Contents" => content_id,
      "Resources" => resources_id, "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()],
    });
    page_ids.push(page_id);
  }

  doc.objects.insert(
    pages_id,
    Object::Dictionary(dictionary! {
      "Type" => "Pages",
      "Kids" => page_ids.iter().map(|id| Object::Reference(*id)).collect::<Vec<_>>(),
      "Count" => page_ids.len() as i64,
    }),
  );
  let catalog_id = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
  doc.trailer.set("Root", catalog_id);

  if let Some(t) = title {
    let info_id = doc.add_object(dictionary! { "Title" => Object::string_literal(t) });
    doc.trailer.set("Info", info_id);
  }

  for (t, page) in outline {
    doc.add_bookmark(Bookmark::new(t.to_string(), [0.0, 0.0, 0.0], 0, page_ids[*page]), None);
  }
  if let Some(outline_id) = doc.build_outline() {
    doc.get_object_mut(catalog_id).unwrap().as_dict_mut().unwrap().set("Outlines", Object::Reference(outline_id));
  }

  let path = std::env::temp_dir().join(format!("typedown-fixture-{name}-{}.pdf", std::process::id()));
  doc.save(&path).unwrap();
  path
}
