use bevy::pbr::{CascadeShadowConfigBuilder, DistanceFog, FogFalloff};
use bevy::prelude::*;
use starwars_shared::{planet_def, PlanetId};

use crate::state::GameSession;

#[derive(Component)]
pub struct PlanetSunLight;

#[derive(Resource, Default)]
pub struct CurrentLightingState {
    pub planet: Option<PlanetId>,
}

pub fn setup_lighting(mut commands: Commands, session: Res<GameSession>) {
    let p = planet_def(session.current_planet);
    let sd = Vec3::from_array(p.sun_dir).normalize_or_zero();
    let cascades = CascadeShadowConfigBuilder {
        num_cascades: 4,
        first_cascade_far_bound: 22.0,
        maximum_distance: 220.0,
        ..default()
    }
    .build();

    commands.spawn((
        DirectionalLight {
            color: Color::srgb(p.sun_color[0], p.sun_color[1], p.sun_color[2]),
            illuminance: 24_000.0,
            shadows_enabled: true,
            shadow_depth_bias: 0.025,
            shadow_normal_bias: 1.0,
            ..default()
        },
        Transform::from_translation(sd * 110.0).looking_at(Vec3::ZERO, Vec3::Y),
        cascades,
        PlanetSunLight,
    ));

    // Cool sky-bounce fill light from opposite azimuth for sculpted shadows on buildings, characters & ships
    let bounce_dir = Vec3::new(-sd.x, 0.42, -sd.z).normalize_or_zero();
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(
                (p.sky_mid[0] * 0.8 + 0.2).min(1.0),
                (p.sky_mid[1] * 0.8 + 0.2).min(1.0),
                (p.sky_mid[2] * 0.85 + 0.15).min(1.0),
            ),
            illuminance: 3_600.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_translation(bounce_dir * 80.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.insert_resource(AmbientLight {
        color: Color::srgb(
            (p.sky_mid[0] * 0.55 + p.horizon_mix().0 * 0.45).min(1.0),
            (p.sky_mid[1] * 0.55 + p.horizon_mix().1 * 0.45).min(1.0),
            (p.sky_mid[2] * 0.55 + p.horizon_mix().2 * 0.45).min(1.0),
        ),
        brightness: 460.0,
        affects_lightmapped_meshes: true,
    });
}

trait HorizonHelper {
    fn horizon_mix(&self) -> (f32, f32, f32);
}

impl HorizonHelper for starwars_shared::PlanetDefinition {
    fn horizon_mix(&self) -> (f32, f32, f32) {
        (self.sky_horizon[0], self.sky_horizon[1], self.sky_horizon[2])
    }
}

pub fn update_planet_lighting(
    session: Res<GameSession>,
    mut lit_state: ResMut<CurrentLightingState>,
    mut sun_q: Query<(&mut DirectionalLight, &mut Transform), With<PlanetSunLight>>,
    mut fog_q: Query<&mut DistanceFog, With<Camera3d>>,
    mut ambient: ResMut<AmbientLight>,
    mut clear_color: ResMut<ClearColor>,
) {
    if lit_state.planet == Some(session.current_planet) {
        return;
    }
    lit_state.planet = Some(session.current_planet);
    let p = planet_def(session.current_planet);
    let sd = Vec3::from_array(p.sun_dir).normalize_or_zero();

    for (mut light, mut tf) in &mut sun_q {
        light.color = Color::srgb(p.sun_color[0], p.sun_color[1], p.sun_color[2]);
        light.illuminance = match p.biome {
            starwars_shared::BiomeKind::Ecumenopolis => 14_000.0,
            starwars_shared::BiomeKind::Volcanic => 19_000.0,
            _ => 24_000.0,
        };
        *tf = Transform::from_translation(sd * 90.0).looking_at(Vec3::ZERO, Vec3::Y);
    }

    ambient.color = Color::srgb(
        (p.sky_mid[0] * 0.5 + p.sky_horizon[0] * 0.5).min(1.0),
        (p.sky_mid[1] * 0.5 + p.sky_horizon[1] * 0.5).min(1.0),
        (p.sky_mid[2] * 0.5 + p.sky_horizon[2] * 0.5).min(1.0),
    );
    ambient.brightness = match p.biome {
        starwars_shared::BiomeKind::Ecumenopolis => 340.0,
        starwars_shared::BiomeKind::Volcanic => 380.0,
        _ => 480.0,
    };

    clear_color.0 = Color::srgb(p.fog_color[0], p.fog_color[1], p.fog_color[2]);

    for mut fog in &mut fog_q {
        fog.color = Color::srgb(p.fog_color[0], p.fog_color[1], p.fog_color[2]);
        fog.falloff = FogFalloff::Linear {
            start: p.fog_start,
            end: p.fog_end,
        };
    }
}
