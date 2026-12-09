#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod design;
mod ui;
fn main() -> eframe::Result {
    eframe::run_native(
        "Folio",
        eframe::NativeOptions {
            viewport: eframe::egui::ViewportBuilder::default()
                .with_icon(crate::design::icon())
                .with_inner_size([1160., 800.])
                .with_min_inner_size([860., 600.]),
            ..Default::default()
        },
        Box::new(|cc| Ok(Box::new(ui::Reader::new(cc)))),
    )
}
