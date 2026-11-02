#!/usr/bin/env bash
# Downloads the PDFium library into src-tauri/pdfium/ (gitignored). Needs the gh CLI.
set -euo pipefail
cd "$(dirname "$0")/../src-tauri"
tmp=$(mktemp -d)
gh release download chromium/8125 --repo bblanchon/pdfium-binaries -p pdfium-win-x64.tgz -D "$tmp"
tar xzf "$tmp/pdfium-win-x64.tgz" -C "$tmp"
mkdir -p pdfium && cp "$tmp/bin/pdfium.dll" pdfium/
echo "pdfium.dll installed in src-tauri/pdfium/"
