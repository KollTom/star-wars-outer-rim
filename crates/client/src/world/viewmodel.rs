use bevy::core_pipeline::bloom::Bloom;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;
use starwars_shared::{planet_def, SaberStyle, WeaponKind};

use crate::state::{AppMode, GameSession, QuickSlot};
use crate::util::hex_to_color;

#[derive(Component)]
pub struct MainCamera;

#[derive(Component)]
pub struct ViewModelRoot;

#[derive(Component)]
pub struct VmSaberGroup;

#[derive(Component)]
pub struct VmSaberBlade;

#[derive(Component)]
pub struct VmSaberCross;

#[derive(Component)]
pub struct VmSaberBackBlade;

#[derive(Component)]
pub struct VmBlasterGroup;

pub fn spawn_camera_and_viewmodel(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
    session: Res<GameSession>,
) {
    let p = planet_def(session.current_planet);
    let cam = commands
        .spawn((
            Camera3d::default(),
            Camera {
                hdr: true,
                clear_color: ClearColorConfig::Custom(Color::srgb(p.fog_color[0], p.fog_color[1], p.fog_color[2])),
                ..default()
            },
            Projection::Perspective(PerspectiveProjection {
                fov: session.save.settings.fov_deg.to_radians(),
                near: 0.08,
                far: 900.0,
                ..default()
            }),
            Tonemapping::TonyMcMapface,
            Bloom {
                intensity: 0.14,
                low_frequency_boost: 0.35,
                high_pass_frequency: 1.0,
                prefilter: bevy::core_pipeline::bloom::BloomPrefilter {
                    threshold: 1.05,
                    threshold_softness: 0.25,
                },
                ..default()
            },
            DistanceFog {
                color: Color::srgb(p.fog_color[0], p.fog_color[1], p.fog_color[2]),
                falloff: FogFalloff::Linear {
                    start: p.fog_start,
                    end: p.fog_end,
                },
                ..default()
            },
            Transform::from_xyz(0.0, 2.5, 18.0),
            MainCamera,
        ))
        .id();

    crate::world::flight_sim::spawn_flight_cockpit_frame(&mut commands, cam, &mut meshes, &mut std_mats);

    let hilt_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.71, 0.75),
        metallic: 0.88,
        perceptual_roughness: 0.24,
        ..default()
    });
    let grip_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.11, 0.12, 0.14),
        perceptual_roughness: 0.68,
        ..default()
    });
    let brass_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgb(0.85, 0.61, 0.22),
        metallic: 0.86,
        perceptual_roughness: 0.25,
        ..default()
    });
    let core_mat = std_mats.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::rgb(3.6, 3.6, 3.6),
        unlit: true,
        ..default()
    });
    let sheath_mat = std_mats.add(StandardMaterial {
        base_color: Color::srgba(0.32, 0.72, 1.0, 0.36),
        emissive: LinearRgba::rgb(0.8, 2.0, 4.4),
        alpha_mode: AlphaMode::Add,
        unlit: true,
        ..default()
    });

    let vm = commands
        .spawn((
            Transform::from_xyz(0.32, -0.34, -0.62),
            Visibility::Hidden,
            ViewModelRoot,
        ))
        .id();
    commands.entity(cam).add_child(vm);

    // First-person lightsaber rig (slim sculpted hilt + grip rings + brass neck + incandescent blade that fits cleanly inside frame)
    let saber = commands
        .spawn((
            Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, 0.16, -0.14, 0.34)),
            Visibility::Hidden,
            VmSaberGroup,
        ))
        .id();
    commands.entity(vm).add_child(saber);

    commands.entity(saber).with_children(|sb| {
        // Main barrel & pommel
        sb.spawn((Mesh3d(meshes.add(Cylinder::new(0.017, 0.22))), MeshMaterial3d(hilt_mat.clone()), Transform::IDENTITY));
        sb.spawn((Mesh3d(meshes.add(Cylinder::new(0.021, 0.025))), MeshMaterial3d(brass_mat.clone()), Transform::from_xyz(0.0, -0.11, 0.0)));
        // Ribbed black grip sleeve
        sb.spawn((Mesh3d(meshes.add(Cylinder::new(0.0195, 0.10))), MeshMaterial3d(grip_mat.clone()), Transform::from_xyz(0.0, -0.04, 0.0)));
        // Activation clamp box
        sb.spawn((Mesh3d(meshes.add(Cuboid::new(0.014, 0.052, 0.026))), MeshMaterial3d(brass_mat.clone()), Transform::from_xyz(-0.016, 0.025, 0.0)));
        // Narrow brass neck & flared emitter shroud
        sb.spawn((Mesh3d(meshes.add(Cylinder::new(0.013, 0.032))), MeshMaterial3d(brass_mat), Transform::from_xyz(0.0, 0.118, 0.0)));
        sb.spawn((Mesh3d(meshes.add(Cylinder::new(0.025, 0.022))), MeshMaterial3d(hilt_mat.clone()), Transform::from_xyz(0.0, 0.142, 0.0)));
        sb.spawn((Mesh3d(meshes.add(Cylinder::new(0.020, 0.012))), MeshMaterial3d(grip_mat), Transform::from_xyz(0.0, 0.155, 0.0)));

        // Crisp white-hot plasma core & tight additive halo sheath (entire blade + tip visible!)
        sb.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.008, 0.46))),
            MeshMaterial3d(core_mat.clone()),
            Transform::from_xyz(0.0, 0.40, 0.0),
            VmSaberBlade,
        ));
        sb.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.019, 0.48))),
            MeshMaterial3d(sheath_mat.clone()),
            Transform::from_xyz(0.0, 0.40, 0.0),
            VmSaberBlade,
        ));

        // Optional crossguard vents
        sb.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.011, 0.24))),
            MeshMaterial3d(sheath_mat.clone()),
            Transform::from_xyz(0.0, 0.135, 0.0).with_rotation(Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)),
            Visibility::Hidden,
            VmSaberCross,
        ));

        // Optional double-blade rear emitter
        sb.spawn((
            Mesh3d(meshes.add(Capsule3d::new(0.016, 0.56))),
            MeshMaterial3d(sheath_mat),
            Transform::from_xyz(0.0, -0.42, 0.0),
            Visibility::Hidden,
            VmSaberBackBlade,
        ));
    });

    // First-person Quaternius Sci-Fi Blaster rig
    let blaster = commands
        .spawn((
            SceneRoot(asset_server.load("models/weapons/AR_1.glb#Scene0")),
            Transform::from_xyz(0.02, 0.02, -0.05)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI))
                .with_scale(Vec3::splat(0.35)),
            Visibility::Hidden,
            VmBlasterGroup,
        ))
        .id();
    commands.entity(vm).add_child(blaster);
}

pub fn update_viewmodel(
    time: Res<Time>,
    mode: Res<State<AppMode>>,
    session: Res<GameSession>,
    mut vm_q: Query<(&mut Transform, &mut Visibility), With<ViewModelRoot>>,
    mut saber_q: Query<&mut Visibility, (With<VmSaberGroup>, Without<ViewModelRoot>, Without<VmBlasterGroup>, Without<VmSaberCross>, Without<VmSaberBackBlade>, Without<VmSaberBlade>)>,
    mut blade_vis_q: Query<&mut Visibility, (With<VmSaberBlade>, Without<ViewModelRoot>, Without<VmSaberGroup>, Without<VmBlasterGroup>, Without<VmSaberCross>, Without<VmSaberBackBlade>)>,
    mut blaster_q: Query<&mut Visibility, (With<VmBlasterGroup>, Without<ViewModelRoot>, Without<VmSaberGroup>, Without<VmSaberCross>, Without<VmSaberBackBlade>, Without<VmSaberBlade>)>,
    mut cross_q: Query<&mut Visibility, (With<VmSaberCross>, Without<ViewModelRoot>, Without<VmSaberGroup>, Without<VmBlasterGroup>, Without<VmSaberBackBlade>, Without<VmSaberBlade>)>,
    mut back_q: Query<&mut Visibility, (With<VmSaberBackBlade>, Without<ViewModelRoot>, Without<VmSaberGroup>, Without<VmBlasterGroup>, Without<VmSaberCross>, Without<VmSaberBlade>)>,
    blade_mats_q: Query<&MeshMaterial3d<StandardMaterial>, With<VmSaberBlade>>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
) {
    let Ok((mut tf, mut vis)) = vm_q.single_mut() else { return };
    let show = *mode.get() == AppMode::Playing
        && !session.third_person
        && !session.in_ship
        && !session.on_speeder
        && !session.any_modal_open()
        && session.quick_slot != QuickSlot::Build;
    *vis = if show { Visibility::Visible } else { Visibility::Hidden };
    if !show {
        for mut sv in &mut saber_q { *sv = Visibility::Hidden; }
        for mut bl in &mut blade_vis_q { *bl = Visibility::Hidden; }
        for mut bv in &mut blaster_q { *bv = Visibility::Hidden; }
        for mut cv in &mut cross_q { *cv = Visibility::Hidden; }
        for mut rv in &mut back_q { *rv = Visibility::Hidden; }
        return;
    }

    let wep = session.equipped_weapon();
    let is_saber = wep.map(|w| w.kind == WeaponKind::Lightsaber).unwrap_or(true);
    let t = time.elapsed_secs();
    let bob_x = (t * 2.1).sin() * 0.006;
    let bob_y = (t * 4.2).cos() * 0.007;

    if is_saber {
        let swing = session.saber_swing_phase;
        let dir = session.saber_swing_dir as f32;
        if session.saber_blocking {
            tf.translation = Vec3::new(0.06 + bob_x, -0.22 + bob_y, -0.58);
            tf.rotation = Quat::from_euler(EulerRot::XYZ, 0.1, 0.0, 1.05);
        } else if swing > 0.01 {
            let arc = (swing * std::f32::consts::PI).sin();
            tf.translation = Vec3::new(0.30 - arc * 0.42 * dir, -0.28 + arc * 0.08, -0.62 - arc * 0.12);
            tf.rotation = Quat::from_euler(EulerRot::XYZ, 0.52 * arc, -0.78 * arc * dir, 1.15 * arc * dir);
        } else {
            tf.translation = Vec3::new(0.33 + bob_x, -0.34 + bob_y, -0.66);
            tf.rotation = Quat::from_euler(EulerRot::XYZ, 0.08, -0.10, 0.12);
        }
        if let Some(w) = wep {
            let col = hex_to_color(&w.accent_color);
            for h in &blade_mats_q {
                if let Some(m) = std_mats.get_mut(&h.0) {
                    if m.alpha_mode == AlphaMode::Add {
                        m.base_color = col.with_alpha(0.56);
                        m.emissive = LinearRgba::from(col) * 5.4;
                    }
                }
            }
            let style = w.saber_style.unwrap_or(SaberStyle::Classic);
            for mut cv in &mut cross_q {
                *cv = if style == SaberStyle::Crossguard { Visibility::Visible } else { Visibility::Hidden };
            }
            for mut bv in &mut back_q {
                *bv = if style == SaberStyle::Double { Visibility::Visible } else { Visibility::Hidden };
            }
        }
    } else {
        let recoil = (session.saber_swing_phase * 0.08).min(0.08);
        tf.translation = Vec3::new(0.30 + bob_x, -0.26 + bob_y, -0.52 + recoil);
        tf.rotation = Quat::from_euler(EulerRot::XYZ, recoil * 1.4, 0.0, 0.0);
        for mut cv in &mut cross_q { *cv = Visibility::Hidden; }
        for mut rv in &mut back_q { *rv = Visibility::Hidden; }
    }

    let saber_vis = if is_saber && !session.saber_thrown { Visibility::Visible } else { Visibility::Hidden };
    for mut sv in &mut saber_q { *sv = saber_vis; }
    for mut bl in &mut blade_vis_q { *bl = saber_vis; }
    for mut bv in &mut blaster_q {
        *bv = if !is_saber { Visibility::Visible } else { Visibility::Hidden };
    }
}
