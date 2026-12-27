use bevy::prelude::*;
use starwars_shared::*;

use crate::audio::{AudioEngine, SfxKind};
use crate::state::{recalc_levels, GameSession};
use crate::util::hex_to_color;
use crate::world::combat::Projectile;
use crate::world::ships::ShipEnginePlume;
use crate::world::terrain::terrain_height;
use crate::world::{AmbientShipEntity, WorldEntity, WorldState};

#[derive(Component)]
pub struct CockpitOverlayRoot;

#[derive(Component)]
pub struct HomingTorpedo {
    pub vel: Vec3,
    pub target: Option<Entity>,
    pub damage: f32,
    pub ttl: f32,
}

pub fn spawn_flight_cockpit_frame(
    commands: &mut Commands,
    cam_ent: Entity,
    meshes: &mut Assets<Mesh>,
    std_mats: &mut Assets<StandardMaterial>,
) {
    let strut_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.16, 0.20),
        metallic: 0.72,
        perceptual_roughness: 0.42,
        ..default()
    });
    let dash_glow = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.61, 0.22),
        emissive: LinearRgba::rgb(1.4, 0.85, 0.25),
        unlit: true,
        ..default()
    });

    let root = commands
        .spawn((Transform::IDENTITY, Visibility::Hidden, CockpitOverlayRoot))
        .id();
    commands.entity(cam_ent).add_child(root);

    commands.entity(root).with_children(|c| {
        // Lower cockpit instrument console dash
        c.spawn((Mesh3d(meshes.add(Cuboid::new(1.5, 0.22, 0.35))), MeshMaterial3d(strut_mat.clone()), Transform::from_xyz(0.0, -0.46, -0.78).with_rotation(Quat::from_rotation_x(-0.35))));
        c.spawn((Mesh3d(meshes.add(Cuboid::new(0.42, 0.04, 0.04))), MeshMaterial3d(dash_glow.clone()), Transform::from_xyz(-0.32, -0.36, -0.68)));
        c.spawn((Mesh3d(meshes.add(Cuboid::new(0.42, 0.04, 0.04))), MeshMaterial3d(dash_glow), Transform::from_xyz(0.32, -0.36, -0.68)));
        // Angled canopy frame struts framing the viewport cinematically
        for sx in [-1.0f32, 1.0] {
            c.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.045, 0.95, 0.045))),
                MeshMaterial3d(strut_mat.clone()),
                Transform::from_xyz(sx * 0.66, 0.02, -0.72).with_rotation(Quat::from_rotation_z(sx * 0.28)),
            ));
        }
        c.spawn((Mesh3d(meshes.add(Cuboid::new(1.18, 0.04, 0.045))), MeshMaterial3d(strut_mat), Transform::from_xyz(0.0, 0.44, -0.72)));
    });
}

/// 6-DOF Star Wars Flight Simulator: throttle, afterburner boost, roll banking, evasive barrel-roll,
/// VTOL hover, power management (WEP/ENG/SHD), target lock-on with lead prediction, alternating twin/quad lasers,
/// homing proton torpedoes, dynamic FOV, cockpit/chase cam toggle, and smooth terrain landing!
pub fn update_flight_simulator(
    mut commands: Commands,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut motion_ev: EventReader<bevy::input::mouse::MouseMotion>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    audio: Res<AudioEngine>,
    mut cam_q: Query<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut cockpit_q: Query<&mut Visibility, With<CockpitOverlayRoot>>,
    mut plume_q: Query<&mut Transform, (With<ShipEnginePlume>, Without<Camera3d>)>,
    air_q: Query<(Entity, &Transform, &AmbientShipEntity), (Without<Camera3d>, Without<ShipEnginePlume>)>,
) {
    let dt = time.delta_secs().min(0.05);
    if !session.in_ship {
        for mut v in &mut cockpit_q { *v = Visibility::Hidden; }
        return;
    }

    // Power allocation hotkeys (1 WEP / 2 ENG / 3 SHD / 4 BAL)
    if keys.just_pressed(KeyCode::Digit1) { session.ship_power_mode = 0; session.push_toast("Power routed to weapons", false); }
    if keys.just_pressed(KeyCode::Digit2) { session.ship_power_mode = 1; session.push_toast("Power routed to engines", false); }
    if keys.just_pressed(KeyCode::Digit3) { session.ship_power_mode = 2; session.push_toast("Power routed to shields", false); }
    if keys.just_pressed(KeyCode::Digit4) { session.ship_power_mode = 3; session.push_toast("Power balanced", false); }
    if keys.just_pressed(KeyCode::KeyG) {
        session.ship_vtol_hover = !session.ship_vtol_hover;
        let msg = if session.ship_vtol_hover { "VTOL hover & landing gear deployed" } else { "Cruise flight engaged" };
        session.push_toast(msg, false);
    }
    if keys.just_pressed(KeyCode::KeyV) {
        session.ship_cockpit_view = !session.ship_cockpit_view;
    }

    // Flight stick mouse look (gentle deadzone + smooth turn)
    let sens = session.save.settings.mouse_sensitivity * 0.85;
    let ship_stats = session.active_ship().map(|s| s.stats.clone()).unwrap_or(ShipStats {
        speed: 55, hull_hp: 300, shield_hp: 120, maneuver: 80, torpedoes: 4, cargo: 40, firepower: 35, hyperdrive_speed: 1.0,
    });
    let agi = (ship_stats.maneuver as f32 / 80.0).clamp(0.7, 1.5);
    if !session.any_modal_open() {
        for ev in motion_ev.read() {
            wstate.ship_yaw -= ev.delta.x * sens * agi;
            wstate.ship_pitch = (wstate.ship_pitch - ev.delta.y * sens * agi).clamp(-1.15, 1.15);
            wstate.ship_roll = (wstate.ship_roll + ev.delta.x * sens * 2.1).clamp(-0.95, 0.95);
        }
    } else {
        motion_ev.clear();
    }

    // Throttle, roll & evasive barrel roll
    if keys.pressed(KeyCode::KeyW) { session.ship_throttle = (session.ship_throttle + dt * 0.85).min(1.0); }
    if keys.pressed(KeyCode::KeyS) { session.ship_throttle = (session.ship_throttle - dt * 0.95).max(0.0); }
    let mut roll_in = 0.0f32;
    if keys.pressed(KeyCode::KeyA) { roll_in += 1.0; }
    if keys.pressed(KeyCode::KeyD) { roll_in -= 1.0; }
    if keys.just_pressed(KeyCode::KeyQ) && session.ship_boost > 18.0 {
        session.ship_boost -= 18.0;
        wstate.ship_roll += 1.9;
        session.push_toast("Evasive barrel roll", false);
    }
    if roll_in.abs() > 0.01 {
        wstate.ship_roll = (wstate.ship_roll + roll_in * dt * 2.8 * agi).clamp(-1.25, 1.25);
        wstate.ship_yaw += roll_in * dt * 1.15 * agi;
    } else {
        // Gentle auto-level toward horizon when not actively rolling
        wstate.ship_roll = wstate.ship_roll.lerp(0.0, 1.0 - (-dt * 2.2).exp());
    }

    let power_speed = if session.ship_power_mode == 1 { 1.22 } else { 1.0 };
    let boost_on = keys.pressed(KeyCode::ShiftLeft) && session.ship_boost > 4.0 && !session.ship_vtol_hover;
    if boost_on {
        session.ship_boost = (session.ship_boost - dt * 26.0).max(0.0);
    } else {
        let regen = if session.ship_power_mode == 1 { 24.0 } else { 13.0 };
        session.ship_boost = (session.ship_boost + dt * regen).min(100.0);
    }

    // Regenerate shields
    let shd_regen = if session.ship_power_mode == 2 { 16.0 } else { 6.0 };
    session.ship_shield = (session.ship_shield + dt * shd_regen).min(ship_stats.shield_hp.max(1) as f32);

    let rot = Quat::from_euler(EulerRot::YXZ, wstate.ship_yaw, wstate.ship_pitch, wstate.ship_roll);
    let fwd = rot * Vec3::NEG_Z;
    let base_max = (ship_stats.speed as f32 * 0.95).clamp(42.0, 88.0) * power_speed;
    let target_speed = if session.ship_vtol_hover {
        session.ship_throttle * 14.0
    } else {
        (12.0 + session.ship_throttle * base_max) * if boost_on { 1.62 } else { 1.0 }
    };
    let mut wish_vel = fwd * target_speed;
    if keys.pressed(KeyCode::Space) { wish_vel += Vec3::Y * 22.0; }
    if keys.pressed(KeyCode::ControlLeft) { wish_vel -= Vec3::Y * 22.0; }

    wstate.ship_vel = wstate.ship_vel.lerp(wish_vel, 1.0 - (-dt * 4.5).exp());
    let delta = wstate.ship_vel * dt;
    wstate.ship_pos += delta;
    wstate.ship_pos.x = wstate.ship_pos.x.clamp(-275.0, 275.0);
    wstate.ship_pos.z = wstate.ship_pos.z.clamp(-275.0, 275.0);
    wstate.ship_pos.y = wstate.ship_pos.y.min(185.0);

    let gy = terrain_height(session.current_planet, wstate.ship_pos.x, wstate.ship_pos.z);
    let min_alt = gy + 2.2;
    if wstate.ship_pos.y < min_alt {
        wstate.ship_pos.y = min_alt;
        wstate.ship_pitch = wstate.ship_pitch.max(0.0);
    }

    if let Some(h) = session.active_hero_mut() {
        h.position = Vec3Data::new(wstate.ship_pos.x, wstate.ship_pos.y, wstate.ship_pos.z);
    }

    // Engine plume flare scales dynamically with throttle + afterburner!
    let plume_scale = 0.7 + session.ship_throttle * 0.7 + if boost_on { 1.1 } else { 0.0 };
    for mut ptf in &mut plume_q {
        ptf.scale = Vec3::new(1.0, 1.0, plume_scale);
    }

    // Land ship safely with [E]
    if keys.just_pressed(KeyCode::KeyE) {
        session.in_ship = false;
        let land_y = terrain_height(session.current_planet, wstate.ship_pos.x, wstate.ship_pos.z);
        wstate.ship_pos.y = land_y + 1.85;
        wstate.ship_pitch = 0.0;
        wstate.ship_roll = 0.0;
        if let Some(s) = session.active_ship_mut() {
            s.parked_position = Vec3Data::new(wstate.ship_pos.x, land_y, wstate.ship_pos.z);
            s.parked_rotation_y = wstate.ship_yaw;
        }
        if let Some(h) = session.active_hero_mut() {
            h.position = Vec3Data::new(wstate.ship_pos.x + 5.8, land_y, wstate.ship_pos.z);
        }
        session.push_toast("Starship landed cleanly", false);
        return;
    }

    // Target lock-on cycling [R]
    let hostiles: Vec<(Entity, Vec3)> = air_q.iter().filter(|(_, _, a)| a.is_hostile).map(|(e, t, _)| (e, t.translation)).collect();
    if keys.just_pressed(KeyCode::KeyR) && !hostiles.is_empty() {
        let cur_idx = session.locked_ship_target.and_then(|cur| hostiles.iter().position(|(e, _)| *e == cur)).unwrap_or(usize::MAX);
        let next = if cur_idx == usize::MAX || cur_idx + 1 >= hostiles.len() { 0 } else { cur_idx + 1 };
        session.locked_ship_target = Some(hostiles[next].0);
        audio.play_sfx(SfxKind::UiClick, session.save.settings.master_volume);
        session.push_toast("Target locked — lead pip active", true);
    }

    // Twin / Quad Starfighter Laser Cannons (LMB) + Homing Proton Torpedoes (RMB)
    wstate.fire_cooldown = (wstate.fire_cooldown - dt).max(0.0);
    let wep_rate = if session.ship_power_mode == 0 { 0.11 } else { 0.17 };
    if mouse.pressed(MouseButton::Left) && wstate.fire_cooldown <= 0.0 && !session.any_modal_open() {
        wstate.fire_cooldown = wep_rate;
        let col = match session.active_ship().map(|s| s.ship_class) {
            Some(ShipClassId::TieFighter | ShipClassId::TieInterceptor) => hex_to_color("#4de37e"),
            Some(ShipClassId::XWing) => hex_to_color("#ff4a3d"),
            _ => hex_to_color("#5ea8d8"),
        };
        let mat = std_mats.add(StandardMaterial { base_color: Color::WHITE, emissive: LinearRgba::from(col) * 4.8, unlit: true, ..default() });
        let right = rot * Vec3::X;
        for side in [-2.6f32, 2.6] {
            let muzzle = wstate.ship_pos + fwd * 4.2 + right * side;
            commands.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.14, 2.4))),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(muzzle).looking_to(fwd, Vec3::Y).with_rotation(rot * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                Projectile { vel: fwd * 220.0, from_player: true, damage: ship_stats.firepower as f32 * 0.9, color: col, ttl: 2.2 },
                WorldEntity,
            ));
        }
        audio.play_sfx(SfxKind::BlasterShot, session.save.settings.master_volume * 0.8);
    }

    if mouse.just_pressed(MouseButton::Right) && session.ship_torpedoes > 0 && !session.any_modal_open() {
        session.ship_torpedoes -= 1;
        let mat = std_mats.add(StandardMaterial { base_color: Color::srgb(1.0, 0.72, 0.25), emissive: LinearRgba::rgb(5.0, 2.4, 0.6), unlit: true, ..default() });
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(0.32))),
            MeshMaterial3d(mat),
            Transform::from_translation(wstate.ship_pos + fwd * 4.0 - Vec3::Y * 0.6),
            HomingTorpedo { vel: fwd * 95.0, target: session.locked_ship_target, damage: 140.0, ttl: 4.5 },
            WorldEntity,
        ));
        audio.play_sfx(SfxKind::ForcePush, session.save.settings.master_volume);
        let left = session.ship_torpedoes;
        session.push_toast(format!("Proton torpedo launched ({left} left)"), true);
    }

    // Dynamic FOV + Cockpit/Chase camera
    let target_fov = (76.0 + session.ship_throttle * 8.0 + if boost_on { 9.0 } else { 0.0 }).to_radians();
    if let Ok((mut ctf, mut proj)) = cam_q.single_mut() {
        if let Projection::Perspective(ref mut pp) = *proj {
            pp.fov = pp.fov + (target_fov - pp.fov) * (dt * 6.0).clamp(0.05, 1.0);
        }
        if session.ship_cockpit_view {
            ctf.translation = wstate.ship_pos + rot * Vec3::new(0.0, 0.45, -1.6);
            ctf.rotation = rot;
        } else {
            let desired = wstate.ship_pos + rot * Vec3::new(0.0, 3.8, 15.5);
            ctf.translation = ctf.translation.lerp(desired, (dt * 7.5).clamp(0.1, 1.0));
            ctf.look_at(wstate.ship_pos + fwd * 14.0, rot * Vec3::Y);
        }
    }
    for mut v in &mut cockpit_q {
        *v = if session.ship_cockpit_view { Visibility::Visible } else { Visibility::Hidden };
    }
}

pub fn update_torpedoes(
    mut commands: Commands,
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut torp_q: Query<(Entity, &mut Transform, &mut HomingTorpedo)>,
    mut air_q: Query<(Entity, &Transform, &mut AmbientShipEntity), Without<HomingTorpedo>>,
) {
    let dt = time.delta_secs();
    for (tent, mut ttf, mut torp) in &mut torp_q {
        torp.ttl -= dt;
        if let Some(target_ent) = torp.target {
            if let Ok((_, atf, _)) = air_q.get(target_ent) {
                let to = (atf.translation - ttf.translation).normalize_or_zero();
                torp.vel = torp.vel.lerp(to * 135.0, (dt * 4.2).clamp(0.05, 1.0));
            }
        }
        let step = torp.vel * dt;
        ttf.translation += step;
        let mut hit = false;
        for (aent, atf, mut ship) in &mut air_q {
            if ship.is_hostile && atf.translation.distance(ttf.translation) < 6.8 {
                ship.hp -= torp.damage;
                hit = true;
                if ship.hp <= 0.0 {
                    commands.entity(aent).despawn();
                    let cur_planet = session.current_planet;
                    let mut bounty_msg = None;
                    if let Some(h) = session.active_hero_mut() {
                        h.credits += 180;
                        h.xp += 140;
                        h.stats.kills += 1;
                        if let Some(b) = h.active_bounties.iter_mut().find(|b| b.accepted && !b.completed && b.is_airborne_ship && b.planet_id == cur_planet) {
                            b.completed = true;
                            h.credits += b.reward_credits;
                            *h.inventory.entry(ResourceKey::Beskar).or_insert(0) += b.reward_beskar;
                            h.xp += b.reward_xp;
                            h.bounty_rep += 1;
                            bounty_msg = Some(format!("Bounty complete: {} (+{} CR, +{} Beskar)", b.target_name, b.reward_credits, b.reward_beskar));
                        }
                        recalc_levels(h);
                    }
                    session.push_toast("Starfighter destroyed (+180 CR)", true);
                    if let Some(msg) = bounty_msg {
                        session.push_toast(msg, true);
                    }
                    session.save_local();
                }
                break;
            }
        }
        if hit || torp.ttl <= 0.0 {
            commands.entity(tent).despawn();
        }
    }
}
