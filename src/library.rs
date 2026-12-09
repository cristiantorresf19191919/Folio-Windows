use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Bookmark {
    pub section: usize,
    pub label: String,
}
#[derive(Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DocumentNotes {
    pub notes: String,
    pub highlights: Vec<String>,
    pub bookmarks: Vec<Bookmark>,
    pub section: usize,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Library {
    pub schema: u32,
    pub recent: Vec<PathBuf>,
    pub queue: Vec<PathBuf>,
    pub notes: BTreeMap<String, DocumentNotes>,
    pub font_size: f32,
    pub theme: String,
    pub folder: Option<PathBuf>,
}
impl Default for Library {
    fn default() -> Self {
        Self {
            schema: 1,
            recent: vec![],
            queue: vec![],
            notes: BTreeMap::new(),
            font_size: 18.,
            theme: "Dark".into(),
            folder: None,
        }
    }
}
impl Library {
    pub fn touch(&mut self, path: &Path) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_owned());
        self.recent.truncate(40);
    }
    pub fn note(&mut self, path: &Path) -> &mut DocumentNotes {
        self.notes
            .entry(path.to_string_lossy().into_owned())
            .or_default()
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = std::fs::read(path).map_err(|e| e.to_string())?;
        if data.len() > 16 * 1024 * 1024 {
            return Err("Library file is too large".into());
        }
        let mut library: Self = serde_json::from_slice(&data).map_err(|e| e.to_string())?;
        if library.schema > 1 {
            return Err("Library requires a newer Folio".into());
        }
        library.font_size = library.font_size.clamp(12., 32.);
        Ok(library)
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        if path.exists() {
            std::fs::copy(path, path.with_extension("backup.json")).map_err(|e| e.to_string())?;
        }
        let temp = path.with_extension("tmp");
        std::fs::write(
            &temp,
            serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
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
}
pub fn config_path() -> PathBuf {
    directories::ProjectDirs::from("com", "CristianScript", "FolioWindows")
        .map(|d| d.config_dir().join("library.json"))
        .unwrap_or_else(|| PathBuf::from("folio-library.json"))
}
pub fn supported(path: &Path) -> bool {
    path.extension().is_some_and(|e| {
        ["md", "markdown", "txt", "pdf", "epub"]
            .contains(&e.to_string_lossy().to_lowercase().as_str())
    })
}
pub fn scan(root: &Path, query: &str) -> Result<Vec<PathBuf>, String> {
    let mut paths = vec![];
    for entry in std::fs::read_dir(root)
        .map_err(|e| e.to_string())?
        .take(10000)
    {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.is_file()
            && supported(&path)
            && path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .to_lowercase()
                .contains(&query.to_lowercase())
        {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}
