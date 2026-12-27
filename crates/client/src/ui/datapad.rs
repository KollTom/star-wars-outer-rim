use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use starwars_shared::*;

use crate::audio::{AudioEngine, SfxKind};
use crate::net::NetworkBridge;
use crate::state::{recalc_levels, AppMode, AriaMessage, DatapadTab, GameSession};
use crate::ui::icons::{draw_icon, IconKind};
use crate::ui::*;
use crate::util::hex_to_egui;
use crate::world::{EnemyEntity, WorldState};

pub fn render_datapad(
    mut contexts: EguiContexts,
    ui_assets: Res<UiAssets>,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    net: Res<NetworkBridge>,
    audio: Res<AudioEngine>,
    mut next_mode: ResMut<NextState<AppMode>>,
    enemy_q: Query<(&Transform, &EnemyEntity)>,
) {
    if !session.datapad_open {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else { return };

    let screen = ctx.screen_rect();
    let pad_size = egui::vec2((screen.width() - 96.0).clamp(760.0, 1120.0), (screen.height() - 96.0).clamp(500.0, 680.0));
    let mut keep_open = session.datapad_open;

    egui::Window::new("Command datapad")
        .open(&mut keep_open)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
        .fixed_size(pad_size)
        .frame(egui::Frame::NONE.fill(BG_PANEL).stroke(egui::Stroke::new(1.0, HAIRLINE_ACTIVE)).corner_radius(6.0))
        .show(ctx, |ui| {
            let full = ui.max_rect();
            draw_chamfered_panel(ui.painter(), full, 14.0, BG_PANEL, HAIRLINE_ACTIVE, false);

            let rail_w = 228.0;
            let rail_rect = egui::Rect::from_min_size(full.min, egui::vec2(rail_w, full.height()));
            ui.painter().rect_filled(rail_rect, 0.0, BG_DEEP);
            ui.painter().line_segment([egui::pos2(rail_rect.right(), rail_rect.top()), egui::pos2(rail_rect.right(), rail_rect.bottom())], egui::Stroke::new(1.0, HAIRLINE));

            // Left Navigation Rail
            ui.scope_builder(egui::UiBuilder::new().max_rect(rail_rect.shrink(16.0)), |ui| {
                ui.label(egui::RichText::new("Command datapad").font(font_display(17.0)).color(TEXT_PRIMARY));
                let credits = session.active_hero().map(|h| h.credits).unwrap_or(0);
                ui.label(egui::RichText::new(format!("{credits} CR available")).font(font_mono(11.0)).color(TEXT_MUTED));
                ui.add_space(16.0);

                let nav_items = [
                    (DatapadTab::WeaponForge, "Weapon forge", IconKind::Weapon),
                    (DatapadTab::ArmorAndHelm, "Armor and visor", IconKind::Shield),
                    (DatapadTab::DroidFab, "Droid fabricator", IconKind::Droid),
                    (DatapadTab::Shipyard, "Shipyard bay", IconKind::Ship),
                    (DatapadTab::GalaxyMap, "Galaxy map", IconKind::Galaxy),
                    (DatapadTab::SectorMap, "Sector map", IconKind::Map),
                    (DatapadTab::ForceTraining, "Force training", IconKind::Force),
                    (DatapadTab::AriaIntel, "A.R.I.A.-7 intel", IconKind::Intel),
                    (DatapadTab::HoloPhone, "Holo-phone comms", IconKind::Comms),
                    (DatapadTab::LoreAndMissions, "Lore and missions", IconKind::Lore),
                ];

                for (tab, label, icon) in nav_items {
                    let active = session.datapad_tab == tab;
                    let (rr, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), egui::Sense::click());
                    let bg = if active { BG_RAISED } else if resp.hovered() { BG_CARD } else { egui::Color32::TRANSPARENT };
                    draw_chamfered_panel(ui.painter(), rr, 5.0, bg, if active { HAIRLINE_ACTIVE } else { egui::Color32::TRANSPARENT }, active);
                    draw_icon(ui.painter(), egui::pos2(rr.left() + 18.0, rr.center().y), icon, if active { ACCENT_AMBER_HI } else { TEXT_SECONDARY });
                    ui.painter().text(
                        egui::pos2(rr.left() + 36.0, rr.center().y),
                        egui::Align2::LEFT_CENTER,
                        label,
                        font_body(13.5),
                        if active { TEXT_PRIMARY } else { TEXT_SECONDARY },
                    );
                    if resp.clicked() {
                        session.datapad_tab = tab;
                        audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                    }
                    ui.add_space(4.0);
                }

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    if secondary_button(ui, "Close [Tab]", egui::vec2(ui.available_width(), 34.0)).clicked() {
                        session.datapad_open = false;
                        wstate.cursor_locked = true;
                    }
                });
            });

            // Main Content Pane
            let body_rect = egui::Rect::from_min_max(egui::pos2(rail_rect.right() + 24.0, full.top() + 20.0), egui::pos2(full.right() - 24.0, full.bottom() - 20.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(body_rect), |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    match session.datapad_tab {
                        DatapadTab::WeaponForge => draw_weapon_forge(ui, &mut session, &audio),
                        DatapadTab::ArmorAndHelm => draw_armor_forge(ui, &mut session, &audio),
                        DatapadTab::DroidFab => draw_droid_fab(ui, &mut session, &audio),
                        DatapadTab::Shipyard => draw_shipyard(ui, &mut session, &mut wstate, &audio),
                        DatapadTab::GalaxyMap => draw_galaxy_map(ui, &ui_assets, &mut session, &audio, &mut next_mode),
                        DatapadTab::SectorMap => draw_sector_map(ui, &session, &enemy_q),
                        DatapadTab::ForceTraining => draw_force_training(ui, &mut session, &audio),
                        DatapadTab::AriaIntel => draw_aria_intel(ui, &mut session),
                        DatapadTab::HoloPhone => draw_holo_phone(ui, &mut session, &net),
                        DatapadTab::LoreAndMissions => draw_lore_and_missions(ui, &mut session),
                    }
                });
            });
        });

    if !keep_open {
        session.datapad_open = false;
        wstate.cursor_locked = true;
    }
}

fn draw_resource_strip(ui: &mut egui::Ui, inv: &InventoryMap) {
    ui.horizontal_wrapped(|ui| {
        for r in RESOURCE_META {
            let amt = inv_get(inv, r.key);
            ui.label(egui::RichText::new(format!("{} {}", r.short, amt)).font(font_mono(11.0)).color(if amt > 0 { TEXT_SECONDARY } else { TEXT_MUTED }));
        }
    });
}

fn format_cost(cost: &InventoryMap) -> String {
    cost.iter().map(|(k, v)| format!("{} {}", v, resource_meta(*k).short)).collect::<Vec<_>>().join("  ·  ")
}

fn draw_weapon_forge(ui: &mut egui::Ui, session: &mut GameSession, audio: &AudioEngine) {
    ui.label(egui::RichText::new("Weapon forge").font(font_display(24.0)).color(TEXT_PRIMARY));
    ui.label(egui::RichText::new("Design modular lightsabers and blasters. Higher Tech Level reduces resource costs and raises output.").font(font_body(13.0)).color(TEXT_SECONDARY));
    ui.add_space(12.0);
    if let Some(h) = session.active_hero() {
        draw_resource_strip(ui, &h.inventory);
    }
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        if ui.selectable_label(session.craft_kind == WeaponKind::Lightsaber, "Lightsaber").clicked() {
            session.craft_kind = WeaponKind::Lightsaber;
            session.craft_p1 = 0; session.craft_p2 = 0; session.craft_p3 = 0; session.craft_p4 = 0;
        }
        if ui.selectable_label(session.craft_kind == WeaponKind::Blaster, "Blaster").clicked() {
            session.craft_kind = WeaponKind::Blaster;
            session.craft_p1 = 0; session.craft_p2 = 0; session.craft_p3 = 0; session.craft_p4 = 0;
        }
        ui.add_space(12.0);
        ui.label(egui::RichText::new("Name").font(font_body(13.0)).color(TEXT_SECONDARY));
        ui.add(egui::TextEdit::singleline(&mut session.craft_name).desired_width(220.0));
    });
    ui.add_space(12.0);

    let pool = if session.craft_kind == WeaponKind::Lightsaber { SABER_PARTS } else { BLASTER_PARTS };
    let slots = if session.craft_kind == WeaponKind::Lightsaber {
        [
            ("Hilt", WeaponPartSlot::Hilt),
            ("Emitter", WeaponPartSlot::Emitter),
            ("Kyber crystal", WeaponPartSlot::Crystal),
            ("Focusing lens", WeaponPartSlot::Lens),
        ]
    } else {
        [
            ("Receiver", WeaponPartSlot::Receiver),
            ("Barrel", WeaponPartSlot::Barrel),
            ("Power cell", WeaponPartSlot::Core),
            ("Optic", WeaponPartSlot::Optic),
        ]
    };

    let mut chosen_ids = [String::new(), String::new(), String::new(), String::new()];
    let mut idxs = [&mut session.craft_p1, &mut session.craft_p2, &mut session.craft_p3, &mut session.craft_p4];

    for i in 0..4 {
        let opts: Vec<&WeaponPartOption> = pool.iter().filter(|p| p.slot == slots[i].1).collect();
        let idx = (*idxs[i]).min(opts.len().saturating_sub(1));
        *idxs[i] = idx;
        chosen_ids[i] = opts[idx].id.to_string();
        ui.horizontal_wrapped(|ui| {
            ui.allocate_ui(egui::vec2(120.0, 24.0), |ui| {
                ui.label(egui::RichText::new(slots[i].0).font(font_body(13.0)).color(TEXT_SECONDARY));
            });
            for (oi, opt) in opts.iter().enumerate() {
                if ui.selectable_label(idx == oi, opt.name).clicked() {
                    *idxs[i] = oi;
                }
            }
        });
        ui.add_space(4.0);
    }

    ui.add_space(12.0);
    let Some(hero) = session.active_hero().cloned() else { return };
    let parts = WeaponParts {
        receiver_or_hilt: chosen_ids[0].clone(),
        barrel_or_emitter: chosen_ids[1].clone(),
        core_or_crystal: chosen_ids[2].clone(),
        optic_or_lens: chosen_ids[3].clone(),
    };
    let (preview, cost) = craft_weapon(session.craft_kind, &session.craft_name, parts.clone(), hero.tech_level, hero.identity.archetype, None, 2);

    egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(16.0).corner_radius(4.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(format!("Damage  {}", preview.stats.damage)).font(font_mono(12.5)).color(TEXT_PRIMARY));
            ui.label(egui::RichText::new(format!("Rate  {:.1}/s", preview.stats.fire_rate)).font(font_mono(12.5)).color(TEXT_SECONDARY));
            ui.label(egui::RichText::new(format!("Crit  {:.2}x", preview.stats.crit_multiplier)).font(font_mono(12.5)).color(TEXT_SECONDARY));
            ui.label(egui::RichText::new(format!("Range  {:.0}m", preview.stats.range)).font(font_mono(12.5)).color(TEXT_SECONDARY));
        });
        ui.add_space(6.0);
        ui.label(egui::RichText::new(format!("Cost: {}", format_cost(&cost))).font(font_mono(11.5)).color(ACCENT_AMBER_HI));
    });

    ui.add_space(12.0);
    let can_afford = has_resources(&hero.inventory, &cost);
    ui.add_enabled_ui(can_afford, |ui| {
        if primary_button(ui, "Forge weapon", egui::vec2(170.0, 38.0)).clicked() {
            if let Some(hm) = session.active_hero_mut() {
                spend_resources(&mut hm.inventory, &cost);
                hm.weapons.push(preview.clone());
                hm.equipped_weapon_index = hm.weapons.len() - 1;
                hm.tech_xp += 65;
                hm.stats.weapons_crafted += 1;
                recalc_levels(hm);
            }
            session.record_mission_progress(MissionGoalType::Craft, 1);
            session.save_local();
            audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
            session.push_toast(format!("Forged {}", preview.name), true);
        }
    });

    ui.add_space(20.0);
    ui.label(egui::RichText::new("Armory").font(font_display(15.0)).color(TEXT_PRIMARY));
    ui.add_space(6.0);
    let mut equip_idx = None;
    for (i, w) in hero.weapons.iter().enumerate() {
        ui.horizontal(|ui| {
            let eq = i == hero.equipped_weapon_index;
            ui.label(egui::RichText::new(&w.name).font(font_body(13.0)).color(if eq { ACCENT_AMBER_HI } else { TEXT_PRIMARY }));
            ui.label(egui::RichText::new(format!("{} DMG", w.stats.damage)).font(font_mono(11.0)).color(TEXT_MUTED));
            if !eq && secondary_button(ui, "Equip", egui::vec2(64.0, 24.0)).clicked() {
                equip_idx = Some(i);
            }
        });
    }
    if let Some(i) = equip_idx {
        if let Some(hm) = session.active_hero_mut() { hm.equipped_weapon_index = i; }
    }
}

fn draw_armor_forge(ui: &mut egui::Ui, session: &mut GameSession, audio: &AudioEngine) {
    ui.label(egui::RichText::new("Armor and visor forge").font(font_display(24.0)).color(TEXT_PRIMARY));
    ui.label(egui::RichText::new("Craft Beskar armor sets, pauldrons, capes, and radar-equipped helmets or AR Holo-Glasses.").font(font_body(13.0)).color(TEXT_SECONDARY));
    ui.add_space(12.0);
    let Some(hero) = session.active_hero().cloned() else { return };
    draw_resource_strip(ui, &hero.inventory);
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        ui.label("Armor name");
        ui.add(egui::TextEdit::singleline(&mut session.armor_name).desired_width(220.0));
        ui.checkbox(&mut session.armor_pauldrons, "Pauldrons");
        ui.checkbox(&mut session.armor_cape, "Cape");
    });
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        for (i, mat) in ARMOR_MATERIALS.iter().enumerate() {
            if ui.selectable_label(session.armor_mat_idx == i, mat.name).clicked() {
                session.armor_mat_idx = i;
            }
        }
    });
    let mat = &ARMOR_MATERIALS[session.armor_mat_idx.min(ARMOR_MATERIALS.len() - 1)];
    ui.add_space(10.0);
    ui.label(egui::RichText::new("Custom tactical features (select up to 2)").font(font_display(14.0)).color(TEXT_PRIMARY));
    ui.add_space(4.0);
    for feat in ARMOR_FEATURE_CATALOG {
        let selected = session.armor_selected_features.contains(&feat.id);
        let at_cap = !selected && session.armor_selected_features.len() >= 2;
        ui.horizontal(|ui| {
            ui.add_enabled_ui(!at_cap || selected, |ui| {
                let mut chk = selected;
                if ui.checkbox(&mut chk, egui::RichText::new(feat.name).font(font_body(12.5)).color(if selected { ACCENT_AMBER_HI } else { TEXT_PRIMARY })).changed() {
                    if chk {
                        if session.armor_selected_features.len() < 2 {
                            session.armor_selected_features.push(feat.id);
                        }
                    } else {
                        session.armor_selected_features.retain(|f| *f != feat.id);
                    }
                }
            });
            ui.label(egui::RichText::new(feat.description).font(font_body(11.5)).color(TEXT_MUTED));
        });
    }
    let (armor_prev, a_cost) = craft_armor_with_features(
        &session.armor_name, mat.id, &session.armor_primary, &session.armor_accent,
        "", session.armor_pauldrons, session.armor_cape, &session.armor_cape_color,
        &session.armor_selected_features, hero.tech_level, hero.identity.archetype, 2,
    );
    ui.add_space(8.0);
    ui.label(egui::RichText::new(format!("Mitigation {:.0}% · Shield +{} · Features {} · Cost: {}", armor_prev.armor_bonus * 100.0, armor_prev.shield_bonus, armor_prev.features.len(), format_cost(&a_cost))).font(font_mono(11.5)).color(ACCENT_AMBER_HI));
    ui.add_enabled_ui(has_resources(&hero.inventory, &a_cost), |ui| {
        if primary_button(ui, "Forge armor set", egui::vec2(170.0, 36.0)).clicked() {
            let grants_jp = armor_prev.features.contains(&ArmorFeature::JetpackThrusters);
            if let Some(hm) = session.active_hero_mut() {
                spend_resources(&mut hm.inventory, &a_cost);
                hm.max_hp += armor_prev.shield_bonus;
                hm.hp = hm.max_hp;
                if grants_jp { hm.has_jetpack = true; }
                hm.equipped_armor_id = Some(armor_prev.id.clone());
                hm.armors.push(armor_prev.clone());
                hm.stats.armors_crafted += 1;
            }
            session.record_mission_progress(MissionGoalType::Armor, 1);
            session.save_local();
            audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
            session.push_toast(format!("Forged {}", armor_prev.name), true);
        }
    });

    ui.add_space(20.0);
    ui.label(egui::RichText::new("Helmets and Holo-Glasses").font(font_display(16.0)).color(TEXT_PRIMARY));
    ui.horizontal_wrapped(|ui| {
        for (i, bp) in HELMET_BLUEPRINTS.iter().enumerate() {
            if ui.selectable_label(session.helm_bp_idx == i, bp.name).clicked() {
                session.helm_bp_idx = i;
                session.helm_color = bp.default_color.into();
                session.helm_visor = bp.default_visor.into();
            }
        }
    });
    let bp = &HELMET_BLUEPRINTS[session.helm_bp_idx.min(HELMET_BLUEPRINTS.len() - 1)];
    let (hprev, hcost) = craft_helmet(bp.id, &session.helm_color, &session.helm_visor, hero.tech_level, hero.identity.archetype);
    ui.label(egui::RichText::new(format!("{} · Radar {:.0}m · Cost: {}", bp.description, bp.radar_range, format_cost(&hcost))).font(font_body(12.0)).color(TEXT_SECONDARY));
    ui.add_enabled_ui(has_resources(&hero.inventory, &hcost), |ui| {
        if secondary_button(ui, "Craft and equip visor", egui::vec2(190.0, 34.0)).clicked() {
            if let Some(hm) = session.active_hero_mut() {
                spend_resources(&mut hm.inventory, &hcost);
                hm.equipped_helmet_id = Some(hprev.id.clone());
                hm.helmets.push(hprev.clone());
            }
            session.save_local();
            audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
            session.push_toast(format!("Equipped {}", hprev.name), false);
        }
    });
}

fn draw_droid_fab(ui: &mut egui::Ui, session: &mut GameSession, audio: &AudioEngine) {
    ui.label(egui::RichText::new("Mini-droid fabricator").font(font_display(24.0)).color(TEXT_PRIMARY));
    ui.label(egui::RichText::new("Assemble autonomous companion droids for combat escort, bacta healing, harvesting, or slicer scans.").font(font_body(13.0)).color(TEXT_SECONDARY));
    ui.add_space(12.0);
    let Some(hero) = session.active_hero().cloned() else { return };
    draw_resource_strip(ui, &hero.inventory);
    ui.add_space(12.0);

    ui.horizontal(|ui| {
        ui.label("Unit designation");
        ui.add(egui::TextEdit::singleline(&mut session.droid_name).desired_width(180.0));
    });
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Chassis").font(font_display(13.5)).color(TEXT_PRIMARY));
    ui.horizontal_wrapped(|ui| {
        for (i, ch) in DROID_CHASSIS.iter().enumerate() {
            if ui.selectable_label(session.droid_chassis_idx == i, ch.name).clicked() {
                session.droid_chassis_idx = i;
            }
        }
    });
    ui.label(egui::RichText::new("Protocol role").font(font_display(13.5)).color(TEXT_PRIMARY));
    ui.horizontal_wrapped(|ui| {
        for (i, rl) in DROID_ROLES.iter().enumerate() {
            if ui.selectable_label(session.droid_role_idx == i, rl.name).clicked() {
                session.droid_role_idx = i;
            }
        }
    });
    let ch = &DROID_CHASSIS[session.droid_chassis_idx.min(DROID_CHASSIS.len() - 1)];
    let rl = &DROID_ROLES[session.droid_role_idx.min(DROID_ROLES.len() - 1)];
    let (dprev, dcost) = craft_mini_droid(&session.droid_name, ch.id, rl.id, &session.droid_color, &session.droid_sensor, hero.tech_level, hero.identity.archetype);

    ui.add_space(8.0);
    egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(12.0).corner_radius(4.0).show(ui, |ui| {
        ui.label(egui::RichText::new(format!("DMG {} · Heal {:.1}/s · Scan {:.0}m · Cost: {}", dprev.damage, dprev.heal_rate, dprev.scan_range, format_cost(&dcost))).font(font_mono(11.5)).color(ACCENT_AMBER_HI));
    });
    ui.add_space(10.0);
    ui.add_enabled_ui(has_resources(&hero.inventory, &dcost), |ui| {
        if primary_button(ui, "Assemble droid", egui::vec2(170.0, 38.0)).clicked() {
            if let Some(hm) = session.active_hero_mut() {
                spend_resources(&mut hm.inventory, &dcost);
                hm.active_droid_id = Some(dprev.id.clone());
                hm.droids.push(dprev.clone());
                hm.has_companion_droid = true;
                hm.stats.droids_crafted += 1;
            }
            session.record_mission_progress(MissionGoalType::Droid, 1);
            session.save_local();
            audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
            session.push_toast(format!("Deployed {}", dprev.name), true);
        }
    });
}

fn draw_shipyard(ui: &mut egui::Ui, session: &mut GameSession, wstate: &mut WorldState, audio: &AudioEngine) {
    ui.label(egui::RichText::new("Shipyard bay").font(font_display(24.0)).color(TEXT_PRIMARY));
    let Some(ship) = session.active_ship().cloned() else { return };
    ui.label(egui::RichText::new(format!("{} · {} · Parked on {}", ship.name, ship.hull_class, planet_def(ship.parked_planet).name)).font(font_body(13.0)).color(TEXT_SECONDARY));
    ui.add_space(10.0);

    // 3 Chamfered Sub-tabs
    ui.horizontal(|ui| {
        for (idx, label) in [(0u8, "Fleet & Dealership"), (1, "Modular Builder"), (2, "Cabin & Home")] {
            let active = session.shipyard_subtab == idx;
            let (r, resp) = ui.allocate_exact_size(egui::vec2(168.0, 32.0), egui::Sense::click());
            draw_chamfered_panel(ui.painter(), r, 5.0, if active { BG_RAISED } else { BG_CARD }, if active { ACCENT_AMBER } else { HAIRLINE }, active);
            ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, label, font_display(12.5), if active { TEXT_PRIMARY } else { TEXT_SECONDARY });
            if resp.clicked() {
                session.shipyard_subtab = idx;
                audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
            }
        }
    });
    ui.add_space(12.0);

    let credits = session.active_hero().map(|h| h.credits).unwrap_or(0);
    match session.shipyard_subtab {
        0 => {
            ui.label(egui::RichText::new("Owned fleet").font(font_display(15.0)).color(TEXT_PRIMARY));
            ui.add_space(4.0);
            let owned = session.active_hero().map(|h| h.owned_ships.clone()).unwrap_or_default();
            let active_id = session.active_hero().and_then(|h| h.active_ship_id.clone());
            for os in owned {
                let is_act = active_id.as_deref() == Some(os.id.as_str());
                egui::Frame::NONE.fill(if is_act { BG_RAISED } else { BG_CARD }).stroke(egui::Stroke::new(1.0, if is_act { ACCENT_AMBER } else { HAIRLINE })).inner_margin(10.0).corner_radius(4.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&os.name).font(font_display(13.5)).color(if is_act { ACCENT_AMBER_HI } else { TEXT_PRIMARY }));
                        ui.label(egui::RichText::new(format!("{} · Hull {} · Shd {} · Spd {}", os.hull_class, os.stats.hull_hp, os.stats.shield_hp, os.stats.speed)).font(font_mono(10.5)).color(TEXT_MUTED));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if is_act {
                                ui.label(egui::RichText::new("Active").font(font_mono(10.5)).color(SEM_VITAL));
                            } else if secondary_button(ui, "Set active", egui::vec2(92.0, 26.0)).clicked() {
                                if let Some(h) = session.active_hero_mut() {
                                    h.active_ship_id = Some(os.id.clone());
                                }
                                wstate.force_rebuild_planet = true;
                                session.save_local();
                                audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                                session.push_toast(format!("Activated {}", os.name), true);
                            }
                        });
                    });
                });
                ui.add_space(4.0);
            }

            ui.add_space(12.0);
            ui.label(egui::RichText::new("Starship dealership catalog").font(font_display(15.0)).color(TEXT_PRIMARY));
            ui.add_space(4.0);
            for entry in SHIP_CATALOG {
                let cabin_tag = if entry.has_walkable_cabin { "Walkable cabin" } else { "Cockpit fighter" };
                egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(10.0).corner_radius(4.0).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(egui::RichText::new(format!("{} · {}", entry.name, cabin_tag)).font(font_display(13.5)).color(TEXT_PRIMARY));
                            ui.label(egui::RichText::new(entry.description).font(font_body(11.5)).color(TEXT_SECONDARY));
                            ui.label(egui::RichText::new(format!("SPD {} · HULL {} · SHD {} · MVR {} · TRP {}", entry.base_speed, entry.base_hull, entry.base_shield, entry.base_maneuver, entry.base_torpedoes)).font(font_mono(10.0)).color(TEXT_MUTED));
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_enabled_ui(credits >= entry.cost_credits, |ui| {
                                if primary_button(ui, &format!("Buy {} CR", entry.cost_credits), egui::vec2(126.0, 30.0)).clicked() {
                                    let cur_planet = session.current_planet;
                                    let new_ship = create_ship_from_catalog(entry.class, None, cur_planet);
                                    if let Some(h) = session.active_hero_mut() {
                                        h.credits -= entry.cost_credits;
                                        h.active_ship_id = Some(new_ship.id.clone());
                                        h.owned_ships.push(new_ship.clone());
                                    }
                                    wstate.force_rebuild_planet = true;
                                    session.save_local();
                                    audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
                                    session.push_toast(format!("Purchased {}", entry.name), true);
                                }
                            });
                        });
                    });
                });
                ui.add_space(4.0);
            }
        }
        1 => {
            egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(14.0).corner_radius(4.0).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(format!("Hull  {}", ship.stats.hull_hp)).font(font_mono(12.0)).color(TEXT_PRIMARY));
                    ui.label(egui::RichText::new(format!("Shield  {}", ship.stats.shield_hp)).font(font_mono(12.0)).color(SEM_FORCE));
                    ui.label(egui::RichText::new(format!("Speed  {}", ship.stats.speed)).font(font_mono(12.0)).color(TEXT_SECONDARY));
                    ui.label(egui::RichText::new(format!("Maneuver  {}", ship.stats.maneuver)).font(font_mono(12.0)).color(TEXT_SECONDARY));
                    ui.label(egui::RichText::new(format!("Firepower  {}", ship.stats.firepower)).font(font_mono(12.0)).color(TEXT_SECONDARY));
                    ui.label(egui::RichText::new(format!("Torpedoes  {}", ship.stats.torpedoes)).font(font_mono(12.0)).color(ACCENT_AMBER_HI));
                    ui.label(egui::RichText::new(format!("Hyperdrive  x{:.2}", ship.stats.hyperdrive_speed)).font(font_mono(12.0)).color(ACCENT_AMBER_HI));
                });
            });
            ui.add_space(10.0);

            ui.label(egui::RichText::new("Hull & accent paint").font(font_display(14.0)).color(TEXT_PRIMARY));
            let swatches = [
                ("Durasteel", "#cbd2da", "#d99b38"),
                ("Red Five", "#e0e4e8", "#d94f3d"),
                ("Imperial Slate", "#7c8591", "#4de37e"),
                ("Bounty Ash", "#4f5660", "#d99b38"),
                ("Cobalt Wing", "#dce3eb", "#4aa8e8"),
                ("Obsidian", "#252930", "#e03a3e"),
            ];
            ui.horizontal_wrapped(|ui| {
                for (name, p_hex, a_hex) in swatches {
                    if secondary_button(ui, name, egui::vec2(104.0, 26.0)).clicked() {
                        if let Some(s) = session.active_ship_mut() {
                            s.paint_primary = p_hex.to_string();
                            s.paint_accent = a_hex.to_string();
                        }
                        wstate.force_rebuild_planet = true;
                        session.save_local();
                        audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
                    }
                }
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("Install modules ({} installed)", ship.modules.len())).font(font_display(15.0)).color(TEXT_PRIMARY));
                if ship.modules.len() > 2 && secondary_button(ui, "Remove last", egui::vec2(108.0, 24.0)).clicked() {
                    if let Some(s) = session.active_ship_mut() {
                        s.modules.pop();
                        s.stats = compute_ship_stats(&s.modules);
                    }
                    wstate.force_rebuild_planet = true;
                    session.save_local();
                }
            });
            ui.add_space(4.0);
            for m in SHIP_MODULES {
                ui.horizontal(|ui| {
                    ui.allocate_ui(egui::vec2(210.0, 24.0), |ui| {
                        ui.label(egui::RichText::new(m.name).font(font_body(12.5)).color(TEXT_PRIMARY));
                    });
                    ui.label(egui::RichText::new(format!("{} CR", m.cost_credits)).font(font_mono(11.0)).color(TEXT_SECONDARY));
                    ui.add_enabled_ui(credits >= m.cost_credits, |ui| {
                        if secondary_button(ui, "Install", egui::vec2(72.0, 24.0)).clicked() {
                            if let Some(h) = session.active_hero_mut() {
                                h.credits -= m.cost_credits;
                            }
                            if let Some(s) = session.active_ship_mut() {
                                s.modules.push(ShipModule { id: make_id("mod"), kind: m.kind, x: 0.0, y: 0.0, z: 0.0, rot_y: 0.0, scale: 1.0 });
                                s.stats = compute_ship_stats(&s.modules);
                            }
                            wstate.force_rebuild_planet = true;
                            session.save_local();
                            audio.play_sfx(SfxKind::CraftDone, session.save.settings.master_volume);
                            session.push_toast(format!("Installed {}", m.name), false);
                        }
                    });
                });
                ui.add_space(2.0);
            }
        }
        _ => {
            let entry = ship_catalog_entry(ship.ship_class);
            egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(16.0).corner_radius(4.0).show(ui, |ui| {
                ui.label(egui::RichText::new(format!("{} — {}", ship.name, entry.hull_class)).font(font_display(16.0)).color(TEXT_PRIMARY));
                ui.label(egui::RichText::new(if entry.has_walkable_cabin {
                    "This vessel includes a full walkable interior cabin with cockpit, lounge couch, Sabacc holo-table, hyperdrive core, workbenches, and bacta pod."
                } else {
                    "This compact starfighter launches directly into the cockpit with no walkable rear cabin."
                }).font(font_body(12.5)).color(TEXT_SECONDARY));
                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    if entry.has_walkable_cabin && primary_button(ui, "Board starship cabin", egui::vec2(176.0, 36.0)).clicked() {
                        if let Some(pos) = session.active_hero().map(|h| Vec3::new(h.position.x, h.position.y, h.position.z)) {
                            session.saved_planet_pos = pos;
                        }
                        session.in_ship_interior = true;
                        session.on_speeder = false;
                        let o = crate::world::ship_interior::SHIP_CABIN_ORIGIN;
                        if let Some(h) = session.active_hero_mut() {
                            h.position = Vec3Data::new(o.x, o.y + 0.15, o.z + 5.6);
                        }
                        wstate.yaw = 0.0;
                        session.datapad_open = false;
                        wstate.cursor_locked = true;
                        session.push_toast("Boarded starship cabin", false);
                    }
                    if secondary_button(ui, "Quick launch", egui::vec2(130.0, 36.0)).clicked() {
                        session.in_ship_interior = false;
                        session.in_ship = true;
                        session.on_speeder = false;
                        session.ship_shield = ship.stats.shield_hp as f32;
                        session.ship_torpedoes = ship.stats.torpedoes;
                        wstate.ship_pos.y = crate::world::terrain::terrain_height(session.current_planet, wstate.ship_pos.x, wstate.ship_pos.z) + 12.0;
                        session.datapad_open = false;
                        wstate.cursor_locked = true;
                        session.push_toast("Launched into airspace", true);
                    }
                    if secondary_button(ui, "Set as home spawn", egui::vec2(150.0, 36.0)).clicked() {
                        let cur_planet = session.current_planet;
                        if let Some(h) = session.active_hero_mut() {
                            h.home_spawn = HomeSpawn {
                                kind: HomeSpawnType::Ship,
                                planet_id: cur_planet,
                                ship_id: Some(ship.id.clone()),
                                build_id: None,
                                x: ship.parked_position.x,
                                y: ship.parked_position.y,
                                z: ship.parked_position.z,
                            };
                        }
                        session.save_local();
                        session.push_toast("Active ship set as Home Spawn", true);
                    }
                });
            });
        }
    }
}

fn draw_galaxy_map(
    ui: &mut egui::Ui,
    ui_assets: &UiAssets,
    session: &mut GameSession,
    audio: &AudioEngine,
    next_mode: &mut NextState<AppMode>,
) {
    ui.label(egui::RichText::new("Galactic hyperspace chart").font(font_display(24.0)).color(TEXT_PRIMARY));
    ui.label(egui::RichText::new("Select any of eight star systems to plot a hyperspace jump.").font(font_body(13.0)).color(TEXT_SECONDARY));
    ui.add_space(12.0);

    let map_size = egui::vec2(ui.available_width(), 340.0);
    let (rect, _) = ui.allocate_exact_size(map_size, egui::Sense::hover());
    let p = ui.painter();
    if let Some(tex) = &ui_assets.galaxy_tex {
        p.image(tex.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    } else {
        p.rect_filled(rect, 6.0, BG_DEEP);
    }
    p.rect_stroke(rect, 6.0, egui::Stroke::new(1.0, HAIRLINE_ACTIVE), egui::StrokeKind::Inside);

    // Subtle hyperlane links
    let links = [
        (PlanetId::Tatooine, PlanetId::Naboo), (PlanetId::Naboo, PlanetId::Coruscant),
        (PlanetId::Coruscant, PlanetId::Mandalore), (PlanetId::Coruscant, PlanetId::Kashyyyk),
        (PlanetId::Naboo, PlanetId::Mustafar), (PlanetId::Endor, PlanetId::Hoth),
        (PlanetId::Endor, PlanetId::Tatooine), (PlanetId::Hoth, PlanetId::Coruscant),
    ];
    for (a, b) in links {
        let pa = planet_def(a).map_pos;
        let pb = planet_def(b).map_pos;
        p.line_segment(
            [egui::pos2(rect.left() + pa[0] * rect.width(), rect.top() + pa[1] * rect.height()),
             egui::pos2(rect.left() + pb[0] * rect.width(), rect.top() + pb[1] * rect.height())],
            egui::Stroke::new(1.0, HAIRLINE_ACTIVE),
        );
    }

    for pl in PLANETS {
        let pt = egui::pos2(rect.left() + pl.map_pos[0] * rect.width(), rect.top() + pl.map_pos[1] * rect.height());
        let is_cur = pl.id == session.current_planet;
        let is_sel = pl.id == session.selected_galaxy_planet;
        let dot_col = if is_cur { SEM_VITAL } else if is_sel { ACCENT_AMBER_HI } else { egui::Color32::from_rgb((pl.accent_color[0] * 255.0) as u8, (pl.accent_color[1] * 255.0) as u8, (pl.accent_color[2] * 255.0) as u8) };
        let resp = ui.interact(egui::Rect::from_center_size(pt, egui::vec2(28.0, 28.0)), ui.id().with(pl.id.as_str()), egui::Sense::click());
        p.circle_filled(pt, if is_sel || is_cur { 7.5 } else { 5.5 }, dot_col);
        p.circle_stroke(pt, if is_sel { 13.0 } else { 9.5 }, egui::Stroke::new(1.0, dot_col.gamma_multiply(0.55)));
        p.text(egui::pos2(pt.x, pt.y + 18.0), egui::Align2::CENTER_CENTER, pl.name, font_display(12.0), if is_sel || is_cur { TEXT_PRIMARY } else { TEXT_SECONDARY });
        if resp.clicked() {
            session.selected_galaxy_planet = pl.id;
        }
    }

    ui.add_space(12.0);
    let sel = planet_def(session.selected_galaxy_planet);
    egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(16.0).corner_radius(4.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            let left_w = (ui.available_width() - 196.0).max(260.0);
            ui.allocate_ui(egui::vec2(left_w, 76.0), |ui| {
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new(format!("{} · {}", sel.name, sel.sector)).font(font_display(16.0)).color(TEXT_PRIMARY));
                    ui.add(egui::Label::new(egui::RichText::new(sel.lore_summary).font(font_body(12.5)).color(TEXT_SECONDARY)).wrap());
                    ui.label(egui::RichText::new(format!("Threat Lv {} · {} settlements · Gravity {:.0} m/s²", sel.threat_level, sel.settlements.len(), sel.gravity)).font(font_mono(11.0)).color(TEXT_MUTED));
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if sel.id != session.current_planet && primary_button(ui, "Jump to hyperspace", egui::vec2(176.0, 40.0)).clicked() {
                    session.hyperspace_target = Some(sel.id);
                    session.hyperspace_timer = 0.0;
                    session.datapad_open = false;
                    audio.play_sfx(SfxKind::HyperspaceJump, session.save.settings.master_volume);
                    next_mode.set(AppMode::Hyperspace);
                }
            });
        });
    });
}

fn draw_sector_map(ui: &mut egui::Ui, session: &GameSession, enemy_q: &Query<(&Transform, &EnemyEntity)>) {
    let pdef = planet_def(session.current_planet);
    ui.label(egui::RichText::new(format!("{} sector map", pdef.name)).font(font_display(24.0)).color(TEXT_PRIMARY));
    ui.add_space(12.0);
    let sz = egui::vec2(440.0, 440.0);
    let (rect, _) = ui.allocate_exact_size(sz, egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 6.0, BG_DEEP);
    p.rect_stroke(rect, 6.0, egui::Stroke::new(1.0, HAIRLINE_ACTIVE), egui::StrokeKind::Inside);
    let to_pt = |x: f32, z: f32| egui::pos2(rect.center().x + (x / 300.0) * (sz.x * 0.45), rect.center().y + (z / 300.0) * (sz.y * 0.45));

    for s in pdef.settlements {
        let pt = to_pt(s.x, s.z);
        p.circle_stroke(pt, 10.0, egui::Stroke::new(1.2, ACCENT_AMBER));
        p.text(egui::pos2(pt.x, pt.y - 16.0), egui::Align2::CENTER_CENTER, s.name, font_mono(10.5), TEXT_PRIMARY);
    }
    for (etf, en) in enemy_q {
        if en.hp > 0.0 {
            p.circle_filled(to_pt(etf.translation.x, etf.translation.z), if en.is_boss { 4.2 } else { 2.6 }, SEM_THREAT);
        }
    }
    if let Some(h) = session.active_hero() {
        p.circle_filled(to_pt(h.position.x, h.position.z), 4.5, SEM_VITAL);
    }
}

fn draw_force_training(ui: &mut egui::Ui, session: &mut GameSession, audio: &AudioEngine) {
    ui.label(egui::RichText::new("Force meditation").font(font_display(24.0)).color(TEXT_PRIMARY));
    let Some(hero) = session.active_hero().cloned() else { return };
    ui.label(egui::RichText::new(format!("Force Lv {} · Alignment {} ({})", hero.force_level, hero.alignment, alignment_label(hero.alignment))).font(font_mono(12.0)).color(SEM_FORCE));
    ui.add_space(12.0);
    for unlock in force_unlocks_for_level(hero.force_level.max(1)) {
        ui.label(egui::RichText::new(format!("Unlocked: {unlock}")).font(font_body(13.0)).color(TEXT_SECONDARY));
    }
    ui.add_space(16.0);
    ui.horizontal(|ui| {
        if primary_button(ui, "Meditate (Light +10)", egui::vec2(170.0, 38.0)).clicked() {
            if let Some(hm) = session.active_hero_mut() {
                hm.force_awakened = true;
                hm.force_xp += 95;
                hm.alignment = (hm.alignment + 10).min(100);
                hm.stats.force_trainings += 1;
                recalc_levels(hm);
            }
            session.record_mission_progress(MissionGoalType::ForceTrain, 1);
            audio.play_sfx(SfxKind::HealChime, session.save.settings.master_volume);
            session.push_toast("Force meditation complete (+95 Force XP)", false);
        }
        if secondary_button(ui, "Center (Balance)", egui::vec2(150.0, 38.0)).clicked() {
            if let Some(hm) = session.active_hero_mut() {
                hm.force_awakened = true;
                hm.force_xp += 85;
                hm.alignment = (hm.alignment as f32 * 0.7) as i32;
                hm.stats.force_trainings += 1;
                recalc_levels(hm);
            }
            session.record_mission_progress(MissionGoalType::ForceTrain, 1);
        }
        if secondary_button(ui, "Channel (Dark -10)", egui::vec2(150.0, 38.0)).clicked() {
            if let Some(hm) = session.active_hero_mut() {
                hm.force_awakened = true;
                hm.force_xp += 100;
                hm.alignment = (hm.alignment - 10).max(-100);
                hm.stats.force_trainings += 1;
                recalc_levels(hm);
            }
            session.record_mission_progress(MissionGoalType::ForceTrain, 1);
        }
    });
}

fn draw_aria_intel(ui: &mut egui::Ui, session: &mut GameSession) {
    ui.label(egui::RichText::new("A.R.I.A.-7 tactical assistant").font(font_display(24.0)).color(TEXT_PRIMARY));
    ui.add_space(10.0);
    egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
        for msg in &session.aria_messages {
            egui::Frame::NONE.fill(if msg.from_ai { BG_CARD } else { BG_RAISED }).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(10.0).corner_radius(4.0).show(ui, |ui| {
                ui.label(egui::RichText::new(&msg.text).font(font_body(13.0)).color(if msg.from_ai { TEXT_PRIMARY } else { ACCENT_AMBER_HI }));
            });
            ui.add_space(4.0);
        }
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.add(egui::TextEdit::singleline(&mut session.aria_input).hint_text("Ask about planets, smiths, Force, or ships").desired_width(420.0));
        if primary_button(ui, "Query", egui::vec2(90.0, 30.0)).clicked() && !session.aria_input.trim().is_empty() {
            let q = session.aria_input.trim().to_string();
            session.aria_input.clear();
            let ql = q.to_lowercase();
            let reply = if ql.contains("beskar") || ql.contains("armor") {
                "Mandalore hosts the Great Beskar Forge (Tier 3, +10% armor bonus). Tatooine, Naboo, Hoth, Mustafar, Kashyyyk, and Endor also maintain armorsmiths."
            } else if ql.contains("force") || ql.contains("jump") {
                "Force Leap double jump unlocks at Force Lv 3. Use Force Meditation in this datapad or visit Master Solen, Elder Qui-Lan, or Gungi Elder."
            } else if ql.contains("ship") || ql.contains("stuck") {
                "Press E near your starship to fly and H to jump hyperspace. If stranded without a ship, open Escape menu and choose Return to Home Spawn."
            } else {
                "Every planet provides open exploration, independent crafting stations, and optional lore contracts. Use visor mode (T) and F to mark enemy weakspots."
            };
            session.aria_messages.push(AriaMessage { from_ai: false, text: q });
            session.aria_messages.push(AriaMessage { from_ai: true, text: reply.into() });
        }
    });
}

fn draw_holo_phone(ui: &mut egui::Ui, session: &mut GameSession, net: &NetworkBridge) {
    ui.label(egui::RichText::new("Holo-phone comms").font(font_display(24.0)).color(TEXT_PRIMARY));
    ui.label(egui::RichText::new("Reach teammates across planets or broadcast pickup coordinates to your server squad.").font(font_body(13.0)).color(TEXT_SECONDARY));
    ui.add_space(12.0);
    ui.horizontal(|ui| {
        if primary_button(ui, if session.in_voice { "Leave voice channel" } else { "Join voice channel" }, egui::vec2(170.0, 36.0)).clicked() {
            session.in_voice = !session.in_voice;
            if session.in_voice {
                net.send_ws(ClientWsMessage::VoiceJoin { scope: session.voice_scope });
            } else {
                net.send_ws(ClientWsMessage::VoiceLeave);
            }
        }
        if secondary_button(ui, "Broadcast pickup beacon", egui::vec2(180.0, 36.0)).clicked() {
            if let Some(h) = session.active_hero() {
                net.send_ws(ClientWsMessage::ShareCoords {
                    planet_id: session.current_planet,
                    position: h.position,
                    note: "Requesting starship pickup".into(),
                });
                session.push_toast("Rescue beacon transmitted", true);
            }
        }
    });
    ui.add_space(16.0);
    ui.label(egui::RichText::new("Online roster").font(font_display(15.0)).color(TEXT_PRIMARY));
    if session.galaxy_roster.is_empty() {
        ui.label(egui::RichText::new("No other pilots online on this channel.").font(font_body(13.0)).color(TEXT_MUTED));
    } else {
        for peer in &session.galaxy_roster {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(format!("{} · {}", peer.name, planet_def(peer.planet_id).name)).font(font_body(13.0)).color(TEXT_PRIMARY));
                if secondary_button(ui, "Call", egui::vec2(64.0, 24.0)).clicked() {
                    net.send_ws(ClientWsMessage::VoiceCallInvite { target_hero_id: peer.hero_id.clone() });
                }
            });
        }
    }
    let _ = hex_to_egui("#d99b38", 255);
}

fn draw_lore_and_missions(ui: &mut egui::Ui, session: &mut GameSession) {
    ui.label(egui::RichText::new("Lore archive and optional missions").font(font_display(24.0)).color(TEXT_PRIMARY));
    ui.add_space(10.0);
    ui.label(egui::RichText::new("Optional missions").font(font_display(15.0)).color(ACCENT_AMBER));
    for m in OPTIONAL_MISSIONS {
        let done = session.active_hero().map(|h| h.completed_mission_ids.contains(&m.id.to_string())).unwrap_or(false);
        let active = session.active_hero().map(|h| h.active_missions.iter().any(|a| a.mission_id == m.id)).unwrap_or(false);
        egui::Frame::NONE.fill(BG_CARD).stroke(egui::Stroke::new(1.0, HAIRLINE)).inner_margin(10.0).corner_radius(4.0).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(m.title).font(font_display(13.5)).color(if done { SEM_VITAL } else { TEXT_PRIMARY }));
                ui.label(egui::RichText::new(format!("{} · +{} CR", m.optional_tag, m.reward_credits)).font(font_mono(10.5)).color(TEXT_MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !done && !active && secondary_button(ui, "Accept", egui::vec2(72.0, 24.0)).clicked() {
                        if let Some(hm) = session.active_hero_mut() {
                            hm.active_missions.push(ActiveMissionProgress {
                                mission_id: m.id.into(),
                                progress: 0,
                                target: m.target,
                                sub_step: 0,
                                accepted_at: now_iso(),
                            });
                        }
                    }
                });
            });
            ui.label(egui::RichText::new(m.description).font(font_body(12.0)).color(TEXT_SECONDARY));
        });
        ui.add_space(4.0);
    }

    ui.add_space(14.0);
    ui.label(egui::RichText::new("Galactic lore codex").font(font_display(15.0)).color(TEXT_PRIMARY));
    for entry in LORE_ENTRIES {
        ui.label(egui::RichText::new(format!("{} ({})", entry.title, entry.era)).font(font_display(13.0)).color(ACCENT_AMBER_HI));
        ui.label(egui::RichText::new(entry.body).font(font_body(12.5)).color(TEXT_SECONDARY));
        ui.add_space(6.0);
    }
}
