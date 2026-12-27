use bevy::prelude::*;
use starwars_shared::*;

use crate::render::stylized_material::{StylizeScene, StylizedExtension, StylizedMaterial};
use crate::util::hex_to_color;
use crate::world::characters::{glb_for_species_and_role, spawn_star_wars_attachments};
use crate::world::terrain::terrain_height;
use crate::world::{NpcEntity, ResourceNodeEntity, StationEntity, WorldEntity};

pub fn spawn_planet_settlements(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    sty_mats: &mut Assets<StylizedMaterial>,
    std_mats: &mut Assets<StandardMaterial>,
    planet_id: PlanetId,
) {
    let pdef = planet_def(planet_id);

    for (s_idx, s) in pdef.settlements.iter().enumerate() {
        let base_y = terrain_height(planet_id, s.x, s.z);

        // Bright architectural landing pad (warm durasteel + amber ring markings — NEVER black slabs!)
        if s.has_landing_pad {
            let pad_mat = sty_mats.add(StylizedMaterial {
                base: StandardMaterial {
                    base_color: Color::srgb(0.56, 0.59, 0.62),
                    perceptual_roughness: 0.72,
                    metallic: 0.25,
                    ..default()
                },
                extension: StylizedExtension::world(pdef.shadow_tint),
            });
            let stripe_mat = std_mats.add(StandardMaterial {
                base_color: Color::srgb(0.86, 0.62, 0.24),
                emissive: LinearRgba::rgb(0.95, 0.62, 0.16),
                perceptual_roughness: 0.4,
                ..default()
            });
            commands.spawn((
                Mesh3d(meshes.add(Cylinder::new(14.5, 0.28))),
                MeshMaterial3d(pad_mat),
                Transform::from_xyz(s.x + 22.0, base_y + 0.12, s.z + 10.0),
                WorldEntity,
            ));
            commands.spawn((
                Mesh3d(meshes.add(Torus::new(12.55, 13.05))),
                MeshMaterial3d(stripe_mat),
                Transform::from_xyz(s.x + 22.0, base_y + 0.22, s.z + 10.0)
                    .with_scale(Vec3::new(1.0, 0.18, 1.0)),
                WorldEntity,
            ));
        }

        // Settlement Kenney Space Kit Architecture fanned into a wide scenic horseshoe (open sunlit plaza + horizon!)
        let building_tint = match pdef.biome {
            BiomeKind::Desert => Color::srgb(0.84, 0.70, 0.52),
            BiomeKind::Meadow => Color::srgb(0.90, 0.87, 0.80),
            BiomeKind::Ice => Color::srgb(0.78, 0.86, 0.94),
            BiomeKind::Volcanic => Color::srgb(0.30, 0.25, 0.24),
            BiomeKind::Ecumenopolis => Color::srgb(0.48, 0.53, 0.62),
            BiomeKind::Jungle | BiomeKind::Forest => Color::srgb(0.62, 0.52, 0.40),
            BiomeKind::BeskarDome => Color::srgb(0.68, 0.73, 0.78),
        };

        let layout: &[(&str, f32, f32, f32, f32)] = if pdef.biome == BiomeKind::Volcanic {
            &[
                ("models/architecture/hangar_largeA.glb#Scene0", -48.0, -42.0, 0.75, 7.0),
                ("models/architecture/hangar_smallA.glb#Scene0", 48.0, -42.0, -0.55, 6.4),
                ("models/architecture/machine_generatorLarge.glb#Scene0", -22.0, -48.0, 0.25, 7.4),
                ("models/architecture/machine_wireless.glb#Scene0", 16.0, -48.0, -0.2, 6.0),
                ("models/architecture/turret_double.glb#Scene0", -48.0, 8.0, 1.35, 4.0),
                ("models/architecture/satelliteDish_large.glb#Scene0", -38.0, -34.0, 0.6, 5.0),
                ("models/architecture/barrels.glb#Scene0", 11.0, -9.0, 0.3, 2.4),
                ("models/architecture/barrels.glb#Scene0", -11.0, -9.0, 1.1, 2.3),
            ]
        } else {
            &[
                ("models/architecture/hangar_largeA.glb#Scene0", -50.0, -42.0, 0.58, 7.0),
                ("models/architecture/hangar_roundA.glb#Scene0", 50.0, -42.0, -0.45, 6.2),
                ("models/architecture/hangar_roundGlass.glb#Scene0", -56.0, 8.0, 1.25, 5.6),
                ("models/architecture/hangar_smallA.glb#Scene0", -4.0, -52.0, 0.0, 6.2),
                ("models/architecture/gate_complex.glb#Scene0", -10.0, 50.0, 0.15, 6.0),
                ("models/architecture/turret_double.glb#Scene0", -44.0, 36.0, 0.85, 3.6),
                ("models/architecture/satelliteDish_large.glb#Scene0", -28.0, -44.0, 0.4, 5.0),
                ("models/architecture/machine_wireless.glb#Scene0", 20.0, -48.0, 0.0, 5.2),
                ("models/architecture/barrels.glb#Scene0", 10.0, -8.0, 0.3, 2.4),
                ("models/architecture/barrels.glb#Scene0", -11.0, -8.0, 1.1, 2.3),
            ]
        };

        for (glb, dx, dz, rot, sc) in layout {
            let bx = s.x + dx;
            let bz = s.z + dz;
            let by = terrain_height(planet_id, bx, bz) - 0.25;
            commands.spawn((
                SceneRoot(asset_server.load(*glb)),
                Transform::from_xyz(bx, by, bz)
                    .with_rotation(Quat::from_rotation_y(*rot))
                    .with_scale(Vec3::splat(*sc)),
                StylizeScene::interactable(Some(building_tint), 0.42),
                WorldEntity,
            ));
        }

        // Mustafar volcanic foundry accent: glowing molten forge channels flanking the terrace!
        if pdef.biome == BiomeKind::Volcanic {
            let magma_mat = std_mats.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.36, 0.08),
                emissive: LinearRgba::rgb(3.4, 0.72, 0.12),
                unlit: true,
                ..default()
            });
            for side in [-36.0f32, 36.0] {
                commands.spawn((
                    Mesh3d(meshes.add(Cuboid::new(2.6, 0.16, 78.0))),
                    MeshMaterial3d(magma_mat.clone()),
                    Transform::from_xyz(s.x + side, base_y + 0.06, s.z - 6.0),
                    WorldEntity,
                ));
            }
            // Glowing magma river ring framing the settlement cliff edge
            commands.spawn((
                Mesh3d(meshes.add(Torus::new(43.0, 48.0))),
                MeshMaterial3d(magma_mat),
                Transform::from_xyz(s.x, base_y - 0.08, s.z).with_scale(Vec3::new(1.0, 0.08, 1.0)),
                WorldEntity,
            ));
        }

        // Interactive Fabrication Stations arranged cleanly around the central plaza
        let stations: &[(StationType, &str, &str, f32, f32, &str)] = &[
            (StationType::Crafting, "Weapon forge", "models/architecture/desk_computerScreen.glb#Scene0", -8.0, -3.5, "#5ea8d8"),
            (StationType::ArmorForge, "Armorsmith forge", "models/architecture/machine_generator.glb#Scene0", -2.8, -5.5, "#d99b38"),
            (StationType::DroidFab, "Mini-droid fabricator", "models/architecture/machine_generatorLarge.glb#Scene0", 3.4, -5.5, "#4cb382"),
            (StationType::Shipyard, "Shipyard console", "models/architecture/desk_computer.glb#Scene0", 9.0, -2.5, "#8cb0d1"),
            (StationType::ForceMat, "Force meditation mat", "models/architecture/platform_center.glb#Scene0", 0.0, 3.2, "#9b8bc4"),
        ];

        for (stype, label, glb, dx, dz, glow_hex) in stations {
            let sx = s.x + dx;
            let sz = s.z + dz;
            let sy = terrain_height(planet_id, sx, sz);
            let st_ent = commands
                .spawn((
                    Transform::from_xyz(sx, sy, sz),
                    Visibility::Visible,
                    StationEntity {
                        station_type: *stype,
                        tier: s.tier,
                        label: label.to_string(),
                    },
                    WorldEntity,
                ))
                .id();
            let mesh_sc = if *stype == StationType::ForceMat { 1.4 } else { 2.6 };
            let child = commands
                .spawn((
                    SceneRoot(asset_server.load(*glb)),
                    Transform::from_scale(Vec3::splat(mesh_sc)),
                    StylizeScene::interactable(None, 0.0),
                ))
                .id();
            commands.entity(st_ent).add_child(child);

            // Subtle tarnished beacon plinth ring for readability
            let ring_mat = std_mats.add(StandardMaterial {
                base_color: hex_to_color(glow_hex),
                emissive: LinearRgba::from(hex_to_color(glow_hex)) * 1.15,
                perceptual_roughness: 0.35,
                ..default()
            });
            commands.spawn((
                Mesh3d(meshes.add(Torus::new(1.25, 1.42))),
                MeshMaterial3d(ring_mat),
                Transform::from_xyz(sx, sy + 0.06, sz).with_scale(Vec3::new(1.0, 0.25, 1.0)),
                WorldEntity,
            ));
        }

        // Settlement NPCs standing in welcoming semi-circle
        let count = s.npcs.len().max(1);
        for (i, npc) in s.npcs.iter().enumerate() {
            let angle = -1.05 + (i as f32 / (count as f32 - 1.0).max(1.0)) * 2.1;
            let radius = 12.2;
            let nx = s.x + angle.sin() * radius;
            let nz = s.z - angle.cos() * radius + 1.5;
            let ny = terrain_height(planet_id, nx, nz);
            let yaw = (s.x - nx).atan2(s.z - nz) + std::f32::consts::PI;

            let root = commands
                .spawn((
                    Transform::from_xyz(nx, ny, nz).with_rotation(Quat::from_rotation_y(yaw)),
                    Visibility::Visible,
                    NpcEntity {
                        def: *npc,
                        settlement_name: s.name.to_string(),
                        price_multiplier: s.price_multiplier,
                        base_yaw: yaw,
                    },
                    crate::world::animation::RiggedCharacter {
                        state: if i % 2 == 0 {
                            crate::world::animation::CharacterAnimState::TalkGesture
                        } else {
                            crate::world::animation::CharacterAnimState::Idle
                        },
                        phase: i as f32 * 1.1,
                        ..default()
                    },
                    WorldEntity,
                ))
                .id();

            let model = glb_for_species_and_role(npc.species, Some(npc.role), None);
            let scale = crate::world::characters::char_model_scale(model, npc.species);
            let sc_ent = commands
                .spawn((
                    SceneRoot(asset_server.load(model)),
                    Transform::from_scale(Vec3::splat(scale))
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                    StylizeScene::character(Some(hex_to_color(npc.color)), 0.32),
                ))
                .id();
            commands.entity(root).add_child(sc_ent);

            let saber = if npc.role == SettlementNpcRole::ForceMaster {
                Some(if npc.name.contains("Malor") { "#e03a3e" } else { "#5ea8d8" })
            } else {
                None
            };
            spawn_star_wars_attachments(
                commands,
                root,
                meshes,
                std_mats,
                npc.species,
                npc.helm,
                npc.color,
                if npc.name.contains("Malor") { "#e03a3e" } else { "#d99b38" },
                matches!(npc.role, SettlementNpcRole::ForceMaster | SettlementNpcRole::Broker),
                "#362e29",
                npc.role == SettlementNpcRole::Armorsmith,
                npc.color,
                false,
                saber,
                npc.species == HeroSpecies::Wookiee,
            );
        }

        // Subtle warm settlement lantern poles along entry walkway
        for side in [-6.5, 6.5] {
            let lx = s.x + side;
            let lz = s.z + 18.0;
            let ly = terrain_height(planet_id, lx, lz);
            let pole_mat = std_mats.add(StandardMaterial {
                base_color: Color::srgb(0.32, 0.35, 0.38),
                metallic: 0.7,
                perceptual_roughness: 0.45,
                ..default()
            });
            let bulb_mat = std_mats.add(StandardMaterial {
                base_color: if pdef.biome == BiomeKind::Volcanic {
                    Color::srgb(1.0, 0.50, 0.18)
                } else {
                    Color::srgb(0.98, 0.78, 0.45)
                },
                emissive: if pdef.biome == BiomeKind::Volcanic {
                    LinearRgba::rgb(2.8, 0.95, 0.25)
                } else {
                    LinearRgba::rgb(2.2, 1.5, 0.75)
                },
                ..default()
            });
            commands.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.11, 4.2))),
                MeshMaterial3d(pole_mat),
                Transform::from_xyz(lx, ly + 2.1, lz),
                WorldEntity,
            ));
            commands.spawn((
                Mesh3d(meshes.add(Sphere::new(0.28))),
                MeshMaterial3d(bulb_mat),
                Transform::from_xyz(lx, ly + 4.35, lz),
                WorldEntity,
            ));
            if s_idx == 0 {
                commands.spawn((
                    PointLight {
                        color: if pdef.biome == BiomeKind::Volcanic {
                            Color::srgb(1.0, 0.48, 0.18)
                        } else {
                            Color::srgb(1.0, 0.78, 0.48)
                        },
                        intensity: 32_000.0,
                        range: 30.0,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(lx, ly + 4.4, lz),
                    WorldEntity,
                ));
            }
        }
    }

    // Biome nature dressing & harvestable ore/crystal clusters (seeded deterministically!)
    let mut seed = (planet_id as u32 + 17).wrapping_mul(2654435761);
    let mut next_f = || -> f32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };

    let tree_glbs = [
        "models/nature/Tree1.glb#Scene0",
        "models/nature/Tree2.glb#Scene0",
        "models/nature/Tree3.glb#Scene0",
        "models/nature/Tree4.glb#Scene0",
    ];
    let rock_glbs = [
        "models/nature/Rock1.glb#Scene0",
        "models/nature/Rock2.glb#Scene0",
        "models/nature/Rock3.glb#Scene0",
        "models/nature/rock_largeA.glb#Scene0",
        "models/nature/rock_largeB.glb#Scene0",
    ];

    let rock_tint = match pdef.biome {
        BiomeKind::Desert => Color::srgb(0.76, 0.54, 0.36),
        BiomeKind::Ice => Color::srgb(0.78, 0.87, 0.96),
        BiomeKind::Volcanic => Color::srgb(0.28, 0.23, 0.22),
        BiomeKind::BeskarDome => Color::srgb(0.54, 0.58, 0.62),
        _ => Color::srgb(0.50, 0.52, 0.48),
    };

    for i in 0..85 {
        let ang = next_f() * std::f32::consts::TAU;
        let dist = 44.0 + next_f() * 215.0;
        let x = ang.cos() * dist;
        let z = ang.sin() * dist;
        if pdef.settlements.iter().any(|s| ((x - s.x).powi(2) + (z - s.z).powi(2)).sqrt() < 34.0) {
            continue;
        }
        let y = terrain_height(planet_id, x, z);
        let is_tree = matches!(pdef.biome, BiomeKind::Meadow | BiomeKind::Jungle | BiomeKind::Forest) && i % 3 != 0;
        let (glb, scale, tint) = if is_tree {
            let s = match pdef.biome {
                BiomeKind::Jungle | BiomeKind::Forest => 3.4 + next_f() * 3.8,
                _ => 2.2 + next_f() * 1.9,
            };
            (tree_glbs[i % tree_glbs.len()], s, None)
        } else {
            (rock_glbs[i % rock_glbs.len()], 2.4 + next_f() * 3.8, Some(rock_tint))
        };
        commands.spawn((
            SceneRoot(asset_server.load(glb)),
            Transform::from_xyz(x, y - 0.15, z)
                .with_rotation(Quat::from_rotation_y(next_f() * std::f32::consts::TAU))
                .with_scale(Vec3::splat(scale)),
            StylizeScene::world_opt(tint),
            WorldEntity,
        ));
    }

    // Harvestable Crystal & Ore Resource Nodes (Kyber, Beskar, Durasteel, Cryo, Tibanna)
    for i in 0..22 {
        let ang = next_f() * std::f32::consts::TAU;
        let dist = 36.0 + next_f() * 175.0;
        let x = ang.cos() * dist;
        let z = ang.sin() * dist;
        let y = terrain_height(planet_id, x, z);
        let res = pdef.primary_resources[i % pdef.primary_resources.len()];
        let rmeta = resource_meta(res);
        commands.spawn((
            SceneRoot(asset_server.load(if i % 2 == 0 {
                "models/nature/rock_crystalsLargeA.glb#Scene0"
            } else {
                "models/nature/rock_crystals.glb#Scene0"
            })),
            Transform::from_xyz(x, y, z)
                .with_rotation(Quat::from_rotation_y(next_f() * std::f32::consts::TAU))
                .with_scale(Vec3::splat(2.8)),
            StylizeScene::interactable(Some(hex_to_color(rmeta.color)), 0.55),
            ResourceNodeEntity {
                resource: res,
                hp: 3.0,
                max_hp: 3.0,
                respawn_timer: 0.0,
            },
            WorldEntity,
        ));
    }
}

trait WorldOpt {
    fn world_opt(tint: Option<Color>) -> Self;
}

impl WorldOpt for StylizeScene {
    fn world_opt(tint: Option<Color>) -> Self {
        Self {
            preset: crate::render::stylized_material::StylizePreset::World,
            tint,
            tint_mix: if tint.is_some() { 0.48 } else { 0.0 },
        }
    }
}
