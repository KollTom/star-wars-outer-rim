use crate::types::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerHealthResponse {
    pub ok: bool,
    pub server_name: String,
    pub version: String,
    pub online_players: usize,
    pub planets: Vec<PlanetId>,
    pub server_time: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthResponse {
    pub token: String,
    pub account_id: String,
    pub username: String,
    pub server_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateHeroRequest {
    pub name: String,
    pub archetype: HeroArchetype,
    pub species: HeroSpecies,
    #[serde(default)]
    pub primary_color: Option<String>,
    #[serde(default)]
    pub secondary_color: Option<String>,
    #[serde(default)]
    pub skin_color: Option<String>,
    #[serde(default)]
    pub saber_crystal_color: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeroesResponse {
    pub heroes: Vec<HeroProfile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SingleHeroResponse {
    pub hero: HeroProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanetBuildsResponse {
    pub planet_id: PlanetId,
    pub builds: Vec<PlacedBuild>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncRequest {
    pub hero: HeroProfile,
    #[serde(default)]
    pub dirty_builds: Vec<PlacedBuild>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncResponse {
    pub hero: HeroProfile,
    pub planet_builds: Vec<PlacedBuild>,
    pub synced_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PeerStateSnapshot {
    pub hero_id: String,
    pub name: String,
    pub archetype: HeroArchetype,
    pub species: HeroSpecies,
    pub primary_color: String,
    pub secondary_color: String,
    pub skin_color: String,
    pub helmet_style: Option<HelmetStyle>,
    pub helmet_color: String,
    pub visor_color: String,
    pub has_cape: bool,
    pub cape_color: String,
    pub has_pauldrons: bool,
    pub planet_id: PlanetId,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub hp: u32,
    pub max_hp: u32,
    pub downed: bool,
    pub weapon_kind: WeaponKind,
    pub weapon_color: String,
    pub saber_style: Option<SaberStyle>,
    pub saber_active: bool,
    pub blocking: bool,
    pub jetpack_active: bool,
    pub in_ship: bool,
    pub in_voice: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OnlinePeerSummary {
    pub hero_id: String,
    pub name: String,
    pub archetype: HeroArchetype,
    pub planet_id: PlanetId,
    pub in_voice: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VoiceScope {
    Planet,
    Galaxy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientWsMessage {
    Ping,
    Join {
        token: String,
        hero_id: String,
        planet_id: PlanetId,
    },
    State {
        state: PeerStateSnapshot,
    },
    ChangePlanet {
        planet_id: PlanetId,
    },
    Action {
        action: String,
        origin: Vec3Data,
        dir: Vec3Data,
        color: String,
    },
    Chat {
        text: String,
    },
    MarkEnemy {
        enemy_key: String,
        label: String,
        position: Vec3Data,
        weakspot_hint: String,
    },
    ShareCoords {
        planet_id: PlanetId,
        position: Vec3Data,
        note: String,
    },
    BuildPlace {
        build: PlacedBuild,
    },
    BuildRemove {
        build_id: String,
        planet_id: PlanetId,
    },
    ReviveStart {
        target_hero_id: String,
    },
    ReviveComplete {
        target_hero_id: String,
    },
    Downed {
        downed: bool,
    },
    RespawnHome {
        position: Vec3Data,
    },
    VoiceJoin {
        scope: VoiceScope,
    },
    VoiceLeave,
    VoiceCallInvite {
        target_hero_id: String,
    },
    VoiceCallAccept {
        target_hero_id: String,
    },
    VoiceCallDecline {
        target_hero_id: String,
    },
    VoiceAudioFrame {
        samples_ulaw: Vec<u8>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerWsMessage {
    Pong {
        server_time: String,
    },
    Error {
        message: String,
    },
    Welcome {
        hero_id: String,
        planet_id: PlanetId,
        peers: Vec<PeerStateSnapshot>,
        online_count: usize,
        galaxy_roster: Vec<OnlinePeerSummary>,
        builds: Vec<PlacedBuild>,
    },
    PeerJoined {
        peer: PeerStateSnapshot,
        online_count: usize,
        galaxy_roster: Vec<OnlinePeerSummary>,
    },
    PeerLeft {
        hero_id: String,
        online_count: usize,
        galaxy_roster: Vec<OnlinePeerSummary>,
    },
    PeerState {
        state: PeerStateSnapshot,
    },
    GalaxyRoster {
        roster: Vec<OnlinePeerSummary>,
        online_count: usize,
    },
    PeerAction {
        hero_id: String,
        name: String,
        action: String,
        origin: Vec3Data,
        dir: Vec3Data,
        color: String,
    },
    Chat {
        from_hero_id: String,
        from_name: String,
        archetype: HeroArchetype,
        text: String,
        timestamp: String,
    },
    MarkEnemy {
        from_hero_id: String,
        from_name: String,
        enemy_key: String,
        label: String,
        position: Vec3Data,
        weakspot_hint: String,
    },
    ShareCoords {
        from_hero_id: String,
        from_name: String,
        planet_id: PlanetId,
        position: Vec3Data,
        note: String,
    },
    BuildPlace {
        build: PlacedBuild,
    },
    BuildRemove {
        build_id: String,
        planet_id: PlanetId,
        by_hero_id: String,
    },
    ReviveStart {
        from_hero_id: String,
        from_name: String,
        target_hero_id: String,
    },
    ReviveComplete {
        from_hero_id: String,
        from_name: String,
        target_hero_id: String,
    },
    PeerDowned {
        hero_id: String,
        name: String,
        downed: bool,
    },
    SquadWipe {
        message: String,
    },
    VoiceCallInvite {
        from_hero_id: String,
        from_name: String,
        planet_id: PlanetId,
    },
    VoiceCallAccept {
        from_hero_id: String,
        from_name: String,
    },
    VoiceCallDecline {
        from_hero_id: String,
        from_name: String,
    },
    VoiceAudioFrame {
        from_hero_id: String,
        samples_ulaw: Vec<u8>,
    },
}
