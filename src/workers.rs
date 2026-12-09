use crate::documents::{Content, Document};
use std::{io::Read, path::PathBuf, sync::mpsc, thread, time::Duration};
pub struct Loader {
    tx: mpsc::Sender<PathBuf>,
    pub rx: mpsc::Receiver<Result<Document, String>>,
}
impl Default for Loader {
    fn default() -> Self {
        Self::new()
    }
}
impl Loader {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<PathBuf>();
        let (out, done) = mpsc::channel();
        thread::spawn(move || {
            while let Ok(mut path) = rx.recv() {
                for newer in rx.try_iter() {
                    path = newer;
                }
                let result = crate::documents::load(&path);
                if out.send(result).is_err() {
                    break;
                }
            }
        });
        Self { tx, rx: done }
    }
    pub fn open(&self, path: PathBuf) {
        let _ = self.tx.send(path);
    }
}
pub struct PdfFrame {
    pub path: PathBuf,
    pub page: usize,
    pub rgba: Vec<u8>,
    pub width: usize,
    pub height: usize,
}
pub struct PdfWorker {
    tx: mpsc::SyncSender<(PathBuf, usize, u32)>,
    pub rx: mpsc::Receiver<Result<PdfFrame, String>>,
}
impl Default for PdfWorker {
    fn default() -> Self {
        Self::new()
    }
}
impl PdfWorker {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel::<(PathBuf, usize, u32)>(1);
        let (out, done) = mpsc::channel();
        thread::spawn(move || {
            let mut cached: Option<(PathBuf, hayro::hayro_syntax::Pdf)> = None;
            while let Ok(mut request) = rx.recv() {
                for newer in rx.try_iter() {
                    request = newer;
                }
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                    || -> Result<PdfFrame, String> {
                        let (path, index, width) = request;
                        if cached.as_ref().is_none_or(|(p, _)| p != &path) {
                            let bytes = crate::documents::bounded_read(&path, 128 * 1024 * 1024)?;
                            let pdf = hayro::hayro_syntax::Pdf::new(bytes)
                                .map_err(|e| format!("PDF parse failed: {e:?}"))?;
                            cached = Some((path.clone(), pdf));
                        }
                        let pdf = &cached.as_ref().ok_or("No PDF loaded")?.1;
                        let page = pdf.pages().get(index).ok_or("PDF page out of range")?;
                        let (w, h) = page.render_dimensions();
                        if w <= 0. || h <= 0. || !w.is_finite() || !h.is_finite() {
                            return Err("Invalid PDF page size".into());
                        }
                        let scale = (width.clamp(200, 2400) as f32 / w)
                            .min((8_000_000. / (w * h)).sqrt())
                            .min(4.);
                        let pixmap = hayro::render(
                            page,
                            &hayro::RenderCache::new(),
                            &hayro::hayro_interpret::InterpreterSettings::default(),
                            &hayro::RenderSettings::default(),
                            &hayro::PixmapSettings {
                                x_scale: scale,
                                y_scale: scale,
                                bg_color: hayro::vello_cpu::color::palette::css::WHITE,
                            },
                        );
                        let png = pixmap
                            .into_png()
                            .map_err(|e| format!("PDF image failed: {e:?}"))?;
                        let image = image::load_from_memory(&png)
                            .map_err(|e| e.to_string())?
                            .into_rgba8();
                        Ok(PdfFrame {
                            path,
                            page: index,
                            width: image.width() as usize,
                            height: image.height() as usize,
                            rgba: image.into_raw(),
                        })
                    },
                ))
                .unwrap_or_else(|_| Err("PDF renderer could not process this page".into()));
                if out.send(result).is_err() {
                    break;
                }
            }
        });
        Self { tx, rx: done }
    }
    pub fn request(&self, path: PathBuf, page: usize, width: u32) -> bool {
        self.tx.try_send((path, page, width)).is_ok()
    }
}
#[derive(Clone)]
pub struct Meaning {
    pub part: String,
    pub definition: String,
    pub example: String,
}
#[derive(Clone)]
pub struct Lookup {
    pub query: String,
    pub translation: String,
    pub meanings: Vec<Meaning>,
}
pub fn lookup(text: String, to_spanish: bool) -> mpsc::Receiver<Result<Lookup, String>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let result = (|| -> Result<Lookup, String> {
            let query = text.trim().chars().take(500).collect::<String>();
            if query.is_empty() {
                return Err("Select or enter text first".into());
            }
            let agent = ureq::AgentBuilder::new()
                .timeout(Duration::from_secs(15))
                .build();
            let language = if to_spanish { "en|es" } else { "es|en" };
            let response: serde_json::Value = agent
                .get("https://api.mymemory.translated.net/get")
                .query("q", &query)
                .query("langpair", language)
                .call()
                .map_err(|e| e.to_string())?
                .into_json()
                .map_err(|e| e.to_string())?;
            if response["responseStatus"].as_i64().unwrap_or(200) != 200 {
                return Err("Translation service could not translate this text".into());
            }
            let translation = response["responseData"]["translatedText"]
                .as_str()
                .ok_or("Empty translation")?
                .to_owned();
            let mut meanings = vec![];
            let word = if to_spanish {
                query.clone()
            } else {
                translation.clone()
            };
            if word.split_whitespace().count() == 1
                && word.chars().all(|c| c.is_alphabetic() || c == '-')
            {
                let mut url = url::Url::parse("https://api.dictionaryapi.dev/api/v2/entries/en/")
                    .map_err(|e| e.to_string())?;
                url.path_segments_mut()
                    .map_err(|_| "Invalid dictionary URL")?
                    .push(&word);
                if let Ok(response) = agent.get(url.as_str()).call() {
                    let mut data = vec![];
                    response
                        .into_reader()
                        .take(2 * 1024 * 1024)
                        .read_to_end(&mut data)
                        .map_err(|e| e.to_string())?;
                    if let Ok(value) = serde_json::from_slice::<serde_json::Value>(&data)
                        && let Some(entries) = value.as_array()
                    {
                        for entry in entries {
                            if let Some(ms) = entry["meanings"].as_array() {
                                for m in ms {
                                    if let Some(defs) = m["definitions"].as_array() {
                                        for d in defs.iter().take(4) {
                                            meanings.push(Meaning {
                                                part: m["partOfSpeech"]
                                                    .as_str()
                                                    .unwrap_or("")
                                                    .into(),
                                                definition: d["definition"]
                                                    .as_str()
                                                    .unwrap_or("")
                                                    .into(),
                                                example: d["example"].as_str().unwrap_or("").into(),
                                            });
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Ok(Lookup {
                query,
                translation,
                meanings,
            })
        })();
        let _ = tx.send(result);
    });
    rx
}
pub struct SearchResult {
    pub path: PathBuf,
    pub excerpt: String,
}
pub fn search_files(root: PathBuf, query: String) -> mpsc::Receiver<Vec<SearchResult>> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let mut hits = vec![];
        if let Ok(paths) = crate::library::scan(&root, "") {
            for path in paths.into_iter().take(1000) {
                if !path
                    .extension()
                    .is_some_and(|e| e == "md" || e == "txt" || e == "markdown")
                {
                    continue;
                }
                if let Ok(bytes) = crate::documents::bounded_read(&path, 2 * 1024 * 1024)
                    && let Ok(text) = String::from_utf8(bytes)
                {
                    for line in text.lines() {
                        if line.to_lowercase().contains(&query.to_lowercase()) {
                            hits.push(SearchResult {
                                path: path.clone(),
                                excerpt: line.chars().take(180).collect(),
                            });
                            break;
                        }
                    }
                }
            }
        }
        let _ = tx.send(hits);
    });
    rx
}
pub fn content_text(document: &Document, section: usize) -> Option<&str> {
    match &document.content {
        Content::Markdown(text) => Some(text),
        Content::Epub(chapters) => chapters.get(section).map(|c| c.markdown.as_str()),
        _ => None,
    }
}
