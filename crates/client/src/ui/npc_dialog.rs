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
        .fixed_size(egui::vec2(600.0, 440.0))
        .frame(egui::Frame::NONE.fill(BG_PANEL).stroke(egui::Stroke::new(1.0, HAIRLINE_ACTIVE)).inner_margin(20.0).corner_radius(6.0))
        .show(ctx, |ui| {
            let credits = session.active_hero().map(|h| h.credits).unwrap_or(0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(format!("{} · Tier {}", dlg.npc.name, dlg.npc.tier)).font(font_display(20.0)).color(TEXT_PRIMARY));
                    ui.label(egui::RichText::new(format!("{} · {}", dlg.npc.title, dlg.settlement_name)).font(font_mono(11.5)).color(ACCENT_AMBER));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                    ui.label(egui::RichText::new(format!("{credits} CR")).font(font_mono(12.5)).color(ACCENT_AMBER_HI));
                });
            });
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Take what you need for the road. Every world has its own smiths and traders, and no job here is mandatory.").font(font_body(12.5)).color(TEXT_SECONDARY));
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                match dlg.npc.role {
                    SettlementNpcRole::Armorsmith => {
                        if primary_button(ui, "Open armor forge", egui::vec2(160.0, 34.0)).clicked() {
                            session.datapad_tab = DatapadTab::ArmorAndHelm;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    SettlementNpcRole::Weaponsmith => {
                        if primary_button(ui, "Open weapon forge", egui::vec2(160.0, 34.0)).clicked() {
                            session.datapad_tab = DatapadTab::WeaponForge;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    SettlementNpcRole::DroidEngineer => {
                        if primary_button(ui, "Open droid fab", egui::vec2(160.0, 34.0)).clicked() {
                            session.datapad_tab = DatapadTab::DroidFab;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    SettlementNpcRole::ShipDealer => {
                        if primary_button(ui, "Open starship dealership", egui::vec2(204.0, 34.0)).clicked() {
                            session.datapad_tab = DatapadTab::Shipyard;
                            session.shipyard_subtab = 0;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    SettlementNpcRole::ForceMaster => {
                        if primary_button(ui, "Meditate", egui::vec2(150.0, 34.0)).clicked() {
                            session.datapad_tab = DatapadTab::ForceTraining;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                    SettlementNpcRole::BountyHunter => {
                        let rumor_cost = 60u32;
                        ui.add_enabled_ui(credits >= rumor_cost, |ui| {
                            if primary_button(ui, &format!("Ask for Rim rumor ({rumor_cost} CR)"), egui::vec2(214.0, 34.0)).clicked() {
                                let cur_planet = session.current_planet;
                                let seed = (session.active_rumors.len() as u64 + 1) * 37 + (cur_planet as u64) * 19 + credits as u64;
                                let rumor = generate_rumor_intel(cur_planet, seed);
                                if let Some(h) = session.active_hero_mut() {
                                    h.credits = h.credits.saturating_sub(rumor_cost);
                                }
                                session.active_rumors.push(rumor.clone());
                                wstate.force_rebuild_planet = true;
                                session.save_local();
                                audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                                session.push_toast(format!("Intel: {}", rumor.headline), true);
                            }
                        });
                    }
                    _ => {
                        if primary_button(ui, "Browse contracts", egui::vec2(160.0, 34.0)).clicked() {
                            session.datapad_tab = DatapadTab::LoreAndMissions;
                            session.datapad_open = true;
                            session.npc_dialog = None;
                        }
                    }
                }
                let med_price = (40.0 * dlg.price_multiplier).round() as u32;
                let has_cr = session.active_hero().map(|h| h.credits >= med_price).unwrap_or(false);
                ui.add_enabled_ui(has_cr, |ui| {
                    if secondary_button(ui, &format!("Buy medkit ({med_price} CR)"), egui::vec2(168.0, 34.0)).clicked() {
                        if let Some(h) = session.active_hero_mut() {
                            h.credits -= med_price;
                            *h.inventory.entry(ResourceKey::Medkit).or_insert(0) += 1;
                        }
                        audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                        session.push_toast("Purchased 1 bacta medkit", false);
                    }
                });
            });

            ui.add_space(12.0);
            egui::ScrollArea::vertical().max_height(246.0).show(ui, |ui| {
                match dlg.npc.role {
                    SettlementNpcRole::Weaponsmith => {
                        ui.label(egui::RichText::new("Buy ready-made weapons").font(font_display(14.0)).color(TEXT_PRIMARY));
                        ui.add_space(4.0);
                        for wdef in VENDOR_WEAPONS {
                            let price = (wdef.cost_credits as f32 * dlg.price_multiplier).round() as u32;
                            egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(8.0).corner_radius(4.0).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(egui::RichText::new(wdef.name).font(font_display(13.0)).color(TEXT_PRIMARY));
                                    ui.label(egui::RichText::new(if wdef.kind == WeaponKind::Lightsaber { "Saber" } else { "Blaster" }).font(font_mono(10.0)).color(TEXT_MUTED));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.add_enabled_ui(credits >= price, |ui| {
                                            if secondary_button(ui, &format!("Buy {price} CR"), egui::vec2(110.0, 26.0)).clicked() {
                                                let arch = session.active_hero().map(|h| h.identity.archetype).unwrap_or(HeroArchetype::JediSurvivor);
                                                let tech = session.active_hero().map(|h| h.tech_level).unwrap_or(1);
                                                let parts = WeaponParts {
                                                    receiver_or_hilt: wdef.receiver_or_hilt.into(),
                                                    barrel_or_emitter: wdef.barrel_or_emitter.into(),
                                                    core_or_crystal: wdef.core_or_crystal.into(),
                                                    optic_or_lens: wdef.optic_or_lens.into(),
                                                };
                                                let (wep, _) = craft_weapon(wdef.kind, wdef.name, parts, tech, arch, Some(wdef.accent_color), dlg.npc.tier);
                                                if let Some(h) = session.active_hero_mut() {
                                                    h.credits -= price;
                                                    h.weapons.push(wep);
                                                    h.equipped_weapon_index = h.weapons.len() - 1;
                                                }
                                                session.save_local();
                                                audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
                                                session.push_toast(format!("Purchased & equipped {}", wdef.name), true);
                                            }
                                        });
                                    });
                                });
                            });
                            ui.add_space(4.0);
                        }
                    }
                    SettlementNpcRole::Armorsmith => {
                        ui.label(egui::RichText::new("Buy ready-made armor sets").font(font_display(14.0)).color(TEXT_PRIMARY));
                        ui.add_space(4.0);
                        for adef in VENDOR_ARMORS {
                            let price = (adef.cost_credits as f32 * dlg.price_multiplier).round() as u32;
                            egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(8.0).corner_radius(4.0).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.label(egui::RichText::new(adef.name).font(font_display(13.0)).color(TEXT_PRIMARY));
                                        let feats = adef.features.iter().map(|f| armor_feature_meta(*f).name).collect::<Vec<_>>().join(" · ");
                                        ui.label(egui::RichText::new(feats).font(font_mono(9.5)).color(TEXT_MUTED));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        ui.add_enabled_ui(credits >= price, |ui| {
                                            if secondary_button(ui, &format!("Buy {price} CR"), egui::vec2(110.0, 26.0)).clicked() {
                                                let arch = session.active_hero().map(|h| h.identity.archetype).unwrap_or(HeroArchetype::MandalorianHunter);
                                                let tech = session.active_hero().map(|h| h.tech_level).unwrap_or(1);
                                                let (armor, _) = craft_armor_with_features(
                                                    adef.name, adef.material, adef.primary, adef.accent, "",
                                                    adef.has_pauldrons, adef.has_cape, adef.cape_color,
                                                    adef.features, tech, arch, dlg.npc.tier,
                                                );
                                                let grants_jp = armor.features.contains(&ArmorFeature::JetpackThrusters);
                                                if let Some(h) = session.active_hero_mut() {
                                                    h.credits -= price;
                                                    h.max_hp += armor.shield_bonus;
                                                    h.hp = h.max_hp;
                                                    if grants_jp { h.has_jetpack = true; }
                                                    h.equipped_armor_id = Some(armor.id.clone());
                                                    h.armors.push(armor);
                                                }
                                                session.save_local();
                                                audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
                                                session.push_toast(format!("Purchased & equipped {}", adef.name), true);
                                            }
                                        });
                                    });
                                });
                            });
                            ui.add_space(4.0);
                        }
                    }
                    SettlementNpcRole::BountyHunter => {
                        let cur_planet = session.current_planet;
                        if let Some(h) = session.active_hero_mut() {
                            if !h.active_bounties.iter().any(|b| b.planet_id == cur_planet) {
                                let fresh = generate_bounty_contracts(cur_planet, 101 + (cur_planet as u64) * 31 + h.bounty_rep as u64);
                                h.active_bounties.extend(fresh);
                            }
                        }
                        ui.label(egui::RichText::new("Guild bounty contracts").font(font_display(14.0)).color(TEXT_PRIMARY));
                        ui.add_space(4.0);
                        let contracts: Vec<BountyContract> = session.active_hero().map(|h| {
                            h.active_bounties.iter().filter(|b| b.planet_id == cur_planet).cloned().collect()
                        }).unwrap_or_default();
                        for b in contracts {
                            egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, if b.completed { SEM_VITAL } else if b.accepted { ACCENT_AMBER } else { HAIRLINE })).inner_margin(8.0).corner_radius(4.0).show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        let mode = if b.is_airborne_ship { "Air intercept" } else { "Ground hunt" };
                                        ui.label(egui::RichText::new(format!("{} — {}", b.target_name, b.target_title)).font(font_display(13.0)).color(TEXT_PRIMARY));
                                        ui.label(egui::RichText::new(format!("{mode} · {} · +{} CR · +{} Beskar", b.sector_hint, b.reward_credits, b.reward_beskar)).font(font_mono(10.0)).color(TEXT_MUTED));
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if b.completed {
                                            ui.label(egui::RichText::new("Completed").font(font_mono(10.5)).color(SEM_VITAL));
                                        } else if b.accepted {
                                            ui.label(egui::RichText::new("Accepted").font(font_mono(10.5)).color(ACCENT_AMBER_HI));
                                        } else if secondary_button(ui, "Accept", egui::vec2(82.0, 26.0)).clicked() {
                                            if let Some(h) = session.active_hero_mut() {
                                                if let Some(bm) = h.active_bounties.iter_mut().find(|x| x.id == b.id) {
                                                    bm.accepted = true;
                                                }
                                            }
                                            session.save_local();
                                            audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                                            session.push_toast(format!("Contract accepted: {}", b.target_name), true);
                                        }
                                    });
                                });
                            });
                            ui.add_space(4.0);
                        }
                        if !session.active_rumors.is_empty() {
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("Active rumors & ship sightings").font(font_display(13.5)).color(ACCENT_AMBER));
                            for r in &session.active_rumors {
                                ui.label(egui::RichText::new(format!("{} — {}", r.headline, r.description)).font(font_body(11.5)).color(TEXT_SECONDARY));
                            }
                        }
                    }
                    _ => {}
                }
            });

            ui.add_space(10.0);
            if secondary_button(ui, "Leave", egui::vec2(96.0, 32.0)).clicked() {
                session.npc_dialog = None;
                wstate.cursor_locked = true;
            }
        });
}
