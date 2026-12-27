pub mod lighting;
pub mod pbr_library;
pub mod sky_dome;
pub mod stylized_material;

use bevy::prelude::*;
use lighting::*;
use pbr_library::*;
use sky_dome::*;
use stylized_material::*;

pub struct StylizedRenderPlugin;

impl Plugin for StylizedRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            MaterialPlugin::<StylizedMaterial>::default(),
            MaterialPlugin::<SkyDomeMaterial>::default(),
        ))
        .init_resource::<CurrentLightingState>()
        .init_resource::<PbrLibrary>()
        .add_systems(Startup, (setup_lighting, setup_sky_dome, init_pbr_library))
        .add_systems(
            Update,
            (
                upgrade_glb_materials,
                update_sky_dome_time,
                sync_sky_dome_to_camera,
                update_planet_lighting,
            ),
        );
    }
}
