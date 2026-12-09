// Intent: a calm reading room with an ivory page, muted teal focus, and charcoal
// navigation. Depth uses subtle surfaces; spacing is 8px; prose gets generous measure.
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use egui_commonmark::{CommonMarkCache, CommonMarkViewer};
use folio_windows::{
    diagrams::{self, Section},
    documents::{self, Content, Document},
    library::{self, Bookmark, Library},
    platform,
    workers::{self, Loader, Lookup, PdfWorker, SearchResult},
};
use std::{
    path::PathBuf,
    sync::mpsc,
    time::{Duration, Instant},
};
const ACCENT: Color32 = Color32::from_rgb(121, 193, 244);
const MUTED: Color32 = Color32::from_rgb(146, 155, 167);
pub struct Reader {
    library: Library,
    loaded: bool,
    path_input: String,
    folder_input: String,
    files: Vec<PathBuf>,
    filter: String,
    tabs: Vec<Document>,
    active: usize,
    loader: Loader,
    pdf: PdfWorker,
    page: usize,
    pdf_request: Option<(PathBuf, usize, u32)>,
    texture: Option<egui::TextureHandle>,
    pending_pdf: Option<workers::PdfFrame>,
    cache: CommonMarkCache,
    query: String,
    search_rx: Option<mpsc::Receiver<Vec<SearchResult>>>,
    search_hits: Vec<SearchResult>,
    error: Option<String>,
    dirty: bool,
    last_save: Instant,
    edit: bool,
    source: String,
    lookup_input: String,
    lookup_to_spanish: bool,
    lookup_consent: bool,
    lookup_rx: Option<mpsc::Receiver<Result<Lookup, String>>>,
    lookup: Option<Lookup>,
    sidebar: bool,
    notebook: bool,
    graph_selected: Option<usize>,
    graph_zoom: f32,
    graph_pan: Vec2,
}
impl Reader {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let result = Library::load(&library::config_path());
        let loaded = result.is_ok();
        let error = result.as_ref().err().cloned();
        let library = result.unwrap_or_default();
        let files = library
            .folder
            .as_ref()
            .and_then(|p| library::scan(p, "").ok())
            .unwrap_or_default();
        let folder_input = library
            .folder
            .as_ref()
            .map(|p| p.display().to_string())
            .unwrap_or_default();
        let mut app = Self {
            library,
            loaded,
            path_input: String::new(),
            folder_input,
            files,
            filter: String::new(),
            tabs: vec![],
            active: 0,
            loader: Loader::new(),
            pdf: PdfWorker::new(),
            page: 0,
            pdf_request: None,
            texture: None,
            pending_pdf: None,
            cache: CommonMarkCache::default(),
            query: String::new(),
            search_rx: None,
            search_hits: vec![],
            error,
            dirty: false,
            last_save: Instant::now(),
            edit: false,
            source: String::new(),
            lookup_input: String::new(),
            lookup_to_spanish: true,
            lookup_consent: false,
            lookup_rx: None,
            lookup: None,
            sidebar: true,
            notebook: false,
            graph_selected: None,
            graph_zoom: 1.,
            graph_pan: Vec2::ZERO,
        };
        app.style(&cc.egui_ctx);
        crate::design::chrome(cc, true);
        if let Some(path) = std::env::args_os().nth(1).map(PathBuf::from) {
            app.loader.open(path);
        }
        app
    }
    fn style(&mut self, ctx: &egui::Context) {
        let mut style = (*ctx.style()).clone();
        style.visuals = if self.library.theme == "Light" || self.library.theme == "Paper" {
            egui::Visuals::light()
        } else {
            egui::Visuals::dark()
        };
        style.visuals.panel_fill = match self.library.theme.as_str() {
            "Light" => Color32::from_rgb(246, 247, 248),
            "Paper" => Color32::from_rgb(238, 228, 208),
            "High contrast" => Color32::BLACK,
            _ => Color32::from_rgb(16, 20, 25),
        };
        style.visuals.selection.bg_fill = ACCENT.gamma_multiply(0.3);
        style.visuals.selection.stroke = Stroke::new(1_f32, ACCENT);
        style.spacing.item_spacing = Vec2::new(10., 12.);
        style.spacing.button_padding = Vec2::new(12., 8.);
        ctx.set_style(style);
        crate::design::configure(
            ctx,
            ACCENT,
            self.library.theme != "Light" && self.library.theme != "Paper",
        );
    }
    fn changed(&mut self) {
        self.dirty = true;
    }
    fn save(&mut self) {
        if !self.loaded {
            return;
        }
        if let Err(e) = self.library.save(&library::config_path()) {
            self.error = Some(e);
        } else {
            self.dirty = false;
        }
        self.last_save = Instant::now();
    }
    fn open(&mut self, path: PathBuf) {
        if let Some(index) = self.tabs.iter().position(|d| d.path == path) {
            self.activate(index);
        } else {
            self.loader.open(path);
        }
    }
    fn activate(&mut self, index: usize) {
        self.active = index;
        self.edit = false;
        self.pdf_request = None;
        self.texture = None;
        if let Some(d) = self.tabs.get(index) {
            self.page = self
                .library
                .notes
                .get(&d.path.to_string_lossy().into_owned())
                .map(|n| n.section)
                .unwrap_or(0);
            self.source = workers::content_text(d, self.page).unwrap_or("").to_owned();
        }
    }
    fn navigate(&mut self, page: usize) {
        self.page = page;
        self.pdf_request = None;
        self.texture = None;
        if let Some(d) = self.tabs.get(self.active) {
            self.library.note(&d.path).section = page;
            self.source = workers::content_text(d, page).unwrap_or("").to_owned();
            self.changed();
        }
    }
    fn poll(&mut self) {
        let loaded: Vec<_> = self.loader.rx.try_iter().collect();
        for result in loaded {
            match result {
                Ok(d) => {
                    self.library.touch(&d.path);
                    self.tabs.push(d);
                    self.activate(self.tabs.len() - 1);
                    self.changed();
                }
                Err(e) => self.error = Some(e),
            }
        }
        for result in self.pdf.rx.try_iter() {
            match result {
                Ok(frame) => {
                    if self
                        .tabs
                        .get(self.active)
                        .is_some_and(|d| d.path == frame.path)
                        && frame.page == self.page
                    {
                        self.pending_pdf = Some(frame);
                    }
                }
                Err(e) => {
                    self.error = Some(e);
                }
            }
        }
        if let Some(rx) = &self.lookup_rx
            && let Ok(result) = rx.try_recv()
        {
            match result {
                Ok(lookup) => self.lookup = Some(lookup),
                Err(e) => self.error = Some(e),
            }
            self.lookup_rx = None;
        }
        if let Some(rx) = &self.search_rx
            && let Ok(hits) = rx.try_recv()
        {
            self.search_hits = hits;
            self.search_rx = None;
        }
        if self.dirty && self.last_save.elapsed() > Duration::from_millis(900) {
            self.save();
        }
    }
    fn graph(&mut self, ui: &mut egui::Ui, source: &str) {
        let Some(graph) = diagrams::parse(source) else {
            ui.label(
                RichText::new(
                    "Diagram source · this Mermaid type is not supported by the native preview yet",
                )
                .color(MUTED),
            );
            ui.add(
                egui::TextEdit::multiline(&mut source.to_owned())
                    .code_editor()
                    .desired_rows(5),
            );
            return;
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new("Explore diagram").strong());
            ui.add(egui::Slider::new(&mut self.graph_zoom, 0.5..=2.0).text("Zoom"));
            if ui.button("Reset view").clicked() {
                self.graph_zoom = 1.;
                self.graph_pan = Vec2::ZERO;
            }
        });
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 360.), egui::Sense::drag());
        if response.dragged() {
            self.graph_pan += response.drag_delta();
        }
        let painter = ui.painter_at(rect);
        let width = 150. * self.graph_zoom;
        let height = 52. * self.graph_zoom;
        let positions: Vec<_> = (0..graph.nodes.len())
            .map(|i| {
                rect.left_top()
                    + self.graph_pan
                    + Vec2::new(
                        28. + (i % 3) as f32 * (width + 40.),
                        28. + (i / 3) as f32 * (height + 50.),
                    )
            })
            .collect();
        for (a, b) in &graph.edges {
            let selected = self.graph_selected == Some(*a) || self.graph_selected == Some(*b);
            painter.arrow(
                positions[*a] + Vec2::new(width / 2., height),
                positions[*b] - positions[*a] + Vec2::new(0., -height),
                Stroke::new(
                    if selected { 2_f32 } else { 1_f32 },
                    if selected { ACCENT } else { MUTED },
                ),
            );
        }
        for (i, (id, label)) in graph.nodes.iter().enumerate() {
            let node = egui::Rect::from_min_size(positions[i], Vec2::new(width, height));
            if ui
                .interact(node, egui::Id::new((source, i)), egui::Sense::click())
                .clicked()
            {
                self.graph_selected = Some(i);
            }
            painter.rect_filled(
                node,
                9,
                if self.graph_selected == Some(i) {
                    ACCENT.gamma_multiply(0.45)
                } else {
                    Color32::from_rgb(45, 57, 63)
                },
            );
            painter.text(
                node.center(),
                egui::Align2::CENTER_CENTER,
                label,
                egui::FontId::proportional(13. * self.graph_zoom),
                Color32::WHITE,
            );
            if self.graph_selected == Some(i) {
                ui.label(format!("Selected: {id} · {label}"));
            }
        }
    }
    fn markdown(&mut self, ui: &mut egui::Ui, text: &str) {
        ui.style_mut().text_styles.insert(
            egui::TextStyle::Body,
            egui::FontId::proportional(self.library.font_size),
        );
        for section in diagrams::sections(text) {
            match section {
                Section::Markdown(text) => {
                    CommonMarkViewer::new().show(ui, &mut self.cache, text);
                }
                Section::Diagram(source) => {
                    self.graph(ui, source);
                }
            }
        }
    }
    fn notebook(&mut self, ui: &mut egui::Ui) {
        ui.heading("Notebook");
        if let Some(doc) = self.tabs.get(self.active) {
            let path = doc.path.clone();
            let note = self.library.note(&path);
            if ui
                .add(
                    egui::TextEdit::multiline(&mut note.notes)
                        .desired_rows(8)
                        .hint_text("Your thoughts, questions and connections…"),
                )
                .changed()
            {
                self.dirty = true;
            }
            ui.add_space(12.);
            ui.label("Saved highlights");
            for text in note.highlights.clone() {
                ui.label(text);
            }
            ui.separator();
        }
        ui.heading("Words, understood");
        ui.label(
            RichText::new("Paste a phrase or type a word. Lookup is optional and online.")
                .color(MUTED),
        );
        ui.add(egui::TextEdit::multiline(&mut self.lookup_input).desired_rows(3));
        ui.checkbox(
            &mut self.lookup_to_spanish,
            "English → Spanish (off: Spanish → English)",
        );
        ui.checkbox(
            &mut self.lookup_consent,
            "Allow sending this text to MyMemory and Dictionary API",
        );
        ui.horizontal(|ui| {
            if ui
                .add_enabled(
                    self.lookup_consent && self.lookup_rx.is_none(),
                    egui::Button::new("Translate & define"),
                )
                .clicked()
            {
                self.lookup_rx = Some(workers::lookup(
                    self.lookup_input.clone(),
                    self.lookup_to_spanish,
                ));
            }
            if ui.button("Save as highlight").clicked()
                && let Some(d) = self.tabs.get(self.active)
                && !self.lookup_input.trim().is_empty()
            {
                self.library
                    .note(&d.path)
                    .highlights
                    .push(self.lookup_input.trim().to_owned());
                self.dirty = true;
            }
        });
        if self.lookup_rx.is_some() {
            ui.spinner();
        }
        if let Some(result) = &self.lookup {
            ui.label(RichText::new(&result.query).strong());
            ui.label(RichText::new(&result.translation).size(21.).color(ACCENT));
            if ui.button("Copy translation").clicked() {
                ui.ctx().copy_text(result.translation.clone());
            }
            ui.label(
                RichText::new("Machine translation · English dictionary senses")
                    .small()
                    .color(MUTED),
            );
            for m in &result.meanings {
                ui.separator();
                ui.label(RichText::new(&m.part).italics());
                ui.label(&m.definition);
                if !m.example.is_empty() {
                    ui.label(RichText::new(&m.example).color(MUTED));
                }
            }
        }
    }
}
impl eframe::App for Reader {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.poll();
        if let Some(frame) = self.pending_pdf.take() {
            self.texture = Some(ctx.load_texture(
                "pdf-page",
                egui::ColorImage::from_rgba_unmultiplied([frame.width, frame.height], &frame.rgba),
                egui::TextureOptions::LINEAR,
            ));
        }
        let dropped: Vec<_> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for path in dropped {
            self.open(path);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::O))
            && let Some(path) = platform::pick_file()
        {
            self.open(path);
        }
        egui::TopBottomPanel::top("top")
            .frame(egui::Frame::new().inner_margin(14))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    crate::design::brand(ui, "Folio", "YOUR READING SPACE", ACCENT);
                    ui.add_space(18.);
                    if ui.button("Open…").clicked()
                        && let Some(path) = platform::pick_file()
                    {
                        self.open(path);
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut self.path_input)
                            .hint_text("Or paste a document path"),
                    );
                    if ui.button("Read path").clicked() {
                        self.open(PathBuf::from(self.path_input.trim()));
                    }
                    ui.toggle_value(&mut self.sidebar, "Library");
                    ui.toggle_value(&mut self.notebook, "Notebook");
                });
                ui.horizontal_wrapped(|ui| {
                    let old = self.library.theme.clone();
                    egui::ComboBox::from_id_salt("theme")
                        .selected_text(&self.library.theme)
                        .show_ui(ui, |ui| {
                            for theme in ["Dark", "Light", "Paper", "High contrast"] {
                                ui.selectable_value(
                                    &mut self.library.theme,
                                    theme.to_owned(),
                                    theme,
                                );
                            }
                        });
                    if old != self.library.theme {
                        self.style(ctx);
                        self.changed();
                    }
                    if ui
                        .add(
                            egui::Slider::new(&mut self.library.font_size, 12.0..=32.0)
                                .text("Type size"),
                        )
                        .changed()
                    {
                        self.changed();
                    }
                    ui.add(
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text("Find in document / folder"),
                    );
                    if ui.button("Search folder").clicked()
                        && let Some(root) = &self.library.folder
                        && !self.query.trim().is_empty()
                    {
                        self.search_rx =
                            Some(workers::search_files(root.clone(), self.query.clone()));
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    let mut close = None;
                    let mut activate = None;
                    for (i, doc) in self.tabs.iter().enumerate() {
                        if crate::design::tab(ui, &doc.title, self.active == i, ACCENT).clicked() {
                            activate = Some(i);
                        }
                        if ui.small_button("×").clicked() {
                            close = Some(i);
                        }
                    }
                    if let Some(index) = close {
                        self.tabs.remove(index);
                        if !self.tabs.is_empty() {
                            self.activate(self.active.min(self.tabs.len() - 1));
                        }
                    } else if let Some(index) = activate {
                        self.activate(index);
                    }
                });
            });
        if self.sidebar {
            egui::SidePanel::left("library")
                .default_width(240.)
                .resizable(true)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.heading("Your reading room");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.folder_input)
                                .hint_text("Folder path"),
                        );
                        if ui.button("Browse folder").clicked() {
                            let path = PathBuf::from(self.folder_input.trim());
                            match library::scan(&path, "") {
                                Ok(files) => {
                                    self.files = files;
                                    self.library.folder = Some(path);
                                    self.changed();
                                }
                                Err(e) => self.error = Some(e),
                            }
                        }
                        ui.add(
                            egui::TextEdit::singleline(&mut self.filter)
                                .hint_text("Filter filenames"),
                        );
                        let paths: Vec<_> = self
                            .files
                            .iter()
                            .filter(|p| {
                                p.file_name()
                                    .unwrap_or_default()
                                    .to_string_lossy()
                                    .to_lowercase()
                                    .contains(&self.filter.to_lowercase())
                            })
                            .cloned()
                            .collect();
                        for path in paths {
                            if ui
                                .selectable_label(
                                    self.tabs.get(self.active).is_some_and(|d| d.path == path),
                                    path.file_name().unwrap_or_default().to_string_lossy(),
                                )
                                .clicked()
                            {
                                self.open(path);
                            }
                        }
                        ui.separator();
                        ui.heading("Recent");
                        for path in self.library.recent.clone() {
                            if ui
                                .button(path.file_name().unwrap_or_default().to_string_lossy())
                                .clicked()
                            {
                                self.open(path);
                            }
                        }
                        ui.separator();
                        ui.heading("Reading queue");
                        if let Some(d) = self.tabs.get(self.active)
                            && ui.button("Queue current document").clicked()
                            && !self.library.queue.contains(&d.path)
                        {
                            self.library.queue.push(d.path.clone());
                            self.changed();
                        }
                        for path in self.library.queue.clone() {
                            ui.horizontal(|ui| {
                                if ui
                                    .button(path.file_name().unwrap_or_default().to_string_lossy())
                                    .clicked()
                                {
                                    self.open(path.clone());
                                }
                                if ui.small_button("Remove").clicked() {
                                    self.library.queue.retain(|p| p != &path);
                                    self.changed();
                                }
                            });
                        }
                        ui.separator();
                        ui.heading("Search results");
                        if self.search_rx.is_some() {
                            ui.spinner();
                        }
                        let mut open = None;
                        for hit in &self.search_hits {
                            if ui
                                .button(hit.path.file_name().unwrap_or_default().to_string_lossy())
                                .clicked()
                            {
                                open = Some(hit.path.clone());
                            }
                            ui.label(RichText::new(&hit.excerpt).small().color(MUTED));
                        }
                        if let Some(path) = open {
                            self.open(path);
                        }
                    });
                });
        }
        if self.notebook {
            egui::SidePanel::right("notebook")
                .default_width(290.)
                .show(ctx, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| self.notebook(ui));
                });
        }
        egui::CentralPanel::default().frame(crate::design::glass().fill(ctx.style().visuals.panel_fill).inner_margin(28)).show(ctx,|ui|{crate::design::atmosphere(ui,ACCENT);crate::design::reveal(ui,(self.active,self.page));if let Some(error)=self.error.clone(){ui.label(RichText::new(error).color(Color32::from_rgb(219,143,104)));if ui.button("Dismiss").clicked(){self.error=None;}ui.separator();}let Some(document)=self.tabs.get(self.active).cloned()else{ui.centered_and_justified(|ui|{ui.vertical_centered(|ui|{ui.label(RichText::new("A clearer space for your documents").size(30.));ui.label("Drop a Markdown, PDF or EPUB here. Your files stay where they are.");});});return;};ui.horizontal(|ui|{ui.heading(&document.title);if ui.button("Bookmark this place").clicked(){let section=self.page;self.library.note(&document.path).bookmarks.push(Bookmark{section,label:format!("{} · {}",document.title,section+1)});self.changed();}
if matches!(document.content,Content::Markdown(_)){ui.toggle_value(&mut self.edit,"Edit source");}ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.label(if self.dirty{"Saving notes…"}else{"Notes saved locally"});});});let bookmarks=self.library.note(&document.path).bookmarks.clone();ui.horizontal_wrapped(|ui|{for b in bookmarks{if ui.small_button(b.label).clicked(){self.navigate(b.section);}}});
 match &document.content{Content::Pdf{pages}=>{if *pages==0{ui.label("This PDF has no pages");return;}self.page=self.page.min(*pages-1);ui.horizontal(|ui|{if ui.button("Previous").clicked()&&self.page>0{self.navigate(self.page-1);}ui.label(format!("Page {} of {}",self.page+1,pages));if ui.button("Next").clicked()&&self.page+1<*pages{self.navigate(self.page+1);}let mut page=self.page+1;if ui.add(egui::DragValue::new(&mut page).range(1..=*pages)).changed(){self.navigate(page-1);}});let width=(ui.available_width().min(1600.)*ctx.pixels_per_point()).clamp(200.,2400.)as u32;let request=(document.path.clone(),self.page,width);if self.pdf_request.as_ref()!=Some(&request)&&self.pdf.request(request.0.clone(),request.1,request.2){self.pdf_request=Some(request);}egui::ScrollArea::both().id_salt(("pdf",&document.path,self.page)).show(ui,|ui|{if let Some(texture)=&self.texture{let width=ui.available_width().min(texture.size()[0]as f32);let height=width*texture.size()[1]as f32/texture.size()[0]as f32;ui.add(egui::Image::new(texture).fit_to_exact_size(Vec2::new(width,height)));}else{ui.spinner();ui.label("Rendering page in the background…");}});},Content::Epub(chapters)=>{self.page=self.page.min(chapters.len().saturating_sub(1));let mut selected=self.page;egui::ComboBox::from_id_salt("chapter").selected_text(chapters.get(selected).map(|c|c.title.as_str()).unwrap_or("Chapter")).show_ui(ui,|ui|{for(i,c)in chapters.iter().enumerate(){ui.selectable_value(&mut selected,i,&c.title);}});if selected!=self.page{self.navigate(selected);}
if let Some(chapter)=chapters.get(self.page){egui::ScrollArea::vertical().id_salt(("epub",&document.path,self.page)).show(ui,|ui|{ui.set_max_width(820.);self.markdown(ui,&chapter.markdown);});}},Content::Markdown(text)=>{if self.edit{ui.label(RichText::new("Source edits are saved only when you choose Save. A .folio-backup is kept.").color(MUTED));if ui.button("Save source with backup").clicked(){match documents::save_markdown(&document.path,&self.source){Ok(())=>{if let Some(doc)=self.tabs.get_mut(self.active){doc.content=Content::Markdown(self.source.clone());}self.edit=false;},Err(e)=>self.error=Some(e)}}egui::ScrollArea::vertical().show(ui,|ui|{ui.add(egui::TextEdit::multiline(&mut self.source).code_editor().desired_width(f32::INFINITY).desired_rows(35));});}else{if !self.query.trim().is_empty(){let hits:Vec<_>=text.lines().enumerate().filter(|(_,l)|l.to_lowercase().contains(&self.query.to_lowercase())).take(50).collect();ui.collapsing(format!("{} matching lines",hits.len()),|ui|{for(i,line)in hits{ui.label(format!("{} · {}",i+1,line));}});}ui.collapsing("Document outline",|ui|{for(level,title)in documents::headings(text){ui.label(format!("{}{}","  ".repeat(level-1),title));}});egui::ScrollArea::vertical().id_salt(("markdown",&document.path)).show(ui,|ui|{ui.set_max_width(820.);self.markdown(ui,text);});}}}
 });
        ctx.request_repaint_after(Duration::from_millis(200));
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.save();
    }
}
