use bevy::prelude::*;
use starwars_shared::{planet_def, PlanetId, WeatherKind};

use crate::state::AppMode;
use crate::world::WorldEntity;

#[derive(Resource, Default)]
pub struct VfxPool {
    pub phase: f32,
}

#[derive(Component)]
pub struct WeatherParticle {
    pub speed: Vec3,
    pub origin: Vec3,
}

#[derive(Component)]
pub struct ForceRingVfx {
    pub ttl: f32,
    pub max_ttl: f32,
}

pub fn spawn_weather_particles(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    std_mats: &mut Assets<StandardMaterial>,
    planet_id: PlanetId,
) {
    let pdef = planet_def(planet_id);
    let (color, speed, size) = match pdef.weather {
        WeatherKind::Sand => (Color::srgba(0.92, 0.78, 0.56, 0.45), Vec3::new(4.2, -0.4, 1.5), 0.14),
        WeatherKind::Snow => (Color::srgba(0.94, 0.97, 1.0, 0.65), Vec3::new(1.1, -2.6, 0.6), 0.12),
        WeatherKind::Ash => (Color::srgba(0.96, 0.52, 0.24, 0.72), Vec3::new(1.8, 1.2, 0.9), 0.11),
        WeatherKind::Pollen => (Color::srgba(0.98, 0.92, 0.62, 0.62), Vec3::new(0.6, -0.35, 0.4), 0.10),
        WeatherKind::NeonRain => (Color::srgba(0.55, 0.78, 0.95, 0.55), Vec3::new(0.0, -14.0, 0.0), 0.06),
        WeatherKind::Fireflies => (Color::srgba(0.95, 0.85, 0.42, 0.80), Vec3::new(0.4, 0.35, -0.3), 0.12),
    };
    let mat = std_mats.add(StandardMaterial {
        base_color: color,
        emissive: LinearRgba::from(color) * 0.9,
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let mesh = meshes.add(Sphere::new(size));

    let mut seed = 4242u32;
    let mut rnd = || -> f32 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / (1u32 << 24) as f32
    };

    for _ in 0..70 {
        let p = Vec3::new((rnd() - 0.5) * 90.0, 1.0 + rnd() * 24.0, (rnd() - 0.5) * 90.0);
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(p),
            WeatherParticle { speed, origin: p },
            WorldEntity,
        ));
    }
}

pub fn spawn_force_ring(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    std_mats: &mut Assets<StandardMaterial>,
    pos: Vec3,
    col: Color,
) {
    let mat = std_mats.add(StandardMaterial {
        base_color: col.with_alpha(0.65),
        emissive: LinearRgba::from(col) * 3.0,
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Torus::new(0.92, 1.08))),
        MeshMaterial3d(mat),
        Transform::from_translation(pos).with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ForceRingVfx { ttl: 0.45, max_ttl: 0.45 },
        WorldEntity,
    ));
}

pub fn update_vfx_and_weather(
    mut commands: Commands,
    time: Res<Time>,
    mode: Res<State<AppMode>>,
    mut wp_q: Query<(&mut Transform, &WeatherParticle)>,
    mut ring_q: Query<(Entity, &mut Transform, &mut ForceRingVfx), Without<WeatherParticle>>,
) {
    let dt = time.delta_secs();
    let mult = if *mode.get() == AppMode::Hyperspace { 6.0 } else { 1.0 };
    for (mut tf, wp) in &mut wp_q {
        tf.translation += wp.speed * dt * mult;
        if tf.translation.y < 0.0 || tf.translation.y > 28.0 || tf.translation.x.abs() > 50.0 {
            tf.translation = wp.origin + Vec3::Y * 14.0;
        }
    }
    for (ent, mut tf, mut ring) in &mut ring_q {
        ring.ttl -= dt;
        if ring.ttl <= 0.0 {
            commands.entity(ent).despawn();
            continue;
        }
        let u = 1.0 - (ring.ttl / ring.max_ttl);
        tf.scale = Vec3::splat(1.0 + u * 8.5);
    }
}
