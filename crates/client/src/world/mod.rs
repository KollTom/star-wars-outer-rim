pub mod animation;
pub mod build_system;
pub mod characters;
pub mod combat;
pub mod droids;
pub mod flight_sim;
pub mod interiors;
pub mod living_world;
pub mod settlements;
pub mod ship_interior;
pub mod ships;
pub mod terrain;
pub mod vfx;
pub mod viewmodel;

use bevy::prelude::*;
use starwars_shared::{PlanetId, ShipClassId};

use crate::state::{AppMode, GameSession};

#[derive(Component)]
pub struct WorldEntity;

#[derive(Component)]
pub struct PlayerEntity;

#[derive(Component)]
pub struct PlayerBodyRoot;

#[derive(Component)]
pub struct NpcEntity {
    pub def: starwars_shared::SettlementNpcDef,
    pub settlement_name: String,
    pub price_multiplier: f32,
    pub base_yaw: f32,
}

#[derive(Component)]
pub struct StationEntity {
    pub station_type: starwars_shared::StationType,
    pub tier: u8,
    pub label: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    SabaccTable,
    BountyBoard,
    SafehouseBed,
    PilotConsole,
    ExitShipRamp,
    WildLootCache,
}

#[derive(Component)]
pub struct InteractablePropEntity {
    pub kind: PropKind,
    pub label: String,
}

#[derive(Component)]
pub struct AmbientCitizenEntity {
    pub home: Vec3,
    pub target: Vec3,
    pub speed: f32,
    pub wait_timer: f32,
    pub fleeing: bool,
}

#[derive(Component)]
pub struct AmbientShipEntity {
    pub label: String,
    pub ship_class: ShipClassId,
    pub orbit_center: Vec3,
    pub orbit_radius: f32,
    pub angle: f32,
    pub angular_speed: f32,
    pub altitude: f32,
    pub is_hostile: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub vel: Vec3,
}

#[derive(Component)]
pub struct ResourceNodeEntity {
    pub resource: starwars_shared::ResourceKey,
    pub hp: f32,
    pub max_hp: f32,
    pub respawn_timer: f32,
}

#[derive(Component)]
pub struct EnemyEntity {
    pub key: String,
    pub template_id: &'static str,
    pub name: &'static str,
    pub hp: f32,
    pub max_hp: f32,
    pub damage: u32,
    pub speed: f32,
    pub attack_range: f32,
    pub fire_cooldown: f32,
    pub weakspot_name: &'static str,
    pub weakspot_mult: f32,
    pub reward_credits: u32,
    pub reward_xp: u32,
    pub home_pos: Vec3,
    pub is_boss: bool,
    pub hit_flash: f32,
    pub patrol_phase: f32,
}

#[derive(Component)]
pub struct RemotePeerEntity {
    pub hero_id: String,
}

#[derive(Component)]
pub struct PlayerShipEntity;

#[derive(Component)]
pub struct PlayerSpeederEntity;

#[derive(Component)]
pub struct CompanionDroidEntity;

#[derive(Component)]
pub struct PlacedBuildEntity {
    pub build_id: String,
}

#[derive(Component)]
pub struct ShipInteriorBuildEntity;

#[derive(Resource, Default)]
pub struct WorldState {
    pub loaded_planet: Option<PlanetId>,
    pub player_vel: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub hero_visual_yaw: f32,
    pub grounded: bool,
    pub jumps_used: u8,
    pub coyote_timer: f32,
    pub force_dash_timer: f32,
    pub fire_cooldown: f32,
    pub saber_cooldown: f32,
    pub speeder_pos: Vec3,
    pub speeder_yaw: f32,
    pub ship_pos: Vec3,
    pub ship_vel: Vec3,
    pub ship_yaw: f32,
    pub ship_pitch: f32,
    pub ship_roll: f32,
    pub cursor_locked: bool,
    pub hitstop_timer: f32,
    pub force_rebuild_planet: bool,
}

pub struct GameWorldPlugin;

impl Plugin for GameWorldPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<WorldState>()
            .init_resource::<vfx::VfxPool>()
            .init_resource::<combat::CombatState>()
            .init_resource::<interiors::WallColliders>()
            .add_systems(Startup, (viewmodel::spawn_camera_and_viewmodel, terrain::spawn_initial_preview_world))
            .add_systems(
                Update,
                (
                    rebuild_planet_if_needed,
                    characters::sync_player_body,
                    characters::sync_remote_peers,
                    characters::animate_characters,
                    animation::bind_character_skeletons,
                    animation::drive_skeletal_animations,
                    animation::start_embedded_glb_animations,
                    viewmodel::update_viewmodel,
                    ships::update_ship_and_speeder,
                    ship_interior::sync_ship_interior_scene,
                    living_world::update_living_world,
                    droids::update_companion_droid,
                    build_system::update_build_system,
                    vfx::update_vfx_and_weather,
                ),
            )
            .add_systems(
                Update,
                (
                    combat::player_movement_and_camera,
                    flight_sim::update_flight_simulator,
                    flight_sim::update_torpedoes,
                    combat::combat_and_interactions,
                    combat::update_enemies,
                    combat::update_projectiles,
                    combat::update_hyperspace_jump,
                    update_cursor_grab,
                )
                    .run_if(in_state(AppMode::Playing).or(in_state(AppMode::Hyperspace))),
            )
            .add_systems(Update, launch_turntable_camera.run_if(in_state(AppMode::Launch)));
    }
}

fn rebuild_planet_if_needed(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut sty_mats: ResMut<Assets<crate::render::stylized_material::StylizedMaterial>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    pbr_lib: Res<crate::render::pbr_library::PbrLibrary>,
    mut colliders: ResMut<interiors::WallColliders>,
    asset_server: Res<AssetServer>,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    existing: Query<Entity, With<WorldEntity>>,
) {
    if !wstate.force_rebuild_planet && wstate.loaded_planet == Some(session.current_planet) {
        return;
    }
    wstate.force_rebuild_planet = false;
    for e in &existing {
        commands.entity(e).despawn();
    }
    let pid = session.current_planet;
    wstate.loaded_planet = Some(pid);

    terrain::spawn_planet_terrain(&mut commands, &mut meshes, &mut sty_mats, &mut std_mats, &pbr_lib, pid);
    settlements::spawn_planet_settlements(&mut commands, &asset_server, &mut meshes, &mut sty_mats, &mut std_mats, pid);
    interiors::spawn_hub_interiors(&mut commands, &asset_server, &mut meshes, &mut sty_mats, &mut std_mats, &pbr_lib, &mut colliders, pid);
    living_world::spawn_living_world(&mut commands, &asset_server, &mut meshes, &mut sty_mats, &mut std_mats, &pbr_lib, pid, &session);
    characters::spawn_planet_enemies(&mut commands, &asset_server, &mut meshes, &mut std_mats, pid);
    ships::spawn_player_ship(&mut commands, &asset_server, &mut meshes, &mut sty_mats, &mut std_mats, &pbr_lib, &session, &mut wstate);
    build_system::respawn_planet_builds(&mut commands, &asset_server, &mut meshes, &mut sty_mats, &session);
    vfx::spawn_weather_particles(&mut commands, &mut meshes, &mut std_mats, pid);

    if let Some(hero) = session.active_hero() {
        if !hero.visited_planets.contains(&pid) {
            if let Some(hm) = session.active_hero_mut() {
                hm.visited_planets.push(pid);
            }
        }
    }
    let pdef = starwars_shared::planet_def(pid);
    session.current_settlement = pdef.outpost_name.to_string();
}

fn launch_turntable_camera(
    time: Res<Time>,
    mut cam_q: Query<&mut Transform, With<Camera3d>>,
) {
    let Ok(mut tf) = cam_q.single_mut() else { return };
    let t = time.elapsed_secs() * 0.14;
    let r = 38.0;
    let target = Vec3::new(0.0, 3.2, -2.0);
    tf.translation = Vec3::new(target.x + t.cos() * r, 11.5 + (t * 0.7).sin() * 1.4, target.z + t.sin() * r);
    tf.look_at(target, Vec3::Y);
}

fn update_cursor_grab(
    mode: Res<State<AppMode>>,
    session: Res<GameSession>,
    verify: Res<crate::state::VerifyConfig>,
    wstate: Res<WorldState>,
    mut windows: Query<&mut bevy::window::Window, With<bevy::window::PrimaryWindow>>,
) {
    let Ok(mut win) = windows.single_mut() else { return };
    let want_grab = *mode.get() == AppMode::Playing
        && !session.any_modal_open()
        && verify.output_dir.is_none()
        && wstate.cursor_locked;
    if want_grab {
        win.cursor_options.visible = false;
        win.cursor_options.grab_mode = bevy::window::CursorGrabMode::Locked;
    } else {
        win.cursor_options.visible = true;
        win.cursor_options.grab_mode = bevy::window::CursorGrabMode::None;
    }
}
