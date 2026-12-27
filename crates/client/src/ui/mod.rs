pub mod crawl;
pub mod datapad;
pub mod hud;
pub mod icons;
pub mod launch;
pub mod npc_dialog;
pub mod pause_menu;
pub mod sabacc;

use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts, EguiPrimaryContextPass};

use crate::state::AppMode;

// Warm Durasteel Graphite Unslop Design Tokens
pub const BG_DEEP: egui::Color32 = egui::Color32::from_rgb(12, 14, 17);
pub const BG_HUD: egui::Color32 = egui::Color32::from_rgba_premultiplied(10, 12, 14, 214);
pub const BG_PANEL: egui::Color32 = egui::Color32::from_rgb(19, 22, 27);
pub const BG_CARD: egui::Color32 = egui::Color32::from_rgb(25, 29, 36);
pub const BG_RAISED: egui::Color32 = egui::Color32::from_rgb(35, 40, 50);

pub const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(236, 231, 220);
pub const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(165, 160, 150);
pub const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(117, 113, 104);

pub const HAIRLINE: egui::Color32 = egui::Color32::from_rgba_premultiplied(20, 19, 18, 22);
pub const HAIRLINE_ACTIVE: egui::Color32 = egui::Color32::from_rgba_premultiplied(44, 42, 40, 48);

pub const ACCENT_AMBER: egui::Color32 = egui::Color32::from_rgb(217, 155, 56);
pub const ACCENT_AMBER_HI: egui::Color32 = egui::Color32::from_rgb(230, 179, 92);
pub const ACCENT_INK_DARK: egui::Color32 = egui::Color32::from_rgb(18, 16, 13);

pub const SEM_VITAL: egui::Color32 = egui::Color32::from_rgb(76, 179, 130);
pub const SEM_THREAT: egui::Color32 = egui::Color32::from_rgb(217, 83, 79);
pub const SEM_FORCE: egui::Color32 = egui::Color32::from_rgb(94, 168, 216);

#[derive(Resource, Default)]
pub struct UiAssets {
    pub initialized: bool,
    pub fonts_active: bool,
    pub hero_tex: Option<egui::TextureHandle>,
    pub galaxy_tex: Option<egui::TextureHandle>,
}

pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UiAssets>()
            .add_systems(
                EguiPrimaryContextPass,
                (
                    ensure_ui_assets_and_fonts,
                    launch::render_launch_ui.run_if(ui_ready.and(in_state(AppMode::Launch))),
                    crawl::render_opening_crawl.run_if(ui_ready.and(in_state(AppMode::OpeningCrawl))),
                    hud::render_hud.run_if(ui_ready.and(in_state(AppMode::Playing).or(in_state(AppMode::Hyperspace)))),
                    datapad::render_datapad.run_if(ui_ready.and(in_state(AppMode::Playing))),
                    npc_dialog::render_npc_dialog.run_if(ui_ready.and(in_state(AppMode::Playing))),
                    sabacc::render_sabacc_modal.run_if(ui_ready.and(in_state(AppMode::Playing))),
                    pause_menu::render_pause_menu.run_if(ui_ready.and(in_state(AppMode::Playing))),
                )
                    .chain(),
            );
    }
}

fn ui_ready(assets: Res<UiAssets>) -> bool {
    assets.fonts_active
}

pub fn font_display(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name("display".into()))
}

pub fn font_body(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Proportional)
}

pub fn font_mono(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Monospace)
}

fn apply_fonts_and_theme(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let assets_dir = crate::util::resolve_assets_dir().join("fonts");

    let try_load = |name: &str| -> Option<Vec<u8>> {
        std::fs::read(assets_dir.join(name)).ok()
    };

    if let Some(bytes) = try_load("Barlow-Regular.ttf") {
        fonts.font_data.insert("barlow".into(), egui::FontData::from_owned(bytes).into());
        fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "barlow".into());
    }
    if let Some(bytes) = try_load("ChakraPetch-SemiBold.ttf") {
        fonts.font_data.insert("chakra".into(), egui::FontData::from_owned(bytes).into());
        fonts.families.insert(egui::FontFamily::Name("display".into()), vec!["chakra".into()]);
    } else {
        fonts.families.insert(egui::FontFamily::Name("display".into()), vec!["barlow".into()]);
    }
    if let Some(bytes) = try_load("IBMPlexMono-Regular.ttf") {
        fonts.font_data.insert("plexmono".into(), egui::FontData::from_owned(bytes).into());
        fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "plexmono".into());
    }

    ctx.set_fonts(fonts);

    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG_PANEL;
    visuals.panel_fill = BG_PANEL;
    visuals.faint_bg_color = BG_CARD;
    visuals.extreme_bg_color = BG_DEEP;
    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.selection.bg_fill = ACCENT_AMBER.gamma_multiply(0.28);
    visuals.selection.stroke = egui::Stroke::new(1.0, ACCENT_AMBER);
    visuals.widgets.noninteractive.bg_fill = BG_CARD;
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, HAIRLINE);
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_fill = BG_RAISED;
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, HAIRLINE);
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(4);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(44, 50, 62);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0, HAIRLINE_ACTIVE);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(4);
    visuals.widgets.active.bg_fill = ACCENT_AMBER.gamma_multiply(0.22);
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0, ACCENT_AMBER);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(4);
    visuals.window_stroke = egui::Stroke::new(1.0, HAIRLINE_ACTIVE);
    visuals.window_corner_radius = egui::CornerRadius::same(4);
    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 7.0);
    ctx.set_style(style);
}

fn ensure_ui_assets_and_fonts(mut contexts: EguiContexts, mut ui_assets: ResMut<UiAssets>) {
    if ui_assets.initialized {
        ui_assets.fonts_active = true;
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };
    apply_fonts_and_theme(ctx);
    ui_assets.initialized = true;
    let dir = crate::util::resolve_assets_dir().join("ui");

    if let Ok(img) = image::open(dir.join("hero_spaceport.jpg")) {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        ui_assets.hero_tex = Some(ctx.load_texture("hero_spaceport", color_img, egui::TextureOptions::LINEAR));
    }
    if let Ok(img) = image::open(dir.join("galaxy_backdrop.jpg")) {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let color_img = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        ui_assets.galaxy_tex = Some(ctx.load_texture("galaxy_backdrop", color_img, egui::TextureOptions::LINEAR));
    }
}

/// Signature chamfered corner shape (top-right & bottom-left 45-degree Star Wars cut).
pub fn draw_chamfered_panel(
    painter: &egui::Painter,
    rect: egui::Rect,
    cut: f32,
    fill: egui::Color32,
    stroke: egui::Color32,
    active_notch: bool,
) {
    let c = cut.min(rect.width() * 0.25).min(rect.height() * 0.25);
    let pts = vec![
        egui::pos2(rect.left(), rect.top()),
        egui::pos2(rect.right() - c, rect.top()),
        egui::pos2(rect.right(), rect.top() + c),
        egui::pos2(rect.right(), rect.bottom()),
        egui::pos2(rect.left() + c, rect.bottom()),
        egui::pos2(rect.left(), rect.bottom() - c),
    ];
    painter.add(egui::Shape::convex_polygon(pts, fill, egui::Stroke::new(1.0, stroke)));
    if active_notch {
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left(), rect.top() + 4.0),
                egui::pos2(rect.left() + 2.5, rect.bottom() - c - 2.0),
            ),
            0.0,
            ACCENT_AMBER_HI,
        );
    }
}

/// Quiet keycap pill (4px radius, mono text).
pub fn keycap(ui: &mut egui::Ui, label: &str) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(label.len() as f32 * 7.2 + 12.0, 20.0), egui::Sense::hover());
    ui.painter().rect(
        rect,
        4.0,
        BG_RAISED,
        egui::Stroke::new(1.0, HAIRLINE_ACTIVE),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        font_mono(11.0),
        TEXT_SECONDARY,
    );
}

/// Tarnished Beskar amber primary button (dark ink text for high contrast).
pub fn primary_button(ui: &mut egui::Ui, text: &str, min_size: egui::Vec2) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(text).font(font_display(14.0)).color(ACCENT_INK_DARK))
        .fill(ACCENT_AMBER)
        .stroke(egui::Stroke::new(1.0, ACCENT_AMBER_HI))
        .corner_radius(4.0)
        .min_size(min_size);
    ui.add(btn)
}

/// Quiet raised durasteel secondary button.
pub fn secondary_button(ui: &mut egui::Ui, text: &str, min_size: egui::Vec2) -> egui::Response {
    let btn = egui::Button::new(egui::RichText::new(text).font(font_body(13.5)).color(TEXT_PRIMARY))
        .fill(BG_RAISED)
        .stroke(egui::Stroke::new(1.0, HAIRLINE_ACTIVE))
        .corner_radius(4.0)
        .min_size(min_size);
    ui.add(btn)
}
