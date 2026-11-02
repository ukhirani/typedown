//! Embedded images: PDFium page image objects, encoded as PNG.

use std::io::Cursor;

use image::ImageFormat;
use pdfium_render::prelude::*;

/// A page's embedded images as (top edge in page points, PNG bytes), in content-stream order.
/// Images PDFium cannot decode are left out.
pub fn page_images(page: &PdfPage) -> Vec<(f32, Vec<u8>)> {
  let mut out = Vec::new();
  for obj in page.objects().iter() {
    let Some(img) = obj.as_image_object() else { continue };
    let (Ok(bounds), Ok(raw)) = (obj.bounds(), img.get_raw_image()) else { continue };
    let mut png = Vec::new();
    if raw.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).is_ok() {
      out.push((bounds.top().value, png));
    }
  }
  out
}
