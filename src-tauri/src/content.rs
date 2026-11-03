//! The content model: what a Book is made of after Import. Shared with the frontend as JSON.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Book {
  pub title: String,
  pub chapters: Vec<Chapter>,
  /// Embedded images as (file name, PNG bytes), referenced by [Block::Figure]; written beside the database.
  #[serde(skip)]
  pub images: Vec<(String, Vec<u8>)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Chapter {
  pub title: String,
  pub kind: ChapterKind,
  /// Cleanup failed or was rejected; content is raw parsed text.
  pub rough: bool,
  /// Why the chapter is rough, shown to the user.
  pub rough_reason: Option<String>,
  pub nodes: Vec<Node>,
  /// Parsed source before Cleanup; kept so Cleanup can be retried.
  pub raw_nodes: Vec<Node>,
  /// Pages (1-based) with no usable text layer whose OCR text is not in `raw_nodes` yet.
  #[serde(default)]
  pub ocr_pages: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ChapterKind {
  Body,
  Front,
  Back,
}

impl ChapterKind {
  pub fn as_str(self) -> &'static str {
    match self {
      ChapterKind::Body => "body",
      ChapterKind::Front => "front",
      ChapterKind::Back => "back",
    }
  }

  pub fn parse(s: &str) -> Self {
    match s {
      "front" => ChapterKind::Front,
      "back" => ChapterKind::Back,
      _ => ChapterKind::Body,
    }
  }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Node {
  Heading { level: u8, text: String },
  Paragraph { text: String },
  Block { block: Block },
  /// A note on the preceding paragraph. Its marker is not in the paragraph's text; it sits after
  /// `at` non-whitespace characters of it. Shown on hover, never typed.
  Footnote { marker: String, at: usize, text: String },
  /// Display only: the original PDF page (1-based) starting here.
  PageMarker { page: u32 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Block {
  /// `width`: the image's width on the page as a share of the text column, so it keeps its size.
  Figure {
    image: String,
    caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    width: Option<f32>,
  },
  Table { markdown: String },
  Code { text: String },
  Equation { latex: String },
}
