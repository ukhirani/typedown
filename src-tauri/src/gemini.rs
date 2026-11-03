//! Gemini client for Cleanup, via the REST `generateContent` endpoint with JSON output.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::content::{Block, Node};
use crate::pipeline::Llm;

pub const MODEL: &str = "gemini-3.6-flash";

const PROMPT: &str = "You clean up text extracted from one chapter of a PDF book. \
Return the chapter as structured nodes in reading order.\n\
- Do not change wording. Never add, remove, reorder, correct, translate or paraphrase any word, \
and keep all punctuation exactly as given.\n\
- Rejoin words hyphenated across line or page breaks (\"won- derful\" becomes \"wonderful\"; \
keep the hyphen in real compounds such as \"well-known\").\n\
- Merge paragraphs split across page breaks into one paragraph.\n\
- Drop running headers, running footers and page numbers.\n\
- Mark chapter and section titles as headings (level 1 for the chapter title, 2+ for sections).\n\
- The source marks page breaks as [page N]. Emit a pageMarker node with that page number at the \
nearest paragraph boundary, in order. Never put [page N] inside text.\n\
- The source marks embedded images as [figure ID]. Emit a figure node with that image ID in its place; \
if the image has a caption, move the caption text verbatim into the figure's caption.\n\
- Emit tables as table nodes whose text is a GitHub markdown pipe table, code listings as code nodes, \
and displayed equations as equation nodes whose text is LaTeX. Keep their wording.\n\
- Footnotes: remove the note text from the prose and put it, verbatim, in the referencing paragraph's \
footnotes with its marker. In that paragraph's text replace the marker with [^marker] (e.g. began.[^3]).";

pub struct Gemini {
  key: String,
  http: reqwest::blocking::Client,
}

impl Gemini {
  pub fn new(key: String) -> Self {
    let http = reqwest::blocking::Client::builder().timeout(Duration::from_secs(300)).build().expect("http client");
    Gemini { key, http }
  }
}

/// Lenient shape of one node as Gemini returns it.
#[derive(Deserialize)]
struct RawNode {
  #[serde(rename = "type")]
  kind: String,
  text: Option<String>,
  level: Option<u8>,
  page: Option<u32>,
  image: Option<String>,
  caption: Option<String>,
  #[serde(default)]
  footnotes: Vec<RawFootnote>,
}

#[derive(Deserialize)]
struct RawFootnote {
  marker: String,
  text: String,
}

fn to_nodes(raw: Vec<RawNode>) -> Vec<Node> {
  let mut out = Vec::new();
  for n in raw {
    let block = |block| Some(Node::Block { block });
    let node = match n.kind.as_str() {
      "heading" => n.text.map(|text| Node::Heading { level: n.level.unwrap_or(1).clamp(1, 6), text }),
      "paragraph" => {
        let Some(text) = n.text else { continue };
        let (text, refs) = split_markers(&text);
        out.push(Node::Paragraph { text });
        let mut notes = n.footnotes;
        for (marker, at) in refs {
          if let Some(i) = notes.iter().position(|f| f.marker == marker) {
            out.push(Node::Footnote { marker, at, text: notes.remove(i).text });
          }
        }
        None
      }
      "pageMarker" => n.page.map(|page| Node::PageMarker { page }),
      "figure" => block(Block::Figure { image: n.image.unwrap_or_default(), caption: n.caption.filter(|c| !c.trim().is_empty()), width: None }),
      "table" => block(Block::Table { markdown: n.text.unwrap_or_default() }),
      "code" => block(Block::Code { text: n.text.unwrap_or_default() }),
      "equation" => block(Block::Equation { latex: n.text.unwrap_or_default() }),
      _ => None,
    };
    out.extend(node);
  }
  out
}

/// Removes `[^marker]` references from paragraph text, returning each marker with the number of
/// non-whitespace characters before it.
fn split_markers(text: &str) -> (String, Vec<(String, usize)>) {
  let mut out = String::new();
  let mut refs = Vec::new();
  let mut rest = text;
  while let Some(start) = rest.find("[^") {
    let Some(len) = rest[start..].find(']') else { break };
    out.push_str(&rest[..start]);
    refs.push((rest[start + 2..start + len].to_string(), out.chars().filter(|c| !c.is_whitespace()).count()));
    rest = &rest[start + len + 1..];
  }
  out.push_str(rest);
  (out, refs)
}


const DETECT_PROMPT: &str = "You are given the start of every page of a PDF book as [page N] followed by its first lines. Find where each chapter begins, including front matter (title page, copyright, contents, preface) and back matter (notes, bibliography, index) as their own chapters. Return each chapter's title as printed and its first page number, in order. Do not split chapters into sections.";

impl Gemini {
  /// One `generateContent` call with JSON output; returns the response text.
  fn generate(&self, system: &str, user: &str, schema: Value) -> Result<String, String> {
    let body = json!({
      "systemInstruction": { "parts": [{ "text": system }] },
      "contents": [{ "role": "user", "parts": [{ "text": user }] }],
      "generationConfig": { "temperature": 0, "responseMimeType": "application/json", "responseJsonSchema": schema }
    });
    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{MODEL}:generateContent");
    let res = self.http.post(url).header("x-goog-api-key", &self.key).json(&body).send().map_err(|e| format!("Could not reach Gemini: {e}"))?;
    let status = res.status();
    let resp: Value = res.json().map_err(|e| format!("Unreadable Gemini response: {e}"))?;
    if !status.is_success() {
      let msg = resp["error"]["message"].as_str().unwrap_or("unknown error");
      return Err(if matches!(status.as_u16(), 400 | 401 | 403) && msg.to_lowercase().contains("api key") {
        "The Gemini API key is invalid. Check it in Settings, then Retry.".into()
      } else {
        format!("Gemini error {status}: {msg}")
      });
    }
    Ok(resp["candidates"][0]["content"]["parts"].as_array().ok_or("Gemini returned no content")?.iter().filter_map(|p| p["text"].as_str()).collect())
  }
}

impl Llm for Gemini {
  fn cleanup(&self, chapter_source: &str) -> Result<Vec<Node>, String> {
    let schema = json!({
      "type": "object",
      "properties": {
        "nodes": {
          "type": "array",
          "items": {
            "type": "object",
            "properties": {
              "type": { "type": "string", "enum": ["heading", "paragraph", "pageMarker", "figure", "table", "code", "equation"] },
              "text": { "type": "string" },
              "level": { "type": "integer" },
              "page": { "type": "integer" },
              "image": { "type": "string" },
              "caption": { "type": "string" },
              "footnotes": {
                "type": "array",
                "items": {
                  "type": "object",
                  "properties": { "marker": { "type": "string" }, "text": { "type": "string" } },
                  "required": ["marker", "text"]
                }
              }
            },
            "required": ["type"]
          }
        }
      },
      "required": ["nodes"]
    });
    let text = self.generate(PROMPT, chapter_source, schema)?;
    #[derive(Deserialize)]
    struct Out {
      nodes: Vec<RawNode>,
    }
    let out: Out = serde_json::from_str(&text).map_err(|e| format!("Gemini returned malformed JSON: {e}"))?;
    Ok(to_nodes(out.nodes))
  }

  fn detect_chapters(&self, page_heads: &str) -> Result<Vec<(String, u32)>, String> {
    let schema = json!({
      "type": "object",
      "properties": {
        "chapters": {
          "type": "array",
          "items": { "type": "object", "properties": { "title": { "type": "string" }, "page": { "type": "integer" } }, "required": ["title", "page"] }
        }
      },
      "required": ["chapters"]
    });
    #[derive(Deserialize)]
    struct Ch {
      title: String,
      page: u32,
    }
    #[derive(Deserialize)]
    struct Out {
      chapters: Vec<Ch>,
    }
    let out: Out = serde_json::from_str(&self.generate(DETECT_PROMPT, page_heads, schema)?).map_err(|e| format!("Gemini returned malformed JSON: {e}"))?;
    Ok(out.chapters.into_iter().map(|c| (c.title, c.page)).collect())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn footnote_references_become_footnote_nodes() {
    let raw: Vec<RawNode> = serde_json::from_value(json!([
      { "type": "paragraph", "text": "The war began.[^3] It ended.", "footnotes": [{ "marker": "3", "text": "See Smith." }] },
      { "type": "figure", "image": "p1-1.png", "caption": "" }
    ]))
    .unwrap();
    assert_eq!(
      to_nodes(raw),
      [
        Node::Paragraph { text: "The war began. It ended.".into() },
        Node::Footnote { marker: "3".into(), at: 12, text: "See Smith.".into() },
        Node::Block { block: Block::Figure { image: "p1-1.png".into(), caption: None, width: None } },
      ]
    );
  }
}
