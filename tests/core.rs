use folio_windows::{diagrams, documents, epub, library::Library};
#[test]
fn compressed_epub_spine_survives_zip_dependency_upgrade() {
    use std::io::{Cursor, Write};
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, text) in [
        (
            "META-INF/container.xml",
            "<container><rootfiles><rootfile full-path=\"OEBPS/package.opf\"/></rootfiles></container>",
        ),
        (
            "OEBPS/package.opf",
            "<package><manifest><item id=\"chapter\" href=\"chapter.xhtml\"/></manifest><spine><itemref idref=\"chapter\"/></spine></package>",
        ),
        (
            "OEBPS/chapter.xhtml",
            "<html><body><h1>A reading room</h1><p>Compressed EPUB content.</p></body></html>",
        ),
    ] {
        zip.start_file(
            name,
            zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated),
        )
        .unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    let data = zip.finish().unwrap().into_inner();
    let chapters = epub::chapters(&data).unwrap();
    assert_eq!(chapters.len(), 1);
    assert!(chapters[0].markdown.contains("A reading room"));
    assert!(chapters[0].markdown.contains("Compressed EPUB content."));
    assert!(epub::chapters(&data[..data.len() / 2]).is_err());
}
#[test]
fn epub_paths_never_escape_the_archive() {
    assert_eq!(
        epub::member_path("OEBPS/package.opf", "text/ch1.xhtml").unwrap(),
        "OEBPS/text/ch1.xhtml"
    );
    assert!(epub::member_path("package.opf", "../../outside").is_err());
    assert!(epub::member_path("package.opf", "https://example.com").is_err());
    assert!(epub::member_path("package.opf", "/absolute").is_err());
}
#[test]
fn epub_html_has_no_scripts_or_style() {
    let text = epub::html_text(
        "<html><head><style>hidden</style></head><body><h1>Bonjour</h1><p>Hello &amp; <strong>bienvenue</strong></p><script>bad()</script></body></html>",
    );
    assert!(text.contains("# Bonjour"));
    assert!(text.contains("Hello & **bienvenue**"));
    assert!(!text.contains("bad()"));
    assert!(!text.contains("hidden"));
}
#[test]
fn headings_ignore_fenced_code() {
    let headings = documents::headings("# Title\n```rust\n# Not heading\n```\n## Next");
    assert_eq!(headings, vec![(1, "Title".into()), (2, "Next".into())]);
}
#[test]
fn native_graph_tracks_real_relationships() {
    let graph =
        diagrams::parse("flowchart LR\nA[Learn] --> B[Practice]\nB --> C[Remember]").unwrap();
    assert_eq!(graph.nodes.len(), 3);
    assert_eq!(graph.edges, vec![(0, 1), (1, 2)]);
    assert!(diagrams::parse("sequenceDiagram\nA->>B: Hi").is_none());
}
#[test]
fn unsupported_diagram_stays_source() {
    let parts = diagrams::sections("# Hello\n```mermaid\nsequenceDiagram\nA->>B: Hi\n```\nAfter");
    assert_eq!(parts.len(), 3);
    assert!(
        matches!(&parts[1],diagrams::Section::Diagram(text)if text.contains("sequenceDiagram"))
    );
}
#[test]
fn library_roundtrip_retains_notes_and_position() {
    let dir = std::env::temp_dir().join(format!("folio-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("library.json");
    let mut library = Library::default();
    library.note(std::path::Path::new("book.epub")).notes = "Remember this".into();
    library.note(std::path::Path::new("book.epub")).section = 3;
    library.save(&file).unwrap();
    let read = Library::load(&file).unwrap();
    assert_eq!(read.notes["book.epub"].section, 3);
    assert_eq!(read.notes["book.epub"].notes, "Remember this");
    std::fs::remove_dir_all(dir).unwrap();
}
#[test]
fn corrupt_library_is_not_replaced_on_read() {
    let file = std::env::temp_dir().join(format!("folio-corrupt-{}.json", std::process::id()));
    std::fs::write(&file, b"bad").unwrap();
    assert!(Library::load(&file).is_err());
    assert_eq!(std::fs::read(&file).unwrap(), b"bad");
    std::fs::remove_file(file).unwrap();
}
#[test]
fn pdf_is_readable_without_external_dlls() {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << >> /Contents 4 0 R >>",
        "<< /Length 29 >>\nstream\n1 0 0 rg 10 10 100 100 re f\nendstream",
    ];
    let mut data = String::from("%PDF-1.4\n");
    let mut offsets = vec![0];
    for (i, object) in objects.iter().enumerate() {
        offsets.push(data.len());
        data += &format!("{} 0 obj\n{}\nendobj\n", i + 1, object);
    }
    let xref = data.len();
    data += &format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for offset in offsets.iter().skip(1) {
        data += &format!("{offset:010} 00000 n \n");
    }
    data += &format!("trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF");
    let pdf = hayro::hayro_syntax::Pdf::new(data.into_bytes()).unwrap();
    assert_eq!(pdf.pages().len(), 1);
    let image = hayro::render(
        &pdf.pages()[0],
        &hayro::RenderCache::new(),
        &Default::default(),
        &Default::default(),
        &Default::default(),
    );
    assert!(image.into_png().unwrap().len() > 10);
}
