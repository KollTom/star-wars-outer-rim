use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::render::view::screenshot::{save_to_disk, Screenshot};
use starwars_shared::*;

use crate::state::{AppMode, DatapadTab, GameSession, VerifyConfig};
use crate::world::WorldState;

/// Frame-stepped deterministic visual verification driver invoked via `--verify-screenshots <dir>`.
/// Uses explicit per-step setup flags so slow software Vulkan frame times never skip transitions.
pub fn verify_screenshots_system(
    mut commands: Commands,
    mut cfg: ResMut<VerifyConfig>,
    mut session: ResMut<GameSession>,
    mut wstate: ResMut<WorldState>,
    mut next_mode: ResMut<NextState<AppMode>>,
    mut exit: EventWriter<AppExit>,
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
                next_mode.set(AppMode::OpeningCrawl);
                session.crawl_time = 8.4;
            }
            2 => {
                next_mode.set(AppMode::Playing);
                session.datapad_open = false;
                session.pause_open = false;
                session.third_person = false;
                session.visor_mode = VisorMode::Normal;
                session.current_planet = PlanetId::Tatooine;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(0.0, 0.0, 18.0);
                }
                wstate.yaw = -0.28;
                wstate.pitch = 0.03;
            }
            3 => {
                session.third_person = true;
                session.visor_mode = VisorMode::Normal;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(2.0, 0.0, 14.0);
                }
                wstate.yaw = -0.35;
                wstate.pitch = -0.08;
            }
            4 => {
                session.third_person = false;
                session.visor_mode = VisorMode::Tactical;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(24.0, 0.0, 22.0);
                }
                wstate.yaw = -2.22;
                wstate.pitch = -0.02;
            }
            5 => {
                session.visor_mode = VisorMode::Normal;
                session.datapad_open = true;
                session.datapad_tab = DatapadTab::WeaponForge;
            }
            6 => {
                session.datapad_open = true;
                session.datapad_tab = DatapadTab::GalaxyMap;
                session.selected_galaxy_planet = PlanetId::Mustafar;
            }
            7 => {
                session.datapad_open = false;
                session.third_person = false;
                session.current_planet = PlanetId::Mustafar;
                if let Some(h) = session.active_hero_mut() {
                    h.position = Vec3Data::new(0.0, 0.0, 18.0);
                }
                wstate.yaw = 0.18;
                wstate.pitch = -0.05;
            }
            _ => {
                exit.write(AppExit::Success);
                return;
            }
        }
        return;
    }

    // Keep crawl mid-scroll so it's perfectly framed
    if step == 1 {
        session.crawl_time = 8.4;
    }

    *step_frames += 1;
    let (wait_frames, filename) = match step {
        0 => (4, "01_launch_hangar.png"),
        1 => (4, "02_opening_crawl.png"),
        2 => (8, "03_tatooine_spaceport.png"),
        3 => (6, "04_third_person_hero.png"),
        4 => (6, "05_visor_combat.png"),
        5 => (4, "06_datapad_forge.png"),
        6 => (4, "07_galaxy_map.png"),
        7 => (10, "08_mustafar_foundry.png"),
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
