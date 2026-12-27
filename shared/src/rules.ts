import {
  ARCHETYPES,
  ARMOR_MATERIALS,
  BLASTER_PARTS,
  DEFAULT_SHIP_PRESETS,
  DROID_CHASSIS,
  DROID_ROLES,
  HELMET_BLUEPRINTS,
  PLANETS,
  SABER_PARTS,
  SHIP_MODULES,
  SPECIES,
} from './catalog.js';
import type {
  ArmorMaterialId,
  CustomArmorSet,
  CustomHelmet,
  CustomMiniDroid,
  CustomShip,
  CustomWeapon,
  DroidChassisId,
  DroidRoleId,
  ForceUnlock,
  HeroArchetype,
  HeroIdentity,
  HeroProfile,
  HeroSpecies,
  InventoryMap,
  PlacedBuild,
  PlanetId,
  ResourceKey,
  ShipModule,
  ShipStats,
  WeaponParts,
} from './types.js';

export function makeId(prefix: string): string {
  const rand = Math.random().toString(36).slice(2, 10);
  const ts = Date.now().toString(36);
  return `${prefix}_${ts}_${rand}`;
}

export function createEmptyInventory(): InventoryMap {
  return {
    durasteel: 0,
    scrap: 0,
    kyber: 0,
    tibanna: 0,
    beskar: 0,
    microchip: 0,
    cryo_crystal: 0,
    plasma_core: 0,
    medkit: 0,
  };
}

export function computeCraftingCost(
  baseCost: Partial<InventoryMap>,
  techLevel: number,
  archetype: HeroArchetype,
  priceMultiplier = 1.0
): Partial<InventoryMap> {
  const arch = ARCHETYPES[archetype];
  const levelDiscount = Math.max(0, techLevel - 1) * 0.04;
  const totalDiscount = Math.min(0.45, levelDiscount + arch.craftingDiscountBonus);
  const result: Partial<InventoryMap> = {};
  for (const [key, value] of Object.entries(baseCost) as [ResourceKey, number][]) {
    if (!value || value <= 0) continue;
    result[key] = Math.max(1, Math.round(value * priceMultiplier * (1 - totalDiscount)));
  }
  return result;
}

export function hasResources(inventory: InventoryMap, cost: Partial<InventoryMap>): boolean {
  for (const [key, value] of Object.entries(cost) as [ResourceKey, number][]) {
    if ((inventory[key] ?? 0) < (value ?? 0)) return false;
  }
  return true;
}

export function spendResources(inventory: InventoryMap, cost: Partial<InventoryMap>): InventoryMap {
  const next: InventoryMap = { ...inventory };
  for (const [key, value] of Object.entries(cost) as [ResourceKey, number][]) {
    next[key] = Math.max(0, (next[key] ?? 0) - (value ?? 0));
  }
  return next;
}

export function craftWeapon(
  kind: 'lightsaber' | 'blaster',
  name: string,
  parts: WeaponParts,
  techLevel: number,
  archetype: HeroArchetype,
  customAccent?: string,
  stationTier: 1 | 2 | 3 = 2
): { weapon: CustomWeapon; baseCost: Partial<InventoryMap>; discountedCost: Partial<InventoryMap> } {
  const pool = kind === 'lightsaber' ? SABER_PARTS : BLASTER_PARTS;
  const find = (id: string) => pool.find((p) => p.id === id) ?? pool[0];

  const p1 = find(parts.receiverOrHilt);
  const p2 = find(parts.barrelOrEmitter);
  const p3 = find(parts.coreOrCrystal);
  const p4 = find(parts.opticOrLens);

  const selected = [p1, p2, p3, p4];
  const arch = ARCHETYPES[archetype];
  const tierBonus = stationTier === 3 ? 0.1 : stationTier === 1 ? -0.04 : 0;
  const powerScale = 1 + arch.craftingPowerBonus + Math.max(0, techLevel - 1) * 0.04 + tierBonus;

  const baseCost: Partial<InventoryMap> = {};
  for (const part of selected) {
    for (const [k, v] of Object.entries(part.cost) as [ResourceKey, number][]) {
      baseCost[k] = (baseCost[k] ?? 0) + v;
    }
  }

  const rawDamage = selected.reduce((sum, p) => sum + p.damageMod, 0);
  const rawFireRate = selected.reduce((sum, p) => sum + p.fireRateMod, 0);
  const rawRange = selected.reduce((sum, p) => sum + p.rangeMod, 0);
  const rawCrit = selected.reduce((sum, p) => sum + p.critMod, 0);
  const rawHeat = selected.reduce((sum, p) => sum + p.heatMod, 0);
  const rawDeflect = selected.reduce((sum, p) => sum + p.deflectMod, 0);

  const weapon: CustomWeapon = {
    id: makeId(kind === 'lightsaber' ? 'saber' : 'blaster'),
    name: name.trim() || (kind === 'lightsaber' ? 'Custom Lightsaber' : 'Custom Blaster'),
    kind,
    parts: {
      receiverOrHilt: p1.id,
      barrelOrEmitter: p2.id,
      coreOrCrystal: p3.id,
      opticOrLens: p4.id,
    },
    accentColor: customAccent || p3.color || (kind === 'lightsaber' ? '#2bd2ff' : '#ff4242'),
    saberStyle: kind === 'lightsaber' ? p1.saberStyle ?? 'classic' : undefined,
    stats: {
      damage: Math.max(8, Math.round(rawDamage * powerScale)),
      fireRate: Math.max(0.8, Number(rawFireRate.toFixed(2))),
      range: Math.max(3.5, Number(rawRange.toFixed(1))),
      critMultiplier: Math.max(1.5, Number(rawCrit.toFixed(2))),
      heatPerShot: Math.max(kind === 'lightsaber' ? 0 : 4, Math.round(rawHeat)),
      deflectBonus: Math.max(0, Number(rawDeflect.toFixed(2))),
      energyCost: kind === 'lightsaber' ? 0 : 1,
    },
    craftedByTechLevel: techLevel,
    craftedAt: new Date().toISOString(),
  };

  return {
    weapon,
    baseCost,
    discountedCost: computeCraftingCost(baseCost, techLevel, archetype),
  };
}

export function craftArmor(params: {
  name: string;
  material: ArmorMaterialId;
  primaryColor: string;
  accentColor: string;
  hasPauldrons: boolean;
  hasCape: boolean;
  capeColor: string;
  techLevel: number;
  archetype: HeroArchetype;
  forgeTier?: 1 | 2 | 3;
}): { armor: CustomArmorSet; cost: Partial<InventoryMap> } {
  const mat = ARMOR_MATERIALS.find((m) => m.id === params.material) ?? ARMOR_MATERIALS[0];
  const tierBonus = params.forgeTier === 3 ? 0.1 : 0;
  const techBonus = Math.max(0, params.techLevel - 1) * 0.015;
  const armorBonus = Number(Math.min(0.55, mat.armorBonus + tierBonus + techBonus + (params.hasPauldrons ? 0.04 : 0)).toFixed(2));
  const shieldBonus = Math.round(mat.shieldBonus * (1 + (params.forgeTier === 3 ? 0.2 : 0)));
  const speedBonus = Number((mat.speedBonus + (params.hasCape ? 0.02 : 0)).toFixed(2));

  const armor: CustomArmorSet = {
    id: makeId('armor'),
    name: params.name.trim() || `${mat.name} Armor`,
    material: mat.id,
    primaryColor: params.primaryColor,
    accentColor: params.accentColor,
    hasPauldrons: params.hasPauldrons,
    hasCape: params.hasCape,
    capeColor: params.capeColor,
    armorBonus,
    shieldBonus,
    speedBonus,
    craftedAt: new Date().toISOString(),
  };

  return {
    armor,
    cost: computeCraftingCost(mat.cost, params.techLevel, params.archetype),
  };
}

export function craftMiniDroid(params: {
  name: string;
  chassis: DroidChassisId;
  role: DroidRoleId;
  primaryColor: string;
  sensorColor: string;
  techLevel: number;
  archetype: HeroArchetype;
}): { droid: CustomMiniDroid; cost: Partial<InventoryMap> } {
  const ch = DROID_CHASSIS.find((c) => c.id === params.chassis) ?? DROID_CHASSIS[0];
  const rl = DROID_ROLES.find((r) => r.id === params.role) ?? DROID_ROLES[0];
  const techScale = 1 + Math.max(0, params.techLevel - 1) * 0.06 + (params.archetype === 'rebel_slicer' ? 0.15 : 0);

  const droid: CustomMiniDroid = {
    id: makeId('droid'),
    name: params.name.trim() || `${ch.id.toUpperCase()}-7`,
    chassis: ch.id,
    role: rl.id,
    primaryColor: params.primaryColor,
    sensorColor: params.sensorColor,
    damage: Math.round(ch.damageMod * rl.damageMult * techScale),
    healRate: Number((ch.healMod * rl.healMult * techScale).toFixed(1)),
    miningPower: Math.round(ch.miningMod * rl.miningMult * techScale),
    scanRange: Math.round(ch.scanMod * rl.scanMult),
    craftedAt: new Date().toISOString(),
  };

  return {
    droid,
    cost: computeCraftingCost(ch.cost, params.techLevel, params.archetype),
  };
}

export function computeShipStats(modules: ShipModule[]): ShipStats {
  let speed = 42;
  let hullHp = 280;
  let cargo = 40;
  let firepower = 20;
  let hyperdriveSpeed = 1.0;

  for (const mod of modules) {
    const def = SHIP_MODULES.find((m) => m.type === mod.type);
    if (!def) continue;
    speed += def.speedMod;
    hullHp += def.hullMod;
    cargo += def.cargoMod;
    firepower += def.firepowerMod;
    hyperdriveSpeed += def.hyperdriveMod;
  }

  return {
    speed: Math.max(24, Math.round(speed)),
    hullHp: Math.max(160, Math.round(hullHp)),
    cargo: Math.max(20, Math.round(cargo)),
    firepower: Math.max(12, Math.round(firepower)),
    hyperdriveSpeed: Number(Math.max(0.8, hyperdriveSpeed).toFixed(2)),
  };
}

export function createStarterShip(archetype: HeroArchetype, planetId: PlanetId = 'tatooine'): CustomShip {
  const preset = DEFAULT_SHIP_PRESETS[archetype];
  const modules: ShipModule[] = [
    { id: makeId('mod'), type: 'fuselage', x: 0, y: 0, z: 0, rotY: 0, scale: 1 },
    { id: makeId('mod'), type: 'cockpit', x: 0, y: 0.55, z: -2.6, rotY: 0, scale: 1 },
    { id: makeId('mod'), type: archetype === 'jedi_survivor' ? 'wing_swept' : archetype === 'mandalorian_hunter' ? 'wing_delta' : 'wing_x', x: -2.6, y: 0, z: 0.4, rotY: 0, scale: 1 },
    { id: makeId('mod'), type: archetype === 'jedi_survivor' ? 'wing_swept' : archetype === 'mandalorian_hunter' ? 'wing_delta' : 'wing_x', x: 2.6, y: 0, z: 0.4, rotY: Math.PI, scale: 1 },
    { id: makeId('mod'), type: archetype === 'corellian_smuggler' ? 'engine_quad' : 'engine_ion', x: -1.35, y: 0, z: 2.8, rotY: 0, scale: 1 },
    { id: makeId('mod'), type: archetype === 'corellian_smuggler' ? 'engine_quad' : 'engine_ion', x: 1.35, y: 0, z: 2.8, rotY: 0, scale: 1 },
    { id: makeId('mod'), type: 'cannon_twin', x: 0, y: -0.5, z: -2.9, rotY: 0, scale: 1 },
    { id: makeId('mod'), type: 'hyperdrive', x: 0, y: 0.1, z: 2.5, rotY: 0, scale: 1 },
  ];

  if (archetype === 'clone_architect' || archetype === 'corellian_smuggler') {
    modules.push({ id: makeId('mod'), type: 'cargo_pod', x: 0, y: -0.25, z: 0.9, rotY: 0, scale: 1 });
  }

  return {
    id: makeId('ship'),
    name: preset.name,
    hullClass: preset.hullClass,
    parkedPlanet: planetId,
    parkedPosition: { x: 24, y: 0, z: 18 },
    parkedRotationY: -0.6,
    modules,
    interiorBuilds: [],
    paintPrimary: preset.primary,
    paintAccent: preset.accent,
    stats: computeShipStats(modules),
    updatedAt: new Date().toISOString(),
  };
}

export function createNewHero(params: {
  accountId: string;
  name: string;
  archetype: HeroArchetype;
  species: HeroSpecies;
  primaryColor?: string;
  secondaryColor?: string;
  skinColor?: string;
  saberCrystalColor?: string;
}): HeroProfile {
  const arch = ARCHETYPES[params.archetype];
  const sp = SPECIES[params.species];
  const now = new Date().toISOString();
  const startPlanet = arch.startingPlanet;

  const inventory = createEmptyInventory();
  for (const [k, v] of Object.entries(arch.starterResources) as [ResourceKey, number][]) {
    inventory[k] = v;
  }

  const starterSaber = craftWeapon(
    'lightsaber',
    params.archetype === 'jedi_survivor' ? 'Padawan Saber' : 'Training Saber',
    {
      receiverOrHilt: 'hilt_classic',
      barrelOrEmitter: 'emit_shroud',
      coreOrCrystal: params.saberCrystalColor === '#ff2b3f' ? 'cry_red' : 'cry_blue',
      opticOrLens: 'lens_focus',
    },
    arch.startingTechLevel,
    params.archetype,
    params.saberCrystalColor || arch.accentColor
  ).weapon;

  const starterBlaster = craftWeapon(
    'blaster',
    params.archetype === 'mandalorian_hunter' ? 'Beskar Carbine' : params.archetype === 'rebel_slicer' ? 'Slicer Pulse-9' : 'DL-44 Blaster',
    {
      receiverOrHilt: params.archetype === 'mandalorian_hunter' || params.archetype === 'rebel_slicer' ? 'rec_carbine' : 'rec_pistol',
      barrelOrEmitter: 'bar_standard',
      coreOrCrystal: params.archetype === 'rebel_slicer' ? 'core_cobalt' : 'core_crimson',
      opticOrLens: params.archetype === 'mandalorian_hunter' ? 'opt_holo' : 'opt_iron',
    },
    arch.startingTechLevel,
    params.archetype
  ).weapon;

  const starterWeapons: CustomWeapon[] =
    arch.starterWeaponKind === 'lightsaber' ? [starterSaber, starterBlaster] : [starterBlaster, starterSaber];

  const bp = HELMET_BLUEPRINTS.find((h) => h.style === arch.starterHelmetStyle) ?? HELMET_BLUEPRINTS[0];
  const starterHelmet: CustomHelmet = {
    id: makeId('helm'),
    name: bp.name,
    style: bp.style,
    color: params.primaryColor || bp.defaultColor,
    visorColor: params.secondaryColor || bp.defaultVisor,
    canMarkEnemies: bp.canMarkEnemies,
    canHighlightWeakspots: bp.canHighlightWeakspots,
    hasMinimap: bp.hasMinimap,
    radarRange: bp.radarRange,
    armorBonus: bp.armorBonus,
  };

  const starterArmor = craftArmor({
    name: `${arch.name} Issue Armor`,
    material: arch.starterArmorMaterial,
    primaryColor: params.primaryColor || arch.accentColor,
    accentColor: params.secondaryColor || '#1e293b',
    hasPauldrons: params.archetype === 'mandalorian_hunter' || params.archetype === 'clone_architect',
    hasCape: params.archetype === 'jedi_survivor' || params.archetype === 'mandalorian_hunter',
    capeColor: params.archetype === 'jedi_survivor' ? '#4f3a29' : '#263241',
    techLevel: arch.startingTechLevel,
    archetype: params.archetype,
  }).armor;

  const droids: CustomMiniDroid[] = [];
  if (arch.startingDroid) {
    const starterDroid = craftMiniDroid({
      name: params.archetype === 'rebel_slicer' ? 'BD-7' : 'R2-K9',
      chassis: arch.starterDroidChassis ?? 'bd_explorer',
      role: params.archetype === 'clone_architect' ? 'medic' : 'slicer',
      primaryColor: '#e2e8f0',
      sensorColor: params.primaryColor || arch.accentColor,
      techLevel: arch.startingTechLevel,
      archetype: params.archetype,
    }).droid;
    droids.push(starterDroid);
  }

  const ship = createStarterShip(params.archetype, startPlanet);
  const identity: HeroIdentity = {
    name: params.name.trim().slice(0, 28) || 'Outer Rim Wanderer',
    archetype: params.archetype,
    species: params.species,
    primaryColor: params.primaryColor || arch.accentColor,
    secondaryColor: params.secondaryColor || '#1e293b',
    skinColor: params.skinColor || sp.defaultSkin,
    originStory: arch.originStory,
    createdAt: now,
  };

  return {
    id: makeId('hero'),
    accountId: params.accountId,
    identity,
    revision: 1,
    updatedAt: now,
    credits: arch.startingCredits,
    xp: 0,
    level: 1,
    alignment: params.archetype === 'jedi_survivor' ? 18 : 0,
    planetId: startPlanet,
    position: { x: 0, y: 0, z: 12 },
    rotationY: 0,
    homeSpawn: { type: 'outpost', planetId: startPlanet, x: 0, y: 0, z: 8 },
    hp: arch.baseHp + starterArmor.shieldBonus,
    maxHp: arch.baseHp + starterArmor.shieldBonus,
    forceXp: 0,
    forceLevel: arch.startingForceLevel,
    forceAwakened: arch.startsForceAwakened,
    techXp: 0,
    techLevel: arch.startingTechLevel,
    combatXp: 0,
    inventory,
    weapons: starterWeapons,
    helmets: [starterHelmet],
    armors: [starterArmor],
    droids,
    equippedWeaponIndex: 0,
    equippedHelmetId: starterHelmet.id,
    equippedArmorId: starterArmor.id,
    activeDroidId: droids[0]?.id ?? null,
    hasJetpack: arch.startingJetpack,
    hasSpeeder: arch.startingSpeeder,
    hasCompanionDroid: arch.startingDroid,
    ownedShips: [ship],
    activeShipId: ship.id,
    activeMissions: [],
    completedMissionIds: [],
    unlockedLoreIds: [startPlanet === 'tatooine' ? 'lore_tatooine' : startPlanet === 'mandalore' ? 'lore_mandalore' : startPlanet === 'coruscant' ? 'lore_1313' : 'lore_order66'],
    visitedPlanets: [startPlanet],
    stats: {
      kills: 0,
      revives: 0,
      buildsPlaced: 0,
      weaponsCrafted: 0,
      armorsCrafted: 0,
      droidsCrafted: droids.length,
      jumpsCompleted: 0,
      forceTrainings: 0,
      weakspotCrits: 0,
      boltsDeflected: 0,
      saberThrows: 0,
    },
  };
}

export function validateHeroLock(
  existing: HeroProfile,
  incoming: HeroProfile
): { ok: true } | { ok: false; reason: string } {
  const a = existing.identity;
  const b = incoming.identity;
  if (!b) return { ok: false, reason: 'Missing hero identity payload.' };
  if (a.archetype !== b.archetype) {
    return { ok: false, reason: `Hero archetype is permanently locked (${a.archetype} cannot become ${b.archetype}).` };
  }
  if (a.species !== b.species) {
    return { ok: false, reason: `Hero species is permanently locked (${a.species} cannot become ${b.species}).` };
  }
  if (a.name !== b.name) {
    return { ok: false, reason: 'Hero name is permanently locked after creation.' };
  }
  if (a.createdAt !== b.createdAt) {
    return { ok: false, reason: 'Hero identity timestamp mismatch.' };
  }
  if (a.primaryColor !== b.primaryColor || a.secondaryColor !== b.secondaryColor || a.skinColor !== b.skinColor) {
    return { ok: false, reason: 'Hero base character appearance is locked after creation.' };
  }
  return { ok: true };
}

export function computeDamage(params: {
  baseDamage: number;
  isWeakspot: boolean;
  critMultiplier: number;
  armorBonus?: number;
  isDeflected?: boolean;
}): { damage: number; isCrit: boolean } {
  const mult = params.isWeakspot ? Math.max(1.5, params.critMultiplier) : 1;
  const deflectMult = params.isDeflected ? 1.35 : 1;
  const armorMitigation = 1 - Math.min(0.65, Math.max(0, params.armorBonus ?? 0));
  const damage = Math.max(1, Math.round(params.baseDamage * mult * deflectMult * armorMitigation));
  return { damage, isCrit: params.isWeakspot };
}

export function getForceUnlocks(forceLevel: number, alignment: number): ForceUnlock[] {
  const unlocks: ForceUnlock[] = [];
  if (forceLevel >= 1) {
    unlocks.push({
      level: 1, id: 'force_push', name: 'Force Push', keyHint: 'Z',
      description: 'Telekinetic blast that sends enemies tumbling backward.',
      energyCost: 22, cooldown: 2.2,
    });
  }
  if (forceLevel >= 2) {
    unlocks.push({
      level: 2, id: 'force_sense', name: 'Force Sense', keyHint: 'C',
      description: 'Reveals hostiles, Kyber crystals, and weak spots.',
      energyCost: 18, cooldown: 5.5,
    });
  }
  if (forceLevel >= 3) {
    unlocks.push({
      level: 3, id: 'force_leap', name: 'Force Leap (Double Jump)', keyHint: 'Space ×2',
      description: 'Press Space mid-air to soar with the Force!',
      energyCost: 14, cooldown: 0.4,
    });
  }
  if (forceLevel >= 4) {
    unlocks.push({
      level: 4, id: 'force_pull', name: 'Force Pull', keyHint: 'X',
      description: 'Yanks enemies off balance right into lightsaber reach.',
      energyCost: 24, cooldown: 3.0,
    });
  }
  if (forceLevel >= 5) {
    unlocks.push({
      level: 5, id: 'deflect_mastery', name: 'Deflect Mastery', keyHint: 'RMB',
      description: 'Perfect blaster bolt reflection back to shooters.',
      energyCost: 0, cooldown: 0,
    });
  }
  if (forceLevel >= 6) {
    if (alignment >= 20) {
      unlocks.push({
        level: 6, id: 'force_heal', name: 'Force Heal Wave', keyHint: 'G',
        description: 'Restores health to yourself and nearby allies.',
        energyCost: 40, cooldown: 8,
      });
    } else if (alignment <= -20) {
      unlocks.push({
        level: 6, id: 'force_lightning', name: 'Force Lightning', keyHint: 'G',
        description: 'Arcs crackling lightning across enemies in front of you.',
        energyCost: 42, cooldown: 6,
      });
    } else {
      unlocks.push({
        level: 6, id: 'force_stasis', name: 'Force Stasis Wave', keyHint: 'G',
        description: 'Freezes and damages all surrounding hostiles.',
        energyCost: 38, cooldown: 7,
      });
    }
  }
  return unlocks;
}

export function xpToNextLevel(level: number): number {
  return 120 + (level - 1) * 90;
}

export function forceXpToNextLevel(forceLevel: number): number {
  return 100 + forceLevel * 75;
}

export function addHeroXp(hero: HeroProfile, amount: number): { leveledUp: boolean } {
  hero.xp += Math.max(0, Math.round(amount));
  let leveledUp = false;
  while (hero.xp >= xpToNextLevel(hero.level)) {
    hero.xp -= xpToNextLevel(hero.level);
    hero.level += 1;
    hero.maxHp += 12;
    hero.hp = hero.maxHp;
    leveledUp = true;
  }
  return { leveledUp };
}

export function addForceXp(hero: HeroProfile, amount: number): { leveledUp: boolean; unlockedDoubleJump: boolean } {
  const arch = ARCHETYPES[hero.identity.archetype];
  const bonus = arch?.id === 'jedi_survivor' ? 1.3 : 1.0;
  hero.forceAwakened = true;
  const before = hero.forceLevel;
  hero.forceXp += Math.max(0, Math.round(amount * bonus));
  let leveledUp = false;
  while (hero.forceXp >= forceXpToNextLevel(hero.forceLevel)) {
    hero.forceXp -= forceXpToNextLevel(hero.forceLevel);
    hero.forceLevel += 1;
    leveledUp = true;
  }
  return { leveledUp, unlockedDoubleJump: before < 3 && hero.forceLevel >= 3 };
}

export function addTechXp(hero: HeroProfile, amount: number): { leveledUp: boolean } {
  const bonus = hero.identity.archetype === 'rebel_slicer' ? 1.35 : 1.0;
  hero.techXp += Math.max(0, Math.round(amount * bonus));
  let leveledUp = false;
  while (hero.techXp >= 100 + hero.techLevel * 65) {
    hero.techXp -= 100 + hero.techLevel * 65;
    hero.techLevel += 1;
    leveledUp = true;
  }
  return { leveledUp };
}

/**
 * Resets partial progress / sub-mission steps on active missions when a player uses
 * Escape -> Return Home (anti-strand), while preserving ALL permanent hero progress.
 */
export function resetMissionSubSteps(hero: HeroProfile): number {
  let resetCount = 0;
  for (const m of hero.activeMissions) {
    if (m.progress > 0 || m.subStep > 0) {
      m.progress = 0;
      m.subStep = 0;
      resetCount += 1;
    }
  }
  return resetCount;
}

function mergeByIdWithTimestamp<T extends { id: string }>(
  serverItems: T[],
  clientItems: T[],
  getTs: (item: T) => number
): T[] {
  const map = new Map<string, T>();
  for (const item of serverItems) map.set(item.id, item);
  for (const item of clientItems) {
    const existing = map.get(item.id);
    if (!existing || getTs(item) >= getTs(existing)) {
      map.set(item.id, item);
    }
  }
  return Array.from(map.values());
}

export function mergeHeroSync(serverHero: HeroProfile, clientHero: HeroProfile): { hero: HeroProfile; merged: boolean } {
  const clientTime = Date.parse(clientHero.updatedAt || '0') || 0;
  const serverTime = Date.parse(serverHero.updatedAt || '0') || 0;
  const preferClient = clientTime >= serverTime || clientHero.revision >= serverHero.revision;
  const merged = clientTime !== serverTime || clientHero.revision !== serverHero.revision;

  const weapons = mergeByIdWithTimestamp(serverHero.weapons, clientHero.weapons, (w) => Date.parse(w.craftedAt || '0') || 0);
  const helmets = mergeByIdWithTimestamp(serverHero.helmets, clientHero.helmets, () => 1);
  const armors = mergeByIdWithTimestamp(serverHero.armors ?? [], clientHero.armors ?? [], (a) => Date.parse(a.craftedAt || '0') || 0);
  const droids = mergeByIdWithTimestamp(serverHero.droids ?? [], clientHero.droids ?? [], (d) => Date.parse(d.craftedAt || '0') || 0);

  const shipMap = new Map<string, CustomShip>();
  for (const s of serverHero.ownedShips) shipMap.set(s.id, s);
  for (const cs of clientHero.ownedShips) {
    const ss = shipMap.get(cs.id);
    if (!ss) {
      shipMap.set(cs.id, cs);
    } else {
      const sTs = Date.parse(ss.updatedAt || '0') || 0;
      const cTs = Date.parse(cs.updatedAt || '0') || 0;
      const mergedBuilds = mergeBuilds(ss.interiorBuilds ?? [], cs.interiorBuilds ?? []);
      const base = cTs >= sTs ? cs : ss;
      shipMap.set(cs.id, { ...base, interiorBuilds: mergedBuilds, stats: computeShipStats(base.modules) });
    }
  }

  const inventory = createEmptyInventory();
  const keys = Object.keys(inventory) as ResourceKey[];
  for (const k of keys) {
    inventory[k] = Math.max(serverHero.inventory[k] ?? 0, clientHero.inventory[k] ?? 0);
  }
  if (clientHero.revision > serverHero.revision && clientTime >= serverTime) {
    for (const k of keys) {
      inventory[k] = Math.max(0, clientHero.inventory[k] ?? 0);
    }
  }

  const completedSet = new Set([...serverHero.completedMissionIds, ...clientHero.completedMissionIds]);
  const activeMissions = (preferClient ? clientHero.activeMissions : serverHero.activeMissions).filter(
    (m) => !completedSet.has(m.missionId)
  );
  const unlockedLoreIds = Array.from(new Set([...(serverHero.unlockedLoreIds ?? []), ...(clientHero.unlockedLoreIds ?? [])]));
  const visitedPlanets = Array.from(new Set([...(serverHero.visitedPlanets ?? []), ...(clientHero.visitedPlanets ?? [])]));

  const level = Math.max(serverHero.level, clientHero.level);
  const xp = level === serverHero.level && level === clientHero.level
    ? Math.max(serverHero.xp, clientHero.xp)
    : (clientHero.level > serverHero.level ? clientHero.xp : serverHero.xp);

  const forceLevel = Math.max(serverHero.forceLevel, clientHero.forceLevel);
  const forceXp = forceLevel === serverHero.forceLevel && forceLevel === clientHero.forceLevel
    ? Math.max(serverHero.forceXp, clientHero.forceXp)
    : (clientHero.forceLevel > serverHero.forceLevel ? clientHero.forceXp : serverHero.forceXp);

  const techLevel = Math.max(serverHero.techLevel, clientHero.techLevel);
  const techXp = techLevel === serverHero.techLevel && techLevel === clientHero.techLevel
    ? Math.max(serverHero.techXp, clientHero.techXp)
    : (clientHero.techLevel > serverHero.techLevel ? clientHero.techXp : serverHero.techXp);

  const validPlanet = (p: PlanetId) => (PLANETS[p] ? p : 'tatooine');
  const newer = preferClient ? clientHero : serverHero;

  const result: HeroProfile = {
    id: serverHero.id,
    accountId: serverHero.accountId,
    identity: { ...serverHero.identity },
    revision: Math.max(serverHero.revision, clientHero.revision) + 1,
    updatedAt: new Date(Math.max(Date.now(), serverTime, clientTime)).toISOString(),
    credits: Math.max(0, newer.credits),
    xp,
    level,
    alignment: Math.max(-100, Math.min(100, newer.alignment)),
    planetId: validPlanet(newer.planetId),
    position: newer.position,
    rotationY: newer.rotationY ?? 0,
    homeSpawn: newer.homeSpawn,
    hp: Math.min(Math.max(serverHero.maxHp, clientHero.maxHp), Math.max(1, newer.hp)),
    maxHp: Math.max(serverHero.maxHp, clientHero.maxHp),
    forceXp,
    forceLevel,
    forceAwakened: serverHero.forceAwakened || clientHero.forceAwakened,
    techXp,
    techLevel,
    combatXp: Math.max(serverHero.combatXp, clientHero.combatXp),
    inventory,
    weapons,
    helmets,
    armors,
    droids,
    equippedWeaponIndex: Math.min(Math.max(0, newer.equippedWeaponIndex), Math.max(0, weapons.length - 1)),
    equippedHelmetId: newer.equippedHelmetId && helmets.some((h) => h.id === newer.equippedHelmetId)
      ? newer.equippedHelmetId
      : (helmets[0]?.id ?? null),
    equippedArmorId: newer.equippedArmorId && armors.some((a) => a.id === newer.equippedArmorId)
      ? newer.equippedArmorId
      : (armors[0]?.id ?? null),
    activeDroidId: newer.activeDroidId && droids.some((d) => d.id === newer.activeDroidId)
      ? newer.activeDroidId
      : (droids[0]?.id ?? null),
    hasJetpack: serverHero.hasJetpack || clientHero.hasJetpack,
    hasSpeeder: serverHero.hasSpeeder || clientHero.hasSpeeder,
    hasCompanionDroid: serverHero.hasCompanionDroid || clientHero.hasCompanionDroid || droids.length > 0,
    ownedShips: Array.from(shipMap.values()),
    activeShipId: newer.activeShipId && shipMap.has(newer.activeShipId)
      ? newer.activeShipId
      : (Array.from(shipMap.values())[0]?.id ?? null),
    activeMissions,
    completedMissionIds: Array.from(completedSet),
    unlockedLoreIds,
    visitedPlanets,
    stats: {
      kills: Math.max(serverHero.stats.kills, clientHero.stats.kills),
      revives: Math.max(serverHero.stats.revives, clientHero.stats.revives),
      buildsPlaced: Math.max(serverHero.stats.buildsPlaced, clientHero.stats.buildsPlaced),
      weaponsCrafted: Math.max(serverHero.stats.weaponsCrafted, clientHero.stats.weaponsCrafted),
      armorsCrafted: Math.max(serverHero.stats.armorsCrafted ?? 0, clientHero.stats.armorsCrafted ?? 0),
      droidsCrafted: Math.max(serverHero.stats.droidsCrafted ?? 0, clientHero.stats.droidsCrafted ?? 0),
      jumpsCompleted: Math.max(serverHero.stats.jumpsCompleted, clientHero.stats.jumpsCompleted),
      forceTrainings: Math.max(serverHero.stats.forceTrainings, clientHero.stats.forceTrainings),
      weakspotCrits: Math.max(serverHero.stats.weakspotCrits, clientHero.stats.weakspotCrits),
      boltsDeflected: Math.max(serverHero.stats.boltsDeflected, clientHero.stats.boltsDeflected),
      saberThrows: Math.max(serverHero.stats.saberThrows ?? 0, clientHero.stats.saberThrows ?? 0),
    },
  };

  return { hero: result, merged };
}

export function mergeBuilds(a: PlacedBuild[], b: PlacedBuild[]): PlacedBuild[] {
  const map = new Map<string, PlacedBuild>();
  for (const item of [...a, ...b]) {
    const existing = map.get(item.id);
    if (!existing) {
      map.set(item.id, item);
      continue;
    }
    const existingTs = Date.parse(existing.updatedAt || existing.createdAt || '0') || 0;
    const nextTs = Date.parse(item.updatedAt || item.createdAt || '0') || 0;
    if (nextTs >= existingTs) {
      map.set(item.id, item);
    }
  }
  return Array.from(map.values()).filter((p) => !p.deleted);
}
