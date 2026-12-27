use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;
use starwars_shared::*;

use crate::audio::{AudioEngine, SfxKind};
use crate::net::NetworkBridge;
use crate::state::{recalc_levels, ActiveNpcDialog, AppMode, DatapadTab, GameSession, InteractTarget, MarkedEnemy, QuickSlot};
use crate::util::hex_to_color;
use crate::world::terrain::terrain_height;
use crate::world::{EnemyEntity, NpcEntity, PlayerShipEntity, ResourceNodeEntity, StationEntity, WorldEntity, WorldState};
use crate::world::vfx::spawn_force_ring;

#[derive(Component)]
pub struct Projectile {
    pub vel: Vec3,
    pub from_player: bool,
    pub damage: f32,
    pub color: Color,
    pub ttl: f32,
}

#[derive(Resource, Default)]
pub struct CombatState {
    pub force_push_cd: f32,
    pub force_pull_cd: f32,
    pub dash_cd: f32,
    pub saber_throw_cd: f32,
}

pub fn player_movement_and_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut motion_ev: EventReader<MouseMotion>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    audio: Res<AudioEngine>,
    mut cam_q: Query<&mut Transform, With<Camera3d>>,
) {
    let dt = time.delta_secs().min(0.05);
    let modal = session.any_modal_open();

    // Hotkeys always accessible cleanly
    if keys.just_pressed(KeyCode::Escape) {
        if session.chat_open {
            session.chat_open = false;
        } else if session.npc_dialog.is_some() {
            session.npc_dialog = None;
        } else if session.datapad_open {
            session.datapad_open = false;
        } else {
            session.pause_open = !session.pause_open;
        }
        wstate.cursor_locked = !session.any_modal_open();
    }

    if !session.chat_open && !session.pause_open {
        let toggle_tab = |s: &mut GameSession, t: DatapadTab| {
            if s.datapad_open && s.datapad_tab == t {
                s.datapad_open = false;
            } else {
                s.datapad_open = true;
                s.datapad_tab = t;
                s.npc_dialog = None;
            }
        };
        if keys.just_pressed(KeyCode::Tab) {
            session.datapad_open = !session.datapad_open;
        } else if keys.just_pressed(KeyCode::KeyK) {
            toggle_tab(&mut session, DatapadTab::WeaponForge);
        } else if keys.just_pressed(KeyCode::KeyJ) {
            toggle_tab(&mut session, DatapadTab::Shipyard);
        } else if keys.just_pressed(KeyCode::KeyH) {
            toggle_tab(&mut session, DatapadTab::GalaxyMap);
        } else if keys.just_pressed(KeyCode::KeyN) {
            toggle_tab(&mut session, DatapadTab::SectorMap);
        } else if keys.just_pressed(KeyCode::KeyI) {
            toggle_tab(&mut session, DatapadTab::AriaIntel);
        } else if keys.just_pressed(KeyCode::KeyP) {
            toggle_tab(&mut session, DatapadTab::HoloPhone);
        } else if keys.just_pressed(KeyCode::KeyM) {
            toggle_tab(&mut session, DatapadTab::LoreAndMissions);
        }
        if keys.just_pressed(KeyCode::Enter) && !session.datapad_open {
            session.chat_open = true;
        }
    }

    if modal {
        motion_ev.clear();
        return;
    }

    // Lock cursor on first click inside viewport
    if mouse.just_pressed(MouseButton::Left) && !wstate.cursor_locked {
        wstate.cursor_locked = true;
    }

    if keys.just_pressed(KeyCode::KeyV) {
        session.third_person = !session.third_person;
    }
    if keys.just_pressed(KeyCode::KeyT) {
        session.visor_mode = match session.visor_mode {
            VisorMode::Normal => VisorMode::Tactical,
            VisorMode::Tactical => VisorMode::Recon,
            VisorMode::Recon => VisorMode::Normal,
        };
        audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
    }

    // Quick Slots 1-6
    if keys.just_pressed(KeyCode::Digit1) {
        session.quick_slot = QuickSlot::Weapon1;
        if let Some(h) = session.active_hero_mut() { h.equipped_weapon_index = 0; }
    }
    if keys.just_pressed(KeyCode::Digit2) {
        session.quick_slot = QuickSlot::Weapon2;
        if let Some(h) = session.active_hero_mut() {
            if h.weapons.len() > 1 { h.equipped_weapon_index = 1; }
        }
    }
    if keys.just_pressed(KeyCode::Digit3) { session.quick_slot = QuickSlot::Mine; }
    if keys.just_pressed(KeyCode::Digit4) || keys.just_pressed(KeyCode::KeyB) {
        session.quick_slot = if session.quick_slot == QuickSlot::Build { QuickSlot::Weapon1 } else { QuickSlot::Build };
    }
    if keys.just_pressed(KeyCode::Digit5) {
        if let Some(h) = session.active_hero_mut() {
            let meds = inv_get(&h.inventory, ResourceKey::Medkit);
            if meds > 0 && h.hp < h.max_hp {
                *h.inventory.entry(ResourceKey::Medkit).or_insert(0) -= 1;
                h.hp = (h.hp + 60).min(h.max_hp);
                audio.play_sfx(SfxKind::HealChime, session.save.settings.master_volume);
                session.push_toast("Used bacta medkit (+60 HP)", false);
            }
        }
    }
    if keys.just_pressed(KeyCode::Digit6) {
        session.on_speeder = !session.on_speeder;
        let msg = if session.on_speeder { "Mounted hover speeder" } else { "Dismounted speeder" };
        session.push_toast(msg, false);
    }

    // Mouse look
    let sens = session.save.settings.mouse_sensitivity;
    let inv_y = if session.save.settings.invert_y { 1.0 } else { -1.0 };
    if wstate.cursor_locked {
        for ev in motion_ev.read() {
            wstate.yaw -= ev.delta.x * sens;
            wstate.pitch = (wstate.pitch + ev.delta.y * sens * inv_y).clamp(-1.35, 1.35);
        }
    } else {
        motion_ev.clear();
    }

    let pdef = planet_def(session.current_planet);

    // Starship flight mode
    if session.in_ship {
        let fwd = Quat::from_euler(EulerRot::YXZ, wstate.ship_yaw, wstate.ship_pitch, 0.0) * Vec3::NEG_Z;
        let right = Vec3::new(fwd.z, 0.0, -fwd.x).normalize_or_zero();
        let mut accel = Vec3::ZERO;
        if keys.pressed(KeyCode::KeyW) { accel += fwd; }
        if keys.pressed(KeyCode::KeyS) { accel -= fwd * 0.6; }
        if keys.pressed(KeyCode::KeyA) { accel += right; }
        if keys.pressed(KeyCode::KeyD) { accel -= right; }
        if keys.pressed(KeyCode::Space) { accel += Vec3::Y; }
        if keys.pressed(KeyCode::ControlLeft) { accel -= Vec3::Y; }
        wstate.ship_yaw = wstate.yaw;
        wstate.ship_pitch = wstate.pitch * 0.65;
        let boost = if keys.pressed(KeyCode::ShiftLeft) { 2.0 } else { 1.0 };
        wstate.ship_vel = wstate.ship_vel.lerp(accel.normalize_or_zero() * 34.0 * boost, 1.0 - (-dt * 4.0).exp());
        let dv = wstate.ship_vel * dt;
        wstate.ship_pos += dv;
        let gy = terrain_height(session.current_planet, wstate.ship_pos.x, wstate.ship_pos.z);
        if wstate.ship_pos.y < gy + 2.0 {
            wstate.ship_pos.y = gy + 2.0;
        }
        wstate.ship_pos.x = wstate.ship_pos.x.clamp(-275.0, 275.0);
        wstate.ship_pos.z = wstate.ship_pos.z.clamp(-275.0, 275.0);

        if let Some(h) = session.active_hero_mut() {
            h.position = Vec3Data::new(wstate.ship_pos.x, wstate.ship_pos.y, wstate.ship_pos.z);
        }
        if keys.just_pressed(KeyCode::KeyE) {
            session.in_ship = false;
            let land_y = terrain_height(session.current_planet, wstate.ship_pos.x, wstate.ship_pos.z);
            wstate.ship_pos.y = land_y + 1.45;
            if let Some(s) = session.active_ship_mut() {
                s.parked_position = Vec3Data::new(wstate.ship_pos.x, land_y, wstate.ship_pos.z);
                s.parked_rotation_y = wstate.ship_yaw;
            }
            if let Some(h) = session.active_hero_mut() {
                h.position = Vec3Data::new(wstate.ship_pos.x + 5.5, land_y, wstate.ship_pos.z);
            }
            session.push_toast("Starship landed", false);
        }
        if let Ok(mut ctf) = cam_q.single_mut() {
            let back = Quat::from_euler(EulerRot::YXZ, wstate.ship_yaw, wstate.ship_pitch, 0.0) * Vec3::new(0.0, 4.8, 17.0);
            ctf.translation = wstate.ship_pos + back;
            ctf.look_at(wstate.ship_pos + fwd * 8.0, Vec3::Y);
        }
        return;
    }

    // Ground & aerial movement
    let forward = Vec3::new(-wstate.yaw.sin(), 0.0, -wstate.yaw.cos());
    let right = Vec3::new(wstate.yaw.cos(), 0.0, -wstate.yaw.sin());
    let mut wish = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) { wish += forward; }
    if keys.pressed(KeyCode::KeyS) { wish -= forward; }
    if keys.pressed(KeyCode::KeyD) { wish += right; }
    if keys.pressed(KeyCode::KeyA) { wish -= right; }
    wish = wish.normalize_or_zero();

    let arch_speed = session.active_hero().map(|h| {
        if h.identity.archetype == HeroArchetype::CorellianSmuggler { 1.15 } else { 1.0 }
    }).unwrap_or(1.0);
    let armor_speed = 1.0 + session.equipped_armor().map(|a| a.speed_bonus).unwrap_or(0.0);
    let move_speed = if session.on_speeder {
        24.0 * arch_speed
    } else if keys.pressed(KeyCode::ShiftLeft) {
        13.2 * arch_speed * armor_speed
    } else {
        8.6 * arch_speed * armor_speed
    };

    let horiz = wish * move_speed;
    let damp = 1.0 - (-dt * if wstate.grounded { 14.0 } else { 5.0 }).exp();
    wstate.player_vel.x = wstate.player_vel.x + (horiz.x - wstate.player_vel.x) * damp;
    wstate.player_vel.z = wstate.player_vel.z + (horiz.z - wstate.player_vel.z) * damp;

    // Force Leap double jump + Mandalorian / Clone Jetpack
    if wstate.grounded {
        wstate.coyote_timer = 0.12;
        wstate.jumps_used = 0;
        session.jetpack_fuel = (session.jetpack_fuel + dt * 32.0).min(100.0);
        session.jetpack_active = false;
    } else {
        wstate.coyote_timer = (wstate.coyote_timer - dt).max(0.0);
    }

    let can_double_jump = session.active_hero().map(|h| h.force_level >= 3).unwrap_or(false);
    let has_jetpack = session.active_hero().map(|h| h.has_jetpack).unwrap_or(false);

    if keys.just_pressed(KeyCode::Space) {
        if wstate.coyote_timer > 0.0 {
            wstate.player_vel.y = 9.4;
            wstate.grounded = false;
            wstate.coyote_timer = 0.0;
            wstate.jumps_used = 1;
            audio.play_sfx(SfxKind::ForceJump, session.save.settings.master_volume * 0.7);
        } else if can_double_jump && wstate.jumps_used < 2 && session.force_energy >= 12.0 {
            wstate.player_vel.y = 11.4;
            wstate.jumps_used = 2;
            session.force_energy -= 12.0;
            audio.play_sfx(SfxKind::ForceJump, session.save.settings.master_volume);
            session.push_toast("Force Leap", false);
        }
    }

    if has_jetpack && !wstate.grounded && keys.pressed(KeyCode::Space) && wstate.jumps_used >= 1 && session.jetpack_fuel > 4.0 && wstate.player_vel.y < 6.5 {
        wstate.player_vel.y += 32.0 * dt;
        session.jetpack_fuel = (session.jetpack_fuel - 28.0 * dt).max(0.0);
        session.jetpack_active = true;
    } else {
        session.jetpack_active = false;
    }

    wstate.player_vel.y -= pdef.gravity * dt;

    let Some(hero_pos) = session.active_hero().map(|h| Vec3::new(h.position.x, h.position.y, h.position.z)) else {
        return;
    };
    let mut pos = hero_pos + wstate.player_vel * dt;
    pos.x = pos.x.clamp(-280.0, 280.0);
    pos.z = pos.z.clamp(-280.0, 280.0);
    let gy = terrain_height(session.current_planet, pos.x, pos.z);
    if pos.y <= gy {
        pos.y = gy;
        wstate.player_vel.y = 0.0;
        wstate.grounded = true;
    } else {
        wstate.grounded = false;
    }

    if session.on_speeder {
        wstate.speeder_pos = pos + Vec3::Y * 0.55;
        wstate.speeder_yaw = wstate.yaw;
    }

    if let Some(h) = session.active_hero_mut() {
        h.position = Vec3Data::new(pos.x, pos.y, pos.z);
        h.rotation_y = wstate.yaw;
    }

    // Regenerate Force energy & cool blaster heat
    session.force_energy = (session.force_energy + dt * 11.0).min(session.max_force_energy);
    session.weapon_heat = (session.weapon_heat - dt * 26.0).max(0.0);
    if session.weapon_heat <= 12.0 { session.overheated = false; }
    session.saber_swing_phase = (session.saber_swing_phase - dt * 3.8).max(0.0);
    session.hit_marker_timer = (session.hit_marker_timer - dt).max(0.0);
    session.damage_flash = (session.damage_flash - dt * 2.5).max(0.0);

    // Update closest settlement name
    let mut closest = pdef.settlements[0];
    let mut best_d = f32::MAX;
    for s in pdef.settlements {
        let d = ((pos.x - s.x).powi(2) + (pos.z - s.z).powi(2)).sqrt();
        if d < best_d {
            best_d = d;
            closest = *s;
        }
    }
    session.current_settlement = if best_d < 46.0 {
        closest.name.to_string()
    } else {
        format!("{} wilds", pdef.name)
    };

    // Position camera (first-person or third-person over-the-shoulder)
    if let Ok(mut ctf) = cam_q.single_mut() {
        let rot = Quat::from_euler(EulerRot::YXZ, wstate.yaw, wstate.pitch, 0.0);
        if session.third_person {
            let shoulder = rot * Vec3::new(0.75, 0.55, 4.4);
            let mut cam_pos = pos + Vec3::Y * 1.75 + shoulder;
            let cam_gy = terrain_height(session.current_planet, cam_pos.x, cam_pos.z);
            if cam_pos.y < cam_gy + 0.6 {
                cam_pos.y = cam_gy + 0.6;
            }
            ctf.translation = cam_pos;
            ctf.rotation = rot;
        } else {
            ctf.translation = pos + Vec3::Y * 1.72;
            ctf.rotation = rot;
        }
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub struct InteractionQueries<'w, 's> {
    npc_q: Query<'w, 's, (&'static Transform, &'static NpcEntity)>,
    station_q: Query<'w, 's, (&'static Transform, &'static StationEntity)>,
    ship_q: Query<'w, 's, &'static Transform, With<PlayerShipEntity>>,
    res_q: Query<'w, 's, (Entity, &'static Transform, &'static mut ResourceNodeEntity)>,
    enemy_q: Query<'w, 's, (Entity, &'static Transform, &'static mut EnemyEntity)>,
}

pub fn combat_and_interactions(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    mut cstate: ResMut<CombatState>,
    net: Res<NetworkBridge>,
    audio: Res<AudioEngine>,
    cam_q: Query<&Transform, With<Camera3d>>,
    mut iq: InteractionQueries,
) {
    let dt = time.delta_secs();
    cstate.force_push_cd = (cstate.force_push_cd - dt).max(0.0);
    cstate.force_pull_cd = (cstate.force_pull_cd - dt).max(0.0);
    cstate.dash_cd = (cstate.dash_cd - dt).max(0.0);
    cstate.saber_throw_cd = (cstate.saber_throw_cd - dt).max(0.0);
    wstate.fire_cooldown = (wstate.fire_cooldown - dt).max(0.0);
    wstate.saber_cooldown = (wstate.saber_cooldown - dt).max(0.0);

    if session.any_modal_open() {
        session.interact_prompt = None;
        return;
    }

    let Ok(cam_tf) = cam_q.single() else { return };
    let origin = cam_tf.translation;
    let fwd = cam_tf.forward().as_vec3();
    let Some(hero_pos) = session.active_hero().map(|h| Vec3::new(h.position.x, h.position.y, h.position.z)) else { return };

    // Update contextual [E] interaction prompt
    let mut best_dist = 4.6f32;
    let mut prompt: Option<String> = None;
    let mut target = InteractTarget::None;

    for (tf, npc) in &iq.npc_q {
        let d = tf.translation.distance(hero_pos);
        if d < best_dist {
            best_dist = d;
            prompt = Some(format!("[E] Speak with {} ({}, T{})", npc.def.name, npc.def.title, npc.def.tier));
            target = InteractTarget::Npc(npc.def, npc.settlement_name.clone(), npc.price_multiplier);
        }
    }
    for (tf, st) in &iq.station_q {
        let d = tf.translation.distance(hero_pos);
        if d < best_dist {
            best_dist = d;
            prompt = Some(format!("[E] Use {} (T{})", st.label, st.tier));
            target = InteractTarget::Station(st.station_type, st.tier);
        }
    }
    for (ent, tf, rn) in &iq.res_q {
        if rn.hp <= 0.0 { continue; }
        let d = tf.translation.distance(hero_pos);
        if d < 5.0 && d < best_dist {
            best_dist = d;
            prompt = Some(format!("[E] Harvest {}", resource_meta(rn.resource).name));
            target = InteractTarget::Resource(ent);
        }
    }
    for stf in &iq.ship_q {
        let d = stf.translation.distance(hero_pos);
        if d < 8.5 {
            prompt = Some("[E] Board starship".into());
            target = InteractTarget::Ship;
        }
    }
    session.interact_prompt = prompt;
    session.interact_target = target.clone();

    if keys.just_pressed(KeyCode::KeyE) {
        match target {
            InteractTarget::Npc(def, sname, mult) => {
                session.npc_dialog = Some(ActiveNpcDialog { npc: def, settlement_name: sname, price_multiplier: mult });
                wstate.cursor_locked = false;
                audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
            }
            InteractTarget::Station(st, _) => {
                match st {
                    StationType::Crafting => { session.datapad_open = true; session.datapad_tab = DatapadTab::WeaponForge; }
                    StationType::ArmorForge => { session.datapad_open = true; session.datapad_tab = DatapadTab::ArmorAndHelm; }
                    StationType::DroidFab => { session.datapad_open = true; session.datapad_tab = DatapadTab::DroidFab; }
                    StationType::Shipyard => { session.datapad_open = true; session.datapad_tab = DatapadTab::Shipyard; }
                    StationType::ForceMat => { session.datapad_open = true; session.datapad_tab = DatapadTab::ForceTraining; }
                    StationType::Medbay => {
                        let cur_planet = session.current_planet;
                        if let Some(h) = session.active_hero_mut() {
                            h.hp = h.max_hp;
                            h.home_spawn = HomeSpawn {
                                kind: HomeSpawnType::Base,
                                planet_id: cur_planet,
                                ship_id: None,
                                build_id: None,
                                x: hero_pos.x,
                                y: hero_pos.y,
                                z: hero_pos.z,
                            };
                        }
                        audio.play_sfx(SfxKind::HealChime, session.save.settings.master_volume);
                        session.push_toast("Healed and set Home Spawn", false);
                    }
                    _ => {}
                }
                wstate.cursor_locked = false;
            }
            InteractTarget::Ship => {
                session.in_ship = true;
                session.on_speeder = false;
                session.push_toast("Starship controls active. [H] Hyperspace map, [E] Land", false);
            }
            InteractTarget::Resource(ent) => {
                if let Ok((_, _, mut rn)) = iq.res_q.get_mut(ent) {
                    rn.hp -= 1.0;
                    if rn.hp <= 0.0 {
                        rn.respawn_timer = 45.0;
                        let rkey = rn.resource;
                        if let Some(h) = session.active_hero_mut() {
                            *h.inventory.entry(rkey).or_insert(0) += 2;
                            h.xp += 18;
                            recalc_levels(h);
                        }
                        audio.play_sfx(SfxKind::HitMarker, session.save.settings.master_volume);
                        session.push_toast(format!("+2 {}", resource_meta(rkey).name), false);
                    }
                }
            }
            _ => {}
        }
    }

    // Mark enemy with [F] via Helmet / Holo-Glasses
    if keys.just_pressed(KeyCode::KeyF) {
        let mut best_en: Option<(String, String, String, Vec3, f32)> = None;
        for (_, etf, en) in &iq.enemy_q {
            if en.hp <= 0.0 { continue; }
            let to = etf.translation + Vec3::Y * 1.2 - origin;
            let dist = to.length();
            if dist < 130.0 && to.normalize_or_zero().dot(fwd) > 0.90 {
                if best_en.as_ref().map(|b| dist < b.4).unwrap_or(true) {
                    best_en = Some((en.key.clone(), en.name.to_string(), en.weakspot_name.to_string(), etf.translation, dist));
                }
            }
        }
        if let Some((key, label, ws, pos, _)) = best_en {
            let now = time.elapsed_secs_f64();
            session.marked_enemies.retain(|m| m.key != key);
            session.marked_enemies.push(MarkedEnemy {
                key: key.clone(),
                label: label.clone(),
                weakspot: ws.clone(),
                position: pos,
                expires_at: now + 20.0,
            });
            net.send_ws(ClientWsMessage::MarkEnemy {
                enemy_key: key,
                label: label.clone(),
                position: Vec3Data::new(pos.x, pos.y, pos.z),
                weakspot_hint: ws,
            });
            session.record_mission_progress(MissionGoalType::Mark, 1);
            audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
            session.push_toast(format!("Marked {label}"), true);
        }
    }

    // Right-click lightsaber bolt deflection
    session.saber_blocking = mouse.pressed(MouseButton::Right);

    // Force abilities: [Z] Push, [X] Pull, [Q] Dash
    let force_lvl = session.active_hero().map(|h| h.force_level).unwrap_or(0);
    if keys.just_pressed(KeyCode::KeyZ) && force_lvl >= 1 && cstate.force_push_cd <= 0.0 && session.force_energy >= 22.0 {
        session.force_energy -= 22.0;
        cstate.force_push_cd = 2.0;
        spawn_force_ring(&mut commands, &mut meshes, &mut std_mats, hero_pos + fwd * 2.5 + Vec3::Y * 1.1, Color::srgb(0.37, 0.66, 0.85));
        audio.play_sfx(SfxKind::ForcePush, session.save.settings.master_volume);
        for (_, etf, mut en) in &mut iq.enemy_q {
            if etf.translation.distance(hero_pos) < 16.0 {
                en.hp -= 24.0 + force_lvl as f32 * 8.0;
                en.hit_flash = 0.25;
            }
        }
        session.push_toast("Force Push", false);
    }
    if keys.just_pressed(KeyCode::KeyQ) && force_lvl >= 1 && cstate.dash_cd <= 0.0 && session.force_energy >= 16.0 {
        session.force_energy -= 16.0;
        cstate.dash_cd = 1.6;
        let flat = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or_zero();
        wstate.player_vel += flat * 24.0;
        audio.play_sfx(SfxKind::ForceJump, session.save.settings.master_volume);
    }

    // Primary attack: lightsaber slash or blaster bolt
    if session.quick_slot != QuickSlot::Build && wstate.cursor_locked && mouse.pressed(MouseButton::Left) {
        let Some(wep) = session.equipped_weapon().cloned() else { return };
        if wep.kind == WeaponKind::Lightsaber && wstate.saber_cooldown <= 0.0 {
            wstate.saber_cooldown = (1.0 / wep.stats.fire_rate).max(0.24);
            session.saber_swing_phase = 1.0;
            session.saber_swing_dir = -session.saber_swing_dir;
            session.jedi_combo = (session.jedi_combo + 1) % 3;
            audio.play_sfx(SfxKind::SaberSwing, session.save.settings.master_volume);
            for (_, etf, mut en) in &mut iq.enemy_q {
                if en.hp <= 0.0 { continue; }
                let to = etf.translation + Vec3::Y * 1.1 - origin;
                if to.length() < wep.stats.range + 2.2 && to.normalize_or_zero().dot(fwd) > 0.45 {
                    en.hp -= wep.stats.damage as f32 * if session.jedi_combo == 0 { 1.35 } else { 1.0 };
                    en.hit_flash = 0.2;
                    session.hit_marker_timer = 0.16;
                    audio.play_sfx(SfxKind::HitMarker, session.save.settings.master_volume);
                }
            }
        } else if wep.kind == WeaponKind::Blaster && wstate.fire_cooldown <= 0.0 && !session.overheated {
            wstate.fire_cooldown = (1.0 / wep.stats.fire_rate).max(0.11);
            session.saber_swing_phase = 0.85;
            session.weapon_heat += wep.stats.heat_per_shot as f32;
            if session.weapon_heat >= 100.0 { session.overheated = true; }
            let col = hex_to_color(&wep.accent_color);
            let mat = std_mats.add(StandardMaterial {
                base_color: Color::WHITE,
                emissive: LinearRgba::from(col) * 4.2,
                unlit: true,
                ..default()
            });
            commands.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.055, 0.72))),
                MeshMaterial3d(mat),
                Transform::from_translation(origin + fwd * 1.0 - Vec3::Y * 0.12)
                    .looking_to(fwd, Vec3::Y)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                Projectile {
                    vel: fwd * 68.0,
                    from_player: true,
                    damage: wep.stats.damage as f32,
                    color: col,
                    ttl: 2.0,
                },
                WorldEntity,
            ));
            audio.play_sfx(SfxKind::BlasterShot, session.save.settings.master_volume);
        }
    }

    // Handle defeated enemies & rewards
    let mut rewards = Vec::new();
    for (ent, _, en) in &iq.enemy_q {
        if en.hp <= 0.0 {
            rewards.push((ent, en.name, en.reward_credits, en.reward_xp, en.template_id));
        }
    }
    for (ent, ename, creds, xp, tid) in rewards {
        commands.entity(ent).despawn();
        let bonus = session.active_hero().map(|h| {
            if h.identity.archetype == HeroArchetype::MandalorianHunter { (creds as f32 * 1.25).round() as u32 } else { creds }
        }).unwrap_or(creds);
        if let Some(h) = session.active_hero_mut() {
            h.credits += bonus;
            h.xp += xp;
            h.stats.kills += 1;
            if let Some(tpl) = ENEMY_TEMPLATES.iter().find(|t| t.id == tid) {
                add_resources(&mut h.inventory, tpl.drops);
            }
            recalc_levels(h);
        }
        session.record_mission_progress(MissionGoalType::Kill, 1);
        session.push_toast(format!("Eliminated {ename} (+{bonus} CR)"), true);
        session.save_local();
    }

    // Tick resource node respawns
    for (_, _, mut rn) in &mut iq.res_q {
        if rn.respawn_timer > 0.0 {
            rn.respawn_timer -= dt;
            if rn.respawn_timer <= 0.0 {
                rn.hp = rn.max_hp;
            }
        }
    }
}

pub fn update_enemies(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    session: Res<GameSession>,
    mut enemy_q: Query<(&mut Transform, &mut EnemyEntity)>,
) {
    let dt = time.delta_secs();
    let Some(hero_pos) = session.active_hero().map(|h| Vec3::new(h.position.x, h.position.y, h.position.z)) else { return };

    for (mut tf, mut en) in &mut enemy_q {
        en.hit_flash = (en.hit_flash - dt).max(0.0);
        let dist = tf.translation.distance(hero_pos);
        if dist < 48.0 && dist > 6.5 {
            let dir = (hero_pos - tf.translation).normalize_or_zero();
            tf.translation += Vec3::new(dir.x, 0.0, dir.z) * en.speed * 0.48 * dt;
            tf.translation.y = terrain_height(session.current_planet, tf.translation.x, tf.translation.z);
            let yaw = dir.x.atan2(dir.z);
            tf.rotation = Quat::from_rotation_y(yaw);
        } else if dist >= 48.0 {
            en.patrol_phase += dt * 0.6;
            let px = en.home_pos.x + en.patrol_phase.cos() * 6.0;
            let pz = en.home_pos.z + en.patrol_phase.sin() * 6.0;
            tf.translation.x = px;
            tf.translation.z = pz;
            tf.translation.y = terrain_height(session.current_planet, px, pz);
        }

        en.fire_cooldown -= dt;
        if dist < en.attack_range && en.fire_cooldown <= 0.0 && !session.in_ship {
            en.fire_cooldown = 1.6;
            let dir = (hero_pos + Vec3::Y * 1.15 - (tf.translation + Vec3::Y * 1.3)).normalize_or_zero();
            let col = Color::srgb(0.95, 0.25, 0.22);
            let mat = std_mats.add(StandardMaterial {
                base_color: Color::WHITE,
                emissive: LinearRgba::from(col) * 3.6,
                unlit: true,
                ..default()
            });
            commands.spawn((
                Mesh3d(meshes.add(Sphere::new(0.14))),
                MeshMaterial3d(mat),
                Transform::from_translation(tf.translation + Vec3::Y * 1.3 + dir * 1.0),
                Projectile {
                    vel: dir * 32.0,
                    from_player: false,
                    damage: en.damage as f32,
                    color: col,
                    ttl: 3.0,
                },
                WorldEntity,
            ));
        }
    }
}

pub fn update_projectiles(
    mut commands: Commands,
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    audio: Res<AudioEngine>,
    mut proj_q: Query<(Entity, &mut Transform, &mut Projectile)>,
    mut enemy_q: Query<(&Transform, &mut EnemyEntity), Without<Projectile>>,
) {
    let dt = time.delta_secs();
    let Some(hero_pos) = session.active_hero().map(|h| Vec3::new(h.position.x, h.position.y, h.position.z)) else { return };

    for (ent, mut tf, mut p) in &mut proj_q {
        p.ttl -= dt;
        if p.ttl <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        tf.translation += p.vel * dt;

        if p.from_player {
            let mut hit = false;
            for (etf, mut en) in &mut enemy_q {
                let d_body = tf.translation.distance(etf.translation + Vec3::Y * 1.0);
                let d_head = tf.translation.distance(etf.translation + Vec3::Y * 1.65);
                if d_head < 0.72 {
                    en.hp -= p.damage * en.weakspot_mult;
                    en.hit_flash = 0.22;
                    session.hit_marker_timer = 0.2;
                    if let Some(h) = session.active_hero_mut() { h.stats.weakspot_crits += 1; }
                    audio.play_sfx(SfxKind::HitMarker, session.save.settings.master_volume);
                    hit = true;
                    break;
                } else if d_body < 1.15 {
                    en.hp -= p.damage;
                    en.hit_flash = 0.16;
                    session.hit_marker_timer = 0.14;
                    hit = true;
                    break;
                }
            }
            if hit { commands.entity(ent).despawn(); }
        } else if tf.translation.distance(hero_pos + Vec3::Y * 1.15) < 1.25 {
            if session.saber_blocking {
                p.from_player = true;
                p.vel = -p.vel * 1.4;
                if let Some(h) = session.active_hero_mut() { h.stats.bolts_deflected += 1; }
                audio.play_sfx(SfxKind::SaberDeflect, session.save.settings.master_volume);
            } else {
                let dmg_reduction = session.equipped_armor().map(|a| a.armor_bonus).unwrap_or(0.0);
                let dmg = ((p.damage * (1.0 - dmg_reduction)).round() as u32).max(1);
                session.damage_flash = 0.65;
                if let Some(h) = session.active_hero_mut() {
                    h.hp = h.hp.saturating_sub(dmg);
                    if h.hp == 0 {
                        // Safe anti-loss respawn at Home Spawn
                        h.hp = h.max_hp;
                        h.position = Vec3Data::new(h.home_spawn.x, h.home_spawn.y, h.home_spawn.z);
                        session.push_toast("Returned to Home Spawn. Progress preserved.", true);
                    }
                }
                commands.entity(ent).despawn();
            }
        }
    }
}

pub fn update_hyperspace_jump(
    time: Res<Time>,
    mode: Res<State<AppMode>>,
    mut next_mode: ResMut<NextState<AppMode>>,
    mut session: ResMut<GameSession>,
    net: Res<NetworkBridge>,
) {
    if *mode.get() != AppMode::Hyperspace {
        return;
    }
    session.hyperspace_timer += time.delta_secs();
    if session.hyperspace_timer >= session.hyperspace_duration {
        if let Some(target) = session.hyperspace_target.take() {
            session.current_planet = target;
            if let Some(h) = session.active_hero_mut() {
                h.planet_id = target;
                h.position = Vec3Data::new(0.0, 0.0, 18.0);
                h.stats.jumps_completed += 1;
            }
            if let Some(s) = session.active_ship_mut() {
                s.parked_planet = target;
                s.parked_position = Vec3Data::new(26.0, 0.0, 14.0);
            }
            session.record_mission_progress(MissionGoalType::Jump, 1);
            net.send_ws(ClientWsMessage::ChangePlanet { planet_id: target });
            session.save_local();
            session.push_toast(format!("Arrived at {}", planet_def(target).name), true);
        }
        session.hyperspace_timer = 0.0;
        next_mode.set(AppMode::Playing);
    }
}
