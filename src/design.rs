//! Shared visual language adapted from the Mac apps: graphite glass, precise
//! accents, readable type, capsule actions and short input-driven transitions.
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
pub const CANVAS: Color32 = Color32::from_rgb(7, 8, 10);
pub const SURFACE: Color32 = Color32::from_rgb(20, 22, 26);
pub const BORDER: Color32 = Color32::from_rgb(43, 46, 51);
pub fn configure(ctx: &egui::Context, accent: Color32, dark: bool) {
    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = Vec2::new(10., 12.);
    style.spacing.button_padding = Vec2::new(15., 10.);
    style.spacing.interact_size = Vec2::new(40., 36.);
    style.spacing.slider_width = 220.;
    style.spacing.text_edit_width = 240.;
    style.spacing.window_margin = egui::Margin::same(20);
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(15.));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(14.));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::proportional(25.));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::proportional(12.));
    style.visuals.window_corner_radius = egui::CornerRadius::same(20);
    style.visuals.menu_corner_radius = egui::CornerRadius::same(14);
    style.visuals.window_stroke = Stroke::new(
        1_f32,
        if dark {
            BORDER
        } else {
            Color32::from_gray(214)
        },
    );
    style.visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 90 } else { 26 }),
    };
    if dark {
        style.visuals.panel_fill = CANVAS;
        style.visuals.window_fill = SURFACE;
        style.visuals.extreme_bg_color = Color32::from_rgb(10, 11, 13);
        style.visuals.faint_bg_color = Color32::from_rgb(17, 19, 22);
        style.visuals.override_text_color = Some(Color32::from_rgb(239, 238, 233));
    } else {
        style.visuals.override_text_color = None;
    }
    style.visuals.selection.bg_fill = accent.gamma_multiply(if dark { 0.28 } else { 0.18 });
    style.visuals.selection.stroke = Stroke::new(1_f32, accent);
    style.visuals.hyperlink_color = if dark {
        accent
    } else {
        Color32::from_rgb(49, 93, 151)
    };
    for widget in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::same(12);
        widget.bg_stroke = Stroke::new(
            1_f32,
            if dark {
                BORDER
            } else {
                Color32::from_gray(207)
            },
        );
    }
    style.visuals.widgets.inactive.weak_bg_fill = if dark {
        Color32::from_rgb(24, 26, 30)
    } else {
        Color32::from_gray(237)
    };
    style.visuals.widgets.inactive.bg_fill = if dark {
        Color32::from_rgb(30, 32, 36)
    } else {
        Color32::from_gray(226)
    };
    style.visuals.widgets.hovered.weak_bg_fill = if dark {
        Color32::from_rgb(37, 40, 46)
    } else {
        Color32::from_gray(220)
    };
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1_f32, accent.gamma_multiply(0.6));
    style.visuals.widgets.active.weak_bg_fill = accent.gamma_multiply(0.24);
    style.visuals.widgets.active.bg_fill = accent.gamma_multiply(0.6);
    style.animation_time = if reduced_motion() { 0. } else { 0.2 };
    ctx.set_style(style);
}
pub fn reduced_motion() -> bool {
    #[cfg(windows)]
    {
        static REDUCED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *REDUCED.get_or_init(|| {
            #[link(name = "user32")]
            unsafe extern "system" {
                fn SystemParametersInfoW(
                    action: u32,
                    param: u32,
                    value: *mut std::ffi::c_void,
                    flags: u32,
                ) -> i32;
            }
            let mut enabled = 1i32;
            unsafe {
                SystemParametersInfoW(
                    0x1042,
                    0,
                    &mut enabled as *mut _ as *mut std::ffi::c_void,
                    0,
                );
            }
            enabled == 0
        })
    }
    #[cfg(not(windows))]
    {
        false
    }
}
pub fn tab(ui: &mut egui::Ui, label: &str, selected: bool, accent: Color32) -> egui::Response {
    let font = egui::FontId::proportional(14.);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, Color32::WHITE);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(galley.size().x + 32., 38.), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label)
    });
    let keyboard = ui.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, egui::Event::Key { pressed: true, .. }))
    });
    let duration = if reduced_motion() || keyboard {
        0.
    } else {
        0.2
    };
    let hover =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), duration);
    let active = ui
        .ctx()
        .animate_bool_with_time(response.id.with("selection"), selected, duration);
    let dark = ui.visuals().dark_mode;
    let base = if dark {
        Color32::from_rgb(26, 28, 32)
    } else {
        Color32::from_gray(235)
    };
    let fill = Color32::from_rgb(
        (base.r() as f32 + hover * 8.) as u8,
        (base.g() as f32 + hover * 8.) as u8,
        (base.b() as f32 + hover * 8.) as u8,
    );
    let rect = if response.is_pointer_button_down_on() {
        rect.shrink(0.7)
    } else {
        rect
    };
    ui.painter().rect_filled(rect, 19, fill);
    if active > 0.001 {
        ui.painter()
            .rect_filled(rect, 19, accent.gamma_multiply(active * 0.22));
        ui.painter().rect_stroke(
            rect,
            19,
            Stroke::new(1_f32, accent.gamma_multiply(active * 0.7)),
            egui::StrokeKind::Inside,
        );
    }
    let color = if selected {
        if dark {
            accent
        } else {
            Color32::from_rgb(32, 47, 40)
        }
    } else {
        ui.visuals().text_color()
    };
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(14.),
        color,
    );
    response
}
pub fn brand(ui: &mut egui::Ui, name: &str, detail: &str, accent: Color32) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 13, SURFACE);
        p.rect_stroke(
            rect,
            13,
            Stroke::new(1_f32, accent.gamma_multiply(0.5)),
            egui::StrokeKind::Inside,
        );
        let c = rect.center();
        match name {
            "Aperture" => {
                p.circle_stroke(c, 13., Stroke::new(1.7_f32, accent));
                for i in 0..6 {
                    let angle = i as f32 * std::f32::consts::TAU / 6.;
                    let a = c + Vec2::angled(angle) * 12.;
                    let b = c + Vec2::angled(angle + 1.2) * 6.;
                    p.line_segment([a, b], Stroke::new(1.3_f32, accent));
                }
            }
            "Penumbra" => {
                p.circle_filled(c, 12., accent);
                p.circle_filled(c - Vec2::new(5., 4.), 11., SURFACE);
            }
            _ => {
                let book = egui::Rect::from_center_size(c, Vec2::new(21., 25.));
                p.rect_stroke(
                    book,
                    3,
                    Stroke::new(1.5_f32, accent),
                    egui::StrokeKind::Inside,
                );
                for offset in [-5., 0., 5.] {
                    p.line_segment(
                        [c + Vec2::new(-6., offset), c + Vec2::new(6., offset)],
                        Stroke::new(1.1_f32, accent),
                    );
                }
            }
        }
        ui.vertical(|ui| {
            ui.label(RichText::new(name).size(24.).strong());
            ui.label(
                RichText::new(detail)
                    .size(10.)
                    .color(Color32::from_rgb(143, 149, 157)),
            );
        });
    });
}
pub fn glass() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .corner_radius(20)
        .inner_margin(20)
        .stroke(Stroke::new(1_f32, BORDER))
        .shadow(egui::epaint::Shadow {
            offset: [0, 6],
            blur: 20,
            spread: 0,
            color: Color32::from_black_alpha(35),
        })
}
pub fn chrome(cc: &eframe::CreationContext<'_>, dark: bool) {
    #[cfg(windows)]
    {
        use raw_window_handle::HasWindowHandle;
        #[link(name = "dwmapi")]
        unsafe extern "system" {
            fn DwmSetWindowAttribute(
                window: isize,
                attribute: u32,
                value: *const std::ffi::c_void,
                size: u32,
            ) -> i32;
        }
        if let Ok(handle) = cc.window_handle()
            && let raw_window_handle::RawWindowHandle::Win32(handle) = handle.as_raw()
        {
            let value = i32::from(dark);
            unsafe {
                DwmSetWindowAttribute(
                    handle.hwnd.get(),
                    20,
                    &value as *const _ as *const std::ffi::c_void,
                    4,
                );
                let backdrop = 2i32;
                DwmSetWindowAttribute(
                    handle.hwnd.get(),
                    38,
                    &backdrop as *const _ as *const std::ffi::c_void,
                    4,
                );
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (cc, dark);
    }
}
