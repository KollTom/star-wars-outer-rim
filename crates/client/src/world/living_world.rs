use bevy::prelude::*;
use starwars_shared::*;

use crate::render::pbr_library::PbrLibrary;
use crate::render::stylized_material::{StylizeScene, StylizedMaterial};
use crate::state::GameSession;
use crate::world::animation::{CharacterAnimState, RiggedCharacter};
use crate::world::ships::{spawn_tie_fighter_mesh, spawn_x_wing_mesh, spawn_yt1300_mesh};
use crate::world::terrain::terrain_height;
use crate::world::{AmbientCitizenEntity, AmbientShipEntity, InteractablePropEntity, PropKind, WorldEntity};

pub fn spawn_living_world(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    pbr_lib: &PbrLibrary,
    planet_id: PlanetId,
    session: &GameSession,
) {
    let pdef = planet_def(planet_id);

    // 1. Ambient Walking Citizens bustling around the spaceport plaza & cantina approaches!
    let citizen_glbs = [
        "models/characters/Casual_M.glb#Scene0",
        "models/characters/Casual_F.glb#Scene0",
        "models/characters/Farmer_M.glb#Scene0",
        "models/characters/Suit_M.glb#Scene0",
        "models/characters/Formal_F.glb#Scene0",
        "models/characters/Medieval_F.glb#Scene0",
        "models/characters/Adventurer_F.glb#Scene0",
        "models/characters/Worker.glb#Scene0",
    ];
    let hub = pdef.settlements[0];
    let count = if matches!(planet_id, PlanetId::Tatooine | PlanetId::Naboo | PlanetId::Mustafar) { 14 } else { 8 };
    for i in 0..count {
        let ang = (i as f32 / count as f32) * std::f32::consts::TAU;
        let rad = 11.0 + (i % 3) as f32 * 5.2;
        let x = hub.x + ang.cos() * rad;
        let z = hub.z + ang.sin() * rad;
        let y = terrain_height(planet_id, x, z);

        let way_a = Vec3::new(hub.x + (ang + 0.5).cos() * rad, y, hub.z + (ang + 0.5).sin() * rad);
        let way_b = Vec3::new(hub.x + (ang + 2.2).cos() * (rad + 4.0), y, hub.z + (ang + 2.2).sin() * (rad + 4.0));
        let talking = i % 4 == 0;

        let root = commands.spawn((
            Transform::from_xyz(x, y, z),
            Visibility::Visible,
            AmbientCitizenEntity {
                home: way_a,
                target: way_b,
                speed: 1.85 + (i % 3) as f32 * 0.45,
                wait_timer: if talking { 999.0 } else { (i % 4) as f32 * 1.2 },
                fleeing: false,
            },
            RiggedCharacter {
                state: if talking { CharacterAnimState::TalkGesture } else { CharacterAnimState::Walk },
                phase: i as f32 * 0.9,
                ..default()
            },
            WorldEntity,
        )).id();

        let sc = commands.spawn((
            SceneRoot(asset_server.load(citizen_glbs[i % citizen_glbs.len()])),
            Transform::from_scale(Vec3::splat(0.96)).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            StylizeScene::character(None, 0.0),
        )).id();
        commands.entity(root).add_child(sc);
    }

    // 2. Ambient Sky Traffic! (Cruising Freighters, X-Wing Escorts, Patrol TIEs, Imperial Aces!)
    let traffic_specs = [
        ("Corellian Freighter", ShipClassId::Yt1300, 125.0f32, 62.0f32, 18.0f32, false, "#cbd2da", "#d4b054"),
        ("Rebel X-Wing Patrol", ShipClassId::XWing, 95.0, 44.0, 28.0, false, "#d9dde2", "#d94f3d"),
        ("Imperial TIE-01", ShipClassId::TieFighter, 82.0, 38.0, 34.0, true, "#8c96a2", "#4de37e"),
        ("Imperial TIE-02", ShipClassId::TieFighter, 108.0, 48.0, -30.0, true, "#7c8591", "#4de37e"),
        ("TIE Interceptor", ShipClassId::TieInterceptor, 138.0, 56.0, 38.0, true, "#6b737f", "#4de37e"),
        ("Cargo Shuttle", ShipClassId::UWing, 148.0, 74.0, -22.0, false, "#5a6875", "#d99b38"),
    ];
    for (i, (label, cls, rad, alt, spd, hostile, prim, acc)) in traffic_specs.iter().enumerate() {
        let ang = (i as f32 / traffic_specs.len() as f32) * std::f32::consts::TAU;
        let pos = Vec3::new(ang.cos() * *rad, *alt, ang.sin() * *rad);
        let root = commands.spawn((
            Transform::from_translation(pos),
            Visibility::Visible,
            AmbientShipEntity {
                label: (*label).to_string(),
                ship_class: *cls,
                orbit_center: Vec3::new(hub.x, *alt, hub.z),
                orbit_radius: *rad,
                angle: ang,
                angular_speed: *spd / (*rad).max(30.0),
                altitude: *alt,
                is_hostile: *hostile,
                hp: if *hostile { 160.0 } else { 400.0 },
                max_hp: if *hostile { 160.0 } else { 400.0 },
                vel: Vec3::ZERO,
            },
            WorldEntity,
        )).id();

        match cls {
            ShipClassId::TieFighter => spawn_tie_fighter_mesh(commands, root, meshes, sty_mats, std_mats, pbr_lib, prim, acc, false),
            ShipClassId::TieInterceptor => spawn_tie_fighter_mesh(commands, root, meshes, sty_mats, std_mats, pbr_lib, prim, acc, true),
            ShipClassId::XWing => spawn_x_wing_mesh(commands, root, meshes, sty_mats, std_mats, pbr_lib, prim, acc),
            ShipClassId::Yt1300 => spawn_yt1300_mesh(commands, root, meshes, sty_mats, std_mats, pbr_lib, prim, acc),
            _ => {
                let sc = commands.spawn((
                    SceneRoot(asset_server.load("models/ships/Insurgent.glb#Scene0")),
                    Transform::from_scale(Vec3::splat(1.35)),
                    StylizeScene::interactable(None, 0.0),
                )).id();
                commands.entity(root).add_child(sc);
            }
        }
    }

    // 3. Rare Wild Landed Ship Encounter / Rumor Cache! (~25% chance naturally, guaranteed if player asked Bounty Hunter for a rumor!)
    let seed = (planet_id as u32 + 13) as u64;
    let has_rumor = session.active_rumors.iter().any(|r| r.planet_id == planet_id);
    if has_rumor || seed % 4 == 0 {
        let (rx, rz) = session.active_rumors.iter().find(|r| r.planet_id == planet_id).map(|r| (r.x, r.z)).unwrap_or((118.0, 96.0));
        let ry = terrain_height(planet_id, rx, rz);
        let wild_root = commands.spawn((
            Transform::from_xyz(rx, ry + 1.8, rz).with_rotation(Quat::from_rotation_y(1.1)),
            Visibility::Visible,
            WorldEntity,
        )).id();
        spawn_yt1300_mesh(commands, wild_root, meshes, sty_mats, std_mats, pbr_lib, "#7a7066", "#d99b38");
        commands.spawn((
            Transform::from_xyz(rx + 6.5, ry + 0.5, rz + 4.5),
            InteractablePropEntity { kind: PropKind::WildLootCache, label: "Salvage Smuggler Cache (+240 CR, +1 Beskar)".into() },
            WorldEntity,
        ));
    }
}

pub fn update_living_world(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut citizen_q: Query<(&mut Transform, &mut AmbientCitizenEntity, &mut RiggedCharacter), Without<AmbientShipEntity>>,
    mut ship_q: Query<(&mut Transform, &mut AmbientShipEntity), Without<AmbientCitizenEntity>>,
) {
    let dt = time.delta_secs();
    let planet = session.current_planet;

    // Update ambient walking citizens
    for (mut tf, mut cit, mut rig) in &mut citizen_q {
        if cit.wait_timer > 0.0 && cit.wait_timer < 500.0 {
            cit.wait_timer -= dt;
            rig.state = CharacterAnimState::Idle;
            continue;
        }
        if cit.wait_timer >= 500.0 {
            rig.state = CharacterAnimState::TalkGesture;
            continue;
        }
        let to = Vec3::new(cit.target.x - tf.translation.x, 0.0, cit.target.z - tf.translation.z);
        let dist = to.length();
        if dist < 1.2 {
            let old = cit.home;
            cit.home = cit.target;
            cit.target = old;
            cit.wait_timer = 1.6;
            rig.state = CharacterAnimState::Idle;
        } else {
            let dir = to / dist;
            let spd = if cit.fleeing { cit.speed * 2.2 } else { cit.speed };
            tf.translation.x += dir.x * spd * dt;
            tf.translation.z += dir.z * spd * dt;
            tf.translation.y = terrain_height(planet, tf.translation.x, tf.translation.z);
            let target_yaw = dir.x.atan2(dir.z) + std::f32::consts::PI;
            tf.rotation = tf.rotation.slerp(Quat::from_rotation_y(target_yaw), (dt * 6.0).clamp(0.1, 1.0));
            rig.state = if cit.fleeing { CharacterAnimState::Run } else { CharacterAnimState::Walk };
        }
    }

    // Update overhead cruising starships, freighters, X-Wings & hostile TIE patrols!
    for (mut tf, mut ship) in &mut ship_q {
        let prev = tf.translation;
        ship.angle += ship.angular_speed * dt;
        let next_x = ship.orbit_center.x + ship.angle.cos() * ship.orbit_radius;
        let next_z = ship.orbit_center.z + ship.angle.sin() * ship.orbit_radius;
        let next_y = ship.altitude + (ship.angle * 2.0).sin() * 6.0;
        let next = Vec3::new(next_x, next_y, next_z);
        let fwd = (next - prev).normalize_or_zero();
        ship.vel = if dt > 0.0001 { (next - prev) / dt } else { Vec3::ZERO };
        tf.translation = next;
        if fwd.length_squared() > 0.01 {
            let bank = if ship.angular_speed > 0.0 { -0.32 } else { 0.32 };
            let look = Quat::IDENTITY * Transform::from_translation(next).looking_to(fwd, Vec3::Y).rotation;
            tf.rotation = look * Quat::from_rotation_z(bank);
        }
    }

    // Decay GTA-style Imperial Heat slowly when out of combat
    if session.imperial_heat > 0 {
        session.heat_decay_timer -= dt;
        if session.heat_decay_timer <= 0.0 {
            session.imperial_heat = session.imperial_heat.saturating_sub(1);
            session.heat_decay_timer = 24.0;
            let heat = session.imperial_heat;
            session.push_toast(format!("Imperial heat dropped to {heat}"), false);
        }
    }
}
