//! Covers render from a PDF's first page.

mod support;

use support::{build_pdf, page};
use typedown_lib::library::render_cover;

#[test]
fn renders_page_one_to_a_jpeg() {
  let pdf = build_pdf("cover", Some("Cover"), &[page(vec![vec!["Title page"]]), page(vec![vec!["Body"]])], &[]);
  let out = std::env::temp_dir().join(format!("typedown-cover-{}", std::process::id())).join("1.jpg");
  render_cover(&pdf, &out).unwrap();
  let bytes = std::fs::read(&out).unwrap();
  assert!(bytes.starts_with(&[0xFF, 0xD8]), "not a JPEG");
  assert!(bytes.len() > 1000);
  std::fs::remove_dir_all(out.parent().unwrap()).ok();
}
