# 09: Mistral OCR for scanned pages

**What to build:** Pages without a usable text layer are detected and sent to Mistral OCR as page images rendered by PDFium. The returned Markdown (text, tables, LaTeX, images) joins the parsed source and flows through Cleanup like any other page. I enter my Mistral API key in settings; it is stored via the OS keychain. Clean text-layer pages never call OCR.

**Blocked by:** 05 (Gemini Cleanup with the word check)

**Status:** ready-for-agent

- [ ] Pages without a usable text layer are flagged at parse time
- [ ] Only flagged pages call OCR (pipeline test with a fake OCR client and a fixture containing a scanned page)
- [ ] The OCR output feeds Cleanup and the word check, using the OCR text as the source for those pages
- [ ] Mistral API key field in settings, stored via the OS keychain
- [ ] An OCR failure leaves that chapter rough instead of failing the import
