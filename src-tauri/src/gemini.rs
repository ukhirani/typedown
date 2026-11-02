//! Gemini client for Cleanup, via the REST `generateContent` endpoint with JSON output.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::content::Node;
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
nearest paragraph boundary, in order. Never put [page N] inside text.";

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
              "type": { "type": "string", "enum": ["heading", "paragraph", "pageMarker"] },
              "text": { "type": "string" },
              "level": { "type": "integer" },
              "page": { "type": "integer" }
            },
            "required": ["type"]
          }
        }
      },
      "required": ["nodes"]
    });
    let body = json!({
      "systemInstruction": { "parts": [{ "text": PROMPT }] },
      "contents": [{ "role": "user", "parts": [{ "text": chapter_source }] }],
      "generationConfig": { "temperature": 0, "responseMimeType": "application/json", "responseJsonSchema": schema }
    });
    let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{MODEL}:generateContent");
    let res = self
      .http
      .post(url)
      .header("x-goog-api-key", &self.key)
      .json(&body)
      .send()
      .map_err(|e| format!("Could not reach Gemini: {e}"))?;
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
    let text: String = resp["candidates"][0]["content"]["parts"]
      .as_array()
      .ok_or("Gemini returned no content")?
      .iter()
      .filter_map(|p| p["text"].as_str())
      .collect();
    #[derive(Deserialize)]
    struct Out {
      nodes: Vec<RawNode>,
    }
    let out: Out = serde_json::from_str(&text).map_err(|e| format!("Gemini returned malformed JSON: {e}"))?;
    Ok(
      out
        .nodes
        .into_iter()
        .filter_map(|n| match n.kind.as_str() {
          "heading" => Some(Node::Heading { level: n.level.unwrap_or(1).clamp(1, 6), text: n.text? }),
          "paragraph" => Some(Node::Paragraph { text: n.text? }),
          "pageMarker" => Some(Node::PageMarker { page: n.page? }),
          _ => None,
        })
        .collect(),
    )
  }
}
