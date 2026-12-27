use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use starwars_shared::*;
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppMode {
    #[default]
    Launch,
    OpeningCrawl,
    Playing,
    Hyperspace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DatapadTab {
    #[default]
    WeaponForge,
    ArmorAndHelm,
    DroidFab,
    Shipyard,
    GalaxyMap,
    SectorMap,
    ForceTraining,
    AriaIntel,
    HoloPhone,
    LoreAndMissions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum QuickSlot {
    #[default]
    Weapon1,
    Weapon2,
    Mine,
    Build,
    Medkit,
    Speeder,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSettings {
    pub master_volume: f32,
    pub music_volume: f32,
    pub mouse_sensitivity: f32,
    pub fov_deg: f32,
    pub invert_y: bool,
    pub show_fps: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            master_volume: 0.7,
            music_volume: 0.45,
            mouse_sensitivity: 0.0022,
            fov_deg: 76.0,
            invert_y: false,
            show_fps: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LocalSaveData {
    pub server_url: String,
    pub username: String,
    pub auth_token: Option<String>,
    pub account_id: Option<String>,
    pub server_name: Option<String>,
    pub heroes: Vec<HeroProfile>,
    pub dirty_builds: Vec<PlacedBuild>,
    pub cached_builds: BTreeMap<String, Vec<PlacedBuild>>,
    pub settings: GameSettings,
}

#[derive(Debug, Clone)]
pub struct ChatLine {
    pub sender: String,
    pub text: String,
    pub is_system: bool,
}

#[derive(Debug, Clone)]
pub struct MarkedEnemy {
    pub key: String,
    pub label: String,
    pub weakspot: String,
    pub position: Vec3,
    pub expires_at: f64,
}

#[derive(Debug, Clone)]
pub struct RescueBeacon {
    pub from_name: String,
    pub planet_id: PlanetId,
    pub position: Vec3,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct AriaMessage {
    pub from_ai: bool,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct IncomingCall {
    pub from_hero_id: String,
    pub from_name: String,
    pub planet_id: PlanetId,
}

#[derive(Debug, Clone)]
pub struct ToastItem {
    pub text: String,
    pub accent_amber: bool,
    pub ttl: f32,
}

#[derive(Debug, Clone)]
pub struct ActiveNpcDialog {
    pub npc: SettlementNpcDef,
    pub settlement_name: String,
    pub price_multiplier: f32,
}

#[derive(Resource)]
pub struct VerifyConfig {
    pub output_dir: Option<PathBuf>,
    pub step: usize,
    pub timer: f32,
    pub capture_in_flight: bool,
}

impl Default for VerifyConfig {
    fn default() -> Self {
        Self {
            output_dir: None,
            step: 0,
            timer: 0.0,
            capture_in_flight: false,
        }
    }
}

#[derive(Resource)]
pub struct GameSession {
    pub save: LocalSaveData,
    pub active_hero_id: Option<String>,
    pub online_mode: bool,
    pub server_status: String,
    pub server_online_count: usize,
    pub auth_error: Option<String>,
    pub auth_loading: bool,

    // Gameplay ephemeral state
    pub current_planet: PlanetId,
    pub current_settlement: String,
    pub datapad_open: bool,
    pub datapad_tab: DatapadTab,
    pub pause_open: bool,
    pub creator_open: bool,
    pub npc_dialog: Option<ActiveNpcDialog>,
    pub chat_open: bool,
    pub chat_input: String,
    pub chat_lines: Vec<ChatLine>,
    pub toasts: Vec<ToastItem>,

    // Combat & movement
    pub quick_slot: QuickSlot,
    pub third_person: bool,
    pub visor_mode: VisorMode,
    pub in_ship: bool,
    pub on_speeder: bool,
    pub downed: bool,
    pub downed_timer: f32,
    pub force_energy: f32,
    pub max_force_energy: f32,
    pub weapon_heat: f32,
    pub overheated: bool,
    pub saber_swing_phase: f32,
    pub saber_swing_dir: i32,
    pub saber_blocking: bool,
    pub saber_thrown: bool,
    pub jedi_combo: u8,
    pub hit_marker_timer: f32,
    pub damage_flash: f32,
    pub jetpack_active: bool,
    pub jetpack_fuel: f32,
    pub interact_prompt: Option<String>,
    pub interact_target: InteractTarget,

    // Build mode
    pub build_piece_idx: usize,
    pub build_rot_y: f32,
    pub build_on_ship: bool,
    pub planet_builds: Vec<PlacedBuild>,

    // Hyperspace transition
    pub hyperspace_target: Option<PlanetId>,
    pub hyperspace_timer: f32,
    pub hyperspace_duration: f32,

    // Crawl
    pub crawl_time: f32,

    // Tactical & Comms
    pub marked_enemies: Vec<MarkedEnemy>,
    pub rescue_beacons: Vec<RescueBeacon>,
    pub aria_messages: Vec<AriaMessage>,
    pub aria_input: String,
    pub galaxy_roster: Vec<OnlinePeerSummary>,
    pub in_voice: bool,
    pub voice_muted: bool,
    pub voice_scope: VoiceScope,
    pub incoming_call: Option<IncomingCall>,
    pub active_call_with: Option<String>,

    // Forge Drafts
    pub craft_kind: WeaponKind,
    pub craft_name: String,
    pub craft_p1: usize,
    pub craft_p2: usize,
    pub craft_p3: usize,
    pub craft_p4: usize,
    pub armor_name: String,
    pub armor_mat_idx: usize,
    pub armor_primary: String,
    pub armor_accent: String,
    pub armor_pauldrons: bool,
    pub armor_cape: bool,
    pub armor_cape_color: String,
    pub helm_bp_idx: usize,
    pub helm_color: String,
    pub helm_visor: String,
    pub droid_name: String,
    pub droid_chassis_idx: usize,
    pub droid_role_idx: usize,
    pub droid_color: String,
    pub droid_sensor: String,
    pub ship_paint_primary: String,
    pub ship_paint_accent: String,

    // Hero Creator Draft
    pub draft_hero_name: String,
    pub draft_archetype: HeroArchetype,
    pub draft_species: HeroSpecies,
    pub draft_primary: String,
    pub draft_secondary: String,
    pub draft_crystal: String,
    pub login_user: String,
    pub login_pass: String,
    pub selected_galaxy_planet: PlanetId,

    // v4.0 Flight Simulator, Ship Cabin, Gadgets, Heat, Rumors & Sabacc
    pub in_ship_interior: bool,
    pub saved_planet_pos: Vec3,
    pub ship_cockpit_view: bool,
    pub ship_throttle: f32,
    pub ship_boost: f32,
    pub ship_shield: f32,
    pub ship_torpedoes: u32,
    pub ship_power_mode: u8,
    pub ship_vtol_hover: bool,
    pub locked_ship_target: Option<Entity>,
    pub dodge_timer: f32,
    pub dodge_cd: f32,
    pub crouching: bool,
    pub player_shield: f32,
    pub max_player_shield: f32,
    pub gadget_cd: f32,
    pub cloak_timer: f32,
    pub imperial_heat: u8,
    pub heat_decay_timer: f32,
    pub armor_selected_features: Vec<ArmorFeature>,
    pub shipyard_subtab: u8,
    pub active_rumors: Vec<RumorIntel>,
    pub sabacc: crate::ui::sabacc::SabaccState,
    pub damage_popups: Vec<DamagePopup>,
}

#[derive(Debug, Clone)]
pub struct DamagePopup {
    pub world_pos: Vec3,
    pub text: String,
    pub is_crit: bool,
    pub ttl: f32,
}

#[derive(Debug, Clone, Default)]
pub enum InteractTarget {
    #[default]
    None,
    Npc(SettlementNpcDef, String, f32),
    Station(StationType, u8),
    Prop(crate::world::PropKind, String),
    Ship,
    Resource(Entity),
    DownedPeer(String, String),
}

impl GameSession {
    pub fn new(save: LocalSaveData) -> Self {
        let active_hero_id = save.heroes.first().map(|h| h.id.clone());
        let login_user = save.username.clone();
        Self {
            save,
            active_hero_id,
            online_mode: false,
            server_status: "Offline local".into(),
            server_online_count: 0,
            auth_error: None,
            auth_loading: false,
            current_planet: PlanetId::Tatooine,
            current_settlement: "Mos Eisley Spaceport".into(),
            datapad_open: false,
            datapad_tab: DatapadTab::WeaponForge,
            pause_open: false,
            creator_open: false,
            npc_dialog: None,
            chat_open: false,
            chat_input: String::new(),
            chat_lines: vec![ChatLine {
                sender: "System".into(),
                text: "Press Enter to open squad comms or Tab for Command Datapad".into(),
                is_system: true,
            }],
            toasts: Vec::new(),
            quick_slot: QuickSlot::Weapon1,
            third_person: false,
            visor_mode: VisorMode::Normal,
            in_ship: false,
            on_speeder: false,
            downed: false,
            downed_timer: 0.0,
            force_energy: 100.0,
            max_force_energy: 100.0,
            weapon_heat: 0.0,
            overheated: false,
            saber_swing_phase: 0.0,
            saber_swing_dir: 1,
            saber_blocking: false,
            saber_thrown: false,
            jedi_combo: 0,
            hit_marker_timer: 0.0,
            damage_flash: 0.0,
            jetpack_active: false,
            jetpack_fuel: 100.0,
            interact_prompt: None,
            interact_target: InteractTarget::None,
            build_piece_idx: 0,
            build_rot_y: 0.0,
            build_on_ship: false,
            planet_builds: Vec::new(),
            hyperspace_target: None,
            hyperspace_timer: 0.0,
            hyperspace_duration: 2.8,
            crawl_time: 0.0,
            marked_enemies: Vec::new(),
            rescue_beacons: Vec::new(),
            aria_messages: vec![AriaMessage {
                from_ai: true,
                text: "A.R.I.A.-7 online. Ask about planets, armor tiers, Force training, crafting costs, or squad rescues.".into(),
            }],
            aria_input: String::new(),
            galaxy_roster: Vec::new(),
            in_voice: false,
            voice_muted: false,
            voice_scope: VoiceScope::Planet,
            incoming_call: None,
            active_call_with: None,
            craft_kind: WeaponKind::Lightsaber,
            craft_name: "Outer Rim Blade".into(),
            craft_p1: 0,
            craft_p2: 0,
            craft_p3: 0,
            craft_p4: 0,
            armor_name: "Clan Beskar Kit".into(),
            armor_mat_idx: 1,
            armor_primary: "#636e78".into(),
            armor_accent: "#d99b38".into(),
            armor_pauldrons: true,
            armor_cape: true,
            armor_cape_color: "#383430".into(),
            helm_bp_idx: 2,
            helm_color: "#89949f".into(),
            helm_visor: "#d99b38".into(),
            droid_name: "BD-9".into(),
            droid_chassis_idx: 0,
            droid_role_idx: 0,
            droid_color: "#dce2e8".into(),
            droid_sensor: "#d99b38".into(),
            ship_paint_primary: "#cbd2da".into(),
            ship_paint_accent: "#d99b38".into(),
            draft_hero_name: "Kaelen Vane".into(),
            draft_archetype: HeroArchetype::JediSurvivor,
            draft_species: HeroSpecies::Human,
            draft_primary: "#5ea8d8".into(),
            draft_secondary: "#262b33".into(),
            draft_crystal: "#38c6ff".into(),
            login_user,
            login_pass: String::new(),
            selected_galaxy_planet: PlanetId::Tatooine,
            in_ship_interior: false,
            saved_planet_pos: Vec3::new(0.0, 0.0, 18.0),
            ship_cockpit_view: false,
            ship_throttle: 0.45,
            ship_boost: 100.0,
            ship_shield: 120.0,
            ship_torpedoes: 6,
            ship_power_mode: 3,
            ship_vtol_hover: false,
            locked_ship_target: None,
            dodge_timer: 0.0,
            dodge_cd: 0.0,
            crouching: false,
            player_shield: 60.0,
            max_player_shield: 60.0,
            gadget_cd: 0.0,
            cloak_timer: 0.0,
            imperial_heat: 0,
            heat_decay_timer: 24.0,
            armor_selected_features: vec![ArmorFeature::EnergyShield],
            shipyard_subtab: 0,
            active_rumors: Vec::new(),
            sabacc: crate::ui::sabacc::SabaccState { wager: 100, ..default() },
            damage_popups: Vec::new(),
        }
    }

    pub fn active_hero(&self) -> Option<&HeroProfile> {
        let id = self.active_hero_id.as_ref()?;
        self.save.heroes.iter().find(|h| &h.id == id)
    }

    pub fn active_hero_mut(&mut self) -> Option<&mut HeroProfile> {
        let id = self.active_hero_id.clone()?;
        self.save.heroes.iter_mut().find(|h| h.id == id)
    }

    pub fn equipped_helmet(&self) -> Option<&CustomHelmet> {
        let hero = self.active_hero()?;
        let hid = hero.equipped_helmet_id.as_ref()?;
        hero.helmets.iter().find(|h| &h.id == hid)
    }

    pub fn equipped_weapon(&self) -> Option<&CustomWeapon> {
        let hero = self.active_hero()?;
        hero.weapons.get(hero.equipped_weapon_index).or_else(|| hero.weapons.first())
    }

    pub fn equipped_armor(&self) -> Option<&CustomArmorSet> {
        let hero = self.active_hero()?;
        let aid = hero.equipped_armor_id.as_ref()?;
        hero.armors.iter().find(|a| &a.id == aid)
    }

    pub fn active_droid(&self) -> Option<&CustomMiniDroid> {
        let hero = self.active_hero()?;
        let did = hero.active_droid_id.as_ref()?;
        hero.droids.iter().find(|d| &d.id == did)
    }

    pub fn active_ship(&self) -> Option<&CustomShip> {
        let hero = self.active_hero()?;
        let sid = hero.active_ship_id.as_ref();
        sid.and_then(|id| hero.owned_ships.iter().find(|s| &s.id == id))
            .or_else(|| hero.owned_ships.first())
    }

    pub fn active_ship_mut(&mut self) -> Option<&mut CustomShip> {
        let hero = self.active_hero_mut()?;
        let sid = hero.active_ship_id.clone();
        if let Some(id) = sid {
            if let Some(pos) = hero.owned_ships.iter().position(|s| s.id == id) {
                return hero.owned_ships.get_mut(pos);
            }
        }
        hero.owned_ships.first_mut()
    }

    pub fn any_modal_open(&self) -> bool {
        self.datapad_open || self.pause_open || self.creator_open || self.npc_dialog.is_some() || self.chat_open || self.sabacc.active
    }

    pub fn push_toast(&mut self, text: impl Into<String>, accent_amber: bool) {
        self.toasts.push(ToastItem {
            text: text.into(),
            accent_amber,
            ttl: 3.8,
        });
        if self.toasts.len() > 5 {
            self.toasts.remove(0);
        }
    }

    pub fn save_local(&self) {
        let path = crate::util::save_file_path();
        if let Ok(json) = serde_json::to_string_pretty(&self.save) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn record_mission_progress(&mut self, goal: MissionGoalType, amount: u32) {
        let Some(hero) = self.active_hero_mut() else { return };
        let mut completed_now = Vec::new();
        for prog in &mut hero.active_missions {
            if let Some(def) = OPTIONAL_MISSIONS.iter().find(|m| m.id == prog.mission_id) {
                if def.goal_type == goal {
                    prog.progress = (prog.progress + amount).min(prog.target);
                    if prog.progress >= prog.target {
                        completed_now.push(def);
                    }
                }
            }
        }
        if !completed_now.is_empty() {
            for def in completed_now {
                hero.active_missions.retain(|m| m.mission_id != def.id);
                if !hero.completed_mission_ids.contains(&def.id.to_string()) {
                    hero.completed_mission_ids.push(def.id.to_string());
                }
                hero.credits += def.reward_credits;
                hero.xp += def.reward_xp;
                hero.force_xp += def.reward_force_xp;
                hero.tech_xp += def.reward_tech_xp;
                add_resources(&mut hero.inventory, def.reward_resources);
                if let Some(lore) = def.unlock_lore_id {
                    if !hero.unlocked_lore_ids.contains(&lore.to_string()) {
                        hero.unlocked_lore_ids.push(lore.to_string());
                    }
                }
                recalc_levels(hero);
                let title = def.title;
                let creds = def.reward_credits;
                self.push_toast(format!("Mission complete: {title} (+{creds} CR)"), true);
                return;
            }
        }
    }
}

pub fn recalc_levels(hero: &mut HeroProfile) {
    let new_lvl = 1 + hero.xp / 240;
    if new_lvl > hero.level {
        hero.level = new_lvl;
        hero.max_hp += 12;
        hero.hp = hero.max_hp;
    }
    if hero.force_awakened || hero.force_xp > 0 {
        let new_f = 1 + hero.force_xp / 180;
        hero.force_level = hero.force_level.max(new_f);
    }
    let new_t = 1 + hero.tech_xp / 160;
    hero.tech_level = hero.tech_level.max(new_t);
}
