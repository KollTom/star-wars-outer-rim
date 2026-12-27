use bevy::prelude::*;
use starwars_shared::*;
use std::collections::HashMap;

use crate::net::NetworkBridge;
use crate::render::stylized_material::{StylizeScene, StylizedExtension, StylizedMaterial};
use crate::state::GameSession;
use crate::util::hex_to_color;
use crate::world::{EnemyEntity, NpcEntity, PlayerBodyRoot, RemotePeerEntity, WorldEntity, WorldState};
use crate::world::terrain::terrain_height;

#[derive(Component)]
pub struct ProceduralCharAnim {
    pub phase: f32,
    pub speed: f32,
    pub bob_amp: f32,
    pub base_y: f32,
}

#[derive(Component)]
pub struct SaberBladeMesh;

pub fn glb_for_species_and_role(species: HeroSpecies, role: Option<SettlementNpcRole>, arch: Option<HeroArchetype>) -> &'static str {
    if species == HeroSpecies::Droid {
        return match role {
            Some(SettlementNpcRole::ShipDealer) => "models/droids/Stan.glb#Scene0",
            Some(SettlementNpcRole::DroidEngineer) => "models/droids/Leela.glb#Scene0",
            _ => "models/droids/George.glb#Scene0",
        };
    }
    if let Some(a) = arch {
        return match a {
            HeroArchetype::JediSurvivor => "models/characters/Adventurer_M.glb#Scene0",
            HeroArchetype::RebelSlicer => "models/characters/SciFi_F.glb#Scene0",
            HeroArchetype::MandalorianHunter => "models/characters/Swat.glb#Scene0",
            HeroArchetype::CorellianSmuggler => "models/characters/Punk.glb#Scene0",
            HeroArchetype::CloneArchitect => "models/characters/Spacesuit.glb#Scene0",
        };
    }
    match role {
        Some(SettlementNpcRole::ForceMaster) => "models/characters/Witch.glb#Scene0",
        Some(SettlementNpcRole::Armorsmith) => "models/characters/Swat.glb#Scene0",
        Some(SettlementNpcRole::Weaponsmith) => "models/characters/Soldier_F.glb#Scene0",
        Some(SettlementNpcRole::DroidEngineer) => "models/characters/Worker.glb#Scene0",
        Some(SettlementNpcRole::Slicer) => "models/characters/Punk.glb#Scene0",
        Some(SettlementNpcRole::Broker) => "models/characters/King.glb#Scene0",
        Some(SettlementNpcRole::BountyHunter) => "models/characters/Spacesuit.glb#Scene0",
        Some(SettlementNpcRole::ShipDealer) => "models/characters/Farmer_M.glb#Scene0",
        _ => "models/characters/Adventurer_F.glb#Scene0",
    }
}

pub fn glb_for_enemy(id: &str) -> &'static str {
    match id {
        "battle_droid" => "models/droids/Enemy_2Legs_Gun.glb#Scene0",
        "sith_inquisitor" => "models/characters/Suit_M.glb#Scene0",
        "wampa_beast" | "dark_enforcer" => "models/droids/Enemy_Large_Gun.glb#Scene0",
        "stormtrooper" => "models/characters/Spacesuit.glb#Scene0",
        "syndicate_merc" => "models/characters/CyberHero.glb#Scene0",
        "trandoshan" => "models/characters/Casual_M.glb#Scene0",
        _ => "models/characters/Adventurer_M.glb#Scene0",
    }
}

pub fn spawn_star_wars_attachments(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    std_mats: &mut Assets<StandardMaterial>,
    species: HeroSpecies,
    helm: Option<HelmetStyle>,
    helm_color: &str,
    visor_color: &str,
    has_cape: bool,
    cape_color: &str,
    has_pauldrons: bool,
    primary_color: &str,
    has_jetpack: bool,
    saber_color: Option<&str>,
    is_wookiee: bool,
) {
    let head_y = if is_wookiee { 1.95 } else { 1.54 };

    commands.entity(parent).with_children(|p| {
        // Iconic Helmet / Visor silhouette overlay
        if let Some(style) = helm {
            let hc = std_mats.add(StandardMaterial {
                base_color: hex_to_color(helm_color),
                perceptual_roughness: 0.35,
                metallic: 0.55,
                ..default()
            });
            let vc = std_mats.add(StandardMaterial {
                base_color: hex_to_color(visor_color),
                emissive: LinearRgba::from(hex_to_color(visor_color)) * 1.4,
                perceptual_roughness: 0.15,
                ..default()
            });
            match style {
                HelmetStyle::Mando => {
                    p.spawn((Mesh3d(meshes.add(Sphere::new(0.18))), MeshMaterial3d(hc.clone()), Transform::from_xyz(0.0, head_y, 0.0)));
                    p.spawn((Mesh3d(meshes.add(Cuboid::new(0.24, 0.055, 0.09))), MeshMaterial3d(vc.clone()), Transform::from_xyz(0.0, head_y + 0.02, -0.15)));
                    p.spawn((Mesh3d(meshes.add(Cuboid::new(0.055, 0.14, 0.09))), MeshMaterial3d(vc), Transform::from_xyz(0.0, head_y - 0.06, -0.15)));
                    p.spawn((Mesh3d(meshes.add(Cylinder::new(0.012, 0.24))), MeshMaterial3d(hc), Transform::from_xyz(0.19, head_y + 0.11, 0.0)));
                }
                HelmetStyle::HoloGlasses => {
                    p.spawn((Mesh3d(meshes.add(Cuboid::new(0.28, 0.07, 0.08))), MeshMaterial3d(vc), Transform::from_xyz(0.0, head_y + 0.03, -0.16)));
                }
                HelmetStyle::TempleGuard => {
                    p.spawn((Mesh3d(meshes.add(Sphere::new(0.175))), MeshMaterial3d(hc.clone()), Transform::from_xyz(0.0, head_y, 0.0).with_scale(Vec3::new(0.92, 1.08, 0.98))));
                    p.spawn((Mesh3d(meshes.add(Cuboid::new(0.19, 0.19, 0.10))), MeshMaterial3d(hc.clone()), Transform::from_xyz(0.0, head_y - 0.02, -0.12)));
                    p.spawn((Mesh3d(meshes.add(Cuboid::new(0.18, 0.04, 0.05))), MeshMaterial3d(vc), Transform::from_xyz(0.0, head_y + 0.02, -0.17)));
                }
                HelmetStyle::Sith => {
                    p.spawn((Mesh3d(meshes.add(Cylinder::new(0.175, 0.24))), MeshMaterial3d(hc), Transform::from_xyz(0.0, head_y, 0.0)));
                    p.spawn((Mesh3d(meshes.add(Cuboid::new(0.22, 0.045, 0.06))), MeshMaterial3d(vc), Transform::from_xyz(0.0, head_y + 0.02, -0.16)));
                }
                HelmetStyle::Commando | HelmetStyle::Scout => {
                    p.spawn((Mesh3d(meshes.add(Sphere::new(0.175))), MeshMaterial3d(hc), Transform::from_xyz(0.0, head_y, 0.0)));
                    p.spawn((Mesh3d(meshes.add(Cuboid::new(0.23, 0.055, 0.07))), MeshMaterial3d(vc), Transform::from_xyz(0.0, head_y + 0.02, -0.15)));
                }
            }
        } else {
            // Distinct Species Silhouette cues when unmasked
            match species {
                HeroSpecies::Twilek => {
                    let lm = std_mats.add(StandardMaterial { base_color: hex_to_color("#4aa3df"), perceptual_roughness: 0.55, ..default() });
                    for side in [-0.14, 0.14] {
                        p.spawn((Mesh3d(meshes.add(Capsule3d::new(0.06, 0.42))), MeshMaterial3d(lm.clone()), Transform::from_xyz(side, head_y - 0.12, 0.16).with_rotation(Quat::from_rotation_x(0.45))));
                    }
                }
                HeroSpecies::Zabrak => {
                    let hm = std_mats.add(StandardMaterial { base_color: Color::srgb(0.85, 0.78, 0.65), perceptual_roughness: 0.6, ..default() });
                    for x in [-0.13, -0.04, 0.04, 0.13] {
                        p.spawn((Mesh3d(meshes.add(Cone::new(0.03, 0.12))), MeshMaterial3d(hm.clone()), Transform::from_xyz(x, head_y + 0.24, -0.02)));
                    }
                }
                HeroSpecies::Togruta => {
                    let tm = std_mats.add(StandardMaterial { base_color: Color::srgb(0.92, 0.88, 0.82), perceptual_roughness: 0.55, ..default() });
                    for side in [-0.14, 0.14] {
                        p.spawn((Mesh3d(meshes.add(Cone::new(0.075, 0.28))), MeshMaterial3d(tm.clone()), Transform::from_xyz(side, head_y + 0.26, 0.0)));
                    }
                }
                _ => {}
            }
        }

        // Pauldrons
        if has_pauldrons {
            let pm = std_mats.add(StandardMaterial {
                base_color: hex_to_color(primary_color),
                metallic: 0.6,
                perceptual_roughness: 0.35,
                ..default()
            });
            for side in [-0.32, 0.32] {
                p.spawn((Mesh3d(meshes.add(Sphere::new(0.12))), MeshMaterial3d(pm.clone()), Transform::from_xyz(side, 1.32, 0.0).with_scale(Vec3::new(1.12, 0.65, 1.0))));
            }
        }

        // Flowing Cloak / Cape
        if has_cape {
            let cm = std_mats.add(StandardMaterial {
                base_color: hex_to_color(cape_color),
                perceptual_roughness: 0.88,
                cull_mode: None,
                ..default()
            });
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.38, 0.84, 0.02))),
                MeshMaterial3d(cm),
                Transform::from_xyz(0.0, 0.88, 0.14).with_rotation(Quat::from_rotation_x(0.14)),
            ));
        }

        // Mandalorian / Clone Jetpack
        if has_jetpack {
            let jm = std_mats.add(StandardMaterial {
                base_color: Color::srgb(0.45, 0.49, 0.54),
                metallic: 0.65,
                perceptual_roughness: 0.35,
                ..default()
            });
            p.spawn((Mesh3d(meshes.add(Cuboid::new(0.36, 0.46, 0.16))), MeshMaterial3d(jm.clone()), Transform::from_xyz(0.0, 1.15, 0.22)));
            for side in [-0.14, 0.14] {
                p.spawn((Mesh3d(meshes.add(Cylinder::new(0.06, 0.38))), MeshMaterial3d(jm.clone()), Transform::from_xyz(side, 1.06, 0.26)));
            }
        }

        // Held Lightsaber Blade
        if let Some(sc) = saber_color {
            let hilt_mat = std_mats.add(StandardMaterial { base_color: Color::srgb(0.55, 0.58, 0.62), metallic: 0.8, perceptual_roughness: 0.28, ..default() });
            let blade_col = hex_to_color(sc);
            let core_mat = std_mats.add(StandardMaterial {
                base_color: Color::WHITE,
                emissive: LinearRgba::from(blade_col) * 3.8,
                unlit: true,
                ..default()
            });
            p.spawn((Mesh3d(meshes.add(Cylinder::new(0.026, 0.26))), MeshMaterial3d(hilt_mat), Transform::from_xyz(0.38, 1.04, -0.26).with_rotation(Quat::from_rotation_x(1.05))));
            p.spawn((
                Mesh3d(meshes.add(Capsule3d::new(0.022, 1.08))),
                MeshMaterial3d(core_mat),
                Transform::from_xyz(0.38, 1.48, -0.78).with_rotation(Quat::from_rotation_x(1.05)),
                SaberBladeMesh,
            ));
        }
    });
}

pub fn char_model_scale(glb_path: &str, species: HeroSpecies) -> f32 {
    if glb_path.contains("Leela.glb") {
        return 0.34;
    }
    if glb_path.contains("Stan.glb") {
        return 0.28;
    }
    if species == HeroSpecies::Droid || glb_path.contains("George.glb") {
        return 0.26;
    }
    let base = if glb_path.contains("Knight.glb") {
        0.33
    } else if glb_path.contains("CyberHero.glb") {
        1.30
    } else if glb_path.contains("Enemy_2Legs_Gun.glb") {
        1.75
    } else if glb_path.contains("Enemy_Large_Gun.glb") {
        1.85
    } else if glb_path.contains("Enemy_Flying_Gun.glb") {
        0.90
    } else {
        0.98
    };
    if species == HeroSpecies::Wookiee { base * 1.18 } else { base }
}

pub fn spawn_planet_enemies(
    commands: &mut Commands,
    asset_server: &AssetServer,
    meshes: &mut Assets<Mesh>,
    std_mats: &mut Assets<StandardMaterial>,
    planet_id: PlanetId,
) {
    let pdef = planet_def(planet_id);
    let pool: Vec<&EnemyTemplate> = ENEMY_TEMPLATES
        .iter()
        .filter(|e| e.planets.contains(&planet_id))
        .collect();
    if pool.is_empty() {
        return;
    }

    // Place 11 hostile patrols + 1 boss cleanly outside settlement safe rings (with 2 visible near entry perimeter)
    let spots = [
        (46.0, 36.0), (-52.0, 34.0), (74.0, -40.0), (-78.0, -52.0),
        (106.0, 68.0), (-112.0, 64.0), (35.0, -96.0), (-42.0, 118.0),
        (165.0, 20.0), (-170.0, -25.0), (88.0, 145.0), (-95.0, -145.0),
    ];

    for (idx, (x, z)) in spots.iter().enumerate() {
        let tpl = if idx == spots.len() - 1 {
            pool.iter().copied().find(|t| t.is_boss).unwrap_or(pool[idx % pool.len()])
        } else {
            pool[idx % pool.len()]
        };
        let y = terrain_height(planet_id, *x, *z);
        let glb = glb_for_enemy(tpl.id);
        let scale = char_model_scale(glb, HeroSpecies::Human) * tpl.scale;

        let tint = hex_to_color(tpl.color);
        let root = commands
            .spawn((
                Transform::from_xyz(*x, y, *z),
                Visibility::Visible,
                EnemyEntity {
                    key: format!("{}_{idx}", tpl.id),
                    template_id: tpl.id,
                    name: tpl.name,
                    hp: tpl.max_hp as f32,
                    max_hp: tpl.max_hp as f32,
                    damage: tpl.damage,
                    speed: tpl.speed,
                    attack_range: tpl.attack_range,
                    fire_cooldown: 1.0 + (idx as f32 * 0.2),
                    weakspot_name: tpl.weakspot_name,
                    weakspot_mult: tpl.weakspot_multiplier,
                    reward_credits: tpl.reward_credits,
                    reward_xp: tpl.reward_xp,
                    home_pos: Vec3::new(*x, y, *z),
                    is_boss: tpl.is_boss,
                    hit_flash: 0.0,
                    patrol_phase: idx as f32 * 1.1,
                },
                ProceduralCharAnim { phase: idx as f32, speed: 2.2, bob_amp: 0.05, base_y: y },
                WorldEntity,
            ))
            .id();

        let scene_ent = commands
            .spawn((
                SceneRoot(asset_server.load(glb_for_enemy(tpl.id))),
                Transform::from_scale(Vec3::splat(scale))
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                StylizeScene::character(Some(tint), 0.36),
            ))
            .id();
        commands.entity(root).add_child(scene_ent);
        commands.entity(root).insert(crate::world::animation::RiggedCharacter {
            is_holding_saber: tpl.weapon_kind == EnemyWeaponKind::Lightsaber,
            is_holding_blaster: tpl.weapon_kind == EnemyWeaponKind::Blaster,
            ..default()
        });

        // Enemy weakspot crest marker glow & Sith blade
        let saber_col = if tpl.weapon_kind == EnemyWeaponKind::Lightsaber {
            Some(tpl.accent_color)
        } else {
            None
        };
        let helm = match tpl.id {
            "sith_inquisitor" => Some(HelmetStyle::Sith),
            "stormtrooper" => Some(HelmetStyle::Commando),
            "dark_enforcer" => Some(HelmetStyle::Mando),
            _ => None,
        };
        spawn_star_wars_attachments(
            commands,
            root,
            meshes,
            std_mats,
            HeroSpecies::Human,
            helm,
            tpl.color,
            tpl.accent_color,
            tpl.is_boss,
            "#1e1c22",
            tpl.is_boss,
            tpl.color,
            false,
            saber_col,
            false,
        );
    }
    let _ = pdef;
}

pub fn sync_player_body(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    session: Res<GameSession>,
    wstate: Res<WorldState>,
    existing: Query<(Entity, &mut Transform, &mut Visibility, Option<&mut crate::world::animation::RiggedCharacter>), With<PlayerBodyRoot>>,
    mut local_built: Local<Option<(String, Option<String>, Option<String>)>>,
) {
    let Some(hero) = session.active_hero() else { return };
    let key = (
        hero.id.clone(),
        hero.equipped_helmet_id.clone(),
        hero.equipped_armor_id.clone(),
    );

    if local_built.as_ref() != Some(&key) {
        for (e, _, _, _) in &existing {
            commands.entity(e).despawn();
        }
        *local_built = Some(key);

        let helm = session.equipped_helmet();
        let armor = session.equipped_armor();
        let wep = session.equipped_weapon();
        let primary = armor.map(|a| a.primary_color.as_str()).unwrap_or(hero.identity.primary_color.as_str());
        let model = glb_for_species_and_role(hero.identity.species, None, Some(hero.identity.archetype));

        let root = commands
            .spawn((
                Transform::from_xyz(hero.position.x, hero.position.y, hero.position.z),
                if session.third_person { Visibility::Visible } else { Visibility::Hidden },
                PlayerBodyRoot,
                crate::world::animation::RiggedCharacter {
                    is_hero: true,
                    is_holding_saber: wep.map(|w| w.kind == WeaponKind::Lightsaber).unwrap_or(false),
                    is_holding_blaster: wep.map(|w| w.kind == WeaponKind::Blaster).unwrap_or(false),
                    ..default()
                },
            ))
            .id();

        let scene_scale = char_model_scale(model, hero.identity.species);
        let scene = commands
            .spawn((
                SceneRoot(asset_server.load(model)),
                Transform::from_scale(Vec3::splat(scene_scale)).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                StylizeScene::character(Some(hex_to_color(primary)), 0.25),
            ))
            .id();
        commands.entity(root).add_child(scene);

        spawn_star_wars_attachments(
            &mut commands,
            root,
            &mut meshes,
            &mut std_mats,
            hero.identity.species,
            helm.map(|h| h.style),
            helm.map(|h| h.color.as_str()).unwrap_or(primary),
            helm.map(|h| h.visor_color.as_str()).unwrap_or("#d99b38"),
            armor.map(|a| a.has_cape).unwrap_or(false),
            armor.map(|a| a.cape_color.as_str()).unwrap_or("#3a342e"),
            armor.map(|a| a.has_pauldrons).unwrap_or(false),
            primary,
            hero.has_jetpack,
            wep.filter(|w| w.kind == WeaponKind::Lightsaber).map(|w| w.accent_color.as_str()),
            hero.identity.species == HeroSpecies::Wookiee,
        );
        return;
    }

    let mut q = existing;
    if let Ok((_, mut tf, mut vis, rig_opt)) = q.single_mut() {
        tf.translation = Vec3::new(hero.position.x, hero.position.y, hero.position.z);
        tf.rotation = Quat::from_rotation_y(wstate.yaw);
        *vis = if session.third_person && !session.in_ship {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if let Some(mut rig) = rig_opt {
            let hspeed = Vec2::new(wstate.player_vel.x, wstate.player_vel.z).length();
            rig.speed = hspeed;
            let wep = session.equipped_weapon();
            rig.is_holding_saber = wep.map(|w| w.kind == WeaponKind::Lightsaber).unwrap_or(false);
            rig.is_holding_blaster = wep.map(|w| w.kind == WeaponKind::Blaster).unwrap_or(false);
            rig.state = if session.dodge_timer > 0.01 {
                crate::world::animation::CharacterAnimState::DodgeRoll
            } else if !wstate.grounded {
                crate::world::animation::CharacterAnimState::JumpAir
            } else if session.saber_swing_phase > 0.25 && rig.is_holding_saber {
                rig.attack_timer = session.saber_swing_phase;
                crate::world::animation::CharacterAnimState::SaberSlash(session.jedi_combo)
            } else if session.saber_blocking && rig.is_holding_saber {
                crate::world::animation::CharacterAnimState::SaberGuard
            } else if session.crouching {
                crate::world::animation::CharacterAnimState::CrouchSlide
            } else if hspeed > 10.5 {
                crate::world::animation::CharacterAnimState::Sprint
            } else if hspeed > 5.0 {
                crate::world::animation::CharacterAnimState::Run
            } else if hspeed > 0.8 {
                crate::world::animation::CharacterAnimState::Walk
            } else if rig.is_holding_blaster && session.saber_blocking {
                crate::world::animation::CharacterAnimState::BlasterAim
            } else {
                crate::world::animation::CharacterAnimState::Idle
            };
        }
    }
}

pub fn sync_remote_peers(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    net: Res<NetworkBridge>,
    mut existing: Query<(Entity, &RemotePeerEntity, &mut Transform)>,
) {
    let mut alive_map: HashMap<String, Entity> = HashMap::new();
    for (ent, rp, mut tf) in &mut existing {
        if let Some(p) = net.remote_peers.get(&rp.hero_id) {
            tf.translation = Vec3::new(p.x, p.y, p.z);
            tf.rotation = Quat::from_rotation_y(p.yaw);
            alive_map.insert(rp.hero_id.clone(), ent);
        } else {
            commands.entity(ent).despawn();
        }
    }

    for (hid, p) in &net.remote_peers {
        if alive_map.contains_key(hid) {
            continue;
        }
        let root = commands
            .spawn((
                Transform::from_xyz(p.x, p.y, p.z).with_rotation(Quat::from_rotation_y(p.yaw)),
                Visibility::Visible,
                RemotePeerEntity { hero_id: hid.clone() },
                crate::world::animation::RiggedCharacter {
                    is_holding_saber: p.weapon_kind == WeaponKind::Lightsaber,
                    is_holding_blaster: p.weapon_kind == WeaponKind::Blaster,
                    ..default()
                },
                WorldEntity,
            ))
            .id();
        let model = glb_for_species_and_role(p.species, None, Some(p.archetype));
        let p_scale = char_model_scale(model, p.species);
        let scene = commands
            .spawn((
                SceneRoot(asset_server.load(model)),
                Transform::from_scale(Vec3::splat(p_scale)).with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
                StylizeScene::character(Some(hex_to_color(&p.primary_color)), 0.28),
            ))
            .id();
        commands.entity(root).add_child(scene);
        spawn_star_wars_attachments(
            &mut commands,
            root,
            &mut meshes,
            &mut std_mats,
            p.species,
            p.helmet_style,
            &p.helmet_color,
            &p.visor_color,
            p.has_cape,
            &p.cape_color,
            p.has_pauldrons,
            &p.primary_color,
            false,
            if p.weapon_kind == WeaponKind::Lightsaber { Some(p.weapon_color.as_str()) } else { None },
            p.species == HeroSpecies::Wookiee,
        );
    }
}

pub fn animate_characters(
    time: Res<Time>,
    mut anim_q: Query<(&mut Transform, &mut ProceduralCharAnim), (Without<EnemyEntity>, Without<crate::world::animation::SkeletonRig>)>,
    mut npc_q: Query<&mut Transform, (With<NpcEntity>, Without<ProceduralCharAnim>, Without<crate::world::animation::SkeletonRig>)>,
) {
    let t = time.elapsed_secs();
    for (mut tf, anim) in &mut anim_q {
        tf.translation.y = anim.base_y + (t * anim.speed + anim.phase).sin() * anim.bob_amp;
    }
    for mut tf in &mut npc_q {
        let sway = (t * 1.4 + tf.translation.x * 0.3).sin() * 0.03;
        tf.scale.y = 1.0 + sway * 0.25;
    }
    let _ = &mut StylizedMaterial::default;
    let _ = &mut StylizedExtension::default;
}
