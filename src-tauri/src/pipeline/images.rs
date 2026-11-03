//! Embedded images: PDFium page image objects, encoded as PNG.

use std::io::Cursor;

use image::ImageFormat;
use pdfium_render::prelude::*;

/// A page's embedded images as (top edge in page points, width as a share of the text column,
/// PNG bytes), in content-stream order. Masks are applied, so transparency survives.
/// Images PDFium cannot decode are left out.
pub fn page_images(doc: &PdfDocument, page: &PdfPage) -> Vec<(f32, f32, Vec<u8>)> {
  let (mut left, mut right) = (f32::MAX, f32::MIN);
  for obj in page.objects().iter().filter(|o| o.object_type() == PdfPageObjectType::Text) {
    if let Ok(b) = obj.bounds() {
      (left, right) = (left.min(b.left().value), right.max(b.right().value));
    }
  }
  let column = if right > left { right - left } else { page.width().value };
  let mut out = Vec::new();
  for obj in page.objects().iter() {
    let Some(img) = obj.as_image_object() else { continue };
    let (Ok(bounds), Ok(image)) = (obj.bounds(), img.get_processed_image(doc).or_else(|_| img.get_raw_image())) else { continue };
    let mut png = Vec::new();
    if image.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).is_ok() {
      out.push((bounds.top().value, (bounds.width().value / column).min(1.0), png));
    }
  }
  out
}
