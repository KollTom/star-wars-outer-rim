use bevy::prelude::*;
use starwars_shared::StationType;

use crate::render::pbr_library::{pbr_stylized_material, PbrKind, PbrLibrary};
use crate::render::stylized_material::{StylizedExtension, StylizedMaterial};
use crate::state::GameSession;
use crate::world::{InteractablePropEntity, PropKind, StationEntity};

pub const SHIP_CABIN_ORIGIN: Vec3 = Vec3::new(0.0, 260.0, 0.0);

#[derive(Component)]
pub struct ShipInteriorEntity;

/// Spawns a richly furnished, walkable Starship Interior (Cockpit, Crew Lounge, Sabacc Table,
/// Hyperdrive Core, Weapon/Armor Workbenches, Bacta Pod, Boarding Ramp) at Y=260 whenever boarded!
pub fn sync_ship_interior_scene(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sty_mats: ResMut<Assets<StylizedMaterial>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    pbr_lib: Res<PbrLibrary>,
    session: Res<GameSession>,
    existing: Query<Entity, With<ShipInteriorEntity>>,
    mut built_for: Local<Option<String>>,
) {
    if !session.in_ship_interior {
        if built_for.is_some() {
            for e in &existing {
                commands.entity(e).despawn();
            }
            *built_for = None;
        }
        return;
    }

    let ship_id = session.active_ship().map(|s| s.id.clone()).unwrap_or_else(|| "default".into());
    if built_for.as_ref() == Some(&ship_id) {
        return;
    }
    for e in &existing {
        commands.entity(e).despawn();
    }
    *built_for = Some(ship_id);

    let o = SHIP_CABIN_ORIGIN;
    let hull_mat = pbr_stylized_material(&mut sty_mats, &pbr_lib, PbrKind::Metal, Color::srgb(0.66, 0.69, 0.74), 5.0, 0.56, 0.42, StylizedExtension::world([0.34, 0.40, 0.52]));
    let floor_mat = pbr_stylized_material(&mut sty_mats, &pbr_lib, PbrKind::Grate, Color::srgb(0.58, 0.61, 0.66), 8.0, 0.62, 0.36, StylizedExtension::world([0.30, 0.36, 0.46]));
    let pad_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.28, 0.32, 0.38),
        perceptual_roughness: 0.65,
        ..default()
    });
    let holo_blue = std_mats.add(StandardMaterial {
        base_color: Color::srgba(0.32, 0.72, 1.0, 0.78),
        emissive: LinearRgba::rgb(0.95, 2.4, 4.2),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let amber_strip = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.72, 0.32),
        emissive: LinearRgba::rgb(2.6, 1.65, 0.5),
        unlit: true,
        ..default()
    });
    let glass = std_mats.add(StandardMaterial {
        base_color: Color::srgba(0.16, 0.26, 0.38, 0.36),
        perceptual_roughness: 0.12,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    // Main deck shell: 10m wide x 16m long x 3.8m tall
    let mut spawn_box = |offset: Vec3, sz: Vec3, mat: Handle<StylizedMaterial>| {
        let mut m = Cuboid::new(sz.x, sz.y, sz.z).mesh().build();
        let _ = m.generate_tangents();
        commands.spawn((Mesh3d(meshes.add(m)), MeshMaterial3d(mat), Transform::from_translation(o + offset), ShipInteriorEntity));
    };
    spawn_box(Vec3::new(0.0, 0.0, 0.0), Vec3::new(10.0, 0.2, 16.0), floor_mat);
    spawn_box(Vec3::new(0.0, 3.8, 0.0), Vec3::new(10.2, 0.2, 16.2), hull_mat.clone());
    spawn_box(Vec3::new(-5.0, 1.9, 0.0), Vec3::new(0.35, 3.8, 16.0), hull_mat.clone());
    spawn_box(Vec3::new(5.0, 1.9, 0.0), Vec3::new(0.35, 3.8, 16.0), hull_mat.clone());
    spawn_box(Vec3::new(0.0, 1.9, 8.0), Vec3::new(10.0, 3.8, 0.35), hull_mat.clone());
    // Forward bulkhead frame with panoramic cockpit viewport!
    spawn_box(Vec3::new(0.0, 0.65, -8.0), Vec3::new(10.0, 1.3, 0.35), hull_mat.clone());
    spawn_box(Vec3::new(-3.8, 2.3, -8.0), Vec3::new(2.4, 2.6, 0.35), hull_mat.clone());
    spawn_box(Vec3::new(3.8, 2.3, -8.0), Vec3::new(2.4, 2.6, 0.35), hull_mat.clone());
    spawn_box(Vec3::new(0.0, 3.3, -8.0), Vec3::new(5.2, 1.0, 0.35), hull_mat);
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(5.2, 1.9, 0.08))),
        MeshMaterial3d(glass),
        Transform::from_translation(o + Vec3::new(0.0, 2.1, -8.0)),
        ShipInteriorEntity,
    ));

    // Overhead recessed lighting strips & warm cabin lights
    for lz in [-5.0f32, 0.0, 5.0] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(6.8, 0.08, 0.24))),
            MeshMaterial3d(amber_strip.clone()),
            Transform::from_translation(o + Vec3::new(0.0, 3.65, lz)),
            ShipInteriorEntity,
        ));
        commands.spawn((
            PointLight { color: Color::srgb(0.98, 0.90, 0.78), intensity: 115_000.0, range: 20.0, shadows_enabled: false, ..default() },
            Transform::from_translation(o + Vec3::new(0.0, 3.1, lz)),
            ShipInteriorEntity,
        ));
    }

    let prop = |cmds: &mut Commands, glb: &str, off: Vec3, ry: f32, sc: f32| {
        cmds.spawn((
            SceneRoot(asset_server.load(glb.to_string())),
            Transform::from_translation(o + off)
                .with_rotation(Quat::from_rotation_y(ry))
                .with_scale(Vec3::splat(sc)),
            ShipInteriorEntity,
        ));
    };

    // Cockpit flight deck (North, z=-6)
    prop(&mut commands, "models/scifi/Computer_Large.glb#Scene0", Vec3::new(0.0, 0.1, -6.7), 0.0, 1.15);
    prop(&mut commands, "models/interior/Chair_2.glb#Scene0", Vec3::new(-1.1, 0.1, -5.2), std::f32::consts::PI, 0.78);
    prop(&mut commands, "models/interior/Chair_2.glb#Scene0", Vec3::new(1.1, 0.1, -5.2), std::f32::consts::PI, 0.78);
    commands.spawn((
        Transform::from_translation(o + Vec3::new(0.0, 1.0, -5.8)),
        InteractablePropEntity { kind: PropKind::PilotConsole, label: "Pilot Seat — Launch Starship".into() },
        ShipInteriorEntity,
    ));

    // Crew Lounge & PLAYABLE DEJARIK/SABACC HOLO-TABLE (Center, z=-0.5)
    prop(&mut commands, "models/interior/Carpet_Round.glb#Scene0", Vec3::new(-1.4, 0.12, -0.4), 0.0, 1.45);
    prop(&mut commands, "models/interior/Couch_L.glb#Scene0", Vec3::new(-2.4, 0.12, -0.5), 1.57, 0.58);
    prop(&mut commands, "models/interior/Table_RoundSmall.glb#Scene0", Vec3::new(-0.9, 0.12, -0.5), 0.0, 0.85);
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.62, 0.06))),
        MeshMaterial3d(holo_blue.clone()),
        Transform::from_translation(o + Vec3::new(-0.9, 1.05, -0.5)),
        ShipInteriorEntity,
    ));
    commands.spawn((
        Transform::from_translation(o + Vec3::new(-0.9, 0.6, -0.5)),
        InteractablePropEntity { kind: PropKind::SabaccTable, label: "Ship Lounge Sabacc Table".into() },
        ShipInteriorEntity,
    ));

    // Glowing Hyperdrive Core & Engineering Console (clearly visible forward-right)
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.55, 3.2))),
        MeshMaterial3d(holo_blue.clone()),
        Transform::from_translation(o + Vec3::new(2.8, 1.7, -2.6)),
        ShipInteriorEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Torus::new(0.64, 0.84))),
        MeshMaterial3d(pad_mat),
        Transform::from_translation(o + Vec3::new(2.8, 1.7, -2.6)),
        ShipInteriorEntity,
    ));
    prop(&mut commands, "models/scifi/Props_Shelf.glb#Scene0", Vec3::new(4.2, 0.12, -2.2), -1.57, 1.05);
    prop(&mut commands, "models/scifi/Props_Computer.glb#Scene0", Vec3::new(3.4, 0.12, -0.4), -1.57, 1.05);

    // Weapon Forge, Armor Locker & Bacta Medbay Pod!
    commands.spawn((
        Transform::from_translation(o + Vec3::new(3.0, 0.5, -0.4)),
        StationEntity { station_type: StationType::Crafting, tier: 2, label: "Onboard Weapon Workbench".into() },
        ShipInteriorEntity,
    ));
    prop(&mut commands, "models/scifi/Props_Crate.glb#Scene0", Vec3::new(-3.8, 0.12, 3.6), 0.2, 1.25);
    commands.spawn((
        Transform::from_translation(o + Vec3::new(-3.6, 0.5, 3.6)),
        StationEntity { station_type: StationType::ArmorForge, tier: 2, label: "Armor & Visor Locker".into() },
        ShipInteriorEntity,
    ));
    prop(&mut commands, "models/scifi/Props_Pod.glb#Scene0", Vec3::new(3.6, 0.12, 5.2), -2.4, 0.85);
    commands.spawn((
        Transform::from_translation(o + Vec3::new(3.4, 0.5, 5.0)),
        StationEntity { station_type: StationType::Medbay, tier: 2, label: "Bacta Pod — Heal & Set Ship Home".into() },
        ShipInteriorEntity,
    ));

    // Aft Bunk & Boarding Ramp back to Planet Surface!
    prop(&mut commands, "models/interior/Bed_Bunk.glb#Scene0", Vec3::new(-3.6, 0.12, 5.8), 1.57, 0.72);
    prop(&mut commands, "models/interior/Houseplant_1.glb#Scene0", Vec3::new(2.2, 0.12, -3.5), 0.0, 1.25);
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(2.8, 0.14, 1.8))),
        MeshMaterial3d(amber_strip),
        Transform::from_translation(o + Vec3::new(0.0, 0.08, 6.8)),
        ShipInteriorEntity,
    ));
    commands.spawn((
        Transform::from_translation(o + Vec3::new(0.0, 0.6, 6.8)),
        InteractablePropEntity { kind: PropKind::ExitShipRamp, label: "Boarding Ramp — Disembark to Planet".into() },
        ShipInteriorEntity,
    ));
}
