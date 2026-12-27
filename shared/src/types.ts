export type PlanetId =
  | 'tatooine'
  | 'naboo'
  | 'hoth'
  | 'mustafar'
  | 'coruscant'
  | 'kashyyyk'
  | 'mandalore'
  | 'endor';

export type HeroArchetype =
  | 'jedi_survivor'
  | 'rebel_slicer'
  | 'mandalorian_hunter'
  | 'corellian_smuggler'
  | 'clone_architect';

export type HeroSpecies =
  | 'human'
  | 'twilek'
  | 'zabrak'
  | 'togruta'
  | 'droid'
  | 'wookiee';

export type HelmetStyle =
  | 'mando'
  | 'commando'
  | 'sith'
  | 'scout'
  | 'temple_guard'
  | 'holo_glasses';

export type ArmorMaterialId = 'plastoid' | 'durasteel' | 'phrik' | 'beskar';

export type DroidChassisId = 'bd_explorer' | 'astromech_r' | 'probe_recon' | 'ig_micro';
export type DroidRoleId = 'combat' | 'medic' | 'miner' | 'slicer';

export type VisorMode = 'normal' | 'tactical' | 'recon';

export type ResourceKey =
  | 'durasteel'
  | 'scrap'
  | 'kyber'
  | 'tibanna'
  | 'beskar'
  | 'microchip'
  | 'cryo_crystal'
  | 'plasma_core'
  | 'medkit';

export type InventoryMap = Record<ResourceKey, number>;

export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

/**
 * Immutable hero identity locked forever after creation.
 * Server and sync engine strictly reject any mutations to these fields.
 */
export interface HeroIdentity {
  readonly name: string;
  readonly archetype: HeroArchetype;
  readonly species: HeroSpecies;
  readonly primaryColor: string;
  readonly secondaryColor: string;
  readonly skinColor: string;
  readonly originStory: string;
  readonly createdAt: string;
}

export interface HomeSpawn {
  type: 'outpost' | 'ship' | 'base';
  planetId: PlanetId;
  shipId?: string;
  buildId?: string;
  x: number;
  y: number;
  z: number;
}

export interface WeaponParts {
  receiverOrHilt: string;
  barrelOrEmitter: string;
  coreOrCrystal: string;
  opticOrLens: string;
}

export interface WeaponStats {
  damage: number;
  fireRate: number;
  range: number;
  critMultiplier: number;
  heatPerShot: number;
  deflectBonus: number;
  energyCost: number;
}

export interface CustomWeapon {
  id: string;
  name: string;
  kind: 'lightsaber' | 'blaster';
  parts: WeaponParts;
  accentColor: string;
  saberStyle?: 'classic' | 'crossguard' | 'curved' | 'double';
  stats: WeaponStats;
  craftedByTechLevel: number;
  craftedAt: string;
}

export interface CustomHelmet {
  id: string;
  name: string;
  style: HelmetStyle;
  color: string;
  visorColor: string;
  canMarkEnemies: boolean;
  canHighlightWeakspots: boolean;
  hasMinimap: boolean;
  radarRange: number;
  armorBonus: number;
}

export interface CustomArmorSet {
  id: string;
  name: string;
  material: ArmorMaterialId;
  primaryColor: string;
  accentColor: string;
  hasPauldrons: boolean;
  hasCape: boolean;
  capeColor: string;
  armorBonus: number;
  shieldBonus: number;
  speedBonus: number;
  craftedAt: string;
}

export interface CustomMiniDroid {
  id: string;
  name: string;
  chassis: DroidChassisId;
  role: DroidRoleId;
  primaryColor: string;
  sensorColor: string;
  damage: number;
  healRate: number;
  miningPower: number;
  scanRange: number;
  craftedAt: string;
}

export type ShipModuleType =
  | 'cockpit'
  | 'fuselage'
  | 'wing_x'
  | 'wing_delta'
  | 'wing_swept'
  | 'engine_ion'
  | 'engine_quad'
  | 'cannon_twin'
  | 'hyperdrive'
  | 'cargo_pod'
  | 'dorsal_fin';

export interface ShipModule {
  id: string;
  type: ShipModuleType;
  x: number;
  y: number;
  z: number;
  rotY: number;
  scale?: number;
}

export interface ShipStats {
  speed: number;
  hullHp: number;
  cargo: number;
  firepower: number;
  hyperdriveSpeed: number;
}

export interface PlacedBuild {
  id: string;
  ownerHeroId: string;
  ownerName: string;
  planetId: PlanetId;
  pieceId: string;
  x: number;
  y: number;
  z: number;
  rotY: number;
  scale: number;
  color: string;
  customLabel?: string;
  shipId?: string;
  createdAt: string;
  updatedAt: string;
  deleted?: boolean;
}

export interface CustomShip {
  id: string;
  name: string;
  hullClass: string;
  parkedPlanet: PlanetId;
  parkedPosition: Vec3;
  parkedRotationY: number;
  modules: ShipModule[];
  interiorBuilds: PlacedBuild[];
  paintPrimary: string;
  paintAccent: string;
  stats: ShipStats;
  updatedAt: string;
}

export interface ActiveMissionProgress {
  missionId: string;
  progress: number;
  target: number;
  subStep: number;
  acceptedAt: string;
}

export interface HeroStats {
  kills: number;
  revives: number;
  buildsPlaced: number;
  weaponsCrafted: number;
  armorsCrafted: number;
  droidsCrafted: number;
  jumpsCompleted: number;
  forceTrainings: number;
  weakspotCrits: number;
  boltsDeflected: number;
  saberThrows: number;
}

export interface HeroProfile {
  id: string;
  accountId: string;
  identity: HeroIdentity;
  revision: number;
  updatedAt: string;
  credits: number;
  xp: number;
  level: number;
  alignment: number; // -100 Dark to +100 Light
  planetId: PlanetId;
  position: Vec3;
  rotationY: number;
  homeSpawn: HomeSpawn;
  hp: number;
  maxHp: number;
  forceXp: number;
  forceLevel: number;
  forceAwakened: boolean;
  techXp: number;
  techLevel: number;
  combatXp: number;
  inventory: InventoryMap;
  weapons: CustomWeapon[];
  helmets: CustomHelmet[];
  armors: CustomArmorSet[];
  droids: CustomMiniDroid[];
  equippedWeaponIndex: number;
  equippedHelmetId: string | null;
  equippedArmorId: string | null;
  activeDroidId: string | null;
  hasJetpack: boolean;
  hasSpeeder: boolean;
  hasCompanionDroid: boolean;
  ownedShips: CustomShip[];
  activeShipId: string | null;
  activeMissions: ActiveMissionProgress[];
  completedMissionIds: string[];
  unlockedLoreIds: string[];
  visitedPlanets: PlanetId[];
  stats: HeroStats;
}

export type SettlementNpcRole =
  | 'broker'
  | 'merchant'
  | 'armorsmith'
  | 'weaponsmith'
  | 'droid_engineer'
  | 'force_master'
  | 'slicer';

export interface SettlementDef {
  id: string;
  name: string;
  kind: 'spaceport' | 'forge' | 'cantina' | 'sanctuary' | 'market' | 'outpost' | 'village';
  description: string;
  x: number;
  z: number;
  tier: 1 | 2 | 3; // 3 = master artisans / rarer gear / better price spreads
  priceMultiplier: number;
  specialty: string;
  hasLandingPad: boolean;
  npcs: {
    name: string;
    title: string;
    role: SettlementNpcRole;
    species: HeroSpecies;
    color: string;
    skin: string;
    helm?: HelmetStyle;
    tier: 1 | 2 | 3;
  }[];
}

export interface PlanetDefinition {
  id: PlanetId;
  name: string;
  sector: string;
  tagline: string;
  loreSummary: string;
  biome: 'desert' | 'meadow' | 'ice' | 'volcanic' | 'ecumenopolis' | 'jungle' | 'beskar_dome' | 'forest';
  threatLevel: number;
  skyTop: string;
  skyHorizon: string;
  fogColor: string;
  fogDensity: number;
  sunColor: string;
  groundColor: string;
  accentColor: string;
  primaryResources: ResourceKey[];
  mapPos: { x: number; y: number };
  weatherType: 'sand' | 'pollen' | 'snow' | 'ash' | 'neon_rain' | 'fireflies';
  gravity: number;
  worldRadius: number;
  outpostName: string;
  settlements: SettlementDef[];
}

export interface ArchetypeDefinition {
  id: HeroArchetype;
  name: string;
  subtitle: string;
  description: string;
  originStory: string;
  startingGearSummary: string;
  perks: string[];
  accentColor: string;
  baseHp: number;
  startsForceAwakened: boolean;
  startingForceLevel: number;
  startingTechLevel: number;
  startingCredits: number;
  startingJetpack: boolean;
  startingDroid: boolean;
  startingSpeeder: boolean;
  craftingDiscountBonus: number;
  craftingPowerBonus: number;
  starterHelmetStyle: HelmetStyle;
  starterArmorMaterial: ArmorMaterialId;
  starterWeaponKind: 'lightsaber' | 'blaster';
  starterDroidChassis?: DroidChassisId;
  starterResources: Partial<InventoryMap>;
  startingPlanet: PlanetId;
}

export interface SpeciesDefinition {
  id: HeroSpecies;
  name: string;
  description: string;
  defaultSkin: string;
}

export interface BuildPieceDefinition {
  id: string;
  name: string;
  category: 'structure' | 'station' | 'defense' | 'decor';
  description: string;
  cost: Partial<InventoryMap>;
  size: Vec3;
  defaultColor: string;
  stationType?: 'crafting' | 'armor_forge' | 'droid_fab' | 'shipyard' | 'force_mat' | 'medbay' | 'storage' | 'turret' | 'shield' | 'speeder_pad';
  canPlaceOnShip: boolean;
}

export interface WeaponPartOption {
  id: string;
  name: string;
  slot: 'receiver' | 'barrel' | 'core' | 'optic' | 'hilt' | 'emitter' | 'crystal' | 'lens';
  damageMod: number;
  fireRateMod: number;
  rangeMod: number;
  critMod: number;
  heatMod: number;
  deflectMod: number;
  color?: string;
  saberStyle?: 'classic' | 'crossguard' | 'curved' | 'double';
  cost: Partial<InventoryMap>;
  minTechLevel?: number;
}

export interface HelmetBlueprint {
  id: string;
  name: string;
  style: HelmetStyle;
  description: string;
  canMarkEnemies: boolean;
  canHighlightWeakspots: boolean;
  hasMinimap: boolean;
  radarRange: number;
  armorBonus: number;
  defaultColor: string;
  defaultVisor: string;
  cost: Partial<InventoryMap>;
  credits: number;
}

export interface ArmorMaterialOption {
  id: ArmorMaterialId;
  name: string;
  description: string;
  armorBonus: number;
  shieldBonus: number;
  speedBonus: number;
  cost: Partial<InventoryMap>;
}

export interface DroidChassisOption {
  id: DroidChassisId;
  name: string;
  description: string;
  damageMod: number;
  healMod: number;
  miningMod: number;
  scanMod: number;
  cost: Partial<InventoryMap>;
}

export interface DroidRoleOption {
  id: DroidRoleId;
  name: string;
  description: string;
  damageMult: number;
  healMult: number;
  miningMult: number;
  scanMult: number;
}

export interface ShipModuleOption {
  type: ShipModuleType;
  name: string;
  description: string;
  speedMod: number;
  hullMod: number;
  cargoMod: number;
  firepowerMod: number;
  hyperdriveMod: number;
  costCredits: number;
  cost: Partial<InventoryMap>;
}

export interface LoreEntry {
  id: string;
  title: string;
  era: string;
  planetId?: PlanetId;
  summary: string;
  body: string;
}

export interface MissionDefinition {
  id: string;
  title: string;
  loreArc: string;
  planetId: PlanetId;
  giverRole: string;
  description: string;
  clueHint: string;
  goalType: 'kill' | 'mine' | 'build' | 'craft' | 'force_train' | 'jump' | 'mark' | 'revive' | 'armor' | 'droid';
  target: number;
  rewardCredits: number;
  rewardXp: number;
  rewardForceXp?: number;
  rewardTechXp?: number;
  rewardResources?: Partial<InventoryMap>;
  unlockLoreId?: string;
  optionalTag: string;
}

export interface EnemyTemplate {
  id: string;
  name: string;
  planets: PlanetId[];
  maxHp: number;
  speed: number;
  damage: number;
  attackRange: number;
  fireRate: number;
  weaponKind: 'blaster' | 'lightsaber' | 'melee';
  color: string;
  accentColor: string;
  scale: number;
  weakspotName: string;
  weakspotMultiplier: number;
  rewardCredits: number;
  rewardXp: number;
  drops: Partial<InventoryMap>;
  isBoss?: boolean;
}

export interface ForceUnlock {
  level: number;
  id: string;
  name: string;
  keyHint: string;
  description: string;
  energyCost: number;
  cooldown: number;
}

// ---------- Cloud Sync & REST API ----------

export interface SyncRequest {
  hero: HeroProfile;
  dirtyBuilds: PlacedBuild[];
  lastSyncAt: string | null;
}

export interface SyncResponse {
  hero: HeroProfile;
  planetBuilds: PlacedBuild[];
  merged: boolean;
  serverTime: string;
  syncNote: string;
}

export interface ServerHealthResponse {
  ok: boolean;
  serverName: string;
  version: string;
  onlinePlayers: number;
  planets: PlanetId[];
  serverTime: string;
}

export interface AuthResponse {
  token: string;
  accountId: string;
  username: string;
  serverName: string;
}

// ---------- Multiplayer WebSocket & WebRTC Voice Signaling Protocol ----------

export interface PeerStateSnapshot {
  heroId: string;
  name: string;
  archetype: HeroArchetype;
  species: HeroSpecies;
  primaryColor: string;
  secondaryColor: string;
  skinColor: string;
  helmetStyle: HelmetStyle | null;
  helmetColor: string;
  visorColor: string;
  hasCape?: boolean;
  capeColor?: string;
  hasPauldrons?: boolean;
  planetId: PlanetId;
  x: number;
  y: number;
  z: number;
  yaw: number;
  pitch: number;
  hp: number;
  maxHp: number;
  downed: boolean;
  weaponKind: 'lightsaber' | 'blaster' | 'tool';
  weaponColor: string;
  saberStyle?: 'classic' | 'crossguard' | 'curved' | 'double';
  saberActive: boolean;
  blocking: boolean;
  jetpackActive: boolean;
  inShip: boolean;
  shipName?: string;
  inVoice?: boolean;
}

export interface OnlinePeerSummary {
  heroId: string;
  name: string;
  archetype: HeroArchetype;
  planetId: PlanetId;
  inVoice: boolean;
}

export type ClientWsMessage =
  | { type: 'join'; token: string; heroId: string; planetId: PlanetId }
  | { type: 'state'; state: PeerStateSnapshot }
  | { type: 'change_planet'; planetId: PlanetId }
  | { type: 'action'; action: 'saber_swing' | 'saber_throw' | 'blaster_shot' | 'force_push' | 'force_pull' | 'force_lightning' | 'force_heal' | 'force_stasis' | 'mining'; origin: Vec3; dir: Vec3; color?: string }
  | { type: 'chat'; text: string }
  | { type: 'mark_enemy'; enemyKey: string; label: string; position: Vec3; weakspotHint?: string }
  | { type: 'share_coords'; planetId: PlanetId; position: Vec3; note?: string }
  | { type: 'build_place'; build: PlacedBuild }
  | { type: 'build_remove'; buildId: string; planetId: PlanetId }
  | { type: 'ship_update'; ship: CustomShip }
  | { type: 'revive_start'; targetHeroId: string }
  | { type: 'revive_complete'; targetHeroId: string }
  | { type: 'downed'; downed: boolean }
  | { type: 'respawn_home'; planetId: PlanetId; position: Vec3 }
  // WebRTC Voice Chat & Holo-Phone Signaling
  | { type: 'voice_join'; scope: 'planet' | 'galaxy' }
  | { type: 'voice_leave' }
  | { type: 'voice_call_invite'; targetHeroId: string }
  | { type: 'voice_call_accept'; targetHeroId: string }
  | { type: 'voice_call_decline'; targetHeroId: string }
  | { type: 'voice_offer'; targetHeroId: string; sdp: string }
  | { type: 'voice_answer'; targetHeroId: string; sdp: string }
  | { type: 'voice_ice'; targetHeroId: string; candidate: Record<string, unknown> }
  | { type: 'ping' };

export type ServerWsMessage =
  | { type: 'welcome'; heroId: string; planetId: PlanetId; peers: PeerStateSnapshot[]; onlineCount: number; galaxyRoster: OnlinePeerSummary[]; builds: PlacedBuild[] }
  | { type: 'peer_joined'; peer: PeerStateSnapshot; onlineCount: number; galaxyRoster: OnlinePeerSummary[] }
  | { type: 'peer_left'; heroId: string; onlineCount: number; galaxyRoster: OnlinePeerSummary[] }
  | { type: 'galaxy_roster'; roster: OnlinePeerSummary[]; onlineCount: number }
  | { type: 'peer_state'; state: PeerStateSnapshot }
  | { type: 'peer_action'; heroId: string; name: string; action: 'saber_swing' | 'saber_throw' | 'blaster_shot' | 'force_push' | 'force_pull' | 'force_lightning' | 'force_heal' | 'force_stasis' | 'mining'; origin: Vec3; dir: Vec3; color?: string }
  | { type: 'chat'; fromHeroId: string; fromName: string; archetype: HeroArchetype; text: string; timestamp: string }
  | { type: 'mark_enemy'; fromHeroId: string; fromName: string; enemyKey: string; label: string; position: Vec3; weakspotHint?: string; expiresAt: number }
  | { type: 'share_coords'; fromHeroId: string; fromName: string; planetId: PlanetId; position: Vec3; note: string; expiresAt: number }
  | { type: 'build_place'; build: PlacedBuild }
  | { type: 'build_remove'; buildId: string; planetId: PlanetId; byHeroId: string }
  | { type: 'ship_update'; fromHeroId: string; ship: CustomShip }
  | { type: 'revive_start'; fromHeroId: string; fromName: string; targetHeroId: string }
  | { type: 'revive_complete'; fromHeroId: string; fromName: string; targetHeroId: string }
  | { type: 'peer_downed'; heroId: string; name: string; downed: boolean }
  | { type: 'squad_wipe'; message: string }
  // WebRTC Voice Chat & Holo-Phone Signaling
  | { type: 'voice_peers'; peers: { heroId: string; name: string }[] }
  | { type: 'voice_peer_joined'; heroId: string; name: string }
  | { type: 'voice_peer_left'; heroId: string }
  | { type: 'voice_call_invite'; fromHeroId: string; fromName: string; planetId: PlanetId }
  | { type: 'voice_call_accept'; fromHeroId: string; fromName: string }
  | { type: 'voice_call_decline'; fromHeroId: string; fromName: string }
  | { type: 'voice_offer'; fromHeroId: string; fromName: string; sdp: string }
  | { type: 'voice_answer'; fromHeroId: string; sdp: string }
  | { type: 'voice_ice'; fromHeroId: string; candidate: Record<string, unknown> }
  | { type: 'error'; message: string }
  | { type: 'pong'; serverTime: string };
