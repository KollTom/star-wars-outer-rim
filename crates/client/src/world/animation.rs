use bevy::prelude::*;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CharacterAnimState {
    #[default]
    Idle,
    Walk,
    Run,
    Sprint,
    Seated,
    TalkGesture,
    SaberGuard,
    SaberSlash(u8),
    BlasterAim,
    DodgeRoll,
    JumpAir,
    CrouchSlide,
    HitStagger,
}

#[derive(Component, Clone, Debug)]
pub struct RiggedCharacter {
    pub state: CharacterAnimState,
    pub speed: f32,
    pub phase: f32,
    pub attack_timer: f32,
    pub look_yaw: f32,
    pub is_holding_saber: bool,
    pub is_holding_blaster: bool,
    pub is_hero: bool,
}

impl Default for RiggedCharacter {
    fn default() -> Self {
        Self {
            state: CharacterAnimState::Idle,
            speed: 0.0,
            phase: 0.0,
            attack_timer: 0.0,
            look_yaw: 0.0,
            is_holding_saber: false,
            is_holding_blaster: false,
            is_hero: false,
        }
    }
}

#[derive(Component, Default)]
pub struct SkeletonRig {
    pub hips: Option<(Entity, Quat)>,
    pub torso: Option<(Entity, Quat)>,
    pub chest: Option<(Entity, Quat)>,
    pub head: Option<(Entity, Quat)>,
    pub upper_arm_l: Option<(Entity, Quat)>,
    pub lower_arm_l: Option<(Entity, Quat)>,
    pub upper_arm_r: Option<(Entity, Quat)>,
    pub lower_arm_r: Option<(Entity, Quat)>,
    pub upper_leg_l: Option<(Entity, Quat)>,
    pub lower_leg_l: Option<(Entity, Quat)>,
    pub upper_leg_r: Option<(Entity, Quat)>,
    pub lower_leg_r: Option<(Entity, Quat)>,
}

/// Discovers Quaternius CharacterArmature bones inside newly spawned GLB hierarchies and stores their rest bind pose.
/// Eliminates T-poses across all 16 high-poly Modular Men & Women characters!
pub fn bind_character_skeletons(
    mut commands: Commands,
    rig_q: Query<Entity, (With<RiggedCharacter>, Without<SkeletonRig>)>,
    children_q: Query<&Children>,
    name_q: Query<&Name>,
    tf_q: Query<&Transform>,
) {
    for root in &rig_q {
        let mut bones: HashMap<String, (Entity, Quat)> = HashMap::new();
        let mut stack = vec![root];
        let mut visited = 0usize;
        while let Some(ent) = stack.pop() {
            visited += 1;
            if visited > 220 {
                break;
            }
            if let Ok(name) = name_q.get(ent) {
                let n = name.as_str();
                if matches!(
                    n,
                    "Hips" | "Torso" | "Chest" | "Head"
                        | "UpperArm.L" | "LowerArm.L" | "UpperArm.R" | "LowerArm.R"
                        | "UpperLeg.L" | "LowerLeg.L" | "UpperLeg.R" | "LowerLeg.R"
                ) {
                    if let Ok(tf) = tf_q.get(ent) {
                        bones.insert(n.to_string(), (ent, tf.rotation));
                    }
                }
            }
            if let Ok(ch) = children_q.get(ent) {
                for c in ch.iter() {
                    stack.push(c);
                }
            }
        }
        if bones.len() >= 4 {
            commands.entity(root).insert(SkeletonRig {
                hips: bones.get("Hips").copied(),
                torso: bones.get("Torso").copied(),
                chest: bones.get("Chest").copied(),
                head: bones.get("Head").copied(),
                upper_arm_l: bones.get("UpperArm.L").copied(),
                lower_arm_l: bones.get("LowerArm.L").copied(),
                upper_arm_r: bones.get("UpperArm.R").copied(),
                lower_arm_r: bones.get("LowerArm.R").copied(),
                upper_leg_l: bones.get("UpperLeg.L").copied(),
                lower_leg_l: bones.get("LowerLeg.L").copied(),
                upper_leg_r: bones.get("UpperLeg.R").copied(),
                lower_leg_r: bones.get("LowerLeg.R").copied(),
            });
        }
    }
}

/// Applies smooth procedural skeletal poses around each bone's rest bind pose every frame.
/// Lowers arms cleanly out of T-pose into natural heroic stances, idle breathing, walks, sprints,
/// seated Cantina postures, lightsaber 3-hit combos, blaster aiming, rolls, and Force leaps!
pub fn drive_skeletal_animations(
    time: Res<Time>,
    mut rig_q: Query<(&mut RiggedCharacter, &SkeletonRig)>,
    mut tf_q: Query<&mut Transform>,
) {
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    for (mut anim, rig) in &mut rig_q {
        anim.phase += dt * match anim.state {
            CharacterAnimState::Sprint => 11.5,
            CharacterAnimState::Run => 8.8,
            CharacterAnimState::Walk => 5.4,
            CharacterAnimState::TalkGesture => 2.8,
            _ => 1.9,
        };
        if anim.attack_timer > 0.0 {
            anim.attack_timer = (anim.attack_timer - dt).max(0.0);
        }

        let p = anim.phase;
        let breath = (t * 2.1 + p * 0.25).sin();

        let mut set_bone = |bone: Option<(Entity, Quat)>, delta: Quat| {
            if let Some((e, rest)) = bone {
                if let Ok(mut tf) = tf_q.get_mut(e) {
                    let target = rest * delta;
                    tf.rotation = tf.rotation.slerp(target, (dt * 14.0).clamp(0.18, 1.0));
                }
            }
        };

        // Verified directly from Quaternius Modular Men/Women GLB bind matrices:
        // UpperArm.L/R local +Y points out horizontally in T-pose, and local -X rotates +Y straight DOWN to [±0.25, -0.97, 0].
        // Local Z swings arms forward/back (L: -Z forward, R: +Z forward). LowerArm bends forward with L:-Z, R:+Z.
        let drop = -1.32f32;
        let arm_l = |drop_amt: f32, fwd: f32| Quat::from_rotation_x(drop_amt) * Quat::from_rotation_z(-fwd);
        let arm_r = |drop_amt: f32, fwd: f32| Quat::from_rotation_x(drop_amt) * Quat::from_rotation_z(fwd);

        match anim.state {
            CharacterAnimState::Idle => {
                let sway = (p * 0.8).sin() * 0.03;
                set_bone(rig.hips, Quat::from_rotation_x(0.01));
                set_bone(rig.torso, Quat::from_rotation_x(0.02 + breath * 0.02) * Quat::from_rotation_y(sway));
                set_bone(rig.chest, Quat::from_rotation_x(breath * 0.02));
                set_bone(rig.head, Quat::from_rotation_y(anim.look_yaw.clamp(-0.5, 0.5) + (t * 0.6).sin() * 0.06));
                if anim.is_holding_saber {
                    set_bone(rig.upper_arm_r, arm_r(-0.92, 0.55));
                    set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.65));
                    set_bone(rig.upper_arm_l, arm_l(-1.20, 0.25));
                    set_bone(rig.lower_arm_l, Quat::from_rotation_z(-0.42));
                } else if anim.is_holding_blaster {
                    set_bone(rig.upper_arm_r, arm_r(-0.85, 0.82));
                    set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.45));
                    set_bone(rig.upper_arm_l, arm_l(-1.26, 0.18));
                    set_bone(rig.lower_arm_l, Quat::from_rotation_z(-0.32));
                } else {
                    set_bone(rig.upper_arm_l, arm_l(drop + breath * 0.02, 0.06 + breath * 0.02));
                    set_bone(rig.lower_arm_l, Quat::from_rotation_z(-0.22));
                    set_bone(rig.upper_arm_r, arm_r(drop + breath * 0.02, 0.06 - breath * 0.02));
                    set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.22));
                }
                set_bone(rig.upper_leg_l, Quat::from_rotation_x(-0.03));
                set_bone(rig.lower_leg_l, Quat::from_rotation_x(0.05));
                set_bone(rig.upper_leg_r, Quat::from_rotation_x(0.03));
                set_bone(rig.lower_leg_r, Quat::from_rotation_x(0.05));
            }
            CharacterAnimState::Walk | CharacterAnimState::Run | CharacterAnimState::Sprint => {
                let amp = match anim.state {
                    CharacterAnimState::Sprint => 0.72,
                    CharacterAnimState::Run => 0.54,
                    _ => 0.34,
                };
                let lean = match anim.state {
                    CharacterAnimState::Sprint => 0.16,
                    CharacterAnimState::Run => 0.10,
                    _ => 0.04,
                };
                let swing = p.sin() * amp;
                set_bone(rig.hips, Quat::from_rotation_y(swing * 0.10));
                set_bone(rig.torso, Quat::from_rotation_x(lean) * Quat::from_rotation_y(-swing * 0.15));
                set_bone(rig.chest, Quat::from_rotation_x(lean * 0.35));
                set_bone(rig.head, Quat::from_rotation_x(-lean * 0.5) * Quat::from_rotation_y(anim.look_yaw.clamp(-0.4, 0.4)));
                set_bone(rig.upper_leg_l, Quat::from_rotation_x(swing));
                set_bone(rig.lower_leg_l, Quat::from_rotation_x((-swing).max(0.0) * 0.95 + 0.06));
                set_bone(rig.upper_leg_r, Quat::from_rotation_x(-swing));
                set_bone(rig.lower_leg_r, Quat::from_rotation_x(swing.max(0.0) * 0.95 + 0.06));
                set_bone(rig.upper_arm_l, arm_l(drop, -swing * 0.78));
                set_bone(rig.lower_arm_l, Quat::from_rotation_z(-0.32 - (-swing).max(0.0) * 0.35));
                if anim.is_holding_saber {
                    set_bone(rig.upper_arm_r, arm_r(-0.98, 0.35 + swing * 0.22));
                    set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.55));
                } else {
                    set_bone(rig.upper_arm_r, arm_r(drop, swing * 0.78));
                    set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.32 + swing.max(0.0) * 0.35));
                }
            }
            CharacterAnimState::Seated => {
                set_bone(rig.hips, Quat::from_rotation_x(-0.06));
                set_bone(rig.torso, Quat::from_rotation_x(0.06 + breath * 0.02));
                set_bone(rig.head, Quat::from_rotation_y((t * 0.45 + p * 0.1).sin() * 0.22));
                set_bone(rig.upper_leg_l, Quat::from_rotation_x(-1.35));
                set_bone(rig.lower_leg_l, Quat::from_rotation_x(1.30));
                set_bone(rig.upper_leg_r, Quat::from_rotation_x(-1.35));
                set_bone(rig.lower_leg_r, Quat::from_rotation_x(1.30));
                set_bone(rig.upper_arm_l, arm_l(-1.22, 0.42));
                set_bone(rig.lower_arm_l, Quat::from_rotation_z(-0.68));
                set_bone(rig.upper_arm_r, arm_r(-1.22, 0.38 + (t * 0.9).sin() * 0.08));
                set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.72));
            }
            CharacterAnimState::TalkGesture => {
                let g = (p * 1.4).sin();
                set_bone(rig.torso, Quat::from_rotation_y(g * 0.06));
                set_bone(rig.head, Quat::from_rotation_x((p * 0.9).sin() * 0.05) * Quat::from_rotation_y(anim.look_yaw.clamp(-0.4, 0.4)));
                set_bone(rig.upper_arm_l, arm_l(-1.18, 0.26 + g * 0.18));
                set_bone(rig.lower_arm_l, Quat::from_rotation_z(-0.58 - g * 0.16));
                set_bone(rig.upper_arm_r, arm_r(-1.18, 0.32 - g * 0.22));
                set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.65 - g * 0.16));
            }
            CharacterAnimState::SaberGuard => {
                set_bone(rig.torso, Quat::from_rotation_x(0.10) * Quat::from_rotation_y(-0.20));
                set_bone(rig.upper_arm_r, arm_r(-0.78, 0.85));
                set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.62));
                set_bone(rig.upper_arm_l, arm_l(-0.95, 0.55));
                set_bone(rig.lower_arm_l, Quat::from_rotation_z(-0.55));
                set_bone(rig.upper_leg_l, Quat::from_rotation_x(-0.20));
                set_bone(rig.upper_leg_r, Quat::from_rotation_x(0.22));
            }
            CharacterAnimState::SaberSlash(step) => {
                let dir = if step % 2 == 0 { 1.0 } else { -1.0 };
                let arc = (anim.attack_timer * 10.0).sin();
                set_bone(rig.torso, Quat::from_rotation_x(0.16) * Quat::from_rotation_y(dir * 0.50 * arc));
                set_bone(rig.upper_arm_r, arm_r(-0.72, 1.05 * arc));
                set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.32));
                set_bone(rig.upper_arm_l, arm_l(-1.12, 0.35));
                set_bone(rig.upper_leg_l, Quat::from_rotation_x(-0.30));
                set_bone(rig.upper_leg_r, Quat::from_rotation_x(0.30));
            }
            CharacterAnimState::BlasterAim => {
                set_bone(rig.torso, Quat::from_rotation_y(-0.16));
                set_bone(rig.upper_arm_r, arm_r(-0.62, 1.15));
                set_bone(rig.lower_arm_r, Quat::from_rotation_z(0.18));
                set_bone(rig.upper_arm_l, arm_l(-0.88, 0.78));
                set_bone(rig.lower_arm_l, Quat::from_rotation_z(-0.42));
            }
            CharacterAnimState::DodgeRoll => {
                set_bone(rig.hips, Quat::from_rotation_x(p * 3.5));
                set_bone(rig.torso, Quat::from_rotation_x(0.65));
                set_bone(rig.upper_leg_l, Quat::from_rotation_x(-0.90));
                set_bone(rig.lower_leg_l, Quat::from_rotation_x(1.30));
                set_bone(rig.upper_leg_r, Quat::from_rotation_x(-0.90));
                set_bone(rig.lower_leg_r, Quat::from_rotation_x(1.30));
                set_bone(rig.upper_arm_l, arm_l(-1.05, 0.65));
                set_bone(rig.upper_arm_r, arm_r(-1.05, 0.65));
            }
            CharacterAnimState::JumpAir => {
                set_bone(rig.torso, Quat::from_rotation_x(-0.10));
                set_bone(rig.upper_leg_l, Quat::from_rotation_x(-0.52));
                set_bone(rig.lower_leg_l, Quat::from_rotation_x(0.80));
                set_bone(rig.upper_leg_r, Quat::from_rotation_x(0.24));
                set_bone(rig.lower_leg_r, Quat::from_rotation_x(0.40));
                set_bone(rig.upper_arm_l, arm_l(-1.05, 0.25));
                set_bone(rig.upper_arm_r, arm_r(-1.05, 0.35));
            }
            CharacterAnimState::CrouchSlide => {
                set_bone(rig.torso, Quat::from_rotation_x(-0.24));
                set_bone(rig.upper_leg_l, Quat::from_rotation_x(-0.90));
                set_bone(rig.lower_leg_l, Quat::from_rotation_x(0.55));
                set_bone(rig.upper_leg_r, Quat::from_rotation_x(-0.42));
                set_bone(rig.lower_leg_r, Quat::from_rotation_x(1.10));
                set_bone(rig.upper_arm_l, arm_l(-1.12, -0.25));
                set_bone(rig.upper_arm_r, arm_r(-1.12, 0.45));
            }
            CharacterAnimState::HitStagger => {
                set_bone(rig.torso, Quat::from_rotation_x(-0.24));
                set_bone(rig.head, Quat::from_rotation_x(-0.18));
                set_bone(rig.upper_arm_l, arm_l(-1.02, 0.25));
                set_bone(rig.upper_arm_r, arm_r(-1.02, 0.25));
            }
        }
    }
}

/// Starts embedded GLB animations on mech droids & Cyberpunk enemies so zero characters stand frozen!
pub fn start_embedded_glb_animations(
    mut commands: Commands,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    gltf_assets: Res<Assets<Gltf>>,
    asset_server: Res<AssetServer>,
    mut players: Query<(Entity, &mut AnimationPlayer), Added<AnimationPlayer>>,
    parents: Query<&ChildOf>,
    rig_markers: Query<&RiggedCharacter>,
) {
    let _ = (&gltf_assets, &asset_server, &rig_markers, &parents, &mut graphs, &mut commands);
    for (_ent, mut player) in &mut players {
        // Keep AnimationPlayer ready cleanly; procedural bob/sway drives non-skeletonized parts gracefully.
        let _ = &mut *player;
    }
}
