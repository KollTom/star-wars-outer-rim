use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlanetId {
    Tatooine,
    Naboo,
    Hoth,
    Mustafar,
    Coruscant,
    Kashyyyk,
    Mandalore,
    Endor,
}

impl PlanetId {
    pub const ALL: [PlanetId; 8] = [
        PlanetId::Tatooine,
        PlanetId::Naboo,
        PlanetId::Hoth,
        PlanetId::Mustafar,
        PlanetId::Coruscant,
        PlanetId::Kashyyyk,
        PlanetId::Mandalore,
        PlanetId::Endor,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Tatooine => "tatooine",
            Self::Naboo => "naboo",
            Self::Hoth => "hoth",
            Self::Mustafar => "mustafar",
            Self::Coruscant => "coruscant",
            Self::Kashyyyk => "kashyyyk",
            Self::Mandalore => "mandalore",
            Self::Endor => "endor",
        }
    }

    pub fn from_str_id(s: &str) -> Option<Self> {
        match s {
            "tatooine" => Some(Self::Tatooine),
            "naboo" => Some(Self::Naboo),
            "hoth" => Some(Self::Hoth),
            "mustafar" => Some(Self::Mustafar),
            "coruscant" => Some(Self::Coruscant),
            "kashyyyk" => Some(Self::Kashyyyk),
            "mandalore" => Some(Self::Mandalore),
            "endor" => Some(Self::Endor),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeroArchetype {
    JediSurvivor,
    RebelSlicer,
    MandalorianHunter,
    CorellianSmuggler,
    CloneArchitect,
}

impl HeroArchetype {
    pub const ALL: [HeroArchetype; 5] = [
        Self::JediSurvivor,
        Self::RebelSlicer,
        Self::MandalorianHunter,
        Self::CorellianSmuggler,
        Self::CloneArchitect,
    ];

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::JediSurvivor => "jedi_survivor",
            Self::RebelSlicer => "rebel_slicer",
            Self::MandalorianHunter => "mandalorian_hunter",
            Self::CorellianSmuggler => "corellian_smuggler",
            Self::CloneArchitect => "clone_architect",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeroSpecies {
    Human,
    Twilek,
    Zabrak,
    Togruta,
    Droid,
    Wookiee,
}

impl HeroSpecies {
    pub const ALL: [HeroSpecies; 6] = [
        Self::Human,
        Self::Twilek,
        Self::Zabrak,
        Self::Togruta,
        Self::Droid,
        Self::Wookiee,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HelmetStyle {
    Mando,
    Commando,
    Sith,
    Scout,
    TempleGuard,
    HoloGlasses,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmorMaterialId {
    Plastoid,
    Durasteel,
    Phrik,
    Beskar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DroidChassisId {
    BdExplorer,
    AstromechR,
    ProbeRecon,
    IgMicro,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DroidRoleId {
    Combat,
    Medic,
    Miner,
    Slicer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VisorMode {
    Normal,
    Tactical,
    Recon,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResourceKey {
    Durasteel,
    Scrap,
    Kyber,
    Tibanna,
    Beskar,
    Microchip,
    CryoCrystal,
    PlasmaCore,
    Medkit,
}

impl ResourceKey {
    pub const ALL: [ResourceKey; 9] = [
        Self::Durasteel,
        Self::Scrap,
        Self::Kyber,
        Self::Tibanna,
        Self::Beskar,
        Self::Microchip,
        Self::CryoCrystal,
        Self::PlasmaCore,
        Self::Medkit,
    ];
}

pub type InventoryMap = BTreeMap<ResourceKey, u32>;

pub fn empty_inventory() -> InventoryMap {
    let mut map = BTreeMap::new();
    for k in ResourceKey::ALL {
        map.insert(k, 0);
    }
    map
}

pub fn inv_get(inv: &InventoryMap, k: ResourceKey) -> u32 {
    inv.get(&k).copied().unwrap_or(0)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Vec3Data {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3Data {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

/// Immutable hero identity locked forever after creation.
/// Server and sync engine strictly reject any mutations to these fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeroIdentity {
    pub name: String,
    pub archetype: HeroArchetype,
    pub species: HeroSpecies,
    pub primary_color: String,
    pub secondary_color: String,
    pub skin_color: String,
    pub origin_story: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeSpawnType {
    Outpost,
    Ship,
    Base,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HomeSpawn {
    pub kind: HomeSpawnType,
    pub planet_id: PlanetId,
    #[serde(default)]
    pub ship_id: Option<String>,
    #[serde(default)]
    pub build_id: Option<String>,
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeaponKind {
    Lightsaber,
    Blaster,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SaberStyle {
    Classic,
    Crossguard,
    Curved,
    Double,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponParts {
    pub receiver_or_hilt: String,
    pub barrel_or_emitter: String,
    pub core_or_crystal: String,
    pub optic_or_lens: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponStats {
    pub damage: u32,
    pub fire_rate: f32,
    pub range: f32,
    pub crit_multiplier: f32,
    pub heat_per_shot: u32,
    pub deflect_bonus: f32,
    pub energy_cost: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomWeapon {
    pub id: String,
    pub name: String,
    pub kind: WeaponKind,
    pub parts: WeaponParts,
    pub accent_color: String,
    #[serde(default)]
    pub saber_style: Option<SaberStyle>,
    pub stats: WeaponStats,
    pub crafted_by_tech_level: u32,
    pub crafted_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomHelmet {
    pub id: String,
    pub name: String,
    pub style: HelmetStyle,
    pub color: String,
    pub visor_color: String,
    pub can_mark_enemies: bool,
    pub can_highlight_weakspots: bool,
    pub has_minimap: bool,
    pub radar_range: f32,
    pub armor_bonus: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArmorFeature {
    JetpackThrusters,
    EnergyShield,
    WristFlamethrower,
    WhistlingBirds,
    OpticalCloak,
    GrappleLine,
    AutoBacta,
    BeskarRicochet,
}

impl ArmorFeature {
    pub const ALL: [ArmorFeature; 8] = [
        Self::JetpackThrusters,
        Self::EnergyShield,
        Self::WristFlamethrower,
        Self::WhistlingBirds,
        Self::OpticalCloak,
        Self::GrappleLine,
        Self::AutoBacta,
        Self::BeskarRicochet,
    ];
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomArmorSet {
    pub id: String,
    pub name: String,
    pub material: ArmorMaterialId,
    pub primary_color: String,
    pub accent_color: String,
    #[serde(default)]
    pub secondary_color: String,
    pub has_pauldrons: bool,
    pub has_cape: bool,
    pub cape_color: String,
    pub armor_bonus: f32,
    pub shield_bonus: u32,
    pub speed_bonus: f32,
    #[serde(default)]
    pub features: Vec<ArmorFeature>,
    pub crafted_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomMiniDroid {
    pub id: String,
    pub name: String,
    pub chassis: DroidChassisId,
    pub role: DroidRoleId,
    pub primary_color: String,
    pub sensor_color: String,
    pub damage: u32,
    pub heal_rate: f32,
    pub mining_power: u32,
    pub scan_range: f32,
    pub crafted_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShipClassId {
    TieFighter,
    TieInterceptor,
    XWing,
    #[default]
    Delta7,
    Firespray,
    Yt1300,
    UWing,
    CustomFrame,
}

impl ShipClassId {
    pub const ALL: [ShipClassId; 8] = [
        Self::TieFighter,
        Self::TieInterceptor,
        Self::XWing,
        Self::Delta7,
        Self::Firespray,
        Self::Yt1300,
        Self::UWing,
        Self::CustomFrame,
    ];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShipModuleType {
    Cockpit,
    Fuselage,
    WingX,
    WingDelta,
    WingSwept,
    WingTieHex,
    WingXfoil,
    EngineIon,
    EngineQuad,
    CannonTwin,
    TorpedoLauncher,
    ShieldGenerator,
    SensorArray,
    Hyperdrive,
    CargoPod,
    DorsalFin,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipModule {
    pub id: String,
    pub kind: ShipModuleType,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rot_y: f32,
    pub scale: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShipStats {
    pub speed: u32,
    pub hull_hp: u32,
    #[serde(default)]
    pub shield_hp: u32,
    #[serde(default)]
    pub maneuver: u32,
    #[serde(default)]
    pub torpedoes: u32,
    pub cargo: u32,
    pub firepower: u32,
    pub hyperdrive_speed: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacedBuild {
    pub id: String,
    pub owner_hero_id: String,
    pub owner_name: String,
    pub planet_id: PlanetId,
    pub piece_id: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub rot_y: f32,
    pub scale: f32,
    pub color: String,
    #[serde(default)]
    pub custom_label: Option<String>,
    #[serde(default)]
    pub ship_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomShip {
    pub id: String,
    pub name: String,
    pub hull_class: String,
    #[serde(default)]
    pub ship_class: ShipClassId,
    pub parked_planet: PlanetId,
    pub parked_position: Vec3Data,
    pub parked_rotation_y: f32,
    pub modules: Vec<ShipModule>,
    pub interior_builds: Vec<PlacedBuild>,
    pub paint_primary: String,
    pub paint_accent: String,
    pub stats: ShipStats,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RumorKind {
    WildShip,
    BeskarCache,
    HighValueTarget,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RumorIntel {
    pub id: String,
    pub headline: String,
    pub description: String,
    pub planet_id: PlanetId,
    pub x: f32,
    pub z: f32,
    pub kind: RumorKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BountyContract {
    pub id: String,
    pub target_name: String,
    pub target_title: String,
    pub planet_id: PlanetId,
    pub sector_hint: String,
    pub target_x: f32,
    pub target_z: f32,
    pub is_airborne_ship: bool,
    pub escort_count: u32,
    pub reward_credits: u32,
    pub reward_beskar: u32,
    pub reward_xp: u32,
    #[serde(default)]
    pub accepted: bool,
    #[serde(default)]
    pub completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveMissionProgress {
    pub mission_id: String,
    pub progress: u32,
    pub target: u32,
    pub sub_step: u32,
    pub accepted_at: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeroStats {
    pub kills: u32,
    pub revives: u32,
    pub builds_placed: u32,
    pub weapons_crafted: u32,
    pub armors_crafted: u32,
    pub droids_crafted: u32,
    pub jumps_completed: u32,
    pub force_trainings: u32,
    pub weakspot_crits: u32,
    pub bolts_deflected: u32,
    pub saber_throws: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeroProfile {
    pub id: String,
    pub account_id: String,
    pub identity: HeroIdentity,
    pub revision: u64,
    pub updated_at: String,
    pub credits: u32,
    pub xp: u32,
    pub level: u32,
    pub alignment: i32,
    pub planet_id: PlanetId,
    pub position: Vec3Data,
    pub rotation_y: f32,
    pub home_spawn: HomeSpawn,
    pub hp: u32,
    pub max_hp: u32,
    pub force_xp: u32,
    pub force_level: u32,
    pub force_awakened: bool,
    pub tech_xp: u32,
    pub tech_level: u32,
    pub combat_xp: u32,
    pub inventory: InventoryMap,
    pub weapons: Vec<CustomWeapon>,
    pub helmets: Vec<CustomHelmet>,
    pub armors: Vec<CustomArmorSet>,
    pub droids: Vec<CustomMiniDroid>,
    pub equipped_weapon_index: usize,
    pub equipped_helmet_id: Option<String>,
    pub equipped_armor_id: Option<String>,
    pub active_droid_id: Option<String>,
    pub has_jetpack: bool,
    pub has_speeder: bool,
    pub has_companion_droid: bool,
    pub owned_ships: Vec<CustomShip>,
    pub active_ship_id: Option<String>,
    pub active_missions: Vec<ActiveMissionProgress>,
    pub completed_mission_ids: Vec<String>,
    pub unlocked_lore_ids: Vec<String>,
    pub visited_planets: Vec<PlanetId>,
    #[serde(default)]
    pub active_bounties: Vec<BountyContract>,
    #[serde(default)]
    pub bounty_rep: u32,
    pub stats: HeroStats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettlementNpcRole {
    Broker,
    Merchant,
    Armorsmith,
    Weaponsmith,
    DroidEngineer,
    ForceMaster,
    Slicer,
    BountyHunter,
    ShipDealer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SettlementKind {
    Spaceport,
    Forge,
    Cantina,
    Sanctuary,
    Market,
    Outpost,
    Village,
}

#[derive(Debug, Clone, Copy)]
pub struct SettlementNpcDef {
    pub name: &'static str,
    pub title: &'static str,
    pub role: SettlementNpcRole,
    pub species: HeroSpecies,
    pub color: &'static str,
    pub skin: &'static str,
    pub helm: Option<HelmetStyle>,
    pub tier: u8,
}

#[derive(Debug, Clone, Copy)]
pub struct SettlementDef {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: SettlementKind,
    pub description: &'static str,
    pub x: f32,
    pub z: f32,
    pub tier: u8,
    pub price_multiplier: f32,
    pub specialty: &'static str,
    pub has_landing_pad: bool,
    pub npcs: &'static [SettlementNpcDef],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BiomeKind {
    Desert,
    Meadow,
    Ice,
    Volcanic,
    Ecumenopolis,
    Jungle,
    BeskarDome,
    Forest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeatherKind {
    Sand,
    Pollen,
    Snow,
    Ash,
    NeonRain,
    Fireflies,
}

#[derive(Debug, Clone, Copy)]
pub struct PlanetDefinition {
    pub id: PlanetId,
    pub name: &'static str,
    pub sector: &'static str,
    pub tagline: &'static str,
    pub lore_summary: &'static str,
    pub biome: BiomeKind,
    pub threat_level: u8,
    pub sky_top: [f32; 3],
    pub sky_mid: [f32; 3],
    pub sky_horizon: [f32; 3],
    pub fog_color: [f32; 3],
    pub fog_start: f32,
    pub fog_end: f32,
    pub sun_color: [f32; 3],
    pub sun_dir: [f32; 3],
    pub twin_suns: bool,
    pub gas_giant: bool,
    pub ground_color: [f32; 3],
    pub ground_alt_color: [f32; 3],
    pub shadow_tint: [f32; 3],
    pub accent_color: [f32; 3],
    pub primary_resources: &'static [ResourceKey],
    pub map_pos: [f32; 2],
    pub weather: WeatherKind,
    pub gravity: f32,
    pub world_radius: f32,
    pub outpost_name: &'static str,
    pub settlements: &'static [SettlementDef],
}

#[derive(Debug, Clone, Copy)]
pub struct ArchetypeDefinition {
    pub id: HeroArchetype,
    pub name: &'static str,
    pub subtitle: &'static str,
    pub description: &'static str,
    pub origin_story: &'static str,
    pub starting_gear_summary: &'static str,
    pub perks: &'static [&'static str],
    pub accent_hex: &'static str,
    pub base_hp: u32,
    pub starts_force_awakened: bool,
    pub starting_force_level: u32,
    pub starting_tech_level: u32,
    pub starting_credits: u32,
    pub starting_jetpack: bool,
    pub starting_droid: bool,
    pub starting_speeder: bool,
    pub crafting_discount_bonus: f32,
    pub crafting_power_bonus: f32,
    pub starter_helmet_style: HelmetStyle,
    pub starter_armor_material: ArmorMaterialId,
    pub starter_weapon_kind: WeaponKind,
    pub starter_droid_chassis: Option<DroidChassisId>,
    pub starter_resources: &'static [(ResourceKey, u32)],
    pub starting_planet: PlanetId,
}

#[derive(Debug, Clone, Copy)]
pub struct SpeciesDefinition {
    pub id: HeroSpecies,
    pub name: &'static str,
    pub description: &'static str,
    pub default_skin: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildCategory {
    Structure,
    Station,
    Defense,
    Decor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StationType {
    Crafting,
    ArmorForge,
    DroidFab,
    Shipyard,
    ForceMat,
    Medbay,
    Storage,
    Turret,
    Shield,
    SpeederPad,
}

#[derive(Debug, Clone, Copy)]
pub struct BuildPieceDefinition {
    pub id: &'static str,
    pub name: &'static str,
    pub category: BuildCategory,
    pub description: &'static str,
    pub cost: &'static [(ResourceKey, u32)],
    pub size: [f32; 3],
    pub default_color: &'static str,
    pub station_type: Option<StationType>,
    pub can_place_on_ship: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponPartSlot {
    Receiver,
    Barrel,
    Core,
    Optic,
    Hilt,
    Emitter,
    Crystal,
    Lens,
}

#[derive(Debug, Clone, Copy)]
pub struct WeaponPartOption {
    pub id: &'static str,
    pub name: &'static str,
    pub slot: WeaponPartSlot,
    pub damage_mod: i32,
    pub fire_rate_mod: f32,
    pub range_mod: f32,
    pub crit_mod: f32,
    pub heat_mod: i32,
    pub deflect_mod: f32,
    pub color: Option<&'static str>,
    pub saber_style: Option<SaberStyle>,
    pub cost: &'static [(ResourceKey, u32)],
    pub min_tech_level: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct HelmetBlueprint {
    pub id: &'static str,
    pub name: &'static str,
    pub style: HelmetStyle,
    pub description: &'static str,
    pub can_mark_enemies: bool,
    pub can_highlight_weakspots: bool,
    pub has_minimap: bool,
    pub radar_range: f32,
    pub armor_bonus: f32,
    pub default_color: &'static str,
    pub default_visor: &'static str,
    pub cost: &'static [(ResourceKey, u32)],
    pub credits: u32,
}

#[derive(Debug, Clone, Copy)]
pub struct ArmorMaterialOption {
    pub id: ArmorMaterialId,
    pub name: &'static str,
    pub description: &'static str,
    pub armor_bonus: f32,
    pub shield_bonus: u32,
    pub speed_bonus: f32,
    pub cost: &'static [(ResourceKey, u32)],
}

#[derive(Debug, Clone, Copy)]
pub struct DroidChassisOption {
    pub id: DroidChassisId,
    pub name: &'static str,
    pub description: &'static str,
    pub damage_mod: f32,
    pub heal_mod: f32,
    pub mining_mod: f32,
    pub scan_mod: f32,
    pub cost: &'static [(ResourceKey, u32)],
}

#[derive(Debug, Clone, Copy)]
pub struct DroidRoleOption {
    pub id: DroidRoleId,
    pub name: &'static str,
    pub description: &'static str,
    pub damage_mult: f32,
    pub heal_mult: f32,
    pub mining_mult: f32,
    pub scan_mult: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ShipModuleOption {
    pub kind: ShipModuleType,
    pub name: &'static str,
    pub description: &'static str,
    pub speed_mod: i32,
    pub hull_mod: i32,
    pub shield_mod: i32,
    pub maneuver_mod: i32,
    pub torpedo_mod: i32,
    pub cargo_mod: i32,
    pub firepower_mod: i32,
    pub hyperdrive_mod: f32,
    pub cost_credits: u32,
    pub cost: &'static [(ResourceKey, u32)],
}

#[derive(Debug, Clone, Copy)]
pub struct ShipCatalogEntry {
    pub class: ShipClassId,
    pub name: &'static str,
    pub hull_class: &'static str,
    pub description: &'static str,
    pub cost_credits: u32,
    pub primary: &'static str,
    pub accent: &'static str,
    pub base_speed: i32,
    pub base_hull: i32,
    pub base_shield: i32,
    pub base_maneuver: i32,
    pub base_torpedoes: i32,
    pub has_walkable_cabin: bool,
    pub glb_name: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct ArmorFeatureMeta {
    pub id: ArmorFeature,
    pub name: &'static str,
    pub description: &'static str,
    pub cooldown_s: f32,
    pub shield_bonus: u32,
    pub armor_bonus: f32,
    pub speed_bonus: f32,
    pub cost: &'static [(ResourceKey, u32)],
}

#[derive(Debug, Clone, Copy)]
pub struct VendorWeaponDef {
    pub id: &'static str,
    pub name: &'static str,
    pub kind: WeaponKind,
    pub cost_credits: u32,
    pub receiver_or_hilt: &'static str,
    pub barrel_or_emitter: &'static str,
    pub core_or_crystal: &'static str,
    pub optic_or_lens: &'static str,
    pub accent_color: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct VendorArmorDef {
    pub id: &'static str,
    pub name: &'static str,
    pub material: ArmorMaterialId,
    pub cost_credits: u32,
    pub primary: &'static str,
    pub accent: &'static str,
    pub has_pauldrons: bool,
    pub has_cape: bool,
    pub cape_color: &'static str,
    pub features: &'static [ArmorFeature],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyWeaponKind {
    Blaster,
    Lightsaber,
    Melee,
}

#[derive(Debug, Clone, Copy)]
pub struct EnemyTemplate {
    pub id: &'static str,
    pub name: &'static str,
    pub planets: &'static [PlanetId],
    pub max_hp: u32,
    pub speed: f32,
    pub damage: u32,
    pub attack_range: f32,
    pub fire_rate: f32,
    pub weapon_kind: EnemyWeaponKind,
    pub color: &'static str,
    pub accent_color: &'static str,
    pub scale: f32,
    pub weakspot_name: &'static str,
    pub weakspot_multiplier: f32,
    pub reward_credits: u32,
    pub reward_xp: u32,
    pub drops: &'static [(ResourceKey, u32)],
    pub is_boss: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct LoreEntry {
    pub id: &'static str,
    pub title: &'static str,
    pub era: &'static str,
    pub planet_id: PlanetId,
    pub summary: &'static str,
    pub body: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissionGoalType {
    ForceTrain,
    Armor,
    Droid,
    Craft,
    Kill,
    Build,
    Mark,
    Jump,
}

#[derive(Debug, Clone, Copy)]
pub struct MissionDefinition {
    pub id: &'static str,
    pub title: &'static str,
    pub lore_arc: &'static str,
    pub planet_id: PlanetId,
    pub giver_role: &'static str,
    pub description: &'static str,
    pub clue_hint: &'static str,
    pub goal_type: MissionGoalType,
    pub target: u32,
    pub reward_credits: u32,
    pub reward_xp: u32,
    pub reward_force_xp: u32,
    pub reward_tech_xp: u32,
    pub reward_resources: &'static [(ResourceKey, u32)],
    pub unlock_lore_id: Option<&'static str>,
    pub optional_tag: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct DefaultShipPreset {
    pub archetype: HeroArchetype,
    pub name: &'static str,
    pub hull_class: &'static str,
    pub primary: &'static str,
    pub accent: &'static str,
    pub glb_name: &'static str,
}
