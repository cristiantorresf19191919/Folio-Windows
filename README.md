# Folio for Windows · Rust reading room

A native Windows reader for Markdown, PDF and EPUB. Graphite glass, illuminated
accents and comfortable reading measure carry the Mac app's visual language into
a Rust interface. Loading, PDF rendering, folder search and online word lookups
run off the UI thread.

This preview is **not full Mac parity**. PDF rendering is native pure-Rust Hayro,
not a WebView or bundled PDFium DLL. It has renderer limitations; test your books
on Windows. [Feature status](docs/FEATURES.md) is explicit about remaining gaps.

## Use / build

Download the ZIP from this repository's **Releases**, unzip, and run `Folio.exe`.
Requires Windows x64 with an OpenGL-capable driver; this preview is not signed.
If Windows requests it, install Microsoft's Visual C++ Redistributable.

To build, install Rust stable and Visual Studio Build Tools with Desktop C++ and
the Windows SDK:

```powershell
git clone https://github.com/cristiantorresf19191919/Folio-Windows.git
cd Folio-Windows
cargo test --locked
cargo run --release --locked
powershell -File scripts/package.ps1
```

No external document engine or server is required. The first Cargo build downloads
dependencies; subsequent document reading is offline.

## Your reading space

- Open or drop Markdown, text, PDF or EPUB. Multiple documents stay in tabs.
- Browse a folder, filter filenames, or search local Markdown/text contents.
- Read Markdown with syntax colors and tables. Simple Mermaid flowcharts become
  clickable, pannable, zoomable native diagrams. Other diagram syntax remains
  visible as source, rather than producing misleading relationships.
- PDFs render one requested page at a time, bounded to an 8-megapixel target;
  pages are raster previews, not selectable PDF text or editable annotations.
- EPUBs follow their declared spine. Basic XHTML formatting becomes Markdown;
  no archive members are extracted and no scripts/resources are executed.
- Dark, Light, Paper and High Contrast appearances, type size and a hideable
  library/notebook help keep reading focused.
- Bookmarks, chapter/page progress, notebook text, saved excerpts and a reading
  queue persist locally. Source edits require Save and retain a `.folio-backup`.
- Paste a phrase into Words, understood. Explicitly permit sending it before
  requesting MyMemory machine translation and Dictionary API English senses.
  Services receive only the lookup text, not the whole document. No automatic
  uploads, account, telemetry, or remote-image fetching is implemented.

The Windows UI uses its native dark caption/backdrop where supported, capsule
navigation, deep graphite surfaces, and short hover/selection transitions.
Reduced-motion preferences disable those transitions. Windows does not provide
Apple's Liquid Glass framework; the visual adaptation is authored in Rust.

## State and files

The per-user configuration directory holds `library.json` and a backup. It stores
local paths, notes, excerpts and progress; review before sharing. Original PDFs
and EPUBs remain untouched. Source editing supports UTF-8 Markdown/text only.
Importing a new library schema requires a compatible newer app; unreadable state
is preserved rather than silently replaced.

Documents: text capped at 16 MiB, PDF/EPUB at 128 MiB. EPUB chapter text is capped
at 8 MiB and expanded text at 64 MiB. These are guardrails, not a guarantee against
all resource-intensive documents. Complex PDF parsing may still use substantial
CPU/memory. Password-protected PDFs and DRM EPUBs are not supported.

## Updating

`git pull --ff-only`, then rebuild. GitHub syncs source, not your books or notebook.
Automated Windows CI checks formatting, tests, lint and portable packaging.
Hands-on Windows behavior/performance validation remains your next step.

## License

Original code: all rights reserved. Dependencies retain their own licenses.
Public source availability is not an open-source license grant.

## Windows glass refresh

App-selected dark/light themes now remain consistent when Windows uses another
appearance. Glass capsules have short hover, press and selection transitions;
reduced-motion preferences disable them. Filled slider tracks and readable value
controls improve precision. Original app icons are embedded in the executable
and window, with `app.ico` included for shortcuts. No idle decorative animation.

### Interface polish

Layered canvas lighting, illuminated native brand marks, animated tab indicators and finite content reveals share the app family design. Windows reduced-motion preference is respected; content reveals stop repainting after 320 ms.
