use bevy::prelude::*;
use starwars_shared::{default_ship_preset, ship_catalog_entry, ShipClassId, ShipModuleType};

use crate::render::pbr_library::{pbr_stylized_material, PbrKind, PbrLibrary};
use crate::render::stylized_material::{StylizeScene, StylizedExtension, StylizedMaterial};
use crate::state::GameSession;
use crate::util::hex_to_color;
use crate::world::terrain::terrain_height;
use crate::world::{PlayerShipEntity, PlayerSpeederEntity, WorldEntity, WorldState};

#[derive(Component)]
pub struct XWingFoil {
    pub sign_y: f32,
    pub sign_x: f32,
}

#[derive(Component)]
pub struct ShipEnginePlume;

pub fn spawn_tie_fighter_mesh(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    pbr_lib: &PbrLibrary,
    primary_hex: &str,
    accent_hex: &str,
    interceptor: bool,
) {
    let hull_mat = pbr_stylized_material(
        sty_mats,
        pbr_lib,
        PbrKind::Metal,
        hex_to_color(primary_hex),
        2.0,
        0.54,
        0.65,
        StylizedExtension::interactable([0.28, 0.34, 0.44], [1.0, 0.92, 0.80]),
    );
    let solar_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.13, 0.17),
        perceptual_roughness: 0.38,
        metallic: 0.45,
        ..default()
    });
    let frame_mat = std_mats.add(StandardMaterial {
        base_color: hex_to_color(primary_hex),
        perceptual_roughness: 0.48,
        metallic: 0.7,
        ..default()
    });
    let glass_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.14, 0.18),
        perceptual_roughness: 0.10,
        metallic: 0.9,
        ..default()
    });
    let ion_mat = std_mats.add(StandardMaterial {
        base_color: hex_to_color(accent_hex),
        emissive: LinearRgba::from(hex_to_color(accent_hex)) * 3.8,
        unlit: true,
        ..default()
    });

    commands.entity(parent).with_children(|p| {
        // Spherical TIE cockpit ball pod + octagonal viewport + chin laser cannons + rear twin ion vents
        p.spawn((Mesh3d(meshes.add(Sphere::new(1.38))), MeshMaterial3d(hull_mat.clone()), Transform::IDENTITY));
        p.spawn((Mesh3d(meshes.add(Cylinder::new(0.82, 0.25))), MeshMaterial3d(glass_mat), Transform::from_xyz(0.0, 0.05, -1.25).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
        p.spawn((Mesh3d(meshes.add(Torus::new(0.68, 0.86))), MeshMaterial3d(frame_mat.clone()), Transform::from_xyz(0.0, 0.05, -1.28).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
        // Chin laser tips
        for side in [-0.42f32, 0.42] {
            p.spawn((Mesh3d(meshes.add(Cylinder::new(0.06, 0.65))), MeshMaterial3d(ion_mat.clone()), Transform::from_xyz(side, -0.95, -1.22).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
            // Rear twin ion vents
            p.spawn((Mesh3d(meshes.add(Sphere::new(0.24))), MeshMaterial3d(ion_mat.clone()), Transform::from_xyz(side * 1.1, 0.0, 1.32), ShipEnginePlume));
        }
        // Horizontal wing pylons
        p.spawn((Mesh3d(meshes.add(Cylinder::new(0.42, 4.9))), MeshMaterial3d(hull_mat.clone()), Transform::from_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))));

        // Twin iconic hexagonal solar wing panels (or 4 swept daggers for TIE Interceptor!)
        for side in [-2.55f32, 2.55] {
            if interceptor {
                for dy in [-1.05f32, 1.05] {
                    let ang = if dy > 0.0 { -0.45 } else { 0.45 } * side.signum();
                    p.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.14, 2.55, 6.4))),
                        MeshMaterial3d(solar_mat.clone()),
                        Transform::from_xyz(side, dy, -0.2).with_rotation(Quat::from_rotation_z(ang)),
                    ));
                    p.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.20, 0.24, 6.8))),
                        MeshMaterial3d(frame_mat.clone()),
                        Transform::from_xyz(side + (if side > 0.0 { 0.45 } else { -0.45 }), dy * 1.9, -0.4),
                    ));
                }
            } else {
                // Iconic flat beveled TIE/ln hexagonal wing
                p.spawn((Mesh3d(meshes.add(Cylinder::new(2.95, 0.14).mesh().resolution(6))), MeshMaterial3d(solar_mat.clone()), Transform::from_xyz(side, 0.0, 0.0).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2))));
                p.spawn((Mesh3d(meshes.add(Cuboid::new(0.22, 5.1, 0.26))), MeshMaterial3d(frame_mat.clone()), Transform::from_xyz(side, 0.0, 0.0)));
                for ang in [0.0f32, 1.047, 2.094] {
                    p.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.22, 0.22, 5.85))),
                        MeshMaterial3d(frame_mat.clone()),
                        Transform::from_xyz(side, 0.0, 0.0).with_rotation(Quat::from_rotation_x(ang)),
                    ));
                }
            }
        }
    });
}

pub fn spawn_x_wing_mesh(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    pbr_lib: &PbrLibrary,
    primary_hex: &str,
    accent_hex: &str,
) {
    let hull_mat = pbr_stylized_material(
        sty_mats,
        pbr_lib,
        PbrKind::Metal,
        hex_to_color(primary_hex),
        2.0,
        0.58,
        0.48,
        StylizedExtension::interactable([0.28, 0.34, 0.44], [1.0, 0.92, 0.80]),
    );
    let stripe_mat = std_mats.add(StandardMaterial {
        base_color: hex_to_color(accent_hex),
        perceptual_roughness: 0.48,
        metallic: 0.35,
        ..default()
    });
    let canopy_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.16, 0.22),
        perceptual_roughness: 0.10,
        metallic: 0.92,
        ..default()
    });
    let engine_glow = std_mats.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.48, 0.62),
        emissive: LinearRgba::rgb(4.2, 1.15, 1.65),
        unlit: true,
        ..default()
    });
    let r2_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.90, 0.96),
        perceptual_roughness: 0.35,
        ..default()
    });
    let r2_blue = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.48, 0.88),
        perceptual_roughness: 0.35,
        ..default()
    });

    commands.entity(parent).with_children(|p| {
        // Tapered fuselage & nose cone
        p.spawn((Mesh3d(meshes.add(Cuboid::new(1.25, 0.98, 7.6))), MeshMaterial3d(hull_mat.clone()), Transform::from_xyz(0.0, 0.0, 0.4)));
        p.spawn((Mesh3d(meshes.add(Cuboid::new(0.82, 0.68, 3.6))), MeshMaterial3d(hull_mat.clone()), Transform::from_xyz(0.0, -0.05, -4.6)));
        // Red Squadron nose stripes
        p.spawn((Mesh3d(meshes.add(Cuboid::new(1.30, 0.20, 2.2))), MeshMaterial3d(stripe_mat.clone()), Transform::from_xyz(0.0, 0.02, -1.8)));
        // Canopy cockpit
        p.spawn((Mesh3d(meshes.add(Cuboid::new(0.92, 0.56, 2.1))), MeshMaterial3d(canopy_mat), Transform::from_xyz(0.0, 0.66, 0.2).with_rotation(Quat::from_rotation_x(-0.18))));
        // R2 Astromech dome tucked right behind cockpit!
        p.spawn((Mesh3d(meshes.add(Sphere::new(0.32))), MeshMaterial3d(r2_mat), Transform::from_xyz(0.0, 0.56, 1.85)));
        p.spawn((Mesh3d(meshes.add(Cylinder::new(0.24, 0.14))), MeshMaterial3d(r2_blue), Transform::from_xyz(0.0, 0.72, 1.85)));

        // 4 Articulated S-Foil Wings (smoothly pivot into X-attack formation in flight!)
        for sx in [-1.0f32, 1.0] {
            for sy in [-1.0f32, 1.0] {
                p.spawn((
                    Transform::from_xyz(sx * 0.62, sy * 0.24, 2.4)
                        .with_rotation(Quat::from_rotation_z(sy * sx * 0.28)),
                    Visibility::Visible,
                    XWingFoil { sign_x: sx, sign_y: sy },
                ))
                .with_children(|f| {
                    f.spawn((
                        Mesh3d(meshes.add(Cuboid::new(4.1, 0.14, 1.85))),
                        MeshMaterial3d(hull_mat.clone()),
                        Transform::from_xyz(sx * 2.05, 0.0, 0.0),
                    ));
                    f.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.75, 0.17, 1.9))),
                        MeshMaterial3d(stripe_mat.clone()),
                        Transform::from_xyz(sx * 3.1, 0.0, 0.0),
                    ));
                    f.spawn((
                        Mesh3d(meshes.add(Cylinder::new(0.34, 2.3))),
                        MeshMaterial3d(hull_mat.clone()),
                        Transform::from_xyz(sx * 0.72, sy * 0.12, 0.25)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                    ));
                    f.spawn((
                        Mesh3d(meshes.add(Sphere::new(0.28))),
                        MeshMaterial3d(engine_glow.clone()),
                        Transform::from_xyz(sx * 0.72, sy * 0.12, 1.48),
                        ShipEnginePlume,
                    ));
                    f.spawn((
                        Mesh3d(meshes.add(Cylinder::new(0.065, 3.6))),
                        MeshMaterial3d(hull_mat.clone()),
                        Transform::from_xyz(sx * 4.05, 0.0, -1.75)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                    ));
                    f.spawn((
                        Mesh3d(meshes.add(Sphere::new(0.11))),
                        MeshMaterial3d(stripe_mat.clone()),
                        Transform::from_xyz(sx * 4.05, 0.0, -3.55),
                    ));
                });
            }
        }
    });
}

pub fn spawn_yt1300_mesh(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    pbr_lib: &PbrLibrary,
    primary_hex: &str,
    accent_hex: &str,
) {
    let hull_mat = pbr_stylized_material(
        sty_mats,
        pbr_lib,
        PbrKind::Metal,
        hex_to_color(primary_hex),
        3.0,
        0.64,
        0.46,
        StylizedExtension::interactable([0.28, 0.34, 0.44], [1.0, 0.92, 0.80]),
    );
    let accent_mat = std_mats.add(StandardMaterial {
        base_color: hex_to_color(accent_hex),
        perceptual_roughness: 0.55,
        ..default()
    });
    let ion_blue = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.45, 0.82, 1.0),
        emissive: LinearRgba::rgb(1.4, 3.2, 5.0),
        unlit: true,
        ..default()
    });
    commands.entity(parent).with_children(|p| {
        // Saucer freighter disc
        p.spawn((Mesh3d(meshes.add(Cylinder::new(5.6, 1.45).mesh().resolution(24))), MeshMaterial3d(hull_mat.clone()), Transform::IDENTITY));
        // Twin forward Corellian mandibles
        for side in [-1.55f32, 1.55] {
            p.spawn((Mesh3d(meshes.add(Cuboid::new(2.05, 1.15, 5.2))), MeshMaterial3d(hull_mat.clone()), Transform::from_xyz(side, 0.0, -5.0)));
            p.spawn((Mesh3d(meshes.add(Cuboid::new(1.1, 1.22, 1.6))), MeshMaterial3d(accent_mat.clone()), Transform::from_xyz(side, 0.02, -4.4)));
        }
        // Offset tubular cockpit corridor & pod
        p.spawn((Mesh3d(meshes.add(Cylinder::new(0.85, 4.4))), MeshMaterial3d(hull_mat.clone()), Transform::from_xyz(4.3, 0.1, -1.6).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
        p.spawn((Mesh3d(meshes.add(Sphere::new(0.95))), MeshMaterial3d(hull_mat.clone()), Transform::from_xyz(4.3, 0.15, -3.7)));
        // Dorsal quad turret & sensor dish
        p.spawn((Mesh3d(meshes.add(Cylinder::new(1.1, 0.45))), MeshMaterial3d(accent_mat), Transform::from_xyz(0.0, 0.88, 0.0)));
        p.spawn((Mesh3d(meshes.add(Cylinder::new(0.92, 0.14))), MeshMaterial3d(hull_mat), Transform::from_xyz(-2.2, 1.35, -1.4).with_rotation(Quat::from_rotation_x(0.7))));
        // Wide glowing sublight drive bar
        p.spawn((Mesh3d(meshes.add(Cuboid::new(6.8, 0.72, 0.35))), MeshMaterial3d(ion_blue), Transform::from_xyz(0.0, 0.0, 5.45), ShipEnginePlume));
    });
}

pub fn spawn_player_ship(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    pbr_lib: &PbrLibrary,
    session: &GameSession,
    wstate: &mut WorldState,
) {
    let Some(hero) = session.active_hero() else { return };
    let preset = default_ship_preset(hero.identity.archetype);
    let ship = session.active_ship();
    let ship_class = ship.map(|s| s.ship_class).unwrap_or(ShipClassId::Delta7);
    let (pos, yaw, primary, accent) = if let Some(s) = ship {
        let py = terrain_height(session.current_planet, s.parked_position.x, s.parked_position.z);
        let h_off = match ship_class {
            ShipClassId::TieFighter | ShipClassId::TieInterceptor => 3.15,
            ShipClassId::XWing => 1.85,
            _ => 1.60,
        };
        (Vec3::new(s.parked_position.x, py + h_off, s.parked_position.z), s.parked_rotation_y, s.paint_primary.clone(), s.paint_accent.clone())
    } else {
        let py = terrain_height(session.current_planet, 22.0, 10.0);
        (Vec3::new(22.0, py + 1.60, 10.0), -0.65, preset.primary.to_string(), preset.accent.to_string())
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

    match ship_class {
        ShipClassId::TieFighter => spawn_tie_fighter_mesh(commands, root, meshes, sty_mats, std_mats, pbr_lib, &primary, &accent, false),
        ShipClassId::TieInterceptor => spawn_tie_fighter_mesh(commands, root, meshes, sty_mats, std_mats, pbr_lib, &primary, &accent, true),
        ShipClassId::XWing => spawn_x_wing_mesh(commands, root, meshes, sty_mats, std_mats, pbr_lib, &primary, &accent),
        ShipClassId::Yt1300 => spawn_yt1300_mesh(commands, root, meshes, sty_mats, std_mats, pbr_lib, &primary, &accent),
        _ => {
            let glb_name = ship_catalog_entry(ship_class).glb_name;
            let sc = commands
                .spawn((
                    SceneRoot(asset_server.load(format!("models/ships/{glb_name}#Scene0"))),
                    Transform::from_scale(Vec3::splat(1.45)),
                    StylizeScene::interactable(Some(hex_to_color(&primary)), 0.25),
                ))
                .id();
            commands.entity(root).add_child(sc);
            let glow_mat = std_mats.add(StandardMaterial {
                base_color: hex_to_color(&accent),
                emissive: LinearRgba::from(hex_to_color(&accent)) * 3.2,
                unlit: true,
                ..default()
            });
            commands.entity(root).with_children(|p| {
                for side in [-1.4f32, 1.4] {
                    p.spawn((Mesh3d(meshes.add(Sphere::new(0.40))), MeshMaterial3d(glow_mat.clone()), Transform::from_xyz(side, 0.0, 4.2), ShipEnginePlume));
                }
            });
        }
    }

    // Dynamic custom modular attachments installed via Shipyard Builder!
    let mod_mat = sty_mats.add(StylizedMaterial {
        base: StandardMaterial {
            base_color: hex_to_color(&accent),
            perceptual_roughness: 0.42,
            metallic: 0.58,
            ..default()
        },
        extension: StylizedExtension::interactable([0.28, 0.34, 0.44], [1.0, 0.9, 0.72]),
    });
    let glow_mat = std_mats.add(StandardMaterial {
        base_color: hex_to_color(&accent),
        emissive: LinearRgba::from(hex_to_color(&accent)) * 2.8,
        unlit: true,
        ..default()
    });
    if let Some(s) = ship {
        commands.entity(root).with_children(|p| {
            for m in &s.modules {
                match m.kind {
                    ShipModuleType::DorsalFin => {
                        p.spawn((Mesh3d(meshes.add(Cuboid::new(0.24, 1.6, 2.0))), MeshMaterial3d(mod_mat.clone()), Transform::from_xyz(m.x, m.y + 1.5, m.z)));
                    }
                    ShipModuleType::Hyperdrive => {
                        if !matches!(ship_class, ShipClassId::Yt1300 | ShipClassId::TieFighter | ShipClassId::TieInterceptor | ShipClassId::XWing) {
                            p.spawn((Mesh3d(meshes.add(Torus::new(2.06, 2.34))), MeshMaterial3d(glow_mat.clone()), Transform::from_xyz(0.0, 0.2, 3.6).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
                        }
                    }
                    ShipModuleType::TorpedoLauncher => {
                        p.spawn((Mesh3d(meshes.add(Cylinder::new(0.22, 1.1))), MeshMaterial3d(mod_mat.clone()), Transform::from_xyz(0.0, -0.78, -2.1).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))));
                    }
                    ShipModuleType::ShieldGenerator => {
                        p.spawn((Mesh3d(meshes.add(Sphere::new(0.55))), MeshMaterial3d(glow_mat.clone()), Transform::from_xyz(0.0, 1.05, 0.9)));
                    }
                    ShipModuleType::SensorArray => {
                        p.spawn((Mesh3d(meshes.add(Cylinder::new(0.68, 0.12))), MeshMaterial3d(mod_mat.clone()), Transform::from_xyz(-1.6, 1.25, -0.5).with_rotation(Quat::from_rotation_x(0.6))));
                    }
                    _ => {}
                }
            }
        });
    }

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
    mut ship_q: Query<&mut Transform, (With<PlayerShipEntity>, Without<PlayerSpeederEntity>, Without<XWingFoil>)>,
    mut speeder_q: Query<&mut Transform, (With<PlayerSpeederEntity>, Without<PlayerShipEntity>, Without<XWingFoil>)>,
    mut foil_q: Query<(&mut Transform, &XWingFoil), (Without<PlayerShipEntity>, Without<PlayerSpeederEntity>)>,
) {
    let dt = time.delta_secs();
    for mut tf in &mut ship_q {
        tf.translation = wstate.ship_pos;
        tf.rotation = Quat::from_euler(EulerRot::YXZ, wstate.ship_yaw, wstate.ship_pitch, wstate.ship_roll);
    }
    let target_foil = if session.in_ship { 0.30 } else { 0.03 };
    for (mut tf, foil) in &mut foil_q {
        let ang = foil.sign_y * foil.sign_x * target_foil;
        tf.rotation = tf.rotation.slerp(Quat::from_rotation_z(ang), (dt * 4.5).clamp(0.05, 1.0));
    }
    for mut tf in &mut speeder_q {
        tf.translation = wstate.speeder_pos;
        tf.rotation = Quat::from_rotation_y(wstate.speeder_yaw);
    }
}
