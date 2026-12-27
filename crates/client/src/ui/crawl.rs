use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use starwars_shared::{archetype_def, planet_def};

use crate::state::{AppMode, GameSession};
use crate::ui::*;

pub fn render_opening_crawl(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut contexts: EguiContexts,
    ui_assets: Res<UiAssets>,
    mut session: ResMut<GameSession>,
    mut next_mode: ResMut<NextState<AppMode>>,
) {
    session.crawl_time += time.delta_secs();
    if keys.just_pressed(KeyCode::Space) || keys.just_pressed(KeyCode::Escape) || session.crawl_time > 14.0 {
        next_mode.set(AppMode::Playing);
        return;
    }

    let Ok(ctx) = contexts.ctx_mut() else { return };
    let t = session.crawl_time;

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(BG_DEEP))
        .show(ctx, |ui| {
            let full = ui.max_rect();
            let p = ui.painter();

            if let Some(tex) = &ui_assets.galaxy_tex {
                p.image(
                    tex.id(),
                    full,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }

            if t < 2.4 {
                let a = ((t / 0.8).min(1.0) * (1.0 - ((t - 1.6) / 0.8).clamp(0.0, 1.0)) * 255.0) as u8;
                p.text(
                    full.center(),
                    egui::Align2::CENTER_CENTER,
                    "A long time ago in a galaxy far, far away....",
                    font_body(24.0),
                    egui::Color32::from_rgba_unmultiplied(94, 168, 216, a),
                );
            } else {
                let ct = t - 2.4;
                let hero_name = session.active_hero().map(|h| h.identity.name.as_str()).unwrap_or("Wanderer");
                let arch_opt = session.active_hero().map(|h| archetype_def(h.identity.archetype));
                let planet = planet_def(session.current_planet);

                // Receding Star Wars crawl paragraphs
                let base_y = full.bottom() - ct * 54.0 + 40.0;
                let cx = full.center().x;

                let lines: Vec<(&str, String, f32)> = vec![
                    ("title", "STAR WARS".into(), 52.0),
                    ("sub", "OUTER RIM CHRONICLES".into(), 22.0),
                    ("body", format!("Following the fall of the Republic, scattered exiles, armorers, and smugglers forge new destinies beyond Imperial reach."), 18.0),
                    ("body", arch_opt.map(|a| a.origin_story.to_string()).unwrap_or_default(), 18.0),
                    ("body", format!("Now arriving above {} ({}). Your ship stands ready on the landing pad below. Where your story leads next is unwritten.", planet.name, planet.sector), 18.0),
                    ("sig", format!("Protagonist: {hero_name}"), 15.0),
                ];

                let mut y = base_y;
                for (kind, text, base_sz) in lines {
                    let norm_y = ((y - full.top()) / full.height()).clamp(0.0, 1.2);
                    if norm_y > 0.08 && norm_y < 1.18 {
                        let depth_scale = (0.45 + norm_y * 0.55).clamp(0.45, 1.0);
                        let alpha = (norm_y * 2.2).clamp(0.0, 1.0) * ((1.2 - norm_y) * 4.5).clamp(0.0, 1.0);
                        let col = if kind == "sig" {
                            TEXT_SECONDARY.gamma_multiply(alpha)
                        } else {
                            ACCENT_AMBER_HI.gamma_multiply(alpha)
                        };
                        let wrap_w = (full.width() * 0.58 * depth_scale).max(280.0);
                        let galley = p.layout(text, if kind == "title" || kind == "sub" { font_display(base_sz * depth_scale) } else { font_body(base_sz * depth_scale) }, col, wrap_w);
                        p.galley(egui::pos2(cx - galley.size().x * 0.5, y), galley, col);
                    }
                    y += match kind {
                        "title" => 66.0,
                        "sub" => 52.0,
                        _ => 92.0,
                    };
                }
            }

            // Quiet bottom-right Skip hint
            let skip_rect = egui::Rect::from_min_size(egui::pos2(full.right() - 168.0, full.bottom() - 52.0), egui::vec2(136.0, 32.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(skip_rect), |ui| {
                if secondary_button(ui, "Space · Skip", egui::vec2(136.0, 32.0)).clicked() {
                    next_mode.set(AppMode::Playing);
                }
            });
        });
}
