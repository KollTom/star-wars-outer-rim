use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use starwars_shared::*;

use crate::audio::{AudioEngine, SfxKind};
use crate::state::{DatapadTab, GameSession};
use crate::ui::*;
use crate::world::WorldState;

pub fn render_npc_dialog(
    mut contexts: EguiContexts,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    audio: Res<AudioEngine>,
) {
    let Some(dlg) = session.npc_dialog.clone() else { return };
    let Ok(ctx) = contexts.ctx_mut() else { return };

    egui::Window::new("Settlement dialogue")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(520.0, 320.0))
        .frame(egui::Frame::NONE.fill(BG_PANEL).stroke(egui::Stroke::new(1.0, HAIRLINE_ACTIVE)).inner_margin(20.0).corner_radius(6.0))
        .show(ctx, |ui| {
            ui.label(egui::RichText::new(format!("{} · Tier {}", dlg.npc.name, dlg.npc.tier)).font(font_display(20.0)).color(TEXT_PRIMARY));
            ui.label(egui::RichText::new(format!("{} · {}", dlg.npc.title, dlg.settlement_name)).font(font_mono(11.5)).color(ACCENT_AMBER));
            ui.add_space(12.0);
            ui.label(egui::RichText::new("Take what you need for the road. Every world has its own smiths and traders, and no job here is mandatory.").font(font_body(13.5)).color(TEXT_SECONDARY));
            ui.add_space(16.0);

            ui.horizontal(|ui| {
                match dlg.npc.role {
                    SettlementNpcRole::Armorsmith => {
                        if primary_button(ui, "Open armor forge", egui::vec2(160.0, 36.0)).clicked() {
                            session.datapad_tab = DatapadTab::ArmorAndHelm;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    SettlementNpcRole::Weaponsmith => {
                        if primary_button(ui, "Open weapon forge", egui::vec2(160.0, 36.0)).clicked() {
                            session.datapad_tab = DatapadTab::WeaponForge;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    SettlementNpcRole::DroidEngineer => {
                        if primary_button(ui, "Open droid fab", egui::vec2(160.0, 36.0)).clicked() {
                            session.datapad_tab = DatapadTab::DroidFab;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    SettlementNpcRole::ForceMaster => {
                        if primary_button(ui, "Meditate", egui::vec2(150.0, 36.0)).clicked() {
                            session.datapad_tab = DatapadTab::ForceTraining;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    _ => {
                        if primary_button(ui, "Browse contracts", egui::vec2(160.0, 36.0)).clicked() {
                            session.datapad_tab = DatapadTab::LoreAndMissions;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                }
                let med_price = (40.0 * dlg.price_multiplier).round() as u32;
                let has_cr = session.active_hero().map(|h| h.credits >= med_price).unwrap_or(false);
                ui.add_enabled_ui(has_cr, |ui| {
                    if secondary_button(ui, &format!("Buy medkit ({med_price} CR)"), egui::vec2(168.0, 36.0)).clicked() {
                        if let Some(h) = session.active_hero_mut() {
                            h.credits -= med_price;
                            *h.inventory.entry(ResourceKey::Medkit).or_insert(0) += 1;
                        }
                        audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                        session.push_toast("Purchased 1 bacta medkit", false);
                    }
                });
            });

            ui.add_space(16.0);
            if secondary_button(ui, "Leave", egui::vec2(96.0, 32.0)).clicked() {
                session.npc_dialog = None;
                wstate.cursor_locked = true;
            }
        });
}
