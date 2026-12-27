use bevy::prelude::*;
use starwars_shared::{DroidChassisId, DroidRoleId};

use crate::render::stylized_material::StylizeScene;
use crate::state::GameSession;
use crate::util::hex_to_color;
use crate::world::{CompanionDroidEntity, EnemyEntity, WorldEntity};

pub fn update_companion_droid(
    mut commands: Commands,
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    mut session: ResMut<GameSession>,
    mut droid_q: Query<(Entity, &mut Transform), (With<CompanionDroidEntity>, Without<EnemyEntity>)>,
    mut enemy_q: Query<(&Transform, &mut EnemyEntity), Without<CompanionDroidEntity>>,
    mut spawned_id: Local<Option<String>>,
    mut action_cd: Local<f32>,
) {
    let Some(droid) = session.active_droid().cloned() else {
        for (e, _) in &droid_q {
            commands.entity(e).despawn();
        }
        *spawned_id = None;
        return;
    };

    if spawned_id.as_deref() != Some(&droid.id) {
        for (e, _) in &droid_q {
            commands.entity(e).despawn();
        }
        *spawned_id = Some(droid.id.clone());
        let (glb, scale) = match droid.chassis {
            DroidChassisId::AstromechR => ("models/droids/George.glb#Scene0", 0.24),
            DroidChassisId::ProbeRecon => ("models/droids/Enemy_Flying_Gun.glb#Scene0", 0.26),
            DroidChassisId::IgMicro => ("models/droids/Enemy_2Legs_Gun.glb#Scene0", 0.26),
            DroidChassisId::BdExplorer => ("models/droids/Enemy_Flying_Gun.glb#Scene0", 0.22),
        };
        let hp = session.active_hero().map(|h| Vec3::new(h.position.x, h.position.y + 1.6, h.position.z)).unwrap_or(Vec3::Y * 2.0);
        commands.spawn((
            SceneRoot(asset_server.load(glb)),
            Transform::from_translation(hp + Vec3::new(1.4, 0.4, 1.0)).with_scale(Vec3::splat(scale)),
            StylizeScene::character(Some(hex_to_color(&droid.primary_color)), 0.4),
            CompanionDroidEntity,
            WorldEntity,
        ));
        return;
    }

    let Some(hero_pos) = session.active_hero().map(|h| Vec3::new(h.position.x, h.position.y, h.position.z)) else {
        return;
    };
    let dt = time.delta_secs();
    let t = time.elapsed_secs();

    for (_, mut tf) in &mut droid_q {
        let target = hero_pos + Vec3::new((t * 0.8).cos() * 1.65, 1.65 + (t * 2.6).sin() * 0.14, (t * 0.8).sin() * 1.65);
        let alpha = 1.0 - (-dt * 5.0).exp();
        tf.translation = tf.translation.lerp(target, alpha);
        tf.rotation = Quat::from_rotation_y((hero_pos.x - tf.translation.x).atan2(hero_pos.z - tf.translation.z));
    }

    *action_cd -= dt;
    if *action_cd <= 0.0 {
        *action_cd = 1.8;
        match droid.role {
            DroidRoleId::Medic => {
                if let Some(h) = session.active_hero_mut() {
                    if h.hp < h.max_hp {
                        h.hp = (h.hp + droid.heal_rate.round().max(2.0) as u32).min(h.max_hp);
                    }
                }
            }
            DroidRoleId::Combat => {
                for (etf, mut en) in &mut enemy_q {
                    if etf.translation.distance(hero_pos) < droid.scan_range.min(34.0) && en.hp > 0.0 {
                        en.hp -= droid.damage as f32 * 0.55;
                        en.hit_flash = 0.2;
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}
