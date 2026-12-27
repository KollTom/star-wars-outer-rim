use bevy::prelude::*;
use starwars_shared::*;

use crate::render::pbr_library::{pbr_stylized_material, PbrKind, PbrLibrary};
use crate::render::stylized_material::{StylizeScene, StylizedExtension, StylizedMaterial};
use crate::world::animation::{CharacterAnimState, RiggedCharacter};
use crate::world::ships::{spawn_tie_fighter_mesh, spawn_x_wing_mesh};
use crate::world::terrain::terrain_height;
use crate::world::{InteractablePropEntity, PropKind, StationEntity, WorldEntity};

#[derive(Clone, Copy, Debug)]
pub struct AabbWall {
    pub min: Vec3,
    pub max: Vec3,
}

#[derive(Resource, Default)]
pub struct WallColliders {
    pub walls: Vec<AabbWall>,
}

impl WallColliders {
    pub fn clear(&mut self) {
        self.walls.clear();
    }

    pub fn add_box(&mut self, center: Vec3, size: Vec3) {
        let half = size * 0.5;
        self.walls.push(AabbWall { min: center - half, max: center + half });
    }

    /// Pushes a point horizontally outside any solid wall box while leaving doorway gaps open.
    pub fn resolve_horizontal(&self, pos: &mut Vec3, radius: f32) {
        for w in &self.walls {
            if pos.y + 1.5 < w.min.y || pos.y > w.max.y - 0.1 {
                continue;
            }
            let cx = pos.x.clamp(w.min.x, w.max.x);
            let cz = pos.z.clamp(w.min.z, w.max.z);
            let dx = pos.x - cx;
            let dz = pos.z - cz;
            let d2 = dx * dx + dz * dz;
            if d2 < radius * radius {
                if d2 > 1e-6 {
                    let d = d2.sqrt();
                    pos.x = cx + dx / d * radius;
                    pos.z = cz + dz / d * radius;
                } else {
                    let dl = (pos.x - w.min.x).abs();
                    let dr = (w.max.x - pos.x).abs();
                    let db = (pos.z - w.min.z).abs();
                    let df = (w.max.z - pos.z).abs();
                    let m = dl.min(dr).min(db).min(df);
                    if m == dl { pos.x = w.min.x - radius; }
                    else if m == dr { pos.x = w.max.x + radius; }
                    else if m == db { pos.z = w.min.z - radius; }
                    else { pos.z = w.max.z + radius; }
                }
            }
        }
    }

    /// Pulls a third-person camera ray closer if a wall sits between pivot and desired camera position.
    pub fn clamp_camera_ray(&self, pivot: Vec3, desired: Vec3) -> Vec3 {
        let dir = desired - pivot;
        let len = dir.length();
        if len < 0.05 {
            return desired;
        }
        let n = dir / len;
        let mut best_t = len;
        for w in &self.walls {
            let mut tmin = 0.0f32;
            let mut tmax = best_t;
            let mut hit = true;
            for axis in 0..3 {
                let o = pivot[axis];
                let d = n[axis];
                let lo = w.min[axis] - 0.12;
                let hi = w.max[axis] + 0.12;
                if d.abs() < 1e-5 {
                    if o < lo || o > hi {
                        hit = false;
                        break;
                    }
                } else {
                    let mut t1 = (lo - o) / d;
                    let mut t2 = (hi - o) / d;
                    if t1 > t2 { std::mem::swap(&mut t1, &mut t2); }
                    tmin = tmin.max(t1);
                    tmax = tmax.min(t2);
                    if tmin > tmax {
                        hit = false;
                        break;
                    }
                }
            }
            if hit && tmin > 0.25 && tmin < best_t {
                best_t = tmin - 0.20;
            }
        }
        pivot + n * best_t.max(0.6)
    }
}

fn spawn_textured_wall(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    colliders: &mut WallColliders,
    mat: Handle<StylizedMaterial>,
    center: Vec3,
    size: Vec3,
    solid: bool,
) {
    let mut mesh = Cuboid::new(size.x, size.y, size.z).mesh().build();
    let _ = mesh.generate_tangents();
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(mat),
        Transform::from_translation(center),
        WorldEntity,
    ));
    if solid {
        colliders.add_box(center, size);
    }
}

fn spawn_prop(
    commands: &mut Commands,
    asset_server: &AssetServer,
    glb: &str,
    pos: Vec3,
    rot_y: f32,
    scale: f32,
    tint: Option<Color>,
) {
    commands.spawn((
        SceneRoot(asset_server.load(glb.to_string())),
        Transform::from_translation(pos)
            .with_rotation(Quat::from_rotation_y(rot_y))
            .with_scale(Vec3::splat(scale)),
        StylizeScene::interactable(tint, if tint.is_some() { 0.22 } else { 0.0 }),
        WorldEntity,
    ));
}

pub fn spawn_hub_interiors(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    pbr_lib: &PbrLibrary,
    colliders: &mut WallColliders,
    planet_id: PlanetId,
) {
    let pdef = planet_def(planet_id);
    colliders.clear();

    let (wall_kind, wall_tint) = match pdef.biome {
        BiomeKind::Volcanic => (PbrKind::Rock, Color::srgb(0.36, 0.28, 0.26)),
        BiomeKind::Ice => (PbrKind::Metal, Color::srgb(0.76, 0.84, 0.92)),
        BiomeKind::Ecumenopolis | BiomeKind::BeskarDome => (PbrKind::Metal, Color::srgb(0.58, 0.63, 0.70)),
        BiomeKind::Meadow => (PbrKind::Plaster, Color::srgb(0.95, 0.91, 0.82)),
        _ => (PbrKind::Plaster, Color::srgb(0.94, 0.84, 0.68)),
    };
    let (floor_kind, floor_tint) = match pdef.biome {
        BiomeKind::Volcanic => (PbrKind::Grate, Color::srgb(0.45, 0.36, 0.34)),
        BiomeKind::Meadow => (PbrKind::Cobble, Color::srgb(0.86, 0.82, 0.74)),
        _ => (PbrKind::Plaster, Color::srgb(0.86, 0.76, 0.62)),
    };

    let wall_mat = pbr_stylized_material(sty_mats, pbr_lib, wall_kind, wall_tint, 5.0, 0.86, if wall_kind == PbrKind::Metal { 0.30 } else { 0.03 }, StylizedExtension::world(pdef.shadow_tint));
    let trim_mat = pbr_stylized_material(sty_mats, pbr_lib, PbrKind::Metal, Color::srgb(0.50, 0.53, 0.57), 3.0, 0.55, 0.45, StylizedExtension::world(pdef.shadow_tint));
    let floor_mat = pbr_stylized_material(sty_mats, pbr_lib, floor_kind, floor_tint, 10.0, 0.82, 0.06, StylizedExtension::world(pdef.shadow_tint));

    // =========================================================================
    // 1. ENTERABLE CANTINA & BOUNTY GUILD HALL (West of Central Plaza, x=-21, z=-4)
    // =========================================================================
    let c_pos = Vec3::new(-21.0, terrain_height(planet_id, -21.0, -4.0), -4.0);
    let cw = 18.0f32;
    let cd = 14.0f32;
    let ch = 5.4f32;
    let wt = 0.65f32;

    // Textured floor + recessed dome ceiling
    spawn_textured_wall(commands, meshes, colliders, floor_mat.clone(), c_pos + Vec3::new(0.0, 0.06, 0.0), Vec3::new(cw, 0.14, cd), false);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), c_pos + Vec3::new(0.0, ch, 0.0), Vec3::new(cw + 0.6, 0.35, cd + 0.6), false);
    // Exterior rounded plaster roof cornice accent + vertical pilaster ribs + doorway awning
    spawn_textured_wall(commands, meshes, colliders, trim_mat.clone(), c_pos + Vec3::new(0.0, ch + 0.25, 0.0), Vec3::new(cw + 1.1, 0.28, cd + 1.1), false);
    for pz in [-6.6f32, -2.5, 2.5, 6.6] {
        spawn_textured_wall(commands, meshes, colliders, trim_mat.clone(), c_pos + Vec3::new(cw * 0.5 + 0.32, ch * 0.5, pz), Vec3::new(0.45, ch, 0.55), false);
    }
    spawn_textured_wall(commands, meshes, colliders, trim_mat.clone(), c_pos + Vec3::new(cw * 0.5 + 1.35, 3.85, 0.0), Vec3::new(2.4, 0.22, 6.2), false);

    // Back (west) solid wall
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), c_pos + Vec3::new(-cw * 0.5, ch * 0.5, 0.0), Vec3::new(wt, ch, cd), true);
    // North wall
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), c_pos + Vec3::new(0.0, ch * 0.5, -cd * 0.5), Vec3::new(cw, ch, wt), true);
    // South wall
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), c_pos + Vec3::new(0.0, ch * 0.5, cd * 0.5), Vec3::new(cw, ch, wt), true);
    // East front wall facing plaza — WIDE 4.4m OPEN ARCHED DOORWAY!
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), c_pos + Vec3::new(cw * 0.5, ch * 0.5, -4.6), Vec3::new(wt, ch, 4.8), true);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), c_pos + Vec3::new(cw * 0.5, ch * 0.5, 4.6), Vec3::new(wt, ch, 4.8), true);
    spawn_textured_wall(commands, meshes, colliders, trim_mat.clone(), c_pos + Vec3::new(cw * 0.5, ch - 0.55, 0.0), Vec3::new(wt + 0.25, 1.1, 4.6), false);

    // Warm Cantina hanging amber sign & interior lighting (bright, atmospheric, readable!)
    let amber_glow = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.70, 0.28),
        emissive: LinearRgba::rgb(3.0, 1.9, 0.55),
        unlit: true,
        ..default()
    });
    let holo_blue = std_mats.add(StandardMaterial {
        base_color: Color::srgba(0.32, 0.70, 0.96, 0.75),
        emissive: LinearRgba::rgb(0.65, 1.85, 3.2),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let holo_amber = std_mats.add(StandardMaterial {
        base_color: Color::srgba(0.92, 0.62, 0.22, 0.78),
        emissive: LinearRgba::rgb(2.4, 1.35, 0.35),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    // Warm sign bar over entrance
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(0.24, 0.38, 3.8))),
        MeshMaterial3d(amber_glow.clone()),
        Transform::from_translation(c_pos + Vec3::new(cw * 0.5 + 0.45, 3.85, 0.0)),
        WorldEntity,
    ));

    // Warm ceiling point lights inside Cantina so furniture, booths & hunters look luminous!
    for (lx, lz, col, inten) in [
        (3.5, 0.0, Color::srgb(1.0, 0.80, 0.50), 115_000.0),
        (-2.5, -3.5, Color::srgb(1.0, 0.74, 0.42), 85_000.0),
        (-4.5, 3.6, Color::srgb(0.96, 0.68, 0.36), 80_000.0),
    ] {
        commands.spawn((
            PointLight { color: col, intensity: inten, range: 22.0, shadows_enabled: false, ..default() },
            Transform::from_translation(c_pos + Vec3::new(lx, 4.4, lz)),
            WorldEntity,
        ));
        spawn_prop(commands, asset_server, "models/interior/Light_Ceiling1.glb#Scene0", c_pos + Vec3::new(lx, 5.15, lz), 0.0, 1.25, None);
    }

    // Cantina Bar Counter along the North-West wall + bottles + stools
    for bx in [-4.5f32, -2.8, -1.1, 0.6] {
        spawn_prop(commands, asset_server, "models/interior/Kitchen_Cabinet1.glb#Scene0", c_pos + Vec3::new(bx, 0.12, -4.4), 0.0, 1.05, Some(Color::srgb(0.45, 0.34, 0.25)));
        spawn_prop(commands, asset_server, "models/interior/Stool.glb#Scene0", c_pos + Vec3::new(bx, 0.12, -3.1), 0.0, 0.75, Some(Color::srgb(0.32, 0.29, 0.26)));
    }
    spawn_prop(commands, asset_server, "models/scifi/Props_Shelf.glb#Scene0", c_pos + Vec3::new(-2.0, 0.12, -6.1), 0.0, 1.25, None);
    for (i, bx) in [-3.4f32, -2.4, -1.5, -0.5, 0.3].iter().enumerate() {
        let bm = if i % 2 == 0 { holo_blue.clone() } else { amber_glow.clone() };
        commands.spawn((
            Mesh3d(meshes.add(Cylinder::new(0.08, 0.34))),
            MeshMaterial3d(bm),
            Transform::from_translation(c_pos + Vec3::new(*bx, 1.92, -4.4)),
            WorldEntity,
        ));
    }

    // 3 Cozy Cantina Booths with couches, tables, rugs, lamps, and seated animated patrons!
    let booth_spots = [
        (Vec3::new(4.8, 0.12, -4.5), 0.0),
        (Vec3::new(4.8, 0.12, 4.3), std::f32::consts::PI),
        (Vec3::new(0.2, 0.12, 4.5), std::f32::consts::PI),
    ];
    let patron_glbs = [
        "models/characters/Casual_M.glb#Scene0",
        "models/characters/Formal_F.glb#Scene0",
        "models/characters/Adventurer_F.glb#Scene0",
    ];
    for (i, (off, ry)) in booth_spots.iter().enumerate() {
        let bp = c_pos + *off;
        spawn_prop(commands, asset_server, "models/interior/Carpet_1.glb#Scene0", bp + Vec3::new(0.0, 0.02, 0.0), *ry, 1.15, None);
        spawn_prop(commands, asset_server, "models/interior/Couch_L.glb#Scene0", bp + Vec3::new(0.0, 0.0, 0.0), *ry, 0.56, Some(Color::srgb(0.46, 0.30, 0.22)));
        spawn_prop(commands, asset_server, "models/interior/Table_RoundSmall.glb#Scene0", bp + Vec3::new(0.4, 0.0, if *ry > 1.0 { -0.8 } else { 0.8 }), 0.0, 0.72, None);
        spawn_prop(commands, asset_server, "models/interior/Light_Stand1.glb#Scene0", bp + Vec3::new(-1.8, 0.0, 0.0), 0.0, 0.65, None);
        // Animated seated Cantina patron!
        let patron = commands.spawn((
            Transform::from_translation(bp + Vec3::new(0.2, -0.08, if *ry > 1.0 { 0.45 } else { -0.45 }))
                .with_rotation(Quat::from_rotation_y(*ry + std::f32::consts::PI)),
            Visibility::Visible,
            RiggedCharacter { state: CharacterAnimState::Seated, phase: i as f32 * 1.3, ..default() },
            WorldEntity,
        )).id();
        let sc = commands.spawn((
            SceneRoot(asset_server.load(patron_glbs[i % patron_glbs.len()])),
            Transform::from_scale(Vec3::splat(0.95)).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            StylizeScene::character(None, 0.0),
        )).id();
        commands.entity(patron).add_child(sc);
    }

    // Center Cantina PLAYABLE SABACC HOLO-TABLE!
    let sabacc_pos = c_pos + Vec3::new(0.5, 0.12, 0.2);
    spawn_prop(commands, asset_server, "models/interior/Carpet_Round.glb#Scene0", sabacc_pos + Vec3::new(0.0, 0.02, 0.0), 0.0, 1.35, Some(Color::srgb(0.48, 0.28, 0.18)));
    spawn_prop(commands, asset_server, "models/interior/Table_RoundSmall.glb#Scene0", sabacc_pos, 0.0, 0.88, Some(Color::srgb(0.28, 0.31, 0.36)));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.68, 0.06))),
        MeshMaterial3d(holo_blue.clone()),
        Transform::from_translation(sabacc_pos + Vec3::new(0.0, 1.04, 0.0)),
        WorldEntity,
    ));
    for sx in [-1.15f32, 1.15] {
        spawn_prop(commands, asset_server, "models/interior/Stool.glb#Scene0", sabacc_pos + Vec3::new(sx, 0.0, 0.0), 0.0, 0.72, None);
    }
    commands.spawn((
        Transform::from_translation(sabacc_pos),
        InteractablePropEntity {
            kind: PropKind::SabaccTable,
            label: "Corellian Sabacc Holo-Table".into(),
        },
        WorldEntity,
    ));

    // Back-Room BOUNTY HUNTER GUILD MEET-UP TABLE (West corner, holographic target projection!)
    let bh_pos = c_pos + Vec3::new(-5.8, 0.12, 2.8);
    spawn_prop(commands, asset_server, "models/interior/Table_RoundLarge.glb#Scene0", bh_pos, 0.4, 0.78, Some(Color::srgb(0.25, 0.28, 0.32)));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.55, 0.08))),
        MeshMaterial3d(holo_amber.clone()),
        Transform::from_translation(bh_pos + Vec3::new(0.0, 0.94, 0.0)),
        WorldEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cone::new(0.26, 0.46))),
        MeshMaterial3d(holo_amber),
        Transform::from_translation(bh_pos + Vec3::new(0.0, 1.45, 0.0)),
        WorldEntity,
    ));
    spawn_prop(commands, asset_server, "models/interior/Houseplant_1.glb#Scene0", c_pos + Vec3::new(7.4, 0.12, -2.8), 0.0, 1.45, None);
    spawn_prop(commands, asset_server, "models/scifi/Props_Crate.glb#Scene0", c_pos + Vec3::new(-7.4, 0.12, -5.2), 0.2, 1.35, None);
    spawn_prop(commands, asset_server, "models/scifi/TV_1.glb#Scene0", c_pos + Vec3::new(-8.4, 2.6, 0.0), std::f32::consts::FRAC_PI_2, 1.25, None);
    spawn_prop(commands, asset_server, "models/scifi/Computer_Large.glb#Scene0", c_pos + Vec3::new(-7.8, 0.12, 5.6), 2.35, 1.0, None);
    commands.spawn((
        Transform::from_translation(bh_pos),
        InteractablePropEntity { kind: PropKind::BountyBoard, label: "Bounty Guild Holo-Board".into() },
        WorldEntity,
    ));

    // =========================================================================
    // 2. ENTERABLE ARMORER & WEAPON FORGE WORKSHOP (North of Plaza, x=2, z=-22)
    // =========================================================================
    let f_pos = Vec3::new(2.0, terrain_height(planet_id, 2.0, -22.0), -22.0);
    let fw = 15.0f32;
    let fd = 12.0f32;
    spawn_textured_wall(commands, meshes, colliders, floor_mat.clone(), f_pos + Vec3::new(0.0, 0.06, 0.0), Vec3::new(fw, 0.14, fd), false);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), f_pos + Vec3::new(0.0, 5.2, 0.0), Vec3::new(fw + 0.5, 0.35, fd + 0.5), false);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), f_pos + Vec3::new(0.0, 2.6, -fd * 0.5), Vec3::new(fw, 5.2, wt), true);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), f_pos + Vec3::new(-fw * 0.5, 2.6, 0.0), Vec3::new(wt, 5.2, fd), true);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), f_pos + Vec3::new(fw * 0.5, 2.6, 0.0), Vec3::new(wt, 5.2, fd), true);
    // Open south doorway facing central plaza
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), f_pos + Vec3::new(-4.8, 2.6, fd * 0.5), Vec3::new(5.4, 5.2, wt), true);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), f_pos + Vec3::new(4.8, 2.6, fd * 0.5), Vec3::new(5.4, 5.2, wt), true);
    spawn_textured_wall(commands, meshes, colliders, trim_mat.clone(), f_pos + Vec3::new(0.0, 4.6, fd * 0.5), Vec3::new(4.6, 1.0, wt + 0.2), false);
    spawn_textured_wall(commands, meshes, colliders, trim_mat.clone(), f_pos + Vec3::new(0.0, 4.1, fd * 0.5 + 1.25), Vec3::new(5.8, 0.22, 2.1), false);
    for px in [-7.2f32, -2.5, 2.5, 7.2] {
        spawn_textured_wall(commands, meshes, colliders, trim_mat.clone(), f_pos + Vec3::new(px, 2.6, fd * 0.5 + 0.30), Vec3::new(0.55, 5.2, 0.45), false);
    }

    // Molten Beskar Furnace Glow Pit & Lights
    let forge_fire = std_mats.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.42, 0.12),
        emissive: LinearRgba::rgb(4.0, 1.15, 0.22),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(1.5, 0.55))),
        MeshMaterial3d(trim_mat.clone()),
        Transform::from_translation(f_pos + Vec3::new(0.0, 0.35, -3.2)),
        WorldEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(1.1, 0.62))),
        MeshMaterial3d(forge_fire),
        Transform::from_translation(f_pos + Vec3::new(0.0, 0.38, -3.2)),
        WorldEntity,
    ));
    commands.spawn((
        PointLight { color: Color::srgb(1.0, 0.58, 0.22), intensity: 110_000.0, range: 24.0, shadows_enabled: false, ..default() },
        Transform::from_translation(f_pos + Vec3::new(0.0, 2.8, -2.5)),
        WorldEntity,
    ));
    spawn_prop(commands, asset_server, "models/scifi/Props_Shelf.glb#Scene0", f_pos + Vec3::new(-5.8, 0.12, -3.2), 1.57, 1.3, None);
    spawn_prop(commands, asset_server, "models/scifi/Props_CrateLong.glb#Scene0", f_pos + Vec3::new(5.4, 0.12, -3.4), -0.4, 1.3, None);
    spawn_prop(commands, asset_server, "models/scifi/Props_Computer.glb#Scene0", f_pos + Vec3::new(-4.0, 0.12, 1.8), 0.7, 1.15, None);
    spawn_prop(commands, asset_server, "models/scifi/Props_Pod.glb#Scene0", f_pos + Vec3::new(5.2, 0.12, 1.4), -1.2, 0.9, None);
    spawn_prop(commands, asset_server, "models/weapons/AR_1.glb#Scene0", f_pos + Vec3::new(-5.4, 1.4, 1.2), 1.57, 0.7, None);
    spawn_prop(commands, asset_server, "models/weapons/AR_4.glb#Scene0", f_pos + Vec3::new(-5.4, 1.9, -0.4), 1.57, 0.7, None);

    // =========================================================================
    // 3. ENTERABLE FRONTIER SAFEHOUSE (South-West of Plaza, x=-18, z=20)
    // =========================================================================
    let h_pos = Vec3::new(-18.0, terrain_height(planet_id, -18.0, 20.0), 20.0);
    spawn_textured_wall(commands, meshes, colliders, floor_mat.clone(), h_pos + Vec3::new(0.0, 0.06, 0.0), Vec3::new(12.0, 0.14, 10.0), false);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), h_pos + Vec3::new(0.0, 4.4, 0.0), Vec3::new(12.4, 0.3, 10.4), false);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), h_pos + Vec3::new(-6.0, 2.2, 0.0), Vec3::new(wt, 4.4, 10.0), true);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), h_pos + Vec3::new(0.0, 2.2, 5.0), Vec3::new(12.0, 4.4, wt), true);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), h_pos + Vec3::new(0.0, 2.2, -5.0), Vec3::new(12.0, 4.4, wt), true);
    // Open east doorway
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), h_pos + Vec3::new(6.0, 2.2, -3.4), Vec3::new(wt, 4.4, 3.2), true);
    spawn_textured_wall(commands, meshes, colliders, wall_mat.clone(), h_pos + Vec3::new(6.0, 2.2, 3.4), Vec3::new(wt, 4.4, 3.2), true);
    commands.spawn((
        PointLight { color: Color::srgb(1.0, 0.84, 0.60), intensity: 65_000.0, range: 18.0, shadows_enabled: false, ..default() },
        Transform::from_translation(h_pos + Vec3::new(0.0, 3.6, 0.0)),
        WorldEntity,
    ));
    // Reused cozy house interior kit!
    spawn_prop(commands, asset_server, "models/interior/Carpet_1.glb#Scene0", h_pos + Vec3::new(0.0, 0.13, 0.0), 0.0, 1.35, None);
    spawn_prop(commands, asset_server, "models/interior/Bed_Bunk.glb#Scene0", h_pos + Vec3::new(-3.8, 0.13, -2.5), 0.0, 0.82, None);
    spawn_prop(commands, asset_server, "models/interior/Couch_Medium1.glb#Scene0", h_pos + Vec3::new(-2.8, 0.13, 2.5), 1.57, 0.66, None);
    spawn_prop(commands, asset_server, "models/interior/Bookshelf.glb#Scene0", h_pos + Vec3::new(-5.2, 0.13, 0.5), 1.57, 0.72, None);
    spawn_prop(commands, asset_server, "models/interior/Table_RoundSmall.glb#Scene0", h_pos + Vec3::new(1.5, 0.13, 1.8), 0.0, 0.72, None);
    spawn_prop(commands, asset_server, "models/interior/Chair_1.glb#Scene0", h_pos + Vec3::new(2.7, 0.13, 1.8), -1.57, 0.78, None);
    spawn_prop(commands, asset_server, "models/interior/Kitchen_2Drawers.glb#Scene0", h_pos + Vec3::new(2.4, 0.13, -3.9), 0.0, 1.0, None);
    spawn_prop(commands, asset_server, "models/interior/Houseplant_3.glb#Scene0", h_pos + Vec3::new(4.8, 0.13, 3.6), 0.0, 1.4, None);
    spawn_prop(commands, asset_server, "models/scifi/Computer.glb#Scene0", h_pos + Vec3::new(2.4, 1.75, -3.9), 0.0, 0.95, None);
    spawn_prop(commands, asset_server, "models/scifi/Props_Chest.glb#Scene0", h_pos + Vec3::new(-1.8, 0.13, -3.8), 0.0, 1.05, None);
    commands.spawn((
        Transform::from_translation(h_pos + Vec3::new(-3.4, 0.6, -2.5)),
        InteractablePropEntity { kind: PropKind::SafehouseBed, label: "Rest and set Home Spawn".into() },
        WorldEntity,
    ));

    // =========================================================================
    // 4. SHIPYARD DEALERSHIP DISPLAY PAD (North-East, x=26, z=-18): real TIE & X-Wing!
    // =========================================================================
    let d_pos = Vec3::new(28.0, terrain_height(planet_id, 28.0, -21.0), -21.0);
    let pad_mat = pbr_stylized_material(sty_mats, pbr_lib, PbrKind::Metal, Color::srgb(0.62, 0.66, 0.70), 4.0, 0.68, 0.42, StylizedExtension::world(pdef.shadow_tint));
    let mut dpad = Cylinder::new(13.5, 0.20).mesh().build();
    let _ = dpad.generate_tangents();
    commands.spawn((Mesh3d(meshes.add(dpad)), MeshMaterial3d(pad_mat), Transform::from_translation(d_pos + Vec3::new(0.0, 0.08, 0.0)), WorldEntity));
    spawn_prop(commands, asset_server, "models/scifi/Tank.glb#Scene0", d_pos + Vec3::new(-10.5, 0.6, -6.5), 0.4, 2.2, None);
    spawn_prop(commands, asset_server, "models/scifi/Light_Street_1.glb#Scene0", d_pos + Vec3::new(10.5, 0.15, 7.5), -2.2, 1.85, None);
    commands.spawn((
        Transform::from_translation(d_pos + Vec3::new(-7.5, 0.2, 4.5)),
        StationEntity { station_type: StationType::Shipyard, tier: pdef.settlements[0].tier, label: "Starship Dealership & Builder".into() },
        WorldEntity,
    ));
    // Physical showcase TIE Fighter & X-Wing parked on the dealership deck!
    let tie_root = commands.spawn((
        Transform::from_translation(d_pos + Vec3::new(-4.5, 3.1, -1.5)).with_rotation(Quat::from_rotation_y(-0.55)),
        Visibility::Visible,
        WorldEntity,
    )).id();
    spawn_tie_fighter_mesh(commands, tie_root, meshes, sty_mats, std_mats, pbr_lib, "#919ba8", "#4de37e", false);
    let xw_root = commands.spawn((
        Transform::from_translation(d_pos + Vec3::new(5.0, 1.85, 2.5)).with_rotation(Quat::from_rotation_y(-0.85)),
        Visibility::Visible,
        WorldEntity,
    )).id();
    spawn_x_wing_mesh(commands, xw_root, meshes, sty_mats, std_mats, pbr_lib, "#e0e4e8", "#d94f3d");

    // Streetlight & sci-fi crates grounding the main Mos Eisley / hub plaza!
    for (px, pz, rot) in [
        (-8.0, 12.0, 1.57), (8.0, 12.0, -1.57), (-9.0, -10.0, 0.5), (12.0, -12.0, -0.6),
    ] {
        let py = terrain_height(planet_id, px, pz);
        spawn_prop(commands, asset_server, "models/scifi/Light_Street_1.glb#Scene0", Vec3::new(px, py, pz), rot, 1.5, None);
    }
    spawn_prop(commands, asset_server, "models/scifi/Props_CrateLong.glb#Scene0", Vec3::new(12.5, terrain_height(planet_id, 12.5, 4.5), 4.5), 0.3, 1.4, None);
    spawn_prop(commands, asset_server, "models/scifi/Lootbox.glb#Scene0", Vec3::new(-9.5, terrain_height(planet_id, -9.5, 4.0), 4.0), 0.8, 1.6, None);
}
