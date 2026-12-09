//! Shared visual language adapted from the Mac apps: graphite glass, precise
//! accents, readable type, capsule actions and short input-driven transitions.
use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
pub const CANVAS: Color32 = Color32::from_rgb(12, 16, 24);
pub const SURFACE: Color32 = Color32::from_rgb(25, 31, 42);
pub const BORDER: Color32 = Color32::from_rgb(61, 70, 86);
pub fn configure(ctx: &egui::Context, accent: Color32, dark: bool) {
    let theme = if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    };
    // Pin the app-selected theme. Styling only the current OS-selected theme
    // causes light controls and black text to return on the next frame.
    ctx.set_theme(if dark {
        egui::ThemePreference::Dark
    } else {
        egui::ThemePreference::Light
    });
    let mut style = (*ctx.style()).clone();
    let paper = style.visuals.panel_fill;
    style.visuals = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    style.spacing.item_spacing = Vec2::new(12., 12.);
    style.spacing.button_padding = Vec2::new(16., 10.);
    style.spacing.interact_size = Vec2::new(40., 36.);
    style.spacing.slider_width = 260.;
    style.spacing.slider_rail_height = 6.;
    style.spacing.text_edit_width = 240.;
    style.spacing.window_margin = egui::Margin::same(22);
    for (kind, size) in [
        (egui::TextStyle::Body, 15.),
        (egui::TextStyle::Button, 14.),
        (egui::TextStyle::Heading, 25.),
        (egui::TextStyle::Small, 12.),
    ] {
        style
            .text_styles
            .insert(kind, egui::FontId::proportional(size));
    }
    style.visuals.window_corner_radius = egui::CornerRadius::same(22);
    style.visuals.menu_corner_radius = egui::CornerRadius::same(14);
    style.visuals.panel_fill = if dark { CANVAS } else { paper };
    style.visuals.window_fill = if dark {
        SURFACE
    } else {
        Color32::from_rgb(249, 249, 246)
    };
    style.visuals.extreme_bg_color = if dark {
        Color32::from_rgb(13, 17, 24)
    } else {
        Color32::from_rgb(239, 241, 244)
    };
    style.visuals.faint_bg_color = if dark {
        Color32::from_rgb(27, 33, 43)
    } else {
        Color32::from_rgb(233, 237, 241)
    };
    let text = if dark {
        Color32::from_rgb(239, 242, 248)
    } else {
        Color32::from_rgb(30, 39, 51)
    };
    style.visuals.override_text_color = Some(text);
    style.visuals.window_stroke = Stroke::new(
        1_f32,
        if dark {
            BORDER
        } else {
            Color32::from_gray(204)
        },
    );
    style.visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 12],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 95 } else { 25 }),
    };
    style.visuals.selection.bg_fill = if dark {
        accent.gamma_multiply(0.30)
    } else {
        Color32::from_rgb(205, 224, 231)
    };
    style.visuals.selection.stroke = Stroke::new(
        1_f32,
        if dark {
            accent
        } else {
            Color32::from_rgb(39, 84, 99)
        },
    );
    style.visuals.hyperlink_color = if dark {
        accent
    } else {
        Color32::from_rgb(32, 86, 126)
    };
    style.visuals.slider_trailing_fill = true;
    style.visuals.handle_shape = egui::style::HandleShape::Circle;
    let widgets = &mut style.visuals.widgets;
    for widget in [
        &mut widgets.noninteractive,
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
        &mut widgets.open,
    ] {
        widget.corner_radius = egui::CornerRadius::same(11);
        widget.fg_stroke = Stroke::new(1.3_f32, text);
        widget.bg_stroke = Stroke::new(
            1_f32,
            if dark {
                BORDER
            } else {
                Color32::from_gray(199)
            },
        );
    }
    widgets.noninteractive.bg_fill = if dark {
        SURFACE
    } else {
        Color32::from_gray(242)
    };
    widgets.noninteractive.fg_stroke.color = if dark {
        Color32::from_rgb(176, 185, 201)
    } else {
        Color32::from_rgb(74, 84, 101)
    };
    widgets.inactive.bg_fill = if dark {
        Color32::from_rgb(44, 52, 66)
    } else {
        Color32::from_rgb(216, 225, 232)
    };
    widgets.inactive.weak_bg_fill = if dark {
        Color32::from_rgb(32, 39, 51)
    } else {
        Color32::from_rgb(236, 240, 244)
    };
    widgets.hovered.bg_fill = if dark {
        Color32::from_rgb(68, 79, 96)
    } else {
        Color32::from_rgb(200, 217, 227)
    };
    widgets.hovered.weak_bg_fill = if dark {
        Color32::from_rgb(42, 51, 67)
    } else {
        Color32::from_rgb(222, 232, 239)
    };
    widgets.hovered.bg_stroke = Stroke::new(1_f32, accent.gamma_multiply(0.72));
    widgets.active.bg_fill = if dark {
        accent.gamma_multiply(0.68)
    } else {
        Color32::from_rgb(149, 184, 196)
    };
    widgets.active.weak_bg_fill = if dark {
        accent.gamma_multiply(0.24)
    } else {
        Color32::from_rgb(210, 228, 235)
    };
    widgets.active.bg_stroke = Stroke::new(1.3_f32, accent);
    widgets.open = widgets.active;
    style.animation_time = if reduced_motion() { 0. } else { 0.18 };
    ctx.set_style_of(theme, style);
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
        ui.allocate_exact_size(Vec2::new(galley.size().x + 36., 40.), egui::Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selected, label)
    });
    let duration = if reduced_motion() { 0. } else { 0.18 };
    let hover =
        ui.ctx()
            .animate_bool_with_time(response.id.with("hover"), response.hovered(), duration);
    let active = ui
        .ctx()
        .animate_bool_with_time(response.id.with("selection"), selected, duration);
    let pressed = ui.ctx().animate_bool_with_time(
        response.id.with("press"),
        response.is_pointer_button_down_on(),
        duration * 0.5,
    );
    let dark = ui.visuals().dark_mode;
    let base = if dark {
        Color32::from_rgb(29, 37, 50)
    } else {
        Color32::from_rgb(233, 239, 243)
    };
    let fill = mix(
        base,
        if dark {
            accent.gamma_multiply(0.30)
        } else {
            Color32::from_rgb(200, 222, 228)
        },
        active,
    );
    let fill = mix(
        fill,
        if dark {
            Color32::from_rgb(57, 67, 84)
        } else {
            Color32::from_rgb(217, 230, 239)
        },
        hover * 0.35,
    );
    let rect = rect.shrink(pressed * 0.8);

    // Rounded base and a restrained inner highlight retain readable content.
    ui.painter().rect_filled(rect, 20, fill);
    let rim = if selected {
        accent
    } else {
        if dark {
            BORDER
        } else {
            Color32::from_gray(204)
        }
    };
    ui.painter().rect_stroke(
        rect,
        20,
        Stroke::new(1_f32, mix(rim, accent, hover * 0.55)),
        egui::StrokeKind::Inside,
    );
    let shine = rect.shrink2(Vec2::new(14., 2.));
    ui.painter().line_segment(
        [
            shine.left_top() + Vec2::new(0., 1.),
            shine.right_top() + Vec2::new(0., 1.),
        ],
        Stroke::new(
            1_f32,
            if dark {
                Color32::from_rgb(83, 92, 108)
            } else {
                Color32::WHITE
            },
        ),
    );
    let color = if selected && dark {
        accent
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
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(3.),
            23,
            Stroke::new(1.5_f32, accent),
            egui::StrokeKind::Outside,
        );
    }
    if active > 0.01 {
        let width = (rect.width() - 32.) * active;
        let center = rect.center_bottom() - Vec2::new(0., 4.);
        ui.painter().line_segment(
            [
                center - Vec2::new(width * 0.5, 0.),
                center + Vec2::new(width * 0.5, 0.),
            ],
            Stroke::new(2.0_f32, accent),
        );
    }
    // Keep allocations and repaint requests bounded to active transitions.

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0., 1.);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}
pub fn brand(ui: &mut egui::Ui, name: &str, detail: &str, accent: Color32) {
    ui.horizontal(|ui| {
        let (rect, response) = ui.allocate_exact_size(Vec2::splat(42.), egui::Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, 13, SURFACE);
        p.rect_stroke(
            rect,
            13,
            Stroke::new(1_f32, accent.gamma_multiply(0.5)),
            egui::StrokeKind::Inside,
        );
        let c = rect.center();
        orbit(p, c, 17., 0.3, accent.gamma_multiply(0.45));
        let t = ui.ctx().animate_bool_with_time(
            response.id.with("brand-glow"),
            response.hovered(),
            if reduced_motion() { 0. } else { 0.25 },
        );
        p.rect_stroke(
            rect.expand(2. * t),
            15,
            Stroke::new(1.0_f32, accent.gamma_multiply(0.2 + t * 0.4)),
            egui::StrokeKind::Outside,
        );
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
        .fill(Color32::from_rgba_unmultiplied(25, 31, 43, 240))
        .corner_radius(24)
        .inner_margin(22)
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

pub fn icon() -> egui::IconData {
    egui::IconData {
        rgba: include_bytes!("../assets/app.rgba").to_vec(),
        width: 64,
        height: 64,
    }
}
/// A finite content reveal: no repaint loop remains after the transition.
pub fn reveal(ui: &mut egui::Ui, key: impl std::hash::Hash) {
    if reduced_motion() {
        return;
    }
    let now = ui.input(|i| i.time);
    let id = egui::Id::new("content-reveal");
    let key = egui::Id::new(key);
    let start = ui.ctx().data_mut(|d| {
        let (old, start) = d.get_temp::<(egui::Id, f64)>(id).unwrap_or((key, now));
        let start = if old == key { start } else { now };
        d.insert_temp(id, (key, start));
        start
    });
    let t = ((now - start) / 0.32).clamp(0., 1.) as f32;
    let eased = 1. - (1. - t).powi(3);
    ui.set_opacity(0.35 + 0.65 * eased);
    ui.add_space((1. - eased) * 8.);
    if t < 1. {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(16));
    }
}
/// Painted light on the canvas, rather than a blur pass over the desktop.
pub fn atmosphere(ui: &egui::Ui, accent: Color32) {
    let r = ui.max_rect();
    let dark = ui.visuals().dark_mode;
    let mut mesh = egui::Mesh::default();
    let base = if dark {
        CANVAS
    } else {
        ui.visuals().panel_fill
    };
    for (p, c) in [
        (r.left_top(), base),
        (
            r.right_top(),
            mix(base, accent, if dark { 0.10 } else { 0.035 }),
        ),
        (r.right_bottom(), base),
        (
            r.left_bottom(),
            mix(
                base,
                Color32::from_rgb(65, 140, 159),
                if dark { 0.08 } else { 0.025 },
            ),
        ),
    ] {
        mesh.colored_vertex(p, c);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}
pub fn orbit(p: &egui::Painter, c: egui::Pos2, radius: f32, phase: f32, accent: Color32) {
    for (scale, alpha) in [(1.16, 9), (1.0, 16), (0.82, 21)] {
        p.circle_filled(
            c,
            radius * scale,
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), alpha),
        );
    }
    p.circle_stroke(c, radius, Stroke::new(1.0_f32, accent.gamma_multiply(0.25)));
    for ring in 0..3 {
        let start = phase * (if ring == 1 { -1. } else { 1. }) + ring as f32 * 2.1;
        let points = (0..42)
            .map(|i| c + Vec2::angled(start + i as f32 / 41. * 1.5) * (radius - ring as f32 * 8.))
            .collect();
        p.add(egui::Shape::line(
            points,
            Stroke::new(
                if ring == 0 { 2.0_f32 } else { 1.0_f32 },
                accent.gamma_multiply(1. - ring as f32 * 0.2),
            ),
        ));
    }
    for i in 0..5 {
        let angle = phase * 0.4 + i as f32 * std::f32::consts::TAU / 5.;
        let point = c + Vec2::angled(angle) * (radius + 7.);
        p.circle_filled(point, if i == 0 { 3. } else { 1.5 }, accent);
    }
}
#[allow(dead_code)]
pub fn card<R>(ui: &mut egui::Ui, accent: Color32, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let output = glass().show(ui, body);
    let hover = ui.ctx().animate_bool_with_time(
        output.response.id.with("card-light"),
        output.response.hovered(),
        if reduced_motion() { 0. } else { 0.2 },
    );
    let r = output.response.rect;
    ui.painter().line_segment(
        [
            r.left_top() + Vec2::new(22., 1.),
            r.right_top() + Vec2::new(-22., 1.),
        ],
        Stroke::new(1.0_f32, mix(BORDER, accent, 0.15 + hover * 0.45)),
    );
    output.inner
}

#[cfg(test)]
mod design_tests {
    use super::*;
    #[test]
    fn explicit_theme_survives_opposite_system_preference() {
        let ctx = egui::Context::default();
        ctx.set_theme(egui::ThemePreference::Light);
        configure(&ctx, Color32::from_rgb(235, 185, 112), true);
        assert_eq!(ctx.theme(), egui::Theme::Dark);
        let s = ctx.style_of(egui::Theme::Dark);
        assert!(s.visuals.dark_mode);
        assert!(s.visuals.text_color().r() > 220);
        assert!(s.visuals.widgets.inactive.bg_fill.r() < 100);
        assert!(s.visuals.slider_trailing_fill);
        configure(&ctx, Color32::from_rgb(100, 160, 190), false);
        assert_eq!(ctx.theme(), egui::Theme::Light);
        assert!(!ctx.style_of(egui::Theme::Light).visuals.dark_mode);
    }
    #[test]
    fn native_window_icon_is_complete_rgba() {
        let i = icon();
        assert_eq!(i.rgba.len(), 64 * 64 * 4);
        assert!(i.rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 0));
        assert!(i.rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 255));
    }
}
