use bevy::prelude::*;
use starwars_shared::*;

use crate::audio::{AudioEngine, SfxKind};
use crate::net::NetworkBridge;
use crate::render::stylized_material::{StylizeScene, StylizedExtension, StylizedMaterial};
use crate::state::{GameSession, QuickSlot};
use crate::util::hex_to_color;
use crate::world::terrain::terrain_height;
use crate::world::{PlacedBuildEntity, StationEntity, WorldEntity, WorldState};

#[derive(Component)]
pub struct BuildGhost;

pub fn respawn_planet_builds(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    session: &GameSession,
) {
    let pdef = planet_def(session.current_planet);
    for b in &session.planet_builds {
        if b.deleted || b.planet_id != session.current_planet {
            continue;
        }
        spawn_single_build(commands, asset_server, meshes, sty_mats, b, pdef.shadow_tint);
    }
}

fn spawn_single_build(
    commands: &mut Commands,
    _asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    b: &PlacedBuild,
    shadow_tint: [f32; 3],
) {
    let Some(def) = build_piece(&b.piece_id) else { return };
    let mat = sty_mats.add(StylizedMaterial {
        base: StandardMaterial {
            base_color: hex_to_color(&b.color),
            perceptual_roughness: 0.58,
            metallic: 0.35,
            ..default()
        },
        extension: StylizedExtension::interactable(shadow_tint, [1.0, 0.9, 0.72]),
    });
    let mut ec = commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(def.size[0], def.size[1], def.size[2]))),
        MeshMaterial3d(mat),
        Transform::from_xyz(b.x, b.y + def.size[1] * 0.5, b.z)
            .with_rotation(Quat::from_rotation_y(b.rot_y)),
        PlacedBuildEntity { build_id: b.id.clone() },
        WorldEntity,
    ));
    if let Some(st) = def.station_type {
        ec.insert(StationEntity {
            station_type: st,
            tier: 2,
            label: def.name.to_string(),
        });
    }
    let _ = StylizeScene::world;
}

pub fn update_build_system(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sty_mats: ResMut<Assets<StylizedMaterial>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut session: ResMut<GameSession>,
    wstate: Res<WorldState>,
    net: Res<NetworkBridge>,
    audio: Res<AudioEngine>,
    mut ghost_q: Query<(Entity, &mut Transform, &mut Visibility), With<BuildGhost>>,
    cam_q: Query<&Transform, (With<Camera3d>, Without<BuildGhost>)>,
) {
    let in_build = session.quick_slot == QuickSlot::Build && !session.any_modal_open();
    if ghost_q.is_empty() {
        let gm = std_mats.add(StandardMaterial {
            base_color: Color::srgba(0.85, 0.61, 0.22, 0.42),
            alpha_mode: AlphaMode::Blend,
            emissive: LinearRgba::rgb(0.65, 0.44, 0.14),
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(2.0, 1.5, 2.0))),
            MeshMaterial3d(gm),
            Transform::IDENTITY,
            Visibility::Hidden,
            BuildGhost,
        ));
        return;
    }

    let Ok((_, mut gtf, mut gvis)) = ghost_q.single_mut() else { return };
    if !in_build {
        *gvis = Visibility::Hidden;
        return;
    }
    *gvis = Visibility::Visible;

    if keys.just_pressed(KeyCode::KeyG) {
        session.build_rot_y += std::f32::consts::FRAC_PI_4;
    }
    if keys.just_pressed(KeyCode::BracketRight) {
        session.build_piece_idx = (session.build_piece_idx + 1) % BUILD_PIECES.len();
    }
    if keys.just_pressed(KeyCode::BracketLeft) {
        session.build_piece_idx = (session.build_piece_idx + BUILD_PIECES.len() - 1) % BUILD_PIECES.len();
    }

    let Ok(cam_tf) = cam_q.single() else { return };
    let forward = cam_tf.forward().as_vec3();
    let flat_f = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
    let mut target = cam_tf.translation + flat_f * 7.0;
    target.x = (target.x * 2.0).round() * 0.5;
    target.z = (target.z * 2.0).round() * 0.5;
    target.y = terrain_height(session.current_planet, target.x, target.z);

    let piece = &BUILD_PIECES[session.build_piece_idx % BUILD_PIECES.len()];
    gtf.translation = Vec3::new(target.x, target.y + piece.size[1] * 0.5, target.z);
    gtf.rotation = Quat::from_rotation_y(session.build_rot_y);
    gtf.scale = Vec3::new(piece.size[0] * 0.5, piece.size[1] / 1.5, piece.size[2] * 0.5);

    if mouse.just_pressed(MouseButton::Left) && wstate.cursor_locked {
        let Some(hero) = session.active_hero().cloned() else { return };
        let cost = compute_crafting_cost(piece.cost, hero.tech_level, hero.identity.archetype, 1.0);
        if !has_resources(&hero.inventory, &cost) {
            session.push_toast(format!("Insufficient materials for {}", piece.name), true);
            return;
        }
        let cur_planet = session.current_planet;
        if let Some(hm) = session.active_hero_mut() {
            spend_resources(&mut hm.inventory, &cost);
            hm.stats.builds_placed += 1;
            if piece.station_type == Some(StationType::Medbay) {
                hm.home_spawn = HomeSpawn {
                    kind: HomeSpawnType::Base,
                    planet_id: cur_planet,
                    ship_id: None,
                    build_id: None,
                    x: target.x,
                    y: target.y,
                    z: target.z + 2.4,
                };
            }
        }
        let b = PlacedBuild {
            id: make_id("bld"),
            owner_hero_id: hero.id,
            owner_name: hero.identity.name,
            planet_id: session.current_planet,
            piece_id: piece.id.to_string(),
            x: target.x,
            y: target.y,
            z: target.z,
            rot_y: session.build_rot_y,
            scale: 1.0,
            color: piece.default_color.to_string(),
            custom_label: None,
            ship_id: None,
            created_at: now_iso(),
            updated_at: now_iso(),
            deleted: false,
        };
        let pdef = planet_def(session.current_planet);
        spawn_single_build(&mut commands, &asset_server, &mut meshes, &mut sty_mats, &b, pdef.shadow_tint);
        session.planet_builds.push(b.clone());
        session.save.dirty_builds.push(b.clone());
        session.record_mission_progress(MissionGoalType::Build, 1);
        session.save_local();
        net.send_ws(ClientWsMessage::BuildPlace { build: b });
        audio.play_sfx(SfxKind::BuildPlace, session.save.settings.master_volume);
        session.push_toast(format!("Placed {}", piece.name), false);
    }
}
