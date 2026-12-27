use bevy::prelude::*;
use starwars_shared::{default_ship_preset, ShipModuleType};

use crate::render::stylized_material::{StylizeScene, StylizedExtension, StylizedMaterial};
use crate::state::GameSession;
use crate::util::hex_to_color;
use crate::world::terrain::terrain_height;
use crate::world::{PlayerShipEntity, PlayerSpeederEntity, WorldEntity, WorldState};

pub fn spawn_player_ship(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    session: &GameSession,
    wstate: &mut WorldState,
) {
    let Some(hero) = session.active_hero() else { return };
    let preset = default_ship_preset(hero.identity.archetype);
    let ship = session.active_ship();
    let (pos, yaw, primary, accent) = if let Some(s) = ship {
        let py = terrain_height(session.current_planet, s.parked_position.x, s.parked_position.z);
        (
            Vec3::new(s.parked_position.x, py + 1.45, s.parked_position.z),
            s.parked_rotation_y,
            s.paint_primary.clone(),
            s.paint_accent.clone(),
        )
    } else {
        let py = terrain_height(session.current_planet, 22.0, 10.0);
        (
            Vec3::new(22.0, py + 1.45, 10.0),
            -0.65,
            preset.primary.to_string(),
            preset.accent.to_string(),
        )
    };
    wstate.ship_pos = pos;
    wstate.ship_yaw = yaw;

    let root = commands
        .spawn((
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Visible,
            PlayerShipEntity,
            WorldEntity,
        ))
        .id();

    let hull_path = format!("models/ships/{}#Scene0", preset.glb_name);
    let sc = commands
        .spawn((
            SceneRoot(asset_server.load(hull_path)),
            Transform::from_scale(Vec3::splat(1.75)),
            StylizeScene::interactable(Some(hex_to_color(&primary)), 0.25),
        ))
        .id();
    commands.entity(root).add_child(sc);

    // Add glowing ion engine plumes + modular accent attachments from custom ship config
    let glow_mat = std_mats.add(StandardMaterial {
        base_color: hex_to_color(&accent),
        emissive: LinearRgba::from(hex_to_color(&accent)) * 2.8,
        unlit: true,
        ..default()
    });
    let mod_mat = sty_mats.add(StylizedMaterial {
        base: StandardMaterial {
            base_color: hex_to_color(&accent),
            perceptual_roughness: 0.4,
            metallic: 0.55,
            ..default()
        },
        extension: StylizedExtension::interactable([0.28, 0.34, 0.44], [1.0, 0.9, 0.72]),
    });

    commands.entity(root).with_children(|p| {
        for side in [-1.5, 1.5] {
            p.spawn((
                Mesh3d(meshes.add(Sphere::new(0.45))),
                MeshMaterial3d(glow_mat.clone()),
                Transform::from_xyz(side, 0.0, 4.4),
            ));
        }
        if let Some(s) = ship {
            for m in &s.modules {
                match m.kind {
                    ShipModuleType::DorsalFin => {
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.28, 1.8, 2.2))),
                            MeshMaterial3d(mod_mat.clone()),
                            Transform::from_xyz(m.x, m.y + 1.5, m.z),
                        ));
                    }
                    ShipModuleType::Hyperdrive => {
                        p.spawn((
                            Mesh3d(meshes.add(Torus::new(2.06, 2.34))),
                            MeshMaterial3d(glow_mat.clone()),
                            Transform::from_xyz(0.0, 0.2, 3.6).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                        ));
                    }
                    _ => {}
                }
            }
        }
    });

    // Spawn parked Hover Speeder beside the landing pad!
    let sp_x = pos.x - 10.5;
    let sp_z = pos.z + 6.0;
    let sp_y = terrain_height(session.current_planet, sp_x, sp_z) + 0.65;
    wstate.speeder_pos = Vec3::new(sp_x, sp_y, sp_z);
    wstate.speeder_yaw = yaw + 0.4;
    commands.spawn((
        SceneRoot(asset_server.load("models/ships/craft_speederA.glb#Scene0")),
        Transform::from_xyz(sp_x, sp_y, sp_z)
            .with_rotation(Quat::from_rotation_y(wstate.speeder_yaw))
            .with_scale(Vec3::splat(2.1)),
        StylizeScene::interactable(Some(hex_to_color(&accent)), 0.35),
        PlayerSpeederEntity,
        WorldEntity,
    ));
}

pub fn update_ship_and_speeder(
    time: Res<Time>,
    session: Res<GameSession>,
    wstate: Res<WorldState>,
    mut ship_q: Query<&mut Transform, (With<PlayerShipEntity>, Without<PlayerSpeederEntity>)>,
    mut sp_q: Query<&mut Transform, (With<PlayerSpeederEntity>, Without<PlayerShipEntity>)>,
) {
    let t = time.elapsed_secs();
    for mut tf in &mut ship_q {
        let hover = if session.in_ship { 0.0 } else { (t * 1.1).sin() * 0.04 };
        tf.translation = wstate.ship_pos + Vec3::Y * hover;
        tf.rotation = Quat::from_euler(EulerRot::YXZ, wstate.ship_yaw, wstate.ship_pitch, 0.0);
    }
    for mut tf in &mut sp_q {
        let hover = (t * 2.4).sin() * 0.08;
        tf.translation = wstate.speeder_pos + Vec3::Y * hover;
        tf.rotation = Quat::from_rotation_y(wstate.speeder_yaw);
    }
}
