use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use starwars_shared::*;

use crate::net::NetworkBridge;
use crate::state::{AppMode, DatapadTab, GameSession, QuickSlot};
use crate::ui::icons::{draw_icon, IconKind};
use crate::ui::*;
use crate::world::terrain::terrain_height;
use crate::world::{AmbientShipEntity, EnemyEntity, WorldState};

pub fn render_hud(
    mut contexts: EguiContexts,
    time: Res<Time>,
    mode: Res<State<AppMode>>,
    mut session: ResMut<GameSession>,
    wstate: Res<WorldState>,
    net: Res<NetworkBridge>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    enemy_q: Query<(&Transform, &EnemyEntity)>,
    air_q: Query<(Entity, &Transform, &AmbientShipEntity)>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return };
    let dt = time.delta_secs();
    session.toasts.retain_mut(|t| {
        t.ttl -= dt;
        t.ttl > 0.0
    });

    let screen = ctx.screen_rect();
    // Dim scrim stays on Background layer behind modal windows
    if session.any_modal_open() {
        let bg = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("sw_hud_scrim")));
        bg.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(8, 10, 14, 165));
        return;
    }

    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("sw_hud")));

    // Hyperspace Star-Streak Tunnel Overlay!
    if *mode.get() == AppMode::Hyperspace {
        let p = session.hyperspace_timer / session.hyperspace_duration.max(0.1);
        painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(10, 14, 24, 210));
        let c = screen.center();
        for i in 0..90 {
            let ang = (i as f32) * 2.39996;
            let r0 = 18.0 + ((p * 420.0 + (i as f32 * 37.0) % 240.0) % 260.0);
            let r1 = r0 + 48.0 + p * 180.0;
            let col = if i % 5 == 0 { ACCENT_AMBER_HI } else { SEM_FORCE };
            painter.line_segment(
                [c + egui::vec2(ang.cos() * r0, ang.sin() * r0), c + egui::vec2(ang.cos() * r1, ang.sin() * r1)],
                egui::Stroke::new(1.6, col.gamma_multiply(0.85)),
            );
        }
        let target_name = session.hyperspace_target.map(|id| planet_def(id).name).unwrap_or("Unknown");
        painter.text(c, egui::Align2::CENTER_CENTER, format!("Entering hyperspace · {target_name}"), font_display(28.0), TEXT_PRIMARY);
        return;
    }

    // =========================================================================
    // FULL 6-DOF FLIGHT SIMULATOR HUD (when piloting starship)
    // =========================================================================
    if session.in_ship {
        render_flight_sim_hud(&painter, screen, &session, &wstate, &cam_q, &air_q);
        render_toasts(&painter, &session);
        return;
    }

    // Subtle damage vignette
    if session.damage_flash > 0.01 {
        let a = (session.damage_flash * 100.0) as u8;
        painter.rect_stroke(screen, 0.0, egui::Stroke::new(28.0, egui::Color32::from_rgba_unmultiplied(217, 83, 79, a)), egui::StrokeKind::Inside);
    }

    // Subtle optical cloak tint when active
    if session.cloak_timer > 0.05 {
        painter.rect_stroke(screen, 0.0, egui::Stroke::new(10.0, SEM_FORCE.gamma_multiply(0.32)), egui::StrokeKind::Inside);
        painter.text(
            egui::pos2(screen.center().x, screen.top() + 86.0),
            egui::Align2::CENTER_CENTER,
            format!("Optical cloak · {:.1}s", session.cloak_timer),
            font_mono(11.0),
            SEM_FORCE,
        );
    }

    // Curved Helmet Visor Optical Brackets (Tactical / Recon mode)
    if session.visor_mode != VisorMode::Normal {
        let vcol = if session.visor_mode == VisorMode::Recon { SEM_FORCE } else { ACCENT_AMBER_HI };
        let vs = egui::Stroke::new(1.5, vcol.gamma_multiply(0.65));
        let inset = 36.0;
        let bl = 28.0;
        for (ox, oy, dx, dy) in [
            (inset, inset, 1.0, 1.0),
            (screen.right() - inset, inset, -1.0, 1.0),
            (inset, screen.bottom() - inset, 1.0, -1.0),
            (screen.right() - inset, screen.bottom() - inset, -1.0, -1.0),
        ] {
            painter.line_segment([egui::pos2(ox, oy), egui::pos2(ox + bl * dx, oy)], vs);
            painter.line_segment([egui::pos2(ox, oy), egui::pos2(ox, oy + bl * dy)], vs);
        }
        let vr = egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.top() + 62.0), egui::vec2(190.0, 22.0));
        draw_chamfered_panel(&painter, vr, 4.0, BG_HUD, vcol.gamma_multiply(0.7), false);
        painter.text(
            vr.center(),
            egui::Align2::CENTER_CENTER,
            if session.visor_mode == VisorMode::Recon { "Recon visor active" } else { "Tactical visor active" },
            font_mono(10.5),
            vcol,
        );
    }

    // 3D -> 2D Projected Enemy Weakspot Brackets, Marked Diamonds & Floating Damage Popups
    if let Ok((cam, cam_gtf)) = cam_q.single() {
        let show_ws = session.visor_mode != VisorMode::Normal;
        for (etf, en) in &enemy_q {
            if en.hp <= 0.0 { continue; }
            let dist = etf.translation.distance(cam_gtf.translation());
            if dist > 130.0 { continue; }
            let marked = session.marked_enemies.iter().any(|m| m.key == en.key);
            if !show_ws && !marked { continue; }
            if let Ok(vp) = cam.world_to_viewport(cam_gtf, etf.translation + Vec3::Y * 1.9) {
                let pt = egui::pos2(vp.x, vp.y);
                let col = if marked { ACCENT_AMBER_HI } else { egui::Color32::from_rgb(255, 148, 140) };
                let r = if marked { 9.0 } else { 6.5 };
                let dia = vec![
                    egui::pos2(pt.x, pt.y - r),
                    egui::pos2(pt.x + r, pt.y),
                    egui::pos2(pt.x, pt.y + r),
                    egui::pos2(pt.x - r, pt.y),
                ];
                painter.add(egui::Shape::closed_line(dia, egui::Stroke::new(1.5, col)));
                let label = format!("{} · {} · {:.0}m", en.name, en.weakspot_name, dist);
                let galley = painter.layout_no_wrap(label, font_mono(10.5), col);
                let pill_rect = egui::Rect::from_center_size(
                    egui::pos2(pt.x, pt.y - 20.0),
                    galley.size() + egui::vec2(14.0, 6.0),
                );
                draw_chamfered_panel(&painter, pill_rect, 4.0, BG_HUD, col.gamma_multiply(0.55), false);
                painter.galley(pill_rect.center() - galley.size() * 0.5, galley, col);
            }
        }

        // Floating combat damage numbers
        for popup in &session.damage_popups {
            if let Ok(vp) = cam.world_to_viewport(cam_gtf, popup.world_pos) {
                let alpha = (popup.ttl / 0.85).clamp(0.0, 1.0);
                let col = if popup.is_crit { ACCENT_AMBER_HI } else { TEXT_PRIMARY }.gamma_multiply(alpha);
                let font = if popup.is_crit { font_display(17.0) } else { font_mono(13.0) };
                painter.text(egui::pos2(vp.x + 1.0, vp.y + 1.0), egui::Align2::CENTER_CENTER, &popup.text, font.clone(), BG_DEEP.gamma_multiply(alpha * 0.85));
                painter.text(egui::pos2(vp.x, vp.y), egui::Align2::CENTER_CENTER, &popup.text, font, col);
            }
        }
    }

    // Clean Top-Center Compass & Location Strip
    let pdef = planet_def(session.current_planet);
    let comp_rect = egui::Rect::from_center_size(egui::pos2(screen.center().x, 30.0), egui::vec2(340.0, 32.0));
    draw_chamfered_panel(&painter, comp_rect, 6.0, BG_HUD, HAIRLINE, false);
    let heading_deg = ((-wstate.yaw.to_degrees()) % 360.0 + 360.0) % 360.0;
    let cardinal = match ((heading_deg + 22.5) / 45.0) as i32 % 8 {
        0 => "N", 1 => "NE", 2 => "E", 3 => "SE", 4 => "S", 5 => "SW", 6 => "W", _ => "NW",
    };
    painter.text(
        comp_rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("{} · {}   |   {} {:03.0}", pdef.name, session.current_settlement, cardinal, heading_deg),
        font_mono(11.5),
        TEXT_PRIMARY,
    );

    // Top-Right Quiet Status Line + Imperial Heat Pips + Circular Helmet Holo-Radar Minimap
    let credits = session.active_hero().map(|h| h.credits).unwrap_or(0);
    let status_txt = format!(
        "{}   ·   {} CR   ·   [Tab] Datapad   ·   [Esc] Menu",
        if session.online_mode { format!("Online ({})", session.server_online_count) } else { "Local".into() },
        credits
    );
    let sr = egui::Rect::from_min_size(egui::pos2(screen.right() - 364.0, 14.0), egui::vec2(344.0, 28.0));
    draw_chamfered_panel(&painter, sr, 6.0, BG_HUD, HAIRLINE, false);
    painter.text(sr.center(), egui::Align2::CENTER_CENTER, status_txt, font_mono(11.0), TEXT_SECONDARY);

    // GTA-style Imperial Heat pips (0..5) when active
    let heat_offset_y = if session.imperial_heat > 0 {
        let hr = egui::Rect::from_min_size(egui::pos2(screen.right() - 210.0, 48.0), egui::vec2(190.0, 24.0));
        draw_chamfered_panel(&painter, hr, 5.0, BG_HUD, SEM_THREAT.gamma_multiply(0.75), false);
        painter.text(egui::pos2(hr.left() + 10.0, hr.center().y), egui::Align2::LEFT_CENTER, "HEAT", font_mono(10.0), SEM_THREAT);
        for i in 0..5u8 {
            let cx = hr.left() + 58.0 + i as f32 * 24.0;
            let active = i < session.imperial_heat;
            let dia = vec![
                egui::pos2(cx, hr.center().y - 5.5),
                egui::pos2(cx + 5.5, hr.center().y),
                egui::pos2(cx, hr.center().y + 5.5),
                egui::pos2(cx - 5.5, hr.center().y),
            ];
            if active {
                painter.add(egui::Shape::convex_polygon(dia, SEM_THREAT, egui::Stroke::NONE));
            } else {
                painter.add(egui::Shape::closed_line(dia, egui::Stroke::new(1.0, TEXT_MUTED)));
            }
        }
        28.0
    } else {
        0.0
    };

    // Helmet built-in Minimap Radar (only when wearing a radar-capable helmet/glasses)
    if session.equipped_helmet().map(|h| h.has_minimap).unwrap_or(false) {
        let rc = egui::pos2(screen.right() - 72.0, 108.0 + heat_offset_y);
        let rad = 52.0;
        painter.circle_filled(rc, rad, BG_HUD);
        painter.circle_stroke(rc, rad, egui::Stroke::new(1.0, HAIRLINE_ACTIVE));
        painter.circle_stroke(rc, rad * 0.55, egui::Stroke::new(1.0, HAIRLINE));
        let range = session.equipped_helmet().map(|h| h.radar_range).unwrap_or(120.0);
        let hero_pos = session.active_hero().map(|h| Vec3::new(h.position.x, h.position.y, h.position.z)).unwrap_or(Vec3::ZERO);

        // Plot enemies on radar
        for (etf, en) in &enemy_q {
            if en.hp <= 0.0 { continue; }
            let dx = etf.translation.x - hero_pos.x;
            let dz = etf.translation.z - hero_pos.z;
            let norm = egui::vec2(dx / range, dz / range) * (rad - 6.0);
            if norm.length() < rad - 5.0 {
                painter.circle_filled(rc + norm, if en.is_boss { 3.5 } else { 2.4 }, SEM_THREAT);
            }
        }
        // Plot player arrow
        painter.circle_filled(rc, 3.0, ACCENT_AMBER_HI);
        let dir = egui::vec2(-wstate.yaw.sin(), -wstate.yaw.cos()) * 11.0;
        painter.line_segment([rc, rc + dir], egui::Stroke::new(1.6, ACCENT_AMBER_HI));
    }

    // Center minimal reticle & hit marker
    if !session.any_modal_open() {
        let c = screen.center();
        painter.circle_filled(c, 2.0, TEXT_PRIMARY.gamma_multiply(0.8));
        if session.hit_marker_timer > 0.01 {
            let s = egui::Stroke::new(1.5, ACCENT_AMBER_HI);
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                painter.line_segment([c + egui::vec2(dx * 5.0, dy * 5.0), c + egui::vec2(dx * 11.0, dy * 11.0)], s);
            }
        }
    }

    // Bottom-Left Hero Vitality, Shield, Force & Active Armor Gadget Bars
    if let Some(hero) = session.active_hero() {
        let vr = egui::Rect::from_min_size(egui::pos2(24.0, screen.bottom() - 120.0), egui::vec2(276.0, 96.0));
        draw_chamfered_panel(&painter, vr, 10.0, BG_HUD, HAIRLINE, true);
        painter.text(
            egui::pos2(vr.left() + 14.0, vr.top() + 17.0),
            egui::Align2::LEFT_CENTER,
            &hero.identity.name,
            font_display(14.0),
            TEXT_PRIMARY,
        );
        painter.text(
            egui::pos2(vr.right() - 12.0, vr.top() + 17.0),
            egui::Align2::RIGHT_CENTER,
            format!("{} · F{} · T{}", alignment_label(hero.alignment), hero.force_level, hero.tech_level),
            font_mono(10.5),
            TEXT_SECONDARY,
        );

        let bar_w = vr.width() - 82.0;
        let hp_frac = (hero.hp as f32 / hero.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let hp_bg = egui::Rect::from_min_size(egui::pos2(vr.left() + 14.0, vr.top() + 33.0), egui::vec2(bar_w, 8.0));
        painter.rect_filled(hp_bg, 2.0, BG_RAISED);
        painter.rect_filled(egui::Rect::from_min_size(hp_bg.min, egui::vec2(bar_w * hp_frac, 8.0)), 2.0, SEM_VITAL);
        painter.text(egui::pos2(vr.right() - 12.0, hp_bg.center().y), egui::Align2::RIGHT_CENTER, format!("HP {}", hero.hp), font_mono(10.0), TEXT_PRIMARY);

        let shd_frac = (session.player_shield / session.max_player_shield.max(1.0)).clamp(0.0, 1.0);
        let shd_bg = egui::Rect::from_min_size(egui::pos2(vr.left() + 14.0, vr.top() + 49.0), egui::vec2(bar_w, 6.0));
        painter.rect_filled(shd_bg, 2.0, BG_RAISED);
        painter.rect_filled(egui::Rect::from_min_size(shd_bg.min, egui::vec2(bar_w * shd_frac, 6.0)), 2.0, SEM_FORCE);
        painter.text(egui::pos2(vr.right() - 12.0, shd_bg.center().y), egui::Align2::RIGHT_CENTER, format!("SH {:.0}", session.player_shield), font_mono(10.0), SEM_FORCE);

        let f_frac = (session.force_energy / session.max_force_energy.max(1.0)).clamp(0.0, 1.0);
        let f_bg = egui::Rect::from_min_size(egui::pos2(vr.left() + 14.0, vr.top() + 63.0), egui::vec2(bar_w, 5.0));
        painter.rect_filled(f_bg, 2.0, BG_RAISED);
        painter.rect_filled(egui::Rect::from_min_size(f_bg.min, egui::vec2(bar_w * f_frac, 5.0)), 2.0, ACCENT_AMBER);
        painter.text(egui::pos2(vr.right() - 12.0, f_bg.center().y), egui::Align2::RIGHT_CENTER, format!("FC {:.0}", session.force_energy), font_mono(10.0), TEXT_SECONDARY);

        let gadget_label = session.equipped_armor().and_then(|a| {
            a.features.iter().find(|f| matches!(
                f,
                ArmorFeature::WristFlamethrower
                    | ArmorFeature::WhistlingBirds
                    | ArmorFeature::OpticalCloak
                    | ArmorFeature::GrappleLine
            )).map(|f| match f {
                ArmorFeature::WristFlamethrower => "Flamer",
                ArmorFeature::WhistlingBirds => "Whistling Birds",
                ArmorFeature::OpticalCloak => "Cloak",
                ArmorFeature::GrappleLine => "Grapple",
                _ => "Gadget",
            })
        });
        if let Some(glbl) = gadget_label {
            let status = if session.gadget_cd > 0.05 {
                format!("[G] {glbl} · {:.1}s", session.gadget_cd)
            } else {
                format!("[G] {glbl} · Ready")
            };
            painter.text(
                egui::pos2(vr.left() + 14.0, vr.top() + 81.0),
                egui::Align2::LEFT_CENTER,
                status,
                font_mono(10.0),
                if session.gadget_cd > 0.05 { TEXT_MUTED } else { ACCENT_AMBER_HI },
            );
        }
    }

    // Bottom-Center Contextual Interaction Prompt + Minimal 6-Slot Quickbar
    if let Some(prompt) = &session.interact_prompt {
        let pr = egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.bottom() - 102.0), egui::vec2(410.0, 30.0));
        draw_chamfered_panel(&painter, pr, 6.0, BG_HUD, ACCENT_AMBER.gamma_multiply(0.8), false);
        painter.text(pr.center(), egui::Align2::CENTER_CENTER, prompt, font_body(13.0), TEXT_PRIMARY);
    }

    let qb_w = 408.0;
    let qb_rect = egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.bottom() - 48.0), egui::vec2(qb_w, 48.0));
    let meds = session.active_hero().map(|h| inv_get(&h.inventory, ResourceKey::Medkit)).unwrap_or(0);
    let slots = [
        (QuickSlot::Weapon1, "1", "Primary", IconKind::Weapon),
        (QuickSlot::Weapon2, "2", "Sidearm", IconKind::Weapon),
        (QuickSlot::Mine, "3", "Harvest", IconKind::Force),
        (QuickSlot::Build, "4", "Build", IconKind::Shield),
        (QuickSlot::Medkit, "5", "Med", IconKind::Plus),
        (QuickSlot::Speeder, "6", "Speeder", IconKind::Ship),
    ];
    for (i, (slot, key, lbl, icon)) in slots.iter().enumerate() {
        let active = session.quick_slot == *slot;
        let sr = egui::Rect::from_min_size(egui::pos2(qb_rect.left() + i as f32 * 68.0, qb_rect.top()), egui::vec2(64.0, 48.0));
        draw_chamfered_panel(&painter, sr, 6.0, if active { BG_RAISED } else { BG_HUD }, if active { ACCENT_AMBER } else { HAIRLINE }, active);
        draw_icon(&painter, egui::pos2(sr.center().x, sr.top() + 17.0), *icon, if active { ACCENT_AMBER_HI } else { TEXT_SECONDARY });
        let caption = if *slot == QuickSlot::Medkit { format!("{lbl} ({meds})") } else { lbl.to_string() };
        painter.text(egui::pos2(sr.center().x, sr.bottom() - 10.0), egui::Align2::CENTER_CENTER, caption, font_mono(9.5), if active { TEXT_PRIMARY } else { TEXT_MUTED });
        painter.text(egui::pos2(sr.left() + 7.0, sr.top() + 8.0), egui::Align2::LEFT_CENTER, *key, font_mono(9.0), TEXT_MUTED);
    }

    // Build mode hint chip
    if session.quick_slot == QuickSlot::Build {
        let piece = &BUILD_PIECES[session.build_piece_idx % BUILD_PIECES.len()];
        let br = egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.bottom() - 138.0), egui::vec2(420.0, 28.0));
        draw_chamfered_panel(&painter, br, 6.0, BG_HUD, HAIRLINE_ACTIVE, false);
        painter.text(br.center(), egui::Align2::CENTER_CENTER, format!("Build: {} · [[] / []] cycle · [G] rotate · [Click] place", piece.name), font_mono(11.0), ACCENT_AMBER_HI);
    }

    render_toasts(&painter, &session);

    // Bottom-Left Collapsible Squad Chat
    if session.chat_open {
        egui::Window::new("Squad comms")
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(24.0, -134.0))
            .fixed_size(egui::vec2(310.0, 150.0))
            .frame(egui::Frame::NONE.fill(BG_HUD).stroke(egui::Stroke::new(1.0, HAIRLINE_ACTIVE)).inner_margin(10.0).corner_radius(4.0))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
                    for line in session.chat_lines.iter().rev().take(12).rev() {
                        ui.label(egui::RichText::new(format!("{}: {}", line.sender, line.text)).font(font_body(12.0)).color(if line.is_system { TEXT_MUTED } else { TEXT_PRIMARY }));
                    }
                });
                ui.horizontal(|ui| {
                    let resp = ui.add(egui::TextEdit::singleline(&mut session.chat_input).hint_text("Message squad").desired_width(220.0));
                    resp.request_focus();
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !session.chat_input.trim().is_empty() {
                        let txt = session.chat_input.trim().to_string();
                        session.chat_input.clear();
                        net.send_ws(ClientWsMessage::Chat { text: txt.clone() });
                        if !net.ws_connected {
                            session.chat_lines.push(crate::state::ChatLine { sender: "You".into(), text: txt, is_system: false });
                        }
                        session.chat_open = false;
                    }
                });
            });
    }

    // Small quiet shortcut strip in bottom-right (clear of centered quickbar)
    painter.text(
        egui::pos2(screen.right() - 18.0, screen.bottom() - 22.0),
        egui::Align2::RIGHT_CENTER,
        "[V] Cam · [T] Visor · [F] Mark · [G] Gadget",
        font_mono(9.5),
        TEXT_MUTED,
    );

    let _ = DatapadTab::WeaponForge;
}

fn render_toasts(painter: &egui::Painter, session: &GameSession) {
    for (i, toast) in session.toasts.iter().rev().take(3).enumerate() {
        let tr = egui::Rect::from_min_size(egui::pos2(24.0, 56.0 + i as f32 * 34.0), egui::vec2(320.0, 28.0));
        draw_chamfered_panel(painter, tr, 6.0, BG_HUD, if toast.accent_amber { ACCENT_AMBER.gamma_multiply(0.65) } else { HAIRLINE_ACTIVE }, toast.accent_amber);
        painter.text(egui::pos2(tr.left() + 12.0, tr.center().y), egui::Align2::LEFT_CENTER, &toast.text, font_body(12.0), TEXT_PRIMARY);
    }
}

fn render_flight_sim_hud(
    painter: &egui::Painter,
    screen: egui::Rect,
    session: &GameSession,
    wstate: &WorldState,
    cam_q: &Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    air_q: &Query<(Entity, &Transform, &AmbientShipEntity)>,
) {
    let c = screen.center();
    bevy::log::info_once!(
        "render_flight_sim_hud active: screen={}x{} yaw={} pitch={} roll={} pos={} locked={:?}",
        screen.width(),
        screen.height(),
        wstate.ship_yaw,
        wstate.ship_pitch,
        wstate.ship_roll,
        wstate.ship_pos,
        session.locked_ship_target,
    );
    let ship_stats = session.active_ship().map(|s| s.stats.clone()).unwrap_or(ShipStats {
        speed: 55, hull_hp: 300, shield_hp: 120, maneuver: 80, torpedoes: 4, cargo: 40, firepower: 35, hyperdrive_speed: 1.0,
    });
    let ship_name = session.active_ship().map(|s| s.name.as_str()).unwrap_or("Starfighter");

    // 1. Top Sliding Heading Tape (000..359)
    let tape_rect = egui::Rect::from_center_size(egui::pos2(c.x, 32.0), egui::vec2(380.0, 34.0));
    draw_chamfered_panel(painter, tape_rect, 6.0, BG_HUD, HAIRLINE_ACTIVE, false);
    let hdg = ((-wstate.ship_yaw.to_degrees()) % 360.0 + 360.0) % 360.0;
    for offset in -45..=45 {
        let deg_i = ((hdg.round() as i32 + offset) % 360 + 360) % 360;
        if deg_i % 5 != 0 { continue; }
        let x = c.x + (offset as f32) * 3.8;
        if x < tape_rect.left() + 14.0 || x > tape_rect.right() - 14.0 { continue; }
        let major = deg_i % 15 == 0;
        let tick_h = if major { 8.0 } else { 4.0 };
        painter.line_segment([egui::pos2(x, tape_rect.bottom() - 2.0), egui::pos2(x, tape_rect.bottom() - 2.0 - tick_h)], egui::Stroke::new(1.0, if major { TEXT_SECONDARY } else { TEXT_MUTED }));
        if major {
            let lbl = match deg_i {
                0 => "N".to_string(),
                90 => "E".to_string(),
                180 => "S".to_string(),
                270 => "W".to_string(),
                _ => format!("{deg_i:03}"),
            };
            painter.text(egui::pos2(x, tape_rect.top() + 11.0), egui::Align2::CENTER_CENTER, lbl, font_mono(9.5), if deg_i % 90 == 0 { ACCENT_AMBER_HI } else { TEXT_SECONDARY });
        }
    }
    painter.line_segment([egui::pos2(c.x, tape_rect.bottom()), egui::pos2(c.x, tape_rect.bottom() + 6.0)], egui::Stroke::new(2.0, ACCENT_AMBER_HI));

    // 2. Central Artificial Horizon & Pitch Ladder (rotated by -ship_roll, shifted by ship_pitch)
    let roll = -wstate.ship_roll;
    let (rs, rc_cos) = roll.sin_cos();
    let pitch_px = wstate.ship_pitch * 240.0;
    let to_hud = |lx: f32, ly: f32| -> egui::Pos2 {
        let py = ly + pitch_px;
        egui::pos2(c.x + lx * rc_cos - py * rs, c.y + lx * rs + py * rc_cos)
    };
    let in_ring = |p: egui::Pos2| p.distance(c) <= 152.0;

    let horizon_stroke = egui::Stroke::new(1.2, SEM_FORCE.gamma_multiply(0.55));
    for seg in [(-112.0f32, -34.0f32), (34.0, 112.0)] {
        let a = to_hud(seg.0, 0.0);
        let b = to_hud(seg.1, 0.0);
        if in_ring(a) && in_ring(b) {
            painter.line_segment([a, b], horizon_stroke);
        }
    }
    for deg in [-20i32, -10, 10, 20] {
        let ly = -(deg as f32).to_radians() * 240.0;
        let pcol = if deg > 0 { TEXT_SECONDARY.gamma_multiply(0.55) } else { ACCENT_AMBER.gamma_multiply(0.55) };
        let ps = egui::Stroke::new(1.0, pcol);
        for sx in [-1.0f32, 1.0] {
            let p1 = to_hud(sx * 32.0, ly);
            let p2 = to_hud(sx * 64.0, ly);
            let p3 = to_hud(sx * 64.0, ly + if deg > 0 { 6.0 } else { -6.0 });
            if in_ring(p1) && in_ring(p2) {
                painter.line_segment([p1, p2], ps);
                painter.line_segment([p2, p3], ps);
                if sx > 0.0 {
                    painter.text(to_hud(76.0, ly), egui::Align2::LEFT_CENTER, format!("{deg}"), font_mono(9.0), pcol);
                }
            }
        }
    }
    // Fixed amber aircraft nose chevron
    let chev = egui::Stroke::new(1.8, ACCENT_AMBER_HI);
    painter.line_segment([c + egui::vec2(-26.0, 0.0), c + egui::vec2(-10.0, 0.0)], chev);
    painter.line_segment([c + egui::vec2(-10.0, 0.0), c + egui::vec2(-4.0, 6.0)], chev);
    painter.line_segment([c + egui::vec2(4.0, 6.0), c + egui::vec2(10.0, 0.0)], chev);
    painter.line_segment([c + egui::vec2(10.0, 0.0), c + egui::vec2(26.0, 0.0)], chev);
    painter.circle_filled(c, 2.0, ACCENT_AMBER_HI);

    // 3. Left Speed / Throttle / Boost Strip
    let spd_val = wstate.ship_vel.length();
    let left_r = egui::Rect::from_center_size(egui::pos2(92.0, c.y), egui::vec2(120.0, 178.0));
    draw_chamfered_panel(painter, left_r, 8.0, BG_HUD, HAIRLINE_ACTIVE, false);
    painter.text(egui::pos2(left_r.left() + 12.0, left_r.top() + 18.0), egui::Align2::LEFT_CENTER, "SPD", font_mono(10.0), TEXT_MUTED);
    painter.text(egui::pos2(left_r.right() - 12.0, left_r.top() + 36.0), egui::Align2::RIGHT_CENTER, format!("{spd_val:03.0}"), font_display(24.0), TEXT_PRIMARY);
    painter.text(egui::pos2(left_r.right() - 12.0, left_r.top() + 54.0), egui::Align2::RIGHT_CENTER, "m/s", font_mono(9.5), TEXT_MUTED);

    let thr_bg = egui::Rect::from_min_size(egui::pos2(left_r.left() + 16.0, left_r.top() + 72.0), egui::vec2(14.0, 86.0));
    painter.rect_filled(thr_bg, 2.0, BG_RAISED);
    let thr_h = thr_bg.height() * session.ship_throttle.clamp(0.0, 1.0);
    painter.rect_filled(egui::Rect::from_min_max(egui::pos2(thr_bg.left(), thr_bg.bottom() - thr_h), thr_bg.max), 2.0, ACCENT_AMBER);
    painter.text(egui::pos2(thr_bg.center().x, thr_bg.bottom() + 10.0), egui::Align2::CENTER_CENTER, "THR", font_mono(8.5), TEXT_SECONDARY);

    let bst_bg = egui::Rect::from_min_size(egui::pos2(left_r.left() + 44.0, left_r.top() + 72.0), egui::vec2(14.0, 86.0));
    painter.rect_filled(bst_bg, 2.0, BG_RAISED);
    let bst_h = bst_bg.height() * (session.ship_boost / 100.0).clamp(0.0, 1.0);
    painter.rect_filled(egui::Rect::from_min_max(egui::pos2(bst_bg.left(), bst_bg.bottom() - bst_h), bst_bg.max), 2.0, SEM_FORCE);
    painter.text(egui::pos2(bst_bg.center().x, bst_bg.bottom() + 10.0), egui::Align2::CENTER_CENTER, "BST", font_mono(8.5), TEXT_SECONDARY);

    painter.text(egui::pos2(left_r.right() - 12.0, left_r.top() + 92.0), egui::Align2::RIGHT_CENTER, format!("{:.0}%", session.ship_throttle * 100.0), font_mono(11.0), ACCENT_AMBER_HI);
    painter.text(egui::pos2(left_r.right() - 12.0, left_r.top() + 126.0), egui::Align2::RIGHT_CENTER, format!("{:.0}%", session.ship_boost), font_mono(11.0), SEM_FORCE);

    // 4. Right Altitude AGL & Flight Mode Strip
    let agl = (wstate.ship_pos.y - terrain_height(session.current_planet, wstate.ship_pos.x, wstate.ship_pos.z)).max(0.0);
    let right_r = egui::Rect::from_center_size(egui::pos2(screen.right() - 92.0, c.y), egui::vec2(124.0, 134.0));
    draw_chamfered_panel(painter, right_r, 8.0, BG_HUD, HAIRLINE_ACTIVE, false);
    painter.text(egui::pos2(right_r.left() + 12.0, right_r.top() + 18.0), egui::Align2::LEFT_CENTER, "ALT AGL", font_mono(10.0), TEXT_MUTED);
    painter.text(egui::pos2(right_r.right() - 12.0, right_r.top() + 40.0), egui::Align2::RIGHT_CENTER, format!("{agl:03.0}"), font_display(24.0), TEXT_PRIMARY);
    painter.text(egui::pos2(right_r.right() - 12.0, right_r.top() + 58.0), egui::Align2::RIGHT_CENTER, "meters", font_mono(9.5), TEXT_MUTED);
    let mode_lbl = if session.ship_vtol_hover { "VTOL / GEAR" } else { "CRUISE" };
    painter.text(egui::pos2(right_r.left() + 12.0, right_r.top() + 86.0), egui::Align2::LEFT_CENTER, mode_lbl, font_mono(10.0), if session.ship_vtol_hover { ACCENT_AMBER_HI } else { SEM_VITAL });
    let cam_lbl = if session.ship_cockpit_view { "COCKPIT" } else { "CHASE CAM" };
    painter.text(egui::pos2(right_r.left() + 12.0, right_r.top() + 108.0), egui::Align2::LEFT_CENTER, cam_lbl, font_mono(10.0), TEXT_SECONDARY);

    // 5. Bottom-Left Starfighter Systems Panel (Hull, Shield, Power Triangle, Torpedoes)
    let sys_r = egui::Rect::from_min_size(egui::pos2(24.0, screen.bottom() - 134.0), egui::vec2(288.0, 110.0));
    draw_chamfered_panel(painter, sys_r, 10.0, BG_HUD, HAIRLINE_ACTIVE, true);
    painter.text(egui::pos2(sys_r.left() + 14.0, sys_r.top() + 18.0), egui::Align2::LEFT_CENTER, ship_name, font_display(14.0), TEXT_PRIMARY);
    painter.text(egui::pos2(sys_r.right() - 14.0, sys_r.top() + 18.0), egui::Align2::RIGHT_CENTER, format!("TRP {}", session.ship_torpedoes), font_mono(11.0), ACCENT_AMBER_HI);

    let bar_w = sys_r.width() - 84.0;
    let hull_bg = egui::Rect::from_min_size(egui::pos2(sys_r.left() + 14.0, sys_r.top() + 36.0), egui::vec2(bar_w, 8.0));
    painter.rect_filled(hull_bg, 2.0, BG_RAISED);
    painter.rect_filled(hull_bg, 2.0, SEM_VITAL);
    painter.text(egui::pos2(sys_r.right() - 14.0, hull_bg.center().y), egui::Align2::RIGHT_CENTER, format!("HL {}", ship_stats.hull_hp), font_mono(10.0), TEXT_PRIMARY);

    let sh_frac = (session.ship_shield / ship_stats.shield_hp.max(1) as f32).clamp(0.0, 1.0);
    let sh_bg = egui::Rect::from_min_size(egui::pos2(sys_r.left() + 14.0, sys_r.top() + 52.0), egui::vec2(bar_w, 7.0));
    painter.rect_filled(sh_bg, 2.0, BG_RAISED);
    painter.rect_filled(egui::Rect::from_min_size(sh_bg.min, egui::vec2(bar_w * sh_frac, 7.0)), 2.0, SEM_FORCE);
    painter.text(egui::pos2(sys_r.right() - 14.0, sh_bg.center().y), egui::Align2::RIGHT_CENTER, format!("SH {:.0}", session.ship_shield), font_mono(10.0), SEM_FORCE);

    painter.text(egui::pos2(sys_r.left() + 14.0, sys_r.top() + 74.0), egui::Align2::LEFT_CENTER, "POWER ROUTING", font_mono(9.0), TEXT_MUTED);
    let p_modes = [(0u8, "1 WEP"), (1, "2 ENG"), (2, "3 SHD"), (3, "4 BAL")];
    for (idx, (m, lbl)) in p_modes.iter().enumerate() {
        let pr = egui::Rect::from_min_size(egui::pos2(sys_r.left() + 14.0 + idx as f32 * 66.0, sys_r.top() + 84.0), egui::vec2(62.0, 18.0));
        let act = session.ship_power_mode == *m;
        painter.rect_filled(pr, 2.0, if act { ACCENT_AMBER } else { BG_RAISED });
        painter.text(pr.center(), egui::Align2::CENTER_CENTER, *lbl, font_mono(9.5), if act { ACCENT_INK_DARK } else { TEXT_SECONDARY });
    }

    // 6. Bottom-Center 3D Spherical Holographic Radar (with elevation stalks!)
    let rc = egui::pos2(c.x, screen.bottom() - 78.0);
    let rad = 62.0f32;
    painter.circle_filled(rc, rad, BG_HUD);
    painter.circle_stroke(rc, rad, egui::Stroke::new(1.2, HAIRLINE_ACTIVE));
    // Tilted 3D equatorial ellipse rings
    for scale in [0.55f32, 1.0] {
        let mut pts = Vec::with_capacity(32);
        for i in 0..32 {
            let a = (i as f32 / 32.0) * std::f32::consts::TAU;
            pts.push(egui::pos2(rc.x + a.cos() * rad * scale, rc.y + a.sin() * rad * scale * 0.42));
        }
        painter.add(egui::Shape::closed_line(pts, egui::Stroke::new(1.0, HAIRLINE_ACTIVE)));
    }
    painter.circle_filled(rc, 3.0, TEXT_PRIMARY);

    let (syaw_s, syaw_c) = wstate.ship_yaw.sin_cos();
    let range = 320.0f32;
    for (ent, atf, ship) in air_q {
        let rel = atf.translation - wstate.ship_pos;
        if rel.length() > range { continue; }
        // Rotate into ship-heading frame (forward = up on radar)
        let rx = rel.x * syaw_c - rel.z * syaw_s;
        let rz = rel.x * syaw_s + rel.z * syaw_c;
        let px = rc.x + (rx / range) * (rad - 8.0);
        let base_y = rc.y + (rz / range) * (rad - 8.0) * 0.42;
        let elev = (rel.y / 80.0).clamp(-1.0, 1.0) * 24.0;
        let blip = egui::pos2(px, base_y - elev);
        let locked = session.locked_ship_target == Some(ent);
        let col = if locked { ACCENT_AMBER_HI } else if ship.is_hostile { SEM_THREAT } else { SEM_FORCE };
        // Vertical elevation stalk connecting blip to equatorial plane
        painter.line_segment([egui::pos2(px, base_y), blip], egui::Stroke::new(1.0, col.gamma_multiply(0.65)));
        painter.circle_filled(blip, if locked { 4.2 } else { 3.0 }, col);
    }
    painter.text(egui::pos2(rc.x, rc.y + rad + 10.0), egui::Align2::CENTER_CENTER, "3D TACTICAL RADAR", font_mono(9.0), TEXT_MUTED);

    // 7. 3D -> 2D Target Lock Diamond & Lead-Prediction Pip
    if let Ok((cam, cam_gtf)) = cam_q.single() {
        if let Some(target_ent) = session.locked_ship_target {
            if let Ok((_, atf, ship)) = air_q.get(target_ent) {
                let dist = atf.translation.distance(wstate.ship_pos);
                let t_lead = dist / 220.0;
                let lead_pos = atf.translation + ship.vel * t_lead;
                let target_vp = cam.world_to_viewport(cam_gtf, atf.translation).ok();
                let lead_vp = cam.world_to_viewport(cam_gtf, lead_pos).ok();
                if let Some(tvp) = target_vp {
                    let pt = egui::pos2(tvp.x, tvp.y);
                    let r = 16.0;
                    let dia = vec![
                        egui::pos2(pt.x, pt.y - r),
                        egui::pos2(pt.x + r, pt.y),
                        egui::pos2(pt.x, pt.y + r),
                        egui::pos2(pt.x - r, pt.y),
                    ];
                    painter.add(egui::Shape::closed_line(dia, egui::Stroke::new(1.8, ACCENT_AMBER_HI)));
                    painter.text(egui::pos2(pt.x, pt.y - 26.0), egui::Align2::CENTER_CENTER, format!("{} · {:.0}m", ship.label, dist), font_mono(10.5), ACCENT_AMBER_HI);
                    if let Some(lvp) = lead_vp {
                        let lp = egui::pos2(lvp.x, lvp.y);
                        painter.line_segment([pt, lp], egui::Stroke::new(1.0, ACCENT_AMBER.gamma_multiply(0.75)));
                        painter.circle_stroke(lp, 8.0, egui::Stroke::new(1.5, SEM_THREAT));
                        painter.circle_filled(lp, 2.0, SEM_THREAT);
                    }
                }
            }
        }
    }

    // Quiet Bottom-Right Flight Controls Strip
    painter.text(
        egui::pos2(screen.right() - 18.0, screen.bottom() - 22.0),
        egui::Align2::RIGHT_CENTER,
        "[W/S] Thr · [A/D] Roll · [R] Lock · [LMB/RMB] Fire · [V] Cam · [E] Land",
        font_mono(9.5),
        TEXT_MUTED,
    );
}
