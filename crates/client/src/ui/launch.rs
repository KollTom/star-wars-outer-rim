use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use starwars_shared::*;

use crate::audio::{AudioEngine, SfxKind};
use crate::net::{NetCommand, NetworkBridge};
use crate::state::{AppMode, GameSession};
use crate::ui::icons::{draw_icon, IconKind};
use crate::ui::*;
use crate::util::hex_to_egui;

pub fn render_launch_ui(
    mut contexts: EguiContexts,
    ui_assets: Res<UiAssets>,
    mut session: ResMut<GameSession>,
    net: Res<NetworkBridge>,
    audio: Res<AudioEngine>,
    mut next_mode: ResMut<NextState<AppMode>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return };

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE.fill(BG_DEEP))
        .show(ctx, |ui| {
            let full = ui.max_rect();
            let painter = ui.painter();

            // 1. Edge-to-edge bespoke painted Star Wars Outer Rim spaceport hero scene
            if let Some(tex) = &ui_assets.hero_tex {
                painter.image(
                    tex.id(),
                    full,
                    egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    egui::Color32::WHITE,
                );
            }

            // Soft left-side atmospheric fade so typography sits on calm #0c0e11 space
            let fade_rect = egui::Rect::from_min_max(full.min, egui::pos2(full.left() + full.width() * 0.56, full.bottom()));
            let steps = 16;
            for i in 0..steps {
                let t0 = i as f32 / steps as f32;
                let t1 = (i + 1) as f32 / steps as f32;
                let alpha = ((1.0 - t0).powf(1.35) * 246.0) as u8;
                let r = egui::Rect::from_min_max(
                    egui::pos2(fade_rect.left() + fade_rect.width() * t0, fade_rect.top()),
                    egui::pos2(fade_rect.left() + fade_rect.width() * t1 + 1.0, fade_rect.bottom()),
                );
                painter.rect_filled(r, 0.0, egui::Color32::from_rgba_unmultiplied(12, 14, 17, alpha));
            }

            // 2. Left-aligned quiet Star Wars header + Hangar controls (max width 472px)
            let content_rect = egui::Rect::from_min_size(
                egui::pos2(full.left() + 44.0, full.top() + 32.0),
                egui::vec2(472.0_f32.min(full.width() - 88.0), full.height() - 56.0),
            );

            ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
                ui.vertical(|ui| {
                    // Wordmark + Brass signature bar
                    ui.horizontal(|ui| {
                        let (bar, _) = ui.allocate_exact_size(egui::vec2(3.0, 16.0), egui::Sense::hover());
                        ui.painter().rect_filled(bar, 0.0, ACCENT_AMBER);
                        ui.label(
                            egui::RichText::new("Galactic Sandbox · v3.0")
                                .font(font_mono(12.0))
                                .color(TEXT_SECONDARY),
                        );
                    });
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("Star Wars: Outer Rim")
                            .font(font_display(42.0))
                            .color(TEXT_PRIMARY),
                    );
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Open-world frontier life across eight worlds. Build ships, forge lightsabers, train the Force, and play solo or with friends.")
                            .font(font_body(14.5))
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(18.0);

                    // Primary & Secondary Hero Actions
                    let has_hero = session.active_hero().is_some();
                    ui.horizontal(|ui| {
                        let play_lbl = if has_hero { "Enter the Rim" } else { "Create your hero" };
                        if primary_button(ui, play_lbl, egui::vec2(176.0, 42.0)).clicked() {
                            audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                            if has_hero {
                                if let Some(h) = session.active_hero() {
                                    session.current_planet = h.planet_id;
                                }
                                session.crawl_time = 0.0;
                                if session.online_mode {
                                    if let (Some(tok), Some(h)) = (session.save.auth_token.clone(), session.active_hero().cloned()) {
                                        net.send(NetCommand::ConnectWs {
                                            url: session.save.server_url.clone(),
                                            token: tok,
                                            hero_id: h.id,
                                            planet_id: h.planet_id,
                                        });
                                    }
                                }
                                next_mode.set(AppMode::OpeningCrawl);
                            } else {
                                session.creator_open = true;
                            }
                        }
                        if has_hero && secondary_button(ui, "New hero", egui::vec2(124.0, 42.0)).clicked() {
                            session.creator_open = true;
                        }
                    });

                    ui.add_space(20.0);

                    // Saved Heroes Hangar Panel
                    let hangar_rect = ui.available_rect_before_wrap();
                    let panel_h = 204.0;
                    let hrect = egui::Rect::from_min_size(hangar_rect.min, egui::vec2(hangar_rect.width(), panel_h));
                    draw_chamfered_panel(ui.painter(), hrect, 12.0, BG_HUD, HAIRLINE_ACTIVE, false);

                    ui.scope_builder(egui::UiBuilder::new().max_rect(hrect.shrink(16.0)), |ui| {
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("Saved heroes").font(font_display(15.0)).color(TEXT_PRIMARY));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(format!("{}/8 slots", session.save.heroes.len())).font(font_mono(11.5)).color(TEXT_MUTED));
                            });
                        });
                        ui.add_space(8.0);

                        if session.save.heroes.is_empty() {
                            ui.add_space(16.0);
                            ui.label(egui::RichText::new("No heroes saved yet. Create a hero to begin your story.").font(font_body(13.5)).color(TEXT_MUTED));
                        } else {
                            let mut select_id = None;
                            egui::ScrollArea::vertical().max_height(136.0).show(ui, |ui| {
                                for h in &session.save.heroes {
                                    let is_sel = session.active_hero_id.as_deref() == Some(&h.id);
                                    let arch = archetype_def(h.identity.archetype);
                                    let pdef = planet_def(h.planet_id);
                                    let row_size = egui::vec2(ui.available_width(), 44.0);
                                    let (rr, resp) = ui.allocate_exact_size(row_size, egui::Sense::click());
                                    let bg = if is_sel { BG_RAISED } else if resp.hovered() { BG_CARD } else { egui::Color32::TRANSPARENT };
                                    draw_chamfered_panel(ui.painter(), rr, 6.0, bg, if is_sel { HAIRLINE_ACTIVE } else { HAIRLINE }, is_sel);

                                    let icon_col = if is_sel { ACCENT_AMBER } else { hex_to_egui(arch.accent_hex, 210) };
                                    draw_icon(ui.painter(), egui::pos2(rr.left() + 20.0, rr.center().y), IconKind::User, icon_col);
                                    ui.painter().text(
                                        egui::pos2(rr.left() + 38.0, rr.top() + 13.0),
                                        egui::Align2::LEFT_CENTER,
                                        &h.identity.name,
                                        font_display(14.0),
                                        TEXT_PRIMARY,
                                    );
                                    ui.painter().text(
                                        egui::pos2(rr.left() + 38.0, rr.top() + 30.0),
                                        egui::Align2::LEFT_CENTER,
                                        format!("{} · {}", arch.name, pdef.name),
                                        font_body(12.0),
                                        TEXT_SECONDARY,
                                    );
                                    ui.painter().text(
                                        egui::pos2(rr.right() - 12.0, rr.center().y),
                                        egui::Align2::RIGHT_CENTER,
                                        format!("Lv {} · {} CR", h.level, h.credits),
                                        font_mono(11.5),
                                        TEXT_MUTED,
                                    );
                                    if resp.clicked() {
                                        select_id = Some(h.id.clone());
                                    }
                                    ui.add_space(4.0);
                                }
                            });
                            if let Some(id) = select_id {
                                session.active_hero_id = Some(id);
                                audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                            }
                        }
                    });

                    // Quiet Server IP & Cloud Sync Strip (anchored deterministically beneath Saved heroes)
                    let srect = egui::Rect::from_min_size(
                        egui::pos2(hrect.left(), hrect.bottom() + 16.0),
                        egui::vec2(content_rect.width(), 124.0),
                    );
                    draw_chamfered_panel(ui.painter(), srect, 12.0, BG_HUD, HAIRLINE, false);
                    ui.scope_builder(egui::UiBuilder::new().max_rect(srect.shrink(14.0)), |ui| {
                        ui.horizontal(|ui| {
                            let dot_col = if session.online_mode { SEM_VITAL } else { TEXT_MUTED };
                            let (dr, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                            ui.painter().circle_filled(dr.center(), 3.5, dot_col);
                            ui.label(egui::RichText::new("Dedicated server").font(font_display(13.5)).color(TEXT_PRIMARY));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(egui::RichText::new(&session.server_status).font(font_mono(11.0)).color(TEXT_SECONDARY));
                            });
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut session.save.server_url).hint_text("127.0.0.1:3001").desired_width(316.0));
                            if secondary_button(ui, "Connect", egui::vec2(104.0, 26.0)).clicked() {
                                net.send(NetCommand::PingServer { url: session.save.server_url.clone() });
                                session.save_local();
                            }
                        });
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.add(egui::TextEdit::singleline(&mut session.login_user).hint_text("Pilot ID").desired_width(142.0));
                            ui.add(egui::TextEdit::singleline(&mut session.login_pass).password(true).hint_text("Passcode").desired_width(130.0));
                            if secondary_button(ui, "Sign in", egui::vec2(72.0, 26.0)).clicked() {
                                session.auth_loading = true;
                                net.send(NetCommand::Login {
                                    url: session.save.server_url.clone(),
                                    username: session.login_user.clone(),
                                    password: session.login_pass.clone(),
                                });
                            }
                            if secondary_button(ui, "Register", egui::vec2(76.0, 26.0)).clicked() {
                                session.auth_loading = true;
                                net.send(NetCommand::Register {
                                    url: session.save.server_url.clone(),
                                    username: session.login_user.clone(),
                                    password: session.login_pass.clone(),
                                });
                            }
                        });
                        if let Some(err) = &session.auth_error {
                            ui.label(egui::RichText::new(err).font(font_body(11.5)).color(SEM_THREAT));
                        }
                    });
                });
            });
        });

    // Hero Creator Modal (Clean unslopped modal)
    if session.creator_open {
        egui::Window::new("Create hero")
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
            .fixed_size(egui::vec2(680.0, 500.0))
            .frame(egui::Frame::window(&ctx.style()).fill(BG_PANEL).stroke(egui::Stroke::new(1.0, HAIRLINE_ACTIVE)).inner_margin(20.0))
            .show(ctx, |ui| {
                ui.label(egui::RichText::new("Identity is locked permanently after creation. Each hero keeps separate gear, ship, and progression.").font(font_body(12.5)).color(TEXT_MUTED));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Hero name").font(font_body(13.0)).color(TEXT_SECONDARY));
                    ui.add(egui::TextEdit::singleline(&mut session.draft_hero_name).desired_width(240.0));
                });
                ui.add_space(12.0);
                ui.label(egui::RichText::new("Archetype").font(font_display(13.5)).color(TEXT_PRIMARY));
                ui.horizontal_wrapped(|ui| {
                    for arch in ARCHETYPES {
                        let sel = session.draft_archetype == arch.id;
                        if ui.selectable_label(sel, arch.name).clicked() {
                            session.draft_archetype = arch.id;
                            session.draft_primary = arch.accent_hex.to_string();
                        }
                    }
                });
                let adef = archetype_def(session.draft_archetype);
                ui.add_space(6.0);
                egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(12.0).corner_radius(4.0).show(ui, |ui| {
                    ui.label(egui::RichText::new(adef.subtitle).font(font_display(13.5)).color(ACCENT_AMBER));
                    ui.label(egui::RichText::new(adef.origin_story).font(font_body(12.5)).color(TEXT_SECONDARY));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new(format!("Starter kit: {}", adef.starting_gear_summary)).font(font_mono(11.0)).color(TEXT_MUTED));
                });

                ui.add_space(12.0);
                ui.label(egui::RichText::new("Species").font(font_display(13.5)).color(TEXT_PRIMARY));
                ui.horizontal_wrapped(|ui| {
                    for sp in SPECIES {
                        let sel = session.draft_species == sp.id;
                        if ui.selectable_label(sel, sp.name).clicked() {
                            session.draft_species = sp.id;
                        }
                    }
                });

                ui.add_space(12.0);
                ui.label(egui::RichText::new("Starting Kyber crystal").font(font_display(13.5)).color(TEXT_PRIMARY));
                ui.horizontal(|ui| {
                    for (label, hex) in [("Azure", "#38c6ff"), ("Emerald", "#4ae880"), ("Gold", "#f5bd3a"), ("Amethyst", "#a96dff"), ("Silver", "#eef6fc"), ("Crimson", "#e03a3e")] {
                        let sel = session.draft_crystal == hex;
                        let btn = egui::Button::new(egui::RichText::new(label).font(font_body(12.0)).color(TEXT_PRIMARY))
                            .fill(if sel { BG_RAISED } else { BG_CARD })
                            .stroke(egui::Stroke::new(1.0, if sel { hex_to_egui(hex, 255) } else { HAIRLINE }));
                        if ui.add(btn).clicked() {
                            session.draft_crystal = hex.to_string();
                        }
                    }
                });

                ui.add_space(20.0);
                ui.horizontal(|ui| {
                    if primary_button(ui, "Confirm hero", egui::vec2(160.0, 38.0)).clicked() {
                        let hero = create_new_hero(
                            session.save.account_id.as_deref().unwrap_or("offline"),
                            &session.draft_hero_name,
                            session.draft_archetype,
                            session.draft_species,
                            Some(&session.draft_primary),
                            Some(&session.draft_secondary),
                            None,
                            Some(&session.draft_crystal),
                        );
                        session.active_hero_id = Some(hero.id.clone());
                        session.current_planet = hero.planet_id;
                        session.save.heroes.push(hero.clone());
                        session.creator_open = false;
                        session.save_local();
                        if session.online_mode {
                            if let Some(tok) = session.save.auth_token.clone() {
                                net.send(NetCommand::CreateHero {
                                    url: session.save.server_url.clone(),
                                    token: tok,
                                    req: CreateHeroRequest {
                                        name: hero.identity.name,
                                        archetype: hero.identity.archetype,
                                        species: hero.identity.species,
                                        primary_color: Some(hero.identity.primary_color),
                                        secondary_color: Some(hero.identity.secondary_color),
                                        skin_color: Some(hero.identity.skin_color),
                                        saber_crystal_color: Some(session.draft_crystal.clone()),
                                    },
                                });
                            }
                        }
                        audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
                    }
                    if secondary_button(ui, "Cancel", egui::vec2(96.0, 38.0)).clicked() {
                        session.creator_open = false;
                    }
                });
            });
    }
}
