use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use rand::Rng;

use crate::audio::{AudioEngine, SfxKind};
use crate::state::GameSession;
use crate::ui::*;
use crate::world::WorldState;

#[derive(Clone, Debug, Default)]
pub struct SabaccState {
    pub active: bool,
    pub wager: u32,
    pub player_hand: Vec<i32>,
    pub house_hand: Vec<i32>,
    pub round: u8,
    pub status: String,
    pub finished: bool,
}

pub fn render_sabacc_modal(
    mut contexts: EguiContexts,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    audio: Res<AudioEngine>,
) {
    if !session.sabacc.active {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };
    let credits = session.active_hero().map(|h| h.credits).unwrap_or(0);

    egui::Window::new("Corellian Sabacc")
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(egui::vec2(620.0, 420.0))
        .frame(egui::Frame::NONE.fill(BG_PANEL).stroke(egui::Stroke::new(1.0, HAIRLINE_ACTIVE)).inner_margin(24.0).corner_radius(6.0))
        .show(ctx, |ui| {
            let full = ui.max_rect();
            draw_chamfered_panel(ui.painter(), full.expand(24.0), 14.0, BG_PANEL, HAIRLINE_ACTIVE, true);

            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("Corellian Sabacc Holo-Table").font(font_display(22.0)).color(TEXT_PRIMARY));
                    ui.label(egui::RichText::new("Closest hand total to 0 wins. Exact 0 is Pure Sabacc (double payout).").font(font_body(12.5)).color(TEXT_SECONDARY));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.label(egui::RichText::new(format!("{credits} CR")).font(font_mono(13.0)).color(ACCENT_AMBER_HI));
                });
            });
            ui.add_space(12.0);

            if session.sabacc.player_hand.is_empty() {
                ui.label(egui::RichText::new("Select wager").font(font_display(14.0)).color(TEXT_PRIMARY));
                ui.horizontal(|ui| {
                    for w in [25u32, 100, 250] {
                        let sel = session.sabacc.wager == w;
                        if ui.selectable_label(sel, format!("{w} CR")).clicked() {
                            session.sabacc.wager = w;
                        }
                    }
                });
                ui.add_space(18.0);
                let wager = session.sabacc.wager;
                ui.add_enabled_ui(credits >= wager, |ui| {
                    if primary_button(ui, "Deal hand", egui::vec2(160.0, 38.0)).clicked() {
                        let mut rng = rand::thread_rng();
                        let draw = |r: &mut rand::rngs::ThreadRng| {
                            let mut v = r.gen_range(-10..=10);
                            if v == 0 { v = 1; }
                            v
                        };
                        session.sabacc.player_hand = vec![draw(&mut rng), draw(&mut rng)];
                        session.sabacc.house_hand = vec![draw(&mut rng), draw(&mut rng)];
                        session.sabacc.round = 1;
                        session.sabacc.finished = false;
                        session.sabacc.status = "Round 1 — Draw a card, swap risk, or stand.".into();
                        audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                    }
                });
            } else {
                let p_sum: i32 = session.sabacc.player_hand.iter().sum();
                let h_sum: i32 = session.sabacc.house_hand.iter().sum();

                ui.label(egui::RichText::new("House hand").font(font_mono(11.0)).color(TEXT_MUTED));
                ui.horizontal(|ui| {
                    for (i, v) in session.sabacc.house_hand.iter().enumerate() {
                        let show = session.sabacc.finished || i == 0;
                        let txt = if show { format!("{v:+}") } else { "?".into() };
                        egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(egui::Margin::symmetric(18, 12)).corner_radius(4.0).show(ui, |ui| {
                            ui.label(egui::RichText::new(txt).font(font_display(22.0)).color(TEXT_SECONDARY));
                        });
                    }
                    if session.sabacc.finished {
                        ui.label(egui::RichText::new(format!("Total {h_sum:+}")).font(font_mono(12.5)).color(TEXT_SECONDARY));
                    }
                });

                ui.add_space(16.0);
                ui.label(egui::RichText::new("Your hand").font(font_mono(11.0)).color(ACCENT_AMBER));
                ui.horizontal(|ui| {
                    for v in &session.sabacc.player_hand {
                        let col = if *v < 0 { SEM_THREAT } else { SEM_FORCE };
                        egui::Frame::NONE.fill(BG_RAISED).stroke(egui::Stroke::new(1.2, ACCENT_AMBER)).inner_margin(egui::Margin::symmetric(18, 14)).corner_radius(4.0).show(ui, |ui| {
                            ui.label(egui::RichText::new(format!("{v:+}")).font(font_display(24.0)).color(col));
                        });
                    }
                    ui.label(egui::RichText::new(format!("Total {p_sum:+}")).font(font_mono(14.0)).color(if p_sum == 0 { ACCENT_AMBER_HI } else { TEXT_PRIMARY }));
                });

                ui.add_space(14.0);
                ui.label(egui::RichText::new(&session.sabacc.status).font(font_body(13.0)).color(TEXT_SECONDARY));
                ui.add_space(14.0);

                if !session.sabacc.finished {
                    ui.horizontal(|ui| {
                        if secondary_button(ui, "Draw card", egui::vec2(126.0, 36.0)).clicked() {
                            let mut rng = rand::thread_rng();
                            let v = rng.gen_range(-8..=8);
                            session.sabacc.player_hand.push(if v == 0 { -1 } else { v });
                            session.sabacc.round += 1;
                            if rng.gen_bool(0.28) {
                                let shift = rng.gen_range(-3..=3);
                                if let Some(first) = session.sabacc.player_hand.get_mut(0) {
                                    *first = (*first + shift).clamp(-10, 10);
                                }
                                session.sabacc.status = format!("Sabacc Shift! First card drifted {shift:+}.");
                            } else {
                                session.sabacc.status = format!("Round {} — Choose your next move.", session.sabacc.round);
                            }
                            audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                        }
                        if primary_button(ui, "Stand & reveal", egui::vec2(148.0, 36.0)).clicked() {
                            let p_abs = p_sum.abs();
                            let h_abs = h_sum.abs();
                            let wager = session.sabacc.wager;
                            let won = p_abs < h_abs || (p_abs == h_abs && p_sum >= 0);
                            if won {
                                let payout = if p_sum == 0 { wager * 2 } else { wager };
                                if let Some(h) = session.active_hero_mut() {
                                    h.credits += payout;
                                }
                                session.sabacc.status = if p_sum == 0 {
                                    format!("Pure Sabacc! Won +{payout} CR.")
                                } else {
                                    format!("You won +{payout} CR.")
                                };
                                audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
                            } else {
                                if let Some(h) = session.active_hero_mut() {
                                    h.credits = h.credits.saturating_sub(wager);
                                }
                                session.sabacc.status = format!("House wins ({h_sum:+} vs {p_sum:+}). Lost {wager} CR.");
                                audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                            }
                            session.sabacc.finished = true;
                            session.save_local();
                        }
                    });
                } else if primary_button(ui, "Play again", egui::vec2(140.0, 36.0)).clicked() {
                    session.sabacc.player_hand.clear();
                    session.sabacc.house_hand.clear();
                    session.sabacc.finished = false;
                }
            }

            ui.add_space(16.0);
            if secondary_button(ui, "Leave table", egui::vec2(120.0, 32.0)).clicked() {
                session.sabacc.active = false;
                wstate.cursor_locked = true;
            }
        });
}
