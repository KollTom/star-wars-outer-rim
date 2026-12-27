use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use starwars_shared::*;

use crate::state::{AppMode, DamagePopup, DatapadTab, GameSession, VerifyConfig};
use crate::world::{AmbientShipEntity, WorldState};

/// Frame-stepped deterministic visual verification driver invoked via `--verify-screenshots <dir>`.
/// Uses explicit per-step setup flags so slow software Vulkan frame times never skip transitions.
pub fn verify_screenshots_system(
    mut commands: Commands,
    mut cfg: ResMut<VerifyConfig>,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    mut next_mode: ResMut<NextState<AppMode>>,
    mut exit: EventWriter<AppExit>,
    air_q: Query<(Entity, &Transform, &AmbientShipEntity)>,
    mut step_frames: Local<u32>,
    mut setup_step: Local<Option<usize>>,
) {
    let Some(dir) = cfg.output_dir.clone() else { return };

    if cfg.capture_in_flight {
        *step_frames += 1;
        if *step_frames >= 3 {
            cfg.capture_in_flight = false;
            *step_frames = 0;
            cfg.step += 1;
        }
        return;
    }

    let step = cfg.step;
    if *setup_step != Some(step) {
        *setup_step = Some(step);
        *step_frames = 0;
        match step {
            0 => {
                next_mode.set(AppMode::Launch);
            }
            1 => {
                next_mode.set(AppMode::Playing);
                session.datapad_open = false;
                session.pause_open = false;
                session.sabacc.active = false;
                session.in_ship = false;
                session.in_ship_interior = false;
                session.third_person = false;
                session.visor_mode = VisorMode::Normal;
                session.current_planet = PlanetId::Tatooine;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(0.0, 0.0, 22.0);
                }
                wstate.yaw = 0.08;
                wstate.pitch = -0.05;
            }
            2 => {
                // Inside Mos Eisley Cantina facing bar, seated patrons, Sabacc table & Bounty Guild corner
                session.in_ship_interior = false;
                session.in_ship = false;
                session.third_person = false;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(-14.0, 0.35, -3.6);
                }
                wstate.yaw = 1.48;
                wstate.pitch = -0.10;
            }
            3 => {
                // Third-person animated hero (verify natural lowered arms, zero T-pose!)
                session.third_person = true;
                session.visor_mode = VisorMode::Normal;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(2.0, 0.0, 14.0);
                }
                wstate.yaw = -0.35;
                wstate.pitch = -0.08;
            }
            4 => {
                // Walkable Starship Interior Lounge (cockpit, couch, Sabacc table, hyperdrive core)
                session.third_person = false;
                session.in_ship_interior = true;
                session.in_ship = false;
                let o = crate::world::ship_interior::SHIP_CABIN_ORIGIN;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(o.x + 0.8, o.y + 0.2, o.z + 4.4);
                }
                wstate.yaw = 0.08;
                wstate.pitch = -0.05;
            }
            5 => {
                // Equip/spawn a T-65 X-Wing and launch into 6-DOF Flight Simulator HUD + target lock!
                session.in_ship_interior = false;
                let cur_planet = session.current_planet;
                let xwing = create_ship_from_catalog(ShipClassId::XWing, Some("Red Five"), cur_planet);
                if let Some(h) = session.active_hero_mut() {
                    h.active_ship_id = Some(xwing.id.clone());
                    h.owned_ships.push(xwing);
                }
                wstate.force_rebuild_planet = true;
                session.in_ship = true;
                session.ship_cockpit_view = false;
                session.ship_throttle = 0.72;
                session.ship_boost = 82.0;
                session.ship_shield = 165.0;
                session.ship_torpedoes = 8;
                session.ship_power_mode = 0;
            }
            6 => {
                // Tactical visor combat with weakspots, shield bar, Imperial Heat pips & floating damage popup
                session.in_ship = false;
                session.third_person = false;
                session.visor_mode = VisorMode::Tactical;
                session.imperial_heat = 3;
                session.player_shield = 42.0;
                session.max_player_shield = 60.0;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(24.0, 0.0, 22.0);
                }
                wstate.yaw = -2.14;
                wstate.pitch = -0.02;
                session.damage_popups = vec![
                    DamagePopup { world_pos: Vec3::new(46.0, 4.2, 36.0), text: "78!".into(), is_crit: true, ttl: 2.5 },
                    DamagePopup { world_pos: Vec3::new(43.2, 3.6, 37.5), text: "32".into(), is_crit: false, ttl: 2.5 },
                ];
            }
            7 => {
                // Shipyard Fleet & Dealership UI
                session.visor_mode = VisorMode::Normal;
                session.imperial_heat = 0;
                session.datapad_open = true;
                session.datapad_tab = DatapadTab::Shipyard;
                session.shipyard_subtab = 0;
            }
            8 => {
                // Playable Corellian Sabacc Holo-Table mid-round
                session.datapad_open = false;
                session.sabacc.active = true;
                session.sabacc.wager = 100;
                session.sabacc.player_hand = vec![4, -3];
                session.sabacc.house_hand = vec![6, -1];
                session.sabacc.round = 2;
                session.sabacc.finished = false;
                session.sabacc.status = "Round 2 — Closest to 0 wins. Draw, swap, or stand.".into();
            }
            9 => {
                // Mustafar Obsidian Foundry with widened magma channels & PBR volcanic rock
                session.sabacc.active = false;
                session.datapad_open = false;
                session.third_person = false;
                session.current_planet = PlanetId::Mustafar;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(0.0, 0.0, 26.0);
                }
                wstate.yaw = 0.08;
                wstate.pitch = -0.06;
            }
            _ => {
                exit.write(AppExit::Success);
                return;
            }
        }
        return;
    }

    // Frame X-Wing behind a hostile TIE Fighter for clean dogfight lead-pip composition
    if step == 5 {
        if let Some((ent, atf, _)) = air_q.iter().find(|(_, _, s)| s.is_hostile) {
            session.locked_ship_target = Some(ent);
            let fwd = atf.forward().as_vec3();
            let ship_pos = atf.translation - fwd * 44.0 + Vec3::Y * 4.0;
            wstate.ship_pos = ship_pos;
            let to = (atf.translation - ship_pos).normalize_or_zero();
            wstate.ship_yaw = (-to.x).atan2(-to.z);
            wstate.ship_pitch = to.y.clamp(-0.6, 0.6).asin();
            wstate.ship_roll = -0.18;
            wstate.ship_vel = to * 58.0;
        }
    }
    if step == 6 {
        for d in &mut session.damage_popups {
            d.ttl = 2.0;
        }
    }

    *step_frames += 1;
    let (wait_frames, filename) = match step {
        0 => (4, "01_launch_hangar.png"),
        1 => (10, "02_mos_eisley_pbr_plaza.png"),
        2 => (8, "03_cantina_interior_bounty.png"),
        3 => (12, "04_third_person_animated_hero.png"),
        4 => (8, "05_starship_interior_lounge.png"),
        5 => (12, "06_flight_sim_xwing_dogfight.png"),
        6 => (6, "07_combat_visor_gadgets.png"),
        7 => (4, "08_shipyard_builder_ui.png"),
        8 => (4, "09_sabacc_holotable_ui.png"),
        9 => (12, "10_mustafar_obsidian_foundry.png"),
        _ => return,
    };

    if *step_frames >= wait_frames {
        let _ = std::fs::create_dir_all(&dir);
        let out_path = dir.join(filename);
        info!("Capturing verification screenshot: {}", out_path.display());
        commands.spawn(Screenshot::primary_window()).observe(save_to_disk(out_path));
        cfg.capture_in_flight = true;
        *step_frames = 0;
    }
}
