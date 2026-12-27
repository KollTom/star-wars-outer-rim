use bevy::pbr::NotShadowCaster;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderRef, ShaderType};
use starwars_shared::planet_def;

use crate::state::GameSession;

#[derive(Clone, Copy, Debug, ShaderType, Reflect)]
pub struct SkyUniform {
    pub zenith: Vec4,
    pub mid: Vec4,
    pub horizon: Vec4,
    pub sun_dir: Vec4,
    pub sun_color: Vec4,
    pub extra: Vec4,
}

#[derive(Asset, AsBindGroup, Reflect, Debug, Clone)]
pub struct SkyDomeMaterial {
    #[uniform(0)]
    pub params: SkyUniform,
}

impl Material for SkyDomeMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/sky_dome.wgsl".into()
    }

    fn specialize(
        _pipeline: &bevy::pbr::MaterialPipeline<Self>,
        descriptor: &mut bevy::render::render_resource::RenderPipelineDescriptor,
        _layout: &bevy::render::mesh::MeshVertexBufferLayoutRef,
        _key: bevy::pbr::MaterialPipelineKey<Self>,
    ) -> Result<(), bevy::render::render_resource::SpecializedMeshPipelineError> {
        // Render inside of sky sphere
        descriptor.primitive.cull_mode = Some(bevy::render::render_resource::Face::Front);
        Ok(())
    }
}

#[derive(Component)]
pub struct SkyDomeEntity;

pub fn setup_sky_dome(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<SkyDomeMaterial>>,
    session: Res<GameSession>,
) {
    let p = planet_def(session.current_planet);
    let mat = mats.add(SkyDomeMaterial {
        params: sky_uniform_for_planet(p, 0.0),
    });
    let mesh = meshes.add(Sphere::new(420.0).mesh().uv(40, 24));
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat),
        Transform::IDENTITY,
        NotShadowCaster,
        SkyDomeEntity,
    ));
}

pub fn sky_uniform_for_planet(p: &starwars_shared::PlanetDefinition, time: f32) -> SkyUniform {
    let sd = Vec3::from_array(p.sun_dir).normalize_or_zero();
    let stars = match p.biome {
        starwars_shared::BiomeKind::Ecumenopolis | starwars_shared::BiomeKind::Volcanic => 0.85,
        starwars_shared::BiomeKind::Ice | starwars_shared::BiomeKind::BeskarDome => 0.35,
        _ => 0.14,
    };
    let clouds = match p.biome {
        starwars_shared::BiomeKind::Ecumenopolis => 0.35,
        starwars_shared::BiomeKind::Volcanic => 0.65,
        _ => 0.72,
    };
    SkyUniform {
        zenith: Vec4::new(p.sky_top[0], p.sky_top[1], p.sky_top[2], 1.0),
        mid: Vec4::new(p.sky_mid[0], p.sky_mid[1], p.sky_mid[2], 1.0),
        horizon: Vec4::new(p.sky_horizon[0], p.sky_horizon[1], p.sky_horizon[2], 1.0),
        sun_dir: Vec4::new(sd.x, sd.y, sd.z, time),
        sun_color: Vec4::new(
            p.sun_color[0],
            p.sun_color[1],
            p.sun_color[2],
            if p.twin_suns { 1.0 } else { 0.0 },
        ),
        extra: Vec4::new(if p.gas_giant { 1.0 } else { 0.0 }, stars, clouds, 0.0),
    }
}

pub fn update_sky_dome_time(
    time: Res<Time>,
    session: Res<GameSession>,
    q: Query<&MeshMaterial3d<SkyDomeMaterial>, With<SkyDomeEntity>>,
    mut mats: ResMut<Assets<SkyDomeMaterial>>,
) {
    let p = planet_def(session.current_planet);
    for h in &q {
        if let Some(m) = mats.get_mut(&h.0) {
            m.params = sky_uniform_for_planet(p, time.elapsed_secs());
        }
    }
}

pub fn sync_sky_dome_to_camera(
    cam_q: Query<&Transform, (With<Camera3d>, Without<SkyDomeEntity>)>,
    mut sky_q: Query<&mut Transform, With<SkyDomeEntity>>,
) {
    let Ok(cam_tf) = cam_q.single() else { return };
    for mut sky_tf in &mut sky_q {
        sky_tf.translation = cam_tf.translation;
    }
}
