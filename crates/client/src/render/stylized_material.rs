use bevy::pbr::{ExtendedMaterial, MaterialExtension};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef, ShaderType};
use starwars_shared::planet_def;

use crate::state::GameSession;

pub type StylizedMaterial = ExtendedMaterial<StandardMaterial, StylizedExtension>;

#[derive(Clone, Copy, Debug, ShaderType, Reflect)]
pub struct StylizedUniform {
    pub shadow_tint: Vec4,
    pub rim_color: Vec4,
    pub outline_params: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct StylizedExtension {
    #[uniform(100)]
    pub params: StylizedUniform,
}

impl Default for StylizedExtension {
    fn default() -> Self {
        Self::world([0.34, 0.40, 0.54])
    }
}

impl StylizedExtension {
    /// Terrain & large architecture: NO ink outline, soft sunlit 3-band ramp, strong hemisphere lift.
    pub fn world(shadow_tint: [f32; 3]) -> Self {
        Self {
            params: StylizedUniform {
                shadow_tint: Vec4::new(shadow_tint[0], shadow_tint[1], shadow_tint[2], 0.42),
                rim_color: Vec4::new(0.96, 0.88, 0.72, 0.08),
                outline_params: Vec4::new(0.0, 0.14, 0.85, 0.72),
            },
        }
    }

    /// Characters, NPCs, Enemies, Droids: crisp grazing ink edge + warm rim highlight for instant figure-ground pop.
    pub fn character(shadow_tint: [f32; 3], rim_rgb: [f32; 3]) -> Self {
        Self {
            params: StylizedUniform {
                shadow_tint: Vec4::new(shadow_tint[0], shadow_tint[1], shadow_tint[2], 0.46),
                rim_color: Vec4::new(rim_rgb[0], rim_rgb[1], rim_rgb[2], 0.44),
                outline_params: Vec4::new(0.76, 0.10, 0.90, 0.85),
            },
        }
    }

    /// Starships, speeders, weapons, crafting stations: crisp silhouette edge + subtle metallic rim.
    pub fn interactable(shadow_tint: [f32; 3], rim_rgb: [f32; 3]) -> Self {
        Self {
            params: StylizedUniform {
                shadow_tint: Vec4::new(shadow_tint[0], shadow_tint[1], shadow_tint[2], 0.40),
                rim_color: Vec4::new(rim_rgb[0], rim_rgb[1], rim_rgb[2], 0.34),
                outline_params: Vec4::new(0.55, 0.11, 0.80, 0.80),
            },
        }
    }
}

impl MaterialExtension for StylizedExtension {
    fn fragment_shader() -> ShaderRef {
        "shaders/stylized_pbr.wgsl".into()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StylizePreset {
    World,
    Character,
    Interactable,
}

/// Marker placed on a SceneRoot (or parent) so all child GLB StandardMaterials are automatically
/// unified into our PEAK / RV There Yet? StylizedMaterial (and Kenney `unlit: true` is disabled).
#[derive(Component, Clone, Copy, Debug)]
pub struct StylizeScene {
    pub preset: StylizePreset,
    pub tint: Option<Color>,
    pub tint_mix: f32,
}

impl StylizeScene {
    pub fn world() -> Self {
        Self { preset: StylizePreset::World, tint: None, tint_mix: 0.0 }
    }

    pub fn character(tint: Option<Color>, tint_mix: f32) -> Self {
        Self { preset: StylizePreset::Character, tint, tint_mix }
    }

    pub fn interactable(tint: Option<Color>, tint_mix: f32) -> Self {
        Self { preset: StylizePreset::Interactable, tint, tint_mix }
    }
}

pub fn upgrade_glb_materials(
    mut commands: Commands,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    mut sty_mats: ResMut<Assets<StylizedMaterial>>,
    added_query: Query<(Entity, &MeshMaterial3d<StandardMaterial>), Added<MeshMaterial3d<StandardMaterial>>>,
    parents: Query<&ChildOf>,
    markers: Query<&StylizeScene>,
    session: Res<GameSession>,
) {
    let pdef = planet_def(session.current_planet);
    let shadow_tint = pdef.shadow_tint;
    let sun_rim = pdef.sun_color;

    for (entity, mat_handle) in &added_query {
        // Walk ancestors to see if this GLB belongs to a StylizeScene hierarchy
        let mut cur = entity;
        let mut found: Option<StylizeScene> = markers.get(cur).ok().copied();
        while found.is_none() {
            if let Ok(p) = parents.get(cur) {
                cur = p.parent();
                found = markers.get(cur).ok().copied();
            } else {
                break;
            }
        }
        let Some(cfg) = found else { continue };
        let Some(orig) = std_mats.get(&mat_handle.0).cloned() else { continue };

        let mut base = orig;
        // CRITICAL: Kenney Space Kit GLBs ship KHR_materials_unlit -> force lit so shadows & sun apply!
        base.unlit = false;
        let min_rough = if matches!(cfg.preset, StylizePreset::World | StylizePreset::Interactable) { 0.76 } else { 0.52 };
        base.perceptual_roughness = base.perceptual_roughness.clamp(min_rough, 0.94);
        base.metallic = base.metallic.min(if matches!(cfg.preset, StylizePreset::World) { 0.25 } else { 0.50 });

        if let Some(tint) = cfg.tint {
            let bc = base.base_color.to_srgba();
            let tc = tint.to_srgba();
            let m = cfg.tint_mix.clamp(0.0, 1.0);
            base.base_color = Color::srgba(
                bc.red * (1.0 - m) + tc.red * m,
                bc.green * (1.0 - m) + tc.green * m,
                bc.blue * (1.0 - m) + tc.blue * m,
                bc.alpha,
            );
        }

        let ext = match cfg.preset {
            StylizePreset::World => StylizedExtension::world(shadow_tint),
            StylizePreset::Character => StylizedExtension::character(shadow_tint, sun_rim),
            StylizePreset::Interactable => StylizedExtension::interactable(shadow_tint, sun_rim),
        };

        let new_handle = sty_mats.add(StylizedMaterial { base, extension: ext });
        commands
            .entity(entity)
            .remove::<MeshMaterial3d<StandardMaterial>>()
            .insert(MeshMaterial3d(new_handle));
        // Keep std_mats handle alive via touch only if needed
        let _ = &mut *std_mats;
    }
}
