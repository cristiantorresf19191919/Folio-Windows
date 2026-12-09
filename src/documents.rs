use crate::epub::Chapter;
use std::{
    io::Read,
    path::{Path, PathBuf},
};
#[derive(Clone)]
pub enum Content {
    Markdown(String),
    Epub(Vec<Chapter>),
    Pdf { pages: usize },
}
#[derive(Clone)]
pub struct Document {
    pub path: PathBuf,
    pub title: String,
    pub content: Content,
}
pub fn bounded_read(path: &Path, max: u64) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut data = vec![];
    file.take(max + 1)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    if data.len() as u64 > max {
        return Err(format!("File exceeds {} MiB limit", max / 1024 / 1024));
    }
    Ok(data)
}
pub fn load(path: &Path) -> Result<Document, String> {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    let content = match ext.as_str() {
        "md" | "markdown" | "txt" => Content::Markdown(
            String::from_utf8(bounded_read(path, 16 * 1024 * 1024)?)
                .map_err(|_| "Document is not UTF-8")?,
        ),
        "epub" => Content::Epub(crate::epub::read(path)?),
        "pdf" => {
            let pdf = hayro::hayro_syntax::Pdf::new(bounded_read(path, 128 * 1024 * 1024)?)
                .map_err(|e| format!("Could not read PDF: {e:?}"))?;
            Content::Pdf {
                pages: pdf.pages().len(),
            }
        }
        _ => return Err("Choose Markdown, text, PDF or EPUB".into()),
    };
    Ok(Document {
        path: path.to_owned(),
        title: path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned(),
        content,
    })
}
pub fn headings(text: &str) -> Vec<(usize, String)> {
    let mut fenced = false;
    let mut result = vec![];
    for line in text.lines() {
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let count = line.chars().take_while(|c| *c == '#').count();
        if (1..=6).contains(&count) && line.as_bytes().get(count) == Some(&b' ') {
            result.push((count, line[count + 1..].trim().into()));
        }
    }
    result
}
pub fn save_markdown(path: &Path, text: &str) -> Result<(), String> {
    let ext = path
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase();
    if !["md", "markdown", "txt"].contains(&ext.as_str()) {
        return Err("Only Markdown and text sources are editable".into());
    }
    if path.exists() {
        std::fs::copy(path, path.with_extension("folio-backup")).map_err(|e| e.to_string())?;
    }
    let temp = path.with_extension("folio-tmp");
    std::fs::write(&temp, text).map_err(|e| e.to_string())?;
    #[cfg(windows)]
    {
        crate::platform::replace_file(&temp, path)?;
    }
    #[cfg(not(windows))]
    {
        std::fs::rename(temp, path).map_err(|e| e.to_string())?;
    }
    Ok(())
}
