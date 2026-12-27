use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};
use starwars_shared::*;

use crate::net::NetworkBridge;
use crate::state::{AppMode, DatapadTab, GameSession, QuickSlot};
use crate::ui::icons::{draw_icon, IconKind};
use crate::ui::*;
use crate::world::{EnemyEntity, WorldState};

pub fn render_hud(
    mut contexts: EguiContexts,
    time: Res<Time>,
    mode: Res<State<AppMode>>,
    mut session: ResMut<GameSession>,
    wstate: Res<WorldState>,
    net: Res<NetworkBridge>,
    cam_q: Query<(&Camera, &GlobalTransform), With<Camera3d>>,
    enemy_q: Query<(&Transform, &EnemyEntity)>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return };
    let dt = time.delta_secs();
    session.toasts.retain_mut(|t| {
        t.ttl -= dt;
        t.ttl > 0.0
    });

    let screen = ctx.screen_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Background, egui::Id::new("sw_hud")));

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

    // Dim scrim and hide HUD behind modal overlays (Datapad, Pause Menu, NPC Dialog)
    if session.any_modal_open() {
        painter.rect_filled(screen, 0.0, egui::Color32::from_rgba_unmultiplied(8, 10, 14, 165));
        return;
    }

    // Subtle damage vignette
    if session.damage_flash > 0.01 {
        let a = (session.damage_flash * 100.0) as u8;
        painter.rect_stroke(screen, 0.0, egui::Stroke::new(28.0, egui::Color32::from_rgba_unmultiplied(217, 83, 79, a)), egui::StrokeKind::Inside);
    }

    // Curved Helmet Visor Optical Brackets (Tactical / Recon mode)
    if session.visor_mode != VisorMode::Normal {
        let vcol = if session.visor_mode == VisorMode::Recon { SEM_FORCE } else { ACCENT_AMBER };
        let vs = egui::Stroke::new(1.5, vcol.gamma_multiply(0.55));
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
        painter.text(
            egui::pos2(screen.center().x, screen.top() + 58.0),
            egui::Align2::CENTER_CENTER,
            if session.visor_mode == VisorMode::Recon { "Recon visor active" } else { "Tactical visor active" },
            font_mono(11.0),
            vcol,
        );
    }

    // 3D -> 2D Projected Enemy Weakspot Brackets & Marked Enemy Diamonds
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
                let col = if marked { ACCENT_AMBER_HI } else { SEM_THREAT };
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
                draw_chamfered_panel(&painter, pill_rect, 4.0, BG_HUD, HAIRLINE, false);
                painter.galley(pill_rect.center() - galley.size() * 0.5, galley, col);
            }
        }
    }

    // Clean Top-Center Compass & Location Strip (NO cluttered 10-button toolbar!)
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

    // Top-Right Quiet Status Line + Circular Helmet Holo-Radar Minimap
    let credits = session.active_hero().map(|h| h.credits).unwrap_or(0);
    let status_txt = format!(
        "{}   ·   {} CR   ·   [Tab] Datapad   ·   [Esc] Menu",
        if session.online_mode { format!("Online ({})", session.server_online_count) } else { "Local".into() },
        credits
    );
    let sr = egui::Rect::from_min_size(egui::pos2(screen.right() - 364.0, 14.0), egui::vec2(344.0, 28.0));
    draw_chamfered_panel(&painter, sr, 6.0, BG_HUD, HAIRLINE, false);
    painter.text(sr.center(), egui::Align2::CENTER_CENTER, status_txt, font_mono(11.0), TEXT_SECONDARY);

    // Helmet built-in Minimap Radar (only when wearing a radar-capable helmet/glasses)
    if session.equipped_helmet().map(|h| h.has_minimap).unwrap_or(false) {
        let rc = egui::pos2(screen.right() - 72.0, 108.0);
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

    // Bottom-Left Hero Vitality & Force Bars (quiet durasteel instrumentation)
    if let Some(hero) = session.active_hero() {
        let vr = egui::Rect::from_min_size(egui::pos2(24.0, screen.bottom() - 104.0), egui::vec2(268.0, 80.0));
        draw_chamfered_panel(&painter, vr, 10.0, BG_HUD, HAIRLINE, true);
        painter.text(
            egui::pos2(vr.left() + 14.0, vr.top() + 18.0),
            egui::Align2::LEFT_CENTER,
            &hero.identity.name,
            font_display(14.0),
            TEXT_PRIMARY,
        );
        painter.text(
            egui::pos2(vr.right() - 12.0, vr.top() + 18.0),
            egui::Align2::RIGHT_CENTER,
            format!("{} · F{} · T{}", alignment_label(hero.alignment), hero.force_level, hero.tech_level),
            font_mono(10.5),
            TEXT_SECONDARY,
        );

        let bar_w = vr.width() - 78.0;
        let hp_frac = (hero.hp as f32 / hero.max_hp.max(1) as f32).clamp(0.0, 1.0);
        let hp_bg = egui::Rect::from_min_size(egui::pos2(vr.left() + 14.0, vr.top() + 34.0), egui::vec2(bar_w, 8.0));
        painter.rect_filled(hp_bg, 2.0, BG_RAISED);
        painter.rect_filled(egui::Rect::from_min_size(hp_bg.min, egui::vec2(bar_w * hp_frac, 8.0)), 2.0, SEM_VITAL);
        painter.text(egui::pos2(vr.right() - 12.0, hp_bg.center().y), egui::Align2::RIGHT_CENTER, format!("{}", hero.hp), font_mono(11.0), TEXT_PRIMARY);

        let f_frac = (session.force_energy / session.max_force_energy.max(1.0)).clamp(0.0, 1.0);
        let f_bg = egui::Rect::from_min_size(egui::pos2(vr.left() + 14.0, vr.top() + 52.0), egui::vec2(bar_w, 6.0));
        painter.rect_filled(f_bg, 2.0, BG_RAISED);
        painter.rect_filled(egui::Rect::from_min_size(f_bg.min, egui::vec2(bar_w * f_frac, 6.0)), 2.0, SEM_FORCE);
        painter.text(egui::pos2(vr.right() - 12.0, f_bg.center().y), egui::Align2::RIGHT_CENTER, format!("{:.0}", session.force_energy), font_mono(10.5), TEXT_SECONDARY);
    }

    // Bottom-Center Contextual Interaction Prompt + Minimal 6-Slot Quickbar
    if let Some(prompt) = &session.interact_prompt {
        let pr = egui::Rect::from_center_size(egui::pos2(screen.center().x, screen.bottom() - 102.0), egui::vec2(380.0, 30.0));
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

    // Subtle Toast stack (top-left quiet notifications)
    for (i, toast) in session.toasts.iter().rev().take(3).enumerate() {
        let tr = egui::Rect::from_min_size(egui::pos2(24.0, 56.0 + i as f32 * 34.0), egui::vec2(300.0, 28.0));
        draw_chamfered_panel(&painter, tr, 6.0, BG_HUD, if toast.accent_amber { ACCENT_AMBER.gamma_multiply(0.65) } else { HAIRLINE_ACTIVE }, toast.accent_amber);
        painter.text(egui::pos2(tr.left() + 12.0, tr.center().y), egui::Align2::LEFT_CENTER, &toast.text, font_body(12.0), TEXT_PRIMARY);
    }

    // Bottom-Left Collapsible Squad Chat
    if session.chat_open {
        egui::Window::new("Squad comms")
            .collapsible(false)
            .resizable(false)
            .title_bar(false)
            .anchor(egui::Align2::LEFT_BOTTOM, egui::vec2(24.0, -118.0))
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

    // Small quiet shortcut strip in bottom-right (well clear of the centered quickbar)
    painter.text(
        egui::pos2(screen.right() - 18.0, screen.bottom() - 22.0),
        egui::Align2::RIGHT_CENTER,
        "[V] Cam · [T] Visor · [F] Mark · [Z] Force · [H] Map",
        font_mono(9.5),
        TEXT_MUTED,
    );

    let _ = DatapadTab::WeaponForge;
}
