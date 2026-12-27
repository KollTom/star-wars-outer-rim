mod audio;
mod net;
mod render;
mod state;
mod ui;
mod util;
mod verify;
mod world;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;
use bevy::window::{PresentMode, WindowResolution};
use bevy_egui::EguiPlugin;
use starwars_shared::*;
use std::path::PathBuf;

use crate::state::{AppMode, GameSession, LocalSaveData, VerifyConfig};

fn parse_verify_dir() -> Option<PathBuf> {
    let args: Vec<String> = std::env::args().collect();
    for i in 0..args.len() {
        if args[i] == "--verify-screenshots" {
            if let Some(p) = args.get(i + 1) {
                return Some(PathBuf::from(p));
            }
        }
    }
    None
}

fn load_or_seed_save(verify_mode: bool) -> LocalSaveData {
    let path = util::save_file_path();
    let mut save = std::fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<LocalSaveData>(&s).ok())
        .unwrap_or_default();
    if save.server_url.is_empty() {
        save.server_url = "127.0.0.1:3001".to_string();
    }
    // Provide a curated Jedi Survivor hero automatically during visual verification or first launch
    if verify_mode && save.heroes.is_empty() {
        save.heroes.push(create_new_hero(
            "local",
            "Kaelen Vane",
            HeroArchetype::JediSurvivor,
            HeroSpecies::Human,
            Some("#5ea8d8"),
            Some("#d99b38"),
            None,
            Some("#38c6ff"),
        ));
    }
    save
}

fn main() {
    let verify_dir = parse_verify_dir();
    let verify_active = verify_dir.is_some();
    let save = load_or_seed_save(verify_active);
    let assets_path = util::resolve_assets_dir();

    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(AssetPlugin {
                file_path: assets_path.to_string_lossy().to_string(),
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Star Wars: Outer Rim".into(),
                    resolution: WindowResolution::new(1280.0, 720.0),
                    present_mode: if verify_active {
                        PresentMode::AutoNoVsync
                    } else {
                        PresentMode::AutoVsync
                    },
                    ..default()
                }),
                ..default()
            }),
    )
    .add_plugins(EguiPlugin::default())
    .init_state::<AppMode>()
    .insert_resource(ClearColor(Color::srgb(0.05, 0.055, 0.066)))
    .insert_resource(GameSession::new(save))
    .insert_resource(VerifyConfig {
        output_dir: verify_dir,
        step: 0,
        timer: 0.0,
        capture_in_flight: false,
    })
    .add_plugins((
        render::StylizedRenderPlugin,
        audio::GameAudioPlugin,
        net::GameNetPlugin,
        world::GameWorldPlugin,
        ui::GameUiPlugin,
    ));

    if verify_active {
        app.add_systems(Update, verify::verify_screenshots_system);
    }

    app.run();
}
