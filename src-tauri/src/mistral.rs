//! Mistral OCR client for pages without a usable text layer, via `POST /v1/ocr`.

use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde_json::{Value, json};

use crate::pipeline::Ocr;

pub const MODEL: &str = "mistral-ocr-latest";
const URL: &str = "https://api.mistral.ai/v1/ocr";

pub struct Mistral {
  key: String,
  http: reqwest::blocking::Client,
}

impl Mistral {
  pub fn new(key: String) -> Self {
    let http = reqwest::blocking::Client::builder().timeout(Duration::from_secs(120)).build().expect("http client");
    Mistral { key, http }
  }
}

impl Ocr for Mistral {
  fn ocr(&self, page_jpeg: &[u8]) -> Result<String, String> {
    let body = json!({
      "model": MODEL,
      "document": { "type": "image_url", "image_url": format!("data:image/jpeg;base64,{}", STANDARD.encode(page_jpeg)) },
    });
    let res = self.http.post(URL).bearer_auth(&self.key).json(&body).send().map_err(|e| format!("Could not reach Mistral: {e}"))?;
    let status = res.status();
    let resp: Value = res.json().map_err(|e| format!("Unreadable Mistral response: {e}"))?;
    if status.as_u16() == 401 {
      return Err("The Mistral API key is invalid. Check it in Settings, then Retry.".into());
    }
    if !status.is_success() {
      let msg = resp["message"].as_str().map(str::to_string).unwrap_or_else(|| resp["detail"].to_string());
      return Err(format!("Mistral error {status}: {msg}"));
    }
    let pages = resp["pages"].as_array().ok_or("Mistral returned no pages")?;
    Ok(pages.iter().filter_map(|p| p["markdown"].as_str()).collect::<Vec<_>>().join("\n\n"))
  }
}
