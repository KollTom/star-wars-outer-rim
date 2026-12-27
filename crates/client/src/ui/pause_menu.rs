use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use starwars_shared::Vec3Data;

use crate::net::{NetCommand, NetworkBridge};
use crate::state::{AppMode, GameSession};
use crate::ui::*;
use crate::world::{EnemyEntity, WorldState};

pub fn render_pause_menu(
    mut contexts: EguiContexts,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    net: Res<NetworkBridge>,
    mut next_mode: ResMut<NextState<AppMode>>,
    mut enemy_q: Query<&mut EnemyEntity>,
) {
    if !session.pause_open {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };

    egui::Window::new("Pause menu")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(420.0, 420.0))
        .frame(egui::Frame::NONE.fill(BG_PANEL).stroke(egui::Stroke::new(1.0, HAIRLINE_ACTIVE)).inner_margin(24.0).corner_radius(6.0))
        .show(ctx, |ui| {
            ui.label(egui::RichText::new("Paused").font(font_display(24.0)).color(TEXT_PRIMARY));
            ui.label(egui::RichText::new("All credits, gear, buildings, and lore remain saved.").font(font_body(12.5)).color(TEXT_MUTED));
            ui.add_space(16.0);

            if primary_button(ui, "Resume", egui::vec2(ui.available_width(), 38.0)).clicked() {
                session.pause_open = false;
                wstate.cursor_locked = true;
            }
            ui.add_space(8.0);
            if secondary_button(ui, "Return to Home Spawn", egui::vec2(ui.available_width(), 36.0)).clicked() {
                if let Some(h) = session.active_hero_mut() {
                    h.hp = h.max_hp;
                    h.planet_id = h.home_spawn.planet_id;
                    h.position = Vec3Data::new(h.home_spawn.x, h.home_spawn.y, h.home_spawn.z);
                    for m in &mut h.active_missions {
                        m.sub_step = 0;
                    }
                    session.current_planet = h.home_spawn.planet_id;
                }
                for mut en in &mut enemy_q {
                    en.hp = en.max_hp;
                }
                session.in_ship = false;
                session.on_speeder = false;
                session.pause_open = false;
                wstate.cursor_locked = true;
                session.save_local();
                session.push_toast("Returned home. Enemy HP reset, progress kept.", true);
            }
            ui.add_space(8.0);
            if secondary_button(ui, "Sync with server now", egui::vec2(ui.available_width(), 34.0)).clicked() {
                session.save_local();
                if let (Some(tok), Some(h)) = (session.save.auth_token.clone(), session.active_hero().cloned()) {
                    net.send(NetCommand::SyncHero {
                        url: session.save.server_url.clone(),
                        token: tok,
                        hero: h,
                        dirty_builds: session.save.dirty_builds.clone(),
                    });
                    session.push_toast("Sync request dispatched", false);
                } else {
                    session.push_toast("Saved locally (offline mode)", false);
                }
            }

            ui.add_space(16.0);
            ui.label(egui::RichText::new("Audio and camera").font(font_display(14.0)).color(TEXT_PRIMARY));
            ui.add(egui::Slider::new(&mut session.save.settings.master_volume, 0.0..=1.0).text("SFX volume"));
            ui.add(egui::Slider::new(&mut session.save.settings.music_volume, 0.0..=1.0).text("Music volume"));
            ui.add(egui::Slider::new(&mut session.save.settings.mouse_sensitivity, 0.0008..=0.006).text("Mouse look"));

            ui.add_space(16.0);
            if secondary_button(ui, "Return to Hero Hangar", egui::vec2(ui.available_width(), 34.0)).clicked() {
                session.save_local();
                session.pause_open = false;
                wstate.cursor_locked = false;
                next_mode.set(AppMode::Launch);
            }
        });
}
