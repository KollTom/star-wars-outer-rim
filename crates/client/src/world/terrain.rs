use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};
use bevy::render::render_asset::RenderAssetUsages;
use noise::{NoiseFn, Perlin};
use starwars_shared::{planet_def, BiomeKind, PlanetId};

use crate::render::stylized_material::{StylizedExtension, StylizedMaterial};
use crate::world::WorldEntity;

pub const TERRAIN_SIZE: f32 = 600.0;
pub const TERRAIN_SEGMENTS: usize = 128;

pub fn terrain_height(planet_id: PlanetId, x: f32, z: f32) -> f32 {
    let pdef = planet_def(planet_id);
    let seed = match planet_id {
        PlanetId::Tatooine => 11,
        PlanetId::Naboo => 23,
        PlanetId::Hoth => 37,
        PlanetId::Mustafar => 53,
        PlanetId::Coruscant => 71,
        PlanetId::Kashyyyk => 89,
        PlanetId::Mandalore => 101,
        PlanetId::Endor => 127,
    };
    let n = Perlin::new(seed);
    let nx = x as f64;
    let nz = z as f64;

    let raw = match pdef.biome {
        BiomeKind::Desert => {
            let dunes = n.get([nx * 0.011, nz * 0.011]) * 7.5
                + n.get([nx * 0.028 + 12.0, nz * 0.028]) * 2.2;
            let mesa_mask = ((x * x + z * z).sqrt() - 95.0).clamp(0.0, 140.0) / 140.0;
            let mesa = (n.get([nx * 0.008 - 5.0, nz * 0.008 + 7.0]).max(0.15) - 0.15) * 34.0 * mesa_mask as f64;
            dunes + mesa
        }
        BiomeKind::Meadow => {
            n.get([nx * 0.009, nz * 0.009]) * 8.5 + n.get([nx * 0.024, nz * 0.024]) * 2.0
        }
        BiomeKind::Ice => {
            let ridge = (1.0 - n.get([nx * 0.014, nz * 0.014]).abs()) * 16.0;
            let drift = n.get([nx * 0.03, nz * 0.03]) * 2.4;
            ridge + drift - 3.0
        }
        BiomeKind::Volcanic => {
            let crag = n.get([nx * 0.015, nz * 0.015]) * 14.0
                + n.get([nx * 0.035, nz * 0.035]) * 4.5;
            crag + 1.8
        }
        BiomeKind::Ecumenopolis => {
            // Clean terraced structural deck plates
            let step = (n.get([nx * 0.008, nz * 0.008]) * 2.0).round() * 1.6;
            step
        }
        BiomeKind::Jungle | BiomeKind::Forest => {
            n.get([nx * 0.010, nz * 0.010]) * 11.0 + n.get([nx * 0.03, nz * 0.03]) * 2.8
        }
        BiomeKind::BeskarDome => {
            let basin = ((x * x + z * z).sqrt() / 240.0).min(1.0).powi(2) * 14.0;
            basin as f64 + n.get([nx * 0.018, nz * 0.018]) * 5.0
        }
    };

    // Smoothly flatten terrain around every settlement so buildings & ships sit level!
    let mut flat_factor = 1.0f32;
    for s in pdef.settlements {
        let d = ((x - s.x).powi(2) + (z - s.z).powi(2)).sqrt();
        if d < 58.0 {
            flat_factor = 0.0;
            break;
        } else if d < 92.0 {
            let t = (d - 58.0) / 34.0;
            let smooth = t * t * (3.0 - 2.0 * t);
            flat_factor = flat_factor.min(smooth);
        }
    }
    raw as f32 * flat_factor
}

pub fn spawn_initial_preview_world(
    _commands: Commands,
) {
    // Actual planet spawns via rebuild_planet_if_needed immediately on first Update tick.
}

pub fn spawn_planet_terrain(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    pbr_lib: &crate::render::pbr_library::PbrLibrary,
    planet_id: PlanetId,
) {
    use crate::render::pbr_library::{pbr_stylized_material, PbrKind};

    let pdef = planet_def(planet_id);
    let n = TERRAIN_SEGMENTS;
    let half = TERRAIN_SIZE * 0.5;
    let step = TERRAIN_SIZE / n as f32;

    let mut positions = Vec::with_capacity((n + 1) * (n + 1));
    let mut colors = Vec::with_capacity((n + 1) * (n + 1));
    let mut uvs = Vec::with_capacity((n + 1) * (n + 1));

    let c_main = Vec3::from_array(pdef.ground_color);
    let c_alt = Vec3::from_array(pdef.ground_alt_color);
    let color_noise = Perlin::new(909);

    for iz in 0..=n {
        let z = -half + iz as f32 * step;
        for ix in 0..=n {
            let x = -half + ix as f32 * step;
            let y = terrain_height(planet_id, x, z);
            positions.push([x, y, z]);
            uvs.push([ix as f32 / n as f32, iz as f32 / n as f32]);

            let patch = (color_noise.get([x as f64 * 0.025, z as f64 * 0.025]) * 0.5 + 0.5) as f32;
            let slope_mix = (y / 14.0).clamp(0.0, 1.0) * 0.52 + patch * 0.48;
            let mut rgb = c_main.lerp(c_alt, slope_mix);

            // Subtle blending into warm compacted courtyard tint around settlements
            for s in pdef.settlements {
                let d = ((x - s.x).powi(2) + (z - s.z).powi(2)).sqrt();
                if d < 32.0 {
                    let k = 1.0 - (d / 32.0).powi(2);
                    let plaza = match pdef.biome {
                        BiomeKind::Desert => Vec3::new(0.84, 0.72, 0.56),
                        BiomeKind::Volcanic => Vec3::new(0.45, 0.36, 0.34),
                        BiomeKind::Ecumenopolis => Vec3::new(0.44, 0.48, 0.54),
                        BiomeKind::Ice => Vec3::new(0.76, 0.82, 0.88),
                        _ => Vec3::new(0.68, 0.64, 0.56),
                    };
                    rgb = rgb.lerp(plaza, k * 0.52);
                }
            }

            // Bright vertex multiplier so Poly Haven diffuse texture shows richly with biome tinting
            rgb = rgb.lerp(Vec3::ONE, 0.34);
            colors.push([rgb.x.clamp(0.0, 1.0), rgb.y.clamp(0.0, 1.0), rgb.z.clamp(0.0, 1.0), 1.0]);
        }
    }

    let mut indices = Vec::with_capacity(n * n * 6);
    for iz in 0..n {
        for ix in 0..n {
            let i0 = (iz * (n + 1) + ix) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + (n + 1) as u32;
            let i3 = i2 + 1;
            indices.push(i0);
            indices.push(i2);
            indices.push(i1);
            indices.push(i1);
            indices.push(i2);
            indices.push(i3);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default());
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    // Smooth organic normals + tangents so Poly Haven normal maps catch sunlight richly!
    mesh.compute_normals();
    let _ = mesh.generate_tangents();

    let (pbr_kind, uv_scale, rough, metal) = match pdef.biome {
        BiomeKind::Desert => (PbrKind::Sand, 60.0, 0.92, 0.02),
        BiomeKind::Volcanic => (PbrKind::Rock, 54.0, 0.88, 0.06),
        BiomeKind::Ice => (PbrKind::Snow, 48.0, 0.72, 0.04),
        BiomeKind::Meadow | BiomeKind::Jungle | BiomeKind::Forest => (PbrKind::Forest, 52.0, 0.90, 0.02),
        BiomeKind::Ecumenopolis | BiomeKind::BeskarDome => (PbrKind::Cobble, 60.0, 0.78, 0.14),
    };

    let mat = pbr_stylized_material(
        sty_mats,
        pbr_lib,
        pbr_kind,
        Color::WHITE,
        uv_scale,
        rough,
        metal,
        StylizedExtension::world(pdef.shadow_tint),
    );

    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(mat),
        Transform::IDENTITY,
        WorldEntity,
    ));

    // Paved sandstone/metal courtyard apron beneath each settlement for crafted architectural grounding
    for s in pdef.settlements {
        let base_y = terrain_height(planet_id, s.x, s.z);
        let (plaza_kind, plaza_tint, plaza_scale) = match pdef.biome {
            BiomeKind::Volcanic => (PbrKind::Grate, Color::srgb(0.46, 0.39, 0.37), 28.0),
            BiomeKind::Ecumenopolis | BiomeKind::BeskarDome => (PbrKind::Metal, Color::srgb(0.68, 0.72, 0.78), 24.0),
            BiomeKind::Desert => (PbrKind::Plaster, Color::srgb(0.88, 0.76, 0.60), 22.0),
            BiomeKind::Ice => (PbrKind::Metal, Color::srgb(0.76, 0.84, 0.92), 24.0),
            _ => (PbrKind::Cobble, Color::srgb(0.88, 0.86, 0.80), 26.0),
        };
        let plaza_mat = pbr_stylized_material(
            sty_mats,
            pbr_lib,
            plaza_kind,
            plaza_tint,
            plaza_scale,
            0.84,
            if plaza_kind == PbrKind::Metal || plaza_kind == PbrKind::Grate { 0.30 } else { 0.03 },
            StylizedExtension::world(pdef.shadow_tint),
        );
        let mut apron = Cylinder::new(30.0, 0.10).mesh().build();
        let _ = apron.generate_tangents();
        commands.spawn((
            Mesh3d(meshes.add(apron)),
            MeshMaterial3d(plaza_mat),
            Transform::from_xyz(s.x, base_y + 0.02, s.z),
            WorldEntity,
        ));
    }

    // Mustafar molten lava river sea!
    if pdef.biome == BiomeKind::Volcanic {
        let lava = std_mats.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.32, 0.06),
            emissive: LinearRgba::rgb(3.2, 0.65, 0.10),
            unlit: true,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(TERRAIN_SIZE, TERRAIN_SIZE))),
            MeshMaterial3d(lava),
            Transform::from_xyz(0.0, -1.35, 0.0),
            WorldEntity,
        ));
    }

    // Naboo tranquil sunlit lake sheen
    if pdef.biome == BiomeKind::Meadow {
        let water = std_mats.add(StandardMaterial {
            base_color: Color::srgba(0.22, 0.58, 0.72, 0.78),
            perceptual_roughness: 0.18,
            metallic: 0.15,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        commands.spawn((
            Mesh3d(meshes.add(Plane3d::default().mesh().size(TERRAIN_SIZE, TERRAIN_SIZE))),
            MeshMaterial3d(water),
            Transform::from_xyz(0.0, -3.0, 0.0),
            WorldEntity,
        ));
    }
}
