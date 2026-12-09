//! Read the spine in order, without extracting archive entries to disk or fetching resources.
use quick_xml::{Reader, events::Event};
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
    path::Path,
};
#[derive(Clone)]
pub struct Chapter {
    pub title: String,
    pub markdown: String,
}
pub fn member_path(base: &str, reference: &str) -> Result<String, String> {
    if reference.contains("://") || reference.starts_with('/') || reference.contains('\\') {
        return Err("External or absolute EPUB member path".into());
    }
    let reference = reference.split('#').next().unwrap_or("");
    let mut parts: Vec<&str> = base
        .rsplit_once('/')
        .map(|(p, _)| p.split('/').collect())
        .unwrap_or_default();
    for part in reference.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.pop().is_none() {
                    return Err("EPUB path escapes archive".into());
                }
            }
            part => parts.push(part),
        }
    }
    Ok(parts.join("/"))
}
fn read_member(
    archive: &mut zip::ZipArchive<Cursor<&[u8]>>,
    name: &str,
    total: &mut usize,
) -> Result<String, String> {
    let mut entry = archive.by_name(name).map_err(|e| e.to_string())?;
    if entry.size() > 8 * 1024 * 1024 {
        return Err("EPUB chapter exceeds 8 MiB limit".into());
    }
    let mut text = String::new();
    entry
        .by_ref()
        .take(8 * 1024 * 1024 + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    *total += text.len();
    if *total > 64 * 1024 * 1024 {
        return Err("EPUB expanded text exceeds 64 MiB limit".into());
    }
    Ok(text)
}
pub fn chapters(data: &[u8]) -> Result<Vec<Chapter>, String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(data)).map_err(|e| e.to_string())?;
    let mut total = 0;
    let container = read_member(&mut archive, "META-INF/container.xml", &mut total)?;
    let mut reader = Reader::from_str(&container);
    let mut package = None;
    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) if e.local_name().as_ref() == b"rootfile" => {
                for a in e.attributes().flatten() {
                    if a.key.as_ref() == b"full-path" {
                        package = Some(a.unescape_value().map_err(|e| e.to_string())?.into_owned());
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(e.to_string()),
            _ => {}
        }
    }
    let package = package.ok_or("EPUB has no package document")?;
    let opf = read_member(&mut archive, &package, &mut total)?;
    let mut manifest = BTreeMap::new();
    let mut spine = vec![];
    let mut reader = Reader::from_str(&opf);
    loop {
        match reader.read_event() {
            Ok(Event::Empty(e)) | Ok(Event::Start(e)) => {
                let attrs: BTreeMap<_, _> = e
                    .attributes()
                    .flatten()
                    .filter_map(|a| {
                        Some((
                            String::from_utf8_lossy(a.key.as_ref()).into_owned(),
                            a.unescape_value().ok()?.into_owned(),
                        ))
                    })
                    .collect();
                if e.local_name().as_ref() == b"item"
                    && let (Some(id), Some(href)) = (attrs.get("id"), attrs.get("href"))
                {
                    manifest.insert(id.clone(), href.clone());
                }
                if e.local_name().as_ref() == b"itemref"
                    && let Some(id) = attrs.get("idref")
                {
                    spine.push(id.clone());
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(e.to_string()),
            _ => {}
        }
    }
    if spine.len() > 2000 {
        return Err("EPUB has too many chapters".into());
    }
    let mut chapters = vec![];
    for id in spine {
        let href = manifest
            .get(&id)
            .ok_or("EPUB spine references a missing item")?;
        let path = member_path(&package, href)?;
        let text = read_member(&mut archive, &path, &mut total)?;
        let markdown = html_text(&text);
        let title = markdown
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("Chapter")
            .trim_start_matches('#')
            .trim()
            .chars()
            .take(100)
            .collect();
        chapters.push(Chapter { title, markdown });
    }
    if chapters.is_empty() {
        return Err("EPUB has no readable spine chapters".into());
    }
    Ok(chapters)
}
pub fn html_text(source: &str) -> String {
    let mut reader = Reader::from_str(source);
    let mut out = String::new();
    let mut skip = 0u32;
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.local_name().as_ref() {
                b"script" | b"style" | b"head" => skip += 1,
                _ if skip > 0 => {}
                b"h1" => out.push_str("\n\n# "),
                b"h2" => out.push_str("\n\n## "),
                b"h3" => out.push_str("\n\n### "),
                b"p" | b"div" | b"section" => out.push_str("\n\n"),
                b"li" => out.push_str("\n- "),
                b"br" => out.push('\n'),
                b"strong" | b"b" => out.push_str("**"),
                b"em" | b"i" => out.push('*'),
                b"pre" => out.push_str("\n```\n"),
                _ => {}
            },
            Ok(Event::Empty(e)) if skip == 0 && e.local_name().as_ref() == b"br" => out.push('\n'),
            Ok(Event::End(e)) => match e.local_name().as_ref() {
                b"script" | b"style" | b"head" => skip = skip.saturating_sub(1),
                _ if skip > 0 => {}
                b"strong" | b"b" => out.push_str("**"),
                b"em" | b"i" => out.push('*'),
                b"pre" => out.push_str("\n```\n"),
                _ => {}
            },
            Ok(Event::Text(e)) if skip == 0 => {
                let value = String::from_utf8_lossy(e.as_ref());
                out.push_str(&quick_xml::escape::unescape(&value).unwrap_or(value.clone()));
            }
            Ok(Event::GeneralRef(e)) if skip == 0 => {
                let reference = format!("&{};", String::from_utf8_lossy(e.as_ref()));
                out.push_str(
                    &quick_xml::escape::unescape(&reference)
                        .unwrap_or(std::borrow::Cow::Borrowed(&reference)),
                );
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    out.trim().to_owned()
}
pub fn read(path: &Path) -> Result<Vec<Chapter>, String> {
    let bytes = crate::documents::bounded_read(path, 128 * 1024 * 1024)?;
    chapters(&bytes)
}
