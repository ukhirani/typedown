---
status: accepted
---

# Import: native PDF parse first, OCR fallback, LLM cleanup guarded by a word-level check

Import parses each PDF natively with PDFium (text layer, images, outline) and sends only pages without a usable text layer to Mistral OCR. A Gemini cleanup pass per chapter then restores reading order, rejoins split words and paragraphs, drops running headers and page numbers, and tags blocks. Its output is accepted only when its word sequence matches the parsed source, apart from hyphenation and whitespace. Otherwise the chapter falls back to raw parsed text as a rough chapter. Typedown exists to make you type the author's exact words, so the AI may restructure the text but never reword it, and it must never block reading.

## Considered Options

- **OCR every page (Mistral OCR or a vision model)**: one uniform pipeline that also structures figures and tables well, but slower, it costs money on every page, and it can hallucinate text that a clean text layer already gives exactly.
- **Local OCR (PaddleOCR-VL)**: free and offline, but impractically slow here. The target machine has only integrated AMD graphics and no CUDA.
- **Heuristic cleanup only, no LLM**: free and deterministic, but too rough on messy layouts (columns, running headers, missing outlines).
- **Trusting LLM output without a check**: simpler, but a silent paraphrase would defeat the product's purpose and is hard to spot while typing.
- **PyMuPDF for parsing**: the best extraction quality, but AGPL-licensed and it needs a bundled Python runtime in a Tauri app.

## Consequences

- The cleanup must return structured content (headings, paragraphs, blocks, footnotes) that can be compared word for word with the source. It cannot return free-form rewritten text.
- A chapter can be rough while the rest of the book is clean. The UI must show rough chapters and offer a Retry.
- Pipeline state is persisted per chapter, so a resumed import never pays for OCR or cleanup twice.
