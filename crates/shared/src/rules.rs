use crate::catalog::*;
use crate::types::*;
use chrono::Utc;
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

pub fn make_id(prefix: &str) -> String {
    let short = Uuid::new_v4().simple().to_string();
    format!("{prefix}_{}", &short[..12])
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339()
}

pub fn compute_crafting_cost(
    base_cost: &[(ResourceKey, u32)],
    tech_level: u32,
    archetype: HeroArchetype,
    price_multiplier: f32,
) -> InventoryMap {
    let arch = archetype_def(archetype);
    let level_discount = tech_level.saturating_sub(1) as f32 * 0.04;
    let total_discount = (level_discount + arch.crafting_discount_bonus).min(0.45);
    let mut out = BTreeMap::new();
    for &(k, v) in base_cost {
        if v == 0 {
            continue;
        }
        let amt = (v as f32 * price_multiplier * (1.0 - total_discount)).round().max(1.0) as u32;
        *out.entry(k).or_insert(0) += amt;
    }
    out
}

pub fn has_resources(inv: &InventoryMap, cost: &InventoryMap) -> bool {
    cost.iter().all(|(&k, &needed)| inv_get(inv, k) >= needed)
}

pub fn spend_resources(inv: &mut InventoryMap, cost: &InventoryMap) -> bool {
    if !has_resources(inv, cost) {
        return false;
    }
    for (&k, &needed) in cost {
        let cur = inv.entry(k).or_insert(0);
        *cur = cur.saturating_sub(needed);
    }
    true
}

pub fn add_resources(inv: &mut InventoryMap, delta: &[(ResourceKey, u32)]) {
    for &(k, v) in delta {
        *inv.entry(k).or_insert(0) += v;
    }
}

pub fn craft_weapon(
    kind: WeaponKind,
    name: &str,
    parts: WeaponParts,
    tech_level: u32,
    archetype: HeroArchetype,
    custom_accent: Option<&str>,
    station_tier: u8,
) -> (CustomWeapon, InventoryMap) {
    let pool = if kind == WeaponKind::Lightsaber {
        SABER_PARTS
    } else {
        BLASTER_PARTS
    };
    let find = |id: &str| pool.iter().find(|p| p.id == id).unwrap_or(&pool[0]);
    let p1 = find(&parts.receiver_or_hilt);
    let p2 = find(&parts.barrel_or_emitter);
    let p3 = find(&parts.core_or_crystal);
    let p4 = find(&parts.optic_or_lens);
    let selected = [p1, p2, p3, p4];

    let arch = archetype_def(archetype);
    let tier_bonus = match station_tier {
        3 => 0.10,
        1 => -0.04,
        _ => 0.0,
    };
    let power_scale = 1.0 + arch.crafting_power_bonus + tech_level.saturating_sub(1) as f32 * 0.04 + tier_bonus;

    let mut base_vec = Vec::new();
    let mut base_map: BTreeMap<ResourceKey, u32> = BTreeMap::new();
    for p in selected {
        for &(k, v) in p.cost {
            *base_map.entry(k).or_insert(0) += v;
        }
    }
    for (k, v) in base_map {
        base_vec.push((k, v));
    }

    let raw_dmg: i32 = selected.iter().map(|p| p.damage_mod).sum();
    let raw_fr: f32 = selected.iter().map(|p| p.fire_rate_mod).sum();
    let raw_rng: f32 = selected.iter().map(|p| p.range_mod).sum();
    let raw_crit: f32 = selected.iter().map(|p| p.crit_mod).sum();
    let raw_heat: i32 = selected.iter().map(|p| p.heat_mod).sum();
    let raw_deflect: f32 = selected.iter().map(|p| p.deflect_mod).sum();

    let accent = custom_accent
        .filter(|s| !s.is_empty())
        .or(p3.color)
        .unwrap_or(if kind == WeaponKind::Lightsaber { "#38c6ff" } else { "#e04a3f" })
        .to_string();

    let display_name = if name.trim().is_empty() {
        if kind == WeaponKind::Lightsaber {
            "Custom Lightsaber".to_string()
        } else {
            "Custom Blaster".to_string()
        }
    } else {
        name.trim().chars().take(36).collect()
    };

    let weapon = CustomWeapon {
        id: make_id(if kind == WeaponKind::Lightsaber { "saber" } else { "blaster" }),
        name: display_name,
        kind,
        parts: WeaponParts {
            receiver_or_hilt: p1.id.to_string(),
            barrel_or_emitter: p2.id.to_string(),
            core_or_crystal: p3.id.to_string(),
            optic_or_lens: p4.id.to_string(),
        },
        accent_color: accent,
        saber_style: if kind == WeaponKind::Lightsaber {
            Some(p1.saber_style.unwrap_or(SaberStyle::Classic))
        } else {
            None
        },
        stats: WeaponStats {
            damage: ((raw_dmg as f32 * power_scale).round() as i32).max(8) as u32,
            fire_rate: raw_fr.max(0.8),
            range: raw_rng.max(3.5),
            crit_multiplier: raw_crit.max(1.5),
            heat_per_shot: if kind == WeaponKind::Lightsaber {
                0
            } else {
                raw_heat.max(4) as u32
            },
            deflect_bonus: raw_deflect.max(0.0),
            energy_cost: if kind == WeaponKind::Lightsaber { 0 } else { 1 },
        },
        crafted_by_tech_level: tech_level,
        crafted_at: now_iso(),
    };

    let cost = compute_crafting_cost(&base_vec, tech_level, archetype, 1.0);
    (weapon, cost)
}

#[allow(clippy::too_many_arguments)]
pub fn craft_armor(
    name: &str,
    material: ArmorMaterialId,
    primary_color: &str,
    accent_color: &str,
    has_pauldrons: bool,
    has_cape: bool,
    cape_color: &str,
    tech_level: u32,
    archetype: HeroArchetype,
    forge_tier: u8,
) -> (CustomArmorSet, InventoryMap) {
    craft_armor_with_features(
        name,
        material,
        primary_color,
        accent_color,
        "",
        has_pauldrons,
        has_cape,
        cape_color,
        &[],
        tech_level,
        archetype,
        forge_tier,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn craft_armor_with_features(
    name: &str,
    material: ArmorMaterialId,
    primary_color: &str,
    accent_color: &str,
    secondary_color: &str,
    has_pauldrons: bool,
    has_cape: bool,
    cape_color: &str,
    features: &[ArmorFeature],
    tech_level: u32,
    archetype: HeroArchetype,
    forge_tier: u8,
) -> (CustomArmorSet, InventoryMap) {
    let mat = ARMOR_MATERIALS.iter().find(|m| m.id == material).unwrap_or(&ARMOR_MATERIALS[0]);
    let tier_bonus = if forge_tier >= 3 { 0.10 } else { 0.0 };
    let tech_bonus = tech_level.saturating_sub(1) as f32 * 0.015;
    let pauldron_bonus = if has_pauldrons { 0.04 } else { 0.0 };

    let mut feat_armor = 0.0f32;
    let mut feat_shield = 0u32;
    let mut feat_speed = 0.0f32;
    let mut base_vec: Vec<(ResourceKey, u32)> = mat.cost.to_vec();
    let chosen: Vec<ArmorFeature> = features.iter().copied().take(2).collect();
    for f in &chosen {
        let fm = armor_feature_meta(*f);
        feat_armor += fm.armor_bonus;
        feat_shield += fm.shield_bonus;
        feat_speed += fm.speed_bonus;
        base_vec.extend_from_slice(fm.cost);
    }

    let armor_bonus = (mat.armor_bonus + tier_bonus + tech_bonus + pauldron_bonus + feat_armor).min(0.62);
    let shield_bonus = (mat.shield_bonus as f32 * if forge_tier >= 3 { 1.2 } else { 1.0 }).round() as u32 + feat_shield;
    let speed_bonus = mat.speed_bonus + if has_cape { 0.02 } else { 0.0 } + feat_speed;

    let armor = CustomArmorSet {
        id: make_id("armor"),
        name: if name.trim().is_empty() {
            format!("{} set", mat.name)
        } else {
            name.trim().chars().take(36).collect()
        },
        material: mat.id,
        primary_color: primary_color.to_string(),
        accent_color: accent_color.to_string(),
        secondary_color: if secondary_color.is_empty() { accent_color.to_string() } else { secondary_color.to_string() },
        has_pauldrons,
        has_cape,
        cape_color: cape_color.to_string(),
        armor_bonus,
        shield_bonus,
        speed_bonus,
        features: chosen,
        crafted_at: now_iso(),
    };
    let cost = compute_crafting_cost(&base_vec, tech_level, archetype, 1.0);
    (armor, cost)
}

pub fn craft_mini_droid(
    name: &str,
    chassis: DroidChassisId,
    role: DroidRoleId,
    primary_color: &str,
    sensor_color: &str,
    tech_level: u32,
    archetype: HeroArchetype,
) -> (CustomMiniDroid, InventoryMap) {
    let ch = DROID_CHASSIS.iter().find(|c| c.id == chassis).unwrap_or(&DROID_CHASSIS[0]);
    let rl = DROID_ROLES.iter().find(|r| r.id == role).unwrap_or(&DROID_ROLES[0]);
    let tech_scale = 1.0
        + tech_level.saturating_sub(1) as f32 * 0.06
        + if archetype == HeroArchetype::RebelSlicer { 0.15 } else { 0.0 };

    let droid = CustomMiniDroid {
        id: make_id("droid"),
        name: if name.trim().is_empty() {
            "BD-9".to_string()
        } else {
            name.trim().chars().take(28).collect()
        },
        chassis: ch.id,
        role: rl.id,
        primary_color: primary_color.to_string(),
        sensor_color: sensor_color.to_string(),
        damage: (ch.damage_mod * rl.damage_mult * tech_scale).round() as u32,
        heal_rate: ch.heal_mod * rl.heal_mult * tech_scale,
        mining_power: (ch.mining_mod * rl.mining_mult * tech_scale).round() as u32,
        scan_range: (ch.scan_mod * rl.scan_mult).round(),
        crafted_at: now_iso(),
    };
    let cost = compute_crafting_cost(ch.cost, tech_level, archetype, 1.0);
    (droid, cost)
}

pub fn craft_helmet(
    blueprint_id: &str,
    color: &str,
    visor_color: &str,
    tech_level: u32,
    archetype: HeroArchetype,
) -> (CustomHelmet, InventoryMap) {
    let bp = HELMET_BLUEPRINTS.iter().find(|h| h.id == blueprint_id).unwrap_or(&HELMET_BLUEPRINTS[0]);
    let helmet = CustomHelmet {
        id: make_id("helm"),
        name: bp.name.to_string(),
        style: bp.style,
        color: color.to_string(),
        visor_color: visor_color.to_string(),
        can_mark_enemies: bp.can_mark_enemies,
        can_highlight_weakspots: bp.can_highlight_weakspots,
        has_minimap: bp.has_minimap,
        radar_range: bp.radar_range,
        armor_bonus: bp.armor_bonus,
    };
    let cost = compute_crafting_cost(bp.cost, tech_level, archetype, 1.0);
    (helmet, cost)
}

pub fn compute_ship_stats(modules: &[ShipModule]) -> ShipStats {
    let mut speed = 42i32;
    let mut hull = 280i32;
    let mut shield = 80i32;
    let mut maneuver = 62i32;
    let mut torpedoes = 2i32;
    let mut cargo = 40i32;
    let mut firepower = 20i32;
    let mut hyperdrive = 1.0f32;
    for m in modules {
        if let Some(def) = SHIP_MODULES.iter().find(|d| d.kind == m.kind) {
            speed += def.speed_mod;
            hull += def.hull_mod;
            shield += def.shield_mod;
            maneuver += def.maneuver_mod;
            torpedoes += def.torpedo_mod;
            cargo += def.cargo_mod;
            firepower += def.firepower_mod;
            hyperdrive += def.hyperdrive_mod;
        }
    }
    ShipStats {
        speed: speed.max(24) as u32,
        hull_hp: hull.max(160) as u32,
        shield_hp: shield.max(20) as u32,
        maneuver: maneuver.max(30) as u32,
        torpedoes: torpedoes.max(0) as u32,
        cargo: cargo.max(20) as u32,
        firepower: firepower.max(12) as u32,
        hyperdrive_speed: hyperdrive.max(0.8),
    }
}

pub fn create_ship_from_catalog(class: ShipClassId, custom_name: Option<&str>, planet_id: PlanetId) -> CustomShip {
    let entry = ship_catalog_entry(class);
    let mut modules = vec![
        ShipModule { id: make_id("mod"), kind: ShipModuleType::Fuselage, x: 0.0, y: 0.0, z: 0.0, rot_y: 0.0, scale: 1.0 },
        ShipModule { id: make_id("mod"), kind: ShipModuleType::Cockpit, x: 0.0, y: 0.5, z: -2.4, rot_y: 0.0, scale: 1.0 },
        ShipModule { id: make_id("mod"), kind: ShipModuleType::CannonTwin, x: 0.0, y: -0.4, z: -2.8, rot_y: 0.0, scale: 1.0 },
    ];
    match class {
        ShipClassId::TieFighter | ShipClassId::TieInterceptor => {
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::WingTieHex, x: -2.8, y: 0.0, z: 0.0, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::WingTieHex, x: 2.8, y: 0.0, z: 0.0, rot_y: std::f32::consts::PI, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::EngineIon, x: 0.0, y: 0.0, z: 2.0, rot_y: 0.0, scale: 1.0 });
        }
        ShipClassId::XWing => {
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::WingXfoil, x: -2.4, y: 0.0, z: 0.8, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::WingXfoil, x: 2.4, y: 0.0, z: 0.8, rot_y: std::f32::consts::PI, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::TorpedoLauncher, x: 0.0, y: -0.35, z: -1.6, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::ShieldGenerator, x: 0.0, y: 0.35, z: 1.4, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::EngineQuad, x: 0.0, y: 0.0, z: 3.0, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::Hyperdrive, x: 0.0, y: 0.1, z: 2.5, rot_y: 0.0, scale: 1.0 });
        }
        ShipClassId::Yt1300 => {
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::CargoPod, x: 0.0, y: -0.25, z: 0.9, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::ShieldGenerator, x: 0.0, y: 0.5, z: 0.5, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::SensorArray, x: -2.2, y: 0.8, z: -0.6, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::EngineQuad, x: 0.0, y: 0.0, z: 3.2, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::Hyperdrive, x: 0.0, y: 0.1, z: 2.5, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::TorpedoLauncher, x: 0.0, y: -0.35, z: -2.0, rot_y: 0.0, scale: 1.0 });
        }
        _ => {
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::WingDelta, x: -2.6, y: 0.0, z: 0.4, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::WingDelta, x: 2.6, y: 0.0, z: 0.4, rot_y: std::f32::consts::PI, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::EngineIon, x: -1.35, y: 0.0, z: 2.8, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::EngineIon, x: 1.35, y: 0.0, z: 2.8, rot_y: 0.0, scale: 1.0 });
            modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::Hyperdrive, x: 0.0, y: 0.1, z: 2.5, rot_y: 0.0, scale: 1.0 });
            if entry.has_walkable_cabin {
                modules.push(ShipModule { id: make_id("mod"), kind: ShipModuleType::CargoPod, x: 0.0, y: -0.25, z: 0.9, rot_y: 0.0, scale: 1.0 });
            }
        }
    }
    let mut stats = compute_ship_stats(&modules);
    stats.speed = stats.speed.max(entry.base_speed.max(24) as u32);
    stats.hull_hp = stats.hull_hp.max(entry.base_hull.max(160) as u32);
    stats.shield_hp = stats.shield_hp.max(entry.base_shield.max(20) as u32);
    stats.maneuver = stats.maneuver.max(entry.base_maneuver.max(30) as u32);
    stats.torpedoes = stats.torpedoes.max(entry.base_torpedoes.max(0) as u32);

    CustomShip {
        id: make_id("ship"),
        name: custom_name
            .filter(|s| !s.trim().is_empty())
            .map(|s| s.trim().chars().take(30).collect())
            .unwrap_or_else(|| entry.name.to_string()),
        hull_class: entry.hull_class.to_string(),
        ship_class: class,
        parked_planet: planet_id,
        parked_position: Vec3Data::new(26.0, 0.0, 14.0),
        parked_rotation_y: -0.65,
        modules,
        interior_builds: Vec::new(),
        paint_primary: entry.primary.to_string(),
        paint_accent: entry.accent.to_string(),
        stats,
        updated_at: now_iso(),
    }
}

pub fn create_starter_ship(archetype: HeroArchetype, planet_id: PlanetId) -> CustomShip {
    let class = match archetype {
        HeroArchetype::JediSurvivor => ShipClassId::Delta7,
        HeroArchetype::RebelSlicer => ShipClassId::UWing,
        HeroArchetype::MandalorianHunter => ShipClassId::Firespray,
        HeroArchetype::CorellianSmuggler => ShipClassId::Yt1300,
        HeroArchetype::CloneArchitect => ShipClassId::CustomFrame,
    };
    let preset = default_ship_preset(archetype);
    let mut ship = create_ship_from_catalog(class, Some(preset.name), planet_id);
    ship.paint_primary = preset.primary.to_string();
    ship.paint_accent = preset.accent.to_string();
    ship
}

pub fn generate_bounty_contracts(planet_id: PlanetId, seed: u64) -> Vec<BountyContract> {
    let mut s = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let mut next_f = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((s >> 33) as f32) / (1u64 << 31) as f32
    };
    let names = [
        ("Vexar Korr", "Black Sun lieutenant", false, 480u32, 1u32),
        ("Capt. Naro Teln", "Imperial sector ace", true, 760u32, 2u32),
        ("Zara Syndicate", "Crimson Dawn slicer", false, 590u32, 1u32),
        ("Baron Drex", "Smuggler cartel captain", true, 920u32, 3u32),
    ];
    names
        .iter()
        .enumerate()
        .map(|(i, (nm, title, air, creds, bsk))| {
            let ang = next_f() * std::f32::consts::TAU;
            let dist = 95.0 + next_f() * 115.0;
            let x = (ang.cos() * dist).clamp(-220.0, 220.0);
            let z = (ang.sin() * dist).clamp(-220.0, 220.0);
            BountyContract {
                id: format!("bounty_{}_{}_{}", planet_id.as_str(), i, (seed % 997)),
                target_name: (*nm).to_string(),
                target_title: (*title).to_string(),
                planet_id,
                sector_hint: if *air {
                    format!("Airspace patrol · {:.0}m out", dist)
                } else {
                    format!("Outer ridge · {:.0}m out", dist)
                },
                target_x: x,
                target_z: z,
                is_airborne_ship: *air,
                escort_count: if *air { 1 } else { 2 },
                reward_credits: *creds,
                reward_beskar: *bsk,
                reward_xp: 160 + (*creds / 4),
                accepted: false,
                completed: false,
            }
        })
        .collect()
}

pub fn generate_rumor_intel(planet_id: PlanetId, seed: u64) -> RumorIntel {
    let pick = (seed % 3) as usize;
    let ang = ((seed.wrapping_mul(1664525) % 360) as f32).to_radians();
    let dist = 110.0 + ((seed % 85) as f32);
    let x = (ang.cos() * dist).clamp(-220.0, 220.0);
    let z = (ang.sin() * dist).clamp(-220.0, 220.0);
    let pdef = planet_def(planet_id);
    match pick {
        0 => RumorIntel {
            id: make_id("rumor"),
            headline: "Abandoned smuggler starship spotted".into(),
            description: format!("Pilots near {} saw a quiet freighter set down {:.0}m out behind the ridge. Could be salvage or an unguarded ship.", pdef.name, dist),
            planet_id,
            x,
            z,
            kind: RumorKind::WildShip,
        },
        1 => RumorIntel {
            id: make_id("rumor"),
            headline: "Unmarked Beskar crate drop".into(),
            description: format!("A syndicate courier ditched a lockbox {:.0}m from {} outpost. Bring a blaster in case scouts returned.", dist, pdef.name),
            planet_id,
            x,
            z,
            kind: RumorKind::BeskarCache,
        },
        _ => RumorIntel {
            id: make_id("rumor"),
            headline: "High-value transponder ping".into(),
            description: format!("Guild sensors briefly locked a pirate commander {:.0}m beyond {} perimeter.", dist, pdef.name),
            planet_id,
            x,
            z,
            kind: RumorKind::HighValueTarget,
        },
    }
}

pub fn create_new_hero(
    account_id: &str,
    name: &str,
    archetype: HeroArchetype,
    species: HeroSpecies,
    primary_color: Option<&str>,
    secondary_color: Option<&str>,
    skin_color: Option<&str>,
    saber_crystal_color: Option<&str>,
) -> HeroProfile {
    let arch = archetype_def(archetype);
    let sp = species_def(species);
    let now = now_iso();
    let planet = arch.starting_planet;

    let mut inventory = empty_inventory();
    add_resources(&mut inventory, arch.starter_resources);

    let crystal_id = match saber_crystal_color {
        Some("#ff3842") | Some("#e03a3e") => "cry_red",
        Some("#4ae880") => "cry_green",
        Some("#a96dff") => "cry_purple",
        Some("#f5bd3a") => "cry_gold",
        Some("#eef6fc") => "cry_white",
        _ => "cry_blue",
    };

    let (starter_saber, _) = craft_weapon(
        WeaponKind::Lightsaber,
        if archetype == HeroArchetype::JediSurvivor { "Padawan Saber" } else { "Training Saber" },
        WeaponParts {
            receiver_or_hilt: "hilt_classic".into(),
            barrel_or_emitter: "emit_shroud".into(),
            core_or_crystal: crystal_id.into(),
            optic_or_lens: "lens_focus".into(),
        },
        arch.starting_tech_level,
        archetype,
        saber_crystal_color.or(Some(arch.accent_hex)),
        2,
    );

    let (starter_blaster, _) = craft_weapon(
        WeaponKind::Blaster,
        match archetype {
            HeroArchetype::MandalorianHunter => "Beskar Carbine",
            HeroArchetype::RebelSlicer => "Slicer Pulse-9",
            _ => "DL-44 Blaster",
        },
        WeaponParts {
            receiver_or_hilt: if matches!(archetype, HeroArchetype::MandalorianHunter | HeroArchetype::RebelSlicer) {
                "rec_carbine".into()
            } else {
                "rec_pistol".into()
            },
            barrel_or_emitter: "bar_standard".into(),
            core_or_crystal: if archetype == HeroArchetype::RebelSlicer { "core_cobalt".into() } else { "core_crimson".into() },
            optic_or_lens: if archetype == HeroArchetype::MandalorianHunter { "opt_holo".into() } else { "opt_iron".into() },
        },
        arch.starting_tech_level,
        archetype,
        None,
        2,
    );

    let weapons = if arch.starter_weapon_kind == WeaponKind::Lightsaber {
        vec![starter_saber, starter_blaster]
    } else {
        vec![starter_blaster, starter_saber]
    };

    let bp = HELMET_BLUEPRINTS.iter().find(|h| h.style == arch.starter_helmet_style).unwrap_or(&HELMET_BLUEPRINTS[0]);
    let p_col = primary_color.unwrap_or(arch.accent_hex);
    let s_col = secondary_color.unwrap_or("#262b33");
    let helm = CustomHelmet {
        id: make_id("helm"),
        name: bp.name.to_string(),
        style: bp.style,
        color: primary_color.unwrap_or(bp.default_color).to_string(),
        visor_color: secondary_color.unwrap_or(bp.default_visor).to_string(),
        can_mark_enemies: bp.can_mark_enemies,
        can_highlight_weakspots: bp.can_highlight_weakspots,
        has_minimap: bp.has_minimap,
        radar_range: bp.radar_range,
        armor_bonus: bp.armor_bonus,
    };

    let (armor, _) = craft_armor(
        &format!("{} issue armor", arch.name),
        arch.starter_armor_material,
        p_col,
        s_col,
        matches!(archetype, HeroArchetype::MandalorianHunter | HeroArchetype::CloneArchitect),
        matches!(archetype, HeroArchetype::JediSurvivor | HeroArchetype::MandalorianHunter),
        if archetype == HeroArchetype::JediSurvivor { "#56402e" } else { "#2b323b" },
        arch.starting_tech_level,
        archetype,
        2,
    );

    let mut droids = Vec::new();
    let mut active_droid_id = None;
    if arch.starting_droid {
        let (d, _) = craft_mini_droid(
            if archetype == HeroArchetype::RebelSlicer { "BD-7" } else { "R2-K9" },
            arch.starter_droid_chassis.unwrap_or(DroidChassisId::BdExplorer),
            if archetype == HeroArchetype::CloneArchitect { DroidRoleId::Medic } else { DroidRoleId::Slicer },
            "#dce2e8",
            p_col,
            arch.starting_tech_level,
            archetype,
        );
        active_droid_id = Some(d.id.clone());
        droids.push(d);
    }

    let ship = create_starter_ship(archetype, planet);
    let max_hp = arch.base_hp + armor.shield_bonus;
    let clean_name: String = name.trim().chars().take(28).collect();
    let hero_name = if clean_name.is_empty() { "Outer Rim Wanderer".to_string() } else { clean_name };

    HeroProfile {
        id: make_id("hero"),
        account_id: account_id.to_string(),
        identity: HeroIdentity {
            name: hero_name,
            archetype,
            species,
            primary_color: p_col.to_string(),
            secondary_color: s_col.to_string(),
            skin_color: skin_color.unwrap_or(sp.default_skin).to_string(),
            origin_story: arch.origin_story.to_string(),
            created_at: now.clone(),
        },
        revision: 1,
        updated_at: now,
        credits: arch.starting_credits,
        xp: 0,
        level: 1,
        alignment: if archetype == HeroArchetype::JediSurvivor { 18 } else { 0 },
        planet_id: planet,
        position: Vec3Data::new(0.0, 0.0, 18.0),
        rotation_y: std::f32::consts::PI,
        home_spawn: HomeSpawn {
            kind: HomeSpawnType::Outpost,
            planet_id: planet,
            ship_id: None,
            build_id: None,
            x: 0.0,
            y: 0.0,
            z: 18.0,
        },
        hp: max_hp,
        max_hp,
        force_xp: 0,
        force_level: arch.starting_force_level,
        force_awakened: arch.starts_force_awakened,
        tech_xp: 0,
        tech_level: arch.starting_tech_level,
        combat_xp: 0,
        inventory,
        weapons,
        helmets: vec![helm.clone()],
        armors: vec![armor.clone()],
        droids,
        equipped_weapon_index: 0,
        equipped_helmet_id: Some(helm.id),
        equipped_armor_id: Some(armor.id),
        active_droid_id,
        has_jetpack: arch.starting_jetpack,
        has_speeder: arch.starting_speeder,
        has_companion_droid: arch.starting_droid,
        active_ship_id: Some(ship.id.clone()),
        owned_ships: vec![ship],
        active_missions: Vec::new(),
        completed_mission_ids: Vec::new(),
        unlocked_lore_ids: vec!["lore_tatooine".to_string()],
        visited_planets: vec![planet],
        active_bounties: Vec::new(),
        bounty_rep: 0,
        stats: HeroStats::default(),
    }
}

pub fn force_unlocks_for_level(force_level: u32) -> Vec<&'static str> {
    let mut out = Vec::new();
    if force_level >= 1 {
        out.push("Force Push [Z]");
    }
    if force_level >= 2 {
        out.push("Force Pull [X] and Dash [Q]");
    }
    if force_level >= 3 {
        out.push("Force Leap double jump [Space]");
    }
    if force_level >= 4 {
        out.push("Saber throw [R]");
    }
    if force_level >= 5 {
        out.push("Alignment ultimate [C]");
    }
    out
}

pub fn alignment_label(alignment: i32) -> &'static str {
    if alignment >= 35 {
        "Light"
    } else if alignment <= -35 {
        "Dark"
    } else {
        "Gray"
    }
}

/// Verifies immutable identity fields have not been tampered with.
pub fn identities_match(a: &HeroIdentity, b: &HeroIdentity) -> bool {
    a.name == b.name
        && a.archetype == b.archetype
        && a.species == b.species
        && a.primary_color == b.primary_color
        && a.secondary_color == b.secondary_color
        && a.skin_color == b.skin_color
}

/// Conflict-safe offline <-> cloud merge preserving immutable identity and monotonic progress.
pub fn merge_hero_profiles(existing: &HeroProfile, incoming: &HeroProfile) -> HeroProfile {
    let incoming_newer = incoming.updated_at >= existing.updated_at;
    let primary = if incoming_newer { incoming } else { existing };
    let secondary = if incoming_newer { existing } else { incoming };

    let mut weapons = primary.weapons.clone();
    let seen_w: BTreeSet<String> = weapons.iter().map(|w| w.id.clone()).collect();
    for w in &secondary.weapons {
        if !seen_w.contains(&w.id) {
            weapons.push(w.clone());
        }
    }

    let mut helmets = primary.helmets.clone();
    let seen_h: BTreeSet<String> = helmets.iter().map(|h| h.id.clone()).collect();
    for h in &secondary.helmets {
        if !seen_h.contains(&h.id) {
            helmets.push(h.clone());
        }
    }

    let mut armors = primary.armors.clone();
    let seen_a: BTreeSet<String> = armors.iter().map(|a| a.id.clone()).collect();
    for a in &secondary.armors {
        if !seen_a.contains(&a.id) {
            armors.push(a.clone());
        }
    }

    let mut droids = primary.droids.clone();
    let seen_d: BTreeSet<String> = droids.iter().map(|d| d.id.clone()).collect();
    for d in &secondary.droids {
        if !seen_d.contains(&d.id) {
            droids.push(d.clone());
        }
    }

    let mut ship_map: BTreeMap<String, CustomShip> = BTreeMap::new();
    for s in &secondary.owned_ships {
        ship_map.insert(s.id.clone(), s.clone());
    }
    for s in &primary.owned_ships {
        match ship_map.get(&s.id) {
            Some(old) if old.updated_at > s.updated_at => {}
            _ => {
                ship_map.insert(s.id.clone(), s.clone());
            }
        }
    }

    let mut completed: BTreeSet<String> = existing.completed_mission_ids.iter().cloned().collect();
    completed.extend(incoming.completed_mission_ids.iter().cloned());

    let mut lore: BTreeSet<String> = existing.unlocked_lore_ids.iter().cloned().collect();
    lore.extend(incoming.unlocked_lore_ids.iter().cloned());

    let mut visited: BTreeSet<PlanetId> = existing.visited_planets.iter().copied().collect();
    visited.extend(incoming.visited_planets.iter().copied());

    let active_missions = primary
        .active_missions
        .iter()
        .filter(|m| !completed.contains(&m.mission_id))
        .cloned()
        .collect();

    let mut inventory = empty_inventory();
    for k in ResourceKey::ALL {
        inventory.insert(k, inv_get(&primary.inventory, k).max(inv_get(&secondary.inventory, k)));
    }

    HeroProfile {
        id: existing.id.clone(),
        account_id: existing.account_id.clone(),
        identity: existing.identity.clone(),
        revision: existing.revision.max(incoming.revision) + 1,
        updated_at: now_iso(),
        credits: primary.credits.max(secondary.credits),
        xp: existing.xp.max(incoming.xp),
        level: existing.level.max(incoming.level),
        alignment: primary.alignment,
        planet_id: primary.planet_id,
        position: primary.position,
        rotation_y: primary.rotation_y,
        home_spawn: primary.home_spawn.clone(),
        hp: primary.hp.min(primary.max_hp.max(secondary.max_hp)),
        max_hp: existing.max_hp.max(incoming.max_hp),
        force_xp: existing.force_xp.max(incoming.force_xp),
        force_level: existing.force_level.max(incoming.force_level),
        force_awakened: existing.force_awakened || incoming.force_awakened,
        tech_xp: existing.tech_xp.max(incoming.tech_xp),
        tech_level: existing.tech_level.max(incoming.tech_level),
        combat_xp: existing.combat_xp.max(incoming.combat_xp),
        inventory,
        weapons,
        helmets,
        armors,
        droids,
        equipped_weapon_index: primary.equipped_weapon_index,
        equipped_helmet_id: primary.equipped_helmet_id.clone(),
        equipped_armor_id: primary.equipped_armor_id.clone(),
        active_droid_id: primary.active_droid_id.clone(),
        has_jetpack: existing.has_jetpack || incoming.has_jetpack,
        has_speeder: existing.has_speeder || incoming.has_speeder,
        has_companion_droid: existing.has_companion_droid || incoming.has_companion_droid,
        owned_ships: ship_map.into_values().collect(),
        active_ship_id: primary.active_ship_id.clone(),
        active_missions,
        completed_mission_ids: completed.into_iter().collect(),
        unlocked_lore_ids: lore.into_iter().collect(),
        visited_planets: visited.into_iter().collect(),
        active_bounties: primary.active_bounties.clone(),
        bounty_rep: existing.bounty_rep.max(incoming.bounty_rep),
        stats: HeroStats {
            kills: existing.stats.kills.max(incoming.stats.kills),
            revives: existing.stats.revives.max(incoming.stats.revives),
            builds_placed: existing.stats.builds_placed.max(incoming.stats.builds_placed),
            weapons_crafted: existing.stats.weapons_crafted.max(incoming.stats.weapons_crafted),
            armors_crafted: existing.stats.armors_crafted.max(incoming.stats.armors_crafted),
            droids_crafted: existing.stats.droids_crafted.max(incoming.stats.droids_crafted),
            jumps_completed: existing.stats.jumps_completed.max(incoming.stats.jumps_completed),
            force_trainings: existing.stats.force_trainings.max(incoming.stats.force_trainings),
            weakspot_crits: existing.stats.weakspot_crits.max(incoming.stats.weakspot_crits),
            bolts_deflected: existing.stats.bolts_deflected.max(incoming.stats.bolts_deflected),
            saber_throws: existing.stats.saber_throws.max(incoming.stats.saber_throws),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_integrity_all_eight_planets_and_five_archetypes() {
        assert_eq!(PLANETS.len(), 8);
        assert_eq!(ARCHETYPES.len(), 5);
        assert_eq!(SPECIES.len(), 6);
        assert_eq!(BUILD_PIECES.len(), 24);
        assert_eq!(OPTIONAL_MISSIONS.len(), 8);
        assert_eq!(LORE_ENTRIES.len(), 8);
        assert_eq!(SHIP_CATALOG.len(), 8);
        assert_eq!(ARMOR_FEATURE_CATALOG.len(), 8);
        for p in PlanetId::ALL {
            let def = planet_def(p);
            assert!(!def.settlements.is_empty());
        }
    }

    #[test]
    fn slicer_crafts_cheaper_and_stronger_weapons() {
        let parts = WeaponParts {
            receiver_or_hilt: "rec_carbine".into(),
            barrel_or_emitter: "bar_long".into(),
            core_or_crystal: "core_cobalt".into(),
            optic_or_lens: "opt_holo".into(),
        };
        let (jedi_w, jedi_cost) = craft_weapon(WeaponKind::Blaster, "Carbine", parts.clone(), 1, HeroArchetype::JediSurvivor, None, 2);
        let (slicer_w, slicer_cost) = craft_weapon(WeaponKind::Blaster, "Carbine", parts, 3, HeroArchetype::RebelSlicer, None, 3);
        assert!(slicer_w.stats.damage > jedi_w.stats.damage);
        assert!(inv_get(&slicer_cost, ResourceKey::Durasteel) < inv_get(&jedi_cost, ResourceKey::Durasteel));
    }

    #[test]
    fn immutable_identity_and_conflict_safe_merge() {
        let h1 = create_new_hero("acc_1", "Kaelen", HeroArchetype::JediSurvivor, HeroSpecies::Human, None, None, None, None);
        let mut h2 = h1.clone();
        h2.credits = 999;
        h2.force_level = 4;
        h2.completed_mission_ids.push("mis_order66_echo".into());
        h2.updated_at = now_iso();
        assert!(identities_match(&h1.identity, &h2.identity));

        let mut bad = h1.clone();
        bad.identity.archetype = HeroArchetype::MandalorianHunter;
        assert!(!identities_match(&h1.identity, &bad.identity));

        let merged = merge_hero_profiles(&h1, &h2);
        assert_eq!(merged.credits, 999);
        assert_eq!(merged.force_level, 4);
        assert_eq!(merged.identity.archetype, HeroArchetype::JediSurvivor);
        assert!(merged.completed_mission_ids.contains(&"mis_order66_echo".into()));
    }

    #[test]
    fn ship_stats_scale_with_modules() {
        let mut ship = create_starter_ship(HeroArchetype::CorellianSmuggler, PlanetId::Tatooine);
        let base_hp = ship.stats.hull_hp;
        ship.modules.push(ShipModule { id: "extra".into(), kind: ShipModuleType::Fuselage, x: 0.0, y: 0.0, z: 2.0, rot_y: 0.0, scale: 1.0 });
        let upgraded = compute_ship_stats(&ship.modules);
        assert!(upgraded.hull_hp > base_hp);
    }

    #[test]
    fn tie_fighter_xwing_armor_features_and_bounties() {
        let tie = create_ship_from_catalog(ShipClassId::TieFighter, Some("Vader Wing"), PlanetId::Tatooine);
        let xwing = create_ship_from_catalog(ShipClassId::XWing, None, PlanetId::Tatooine);
        assert_eq!(tie.ship_class, ShipClassId::TieFighter);
        assert_eq!(xwing.ship_class, ShipClassId::XWing);
        assert!(tie.stats.maneuver >= xwing.stats.maneuver);
        assert!(xwing.stats.shield_hp > tie.stats.shield_hp);
        assert!(xwing.stats.torpedoes >= 4);

        let (armor, cost) = craft_armor_with_features(
            "Beskar Hunter",
            ArmorMaterialId::Beskar,
            "#707a85",
            "#d99b38",
            "#222832",
            true,
            true,
            "#3c2f2a",
            &[ArmorFeature::EnergyShield, ArmorFeature::WhistlingBirds],
            2,
            HeroArchetype::MandalorianHunter,
            3,
        );
        assert_eq!(armor.features.len(), 2);
        assert!(armor.shield_bonus >= 150);
        assert!(inv_get(&cost, ResourceKey::Beskar) >= 2);

        let bounties = generate_bounty_contracts(PlanetId::Tatooine, 42);
        assert_eq!(bounties.len(), 4);
        assert!(bounties.iter().any(|b| b.is_airborne_ship));
        let rumor = generate_rumor_intel(PlanetId::Tatooine, 9);
        assert_eq!(rumor.planet_id, PlanetId::Tatooine);
    }
}
