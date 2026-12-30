use bevy::prelude::*;
use crate::combat::BattleEntity;

#[derive(Component)]
pub struct DamagePopup {
    timer: Timer,
    velocity_y: f32
}

pub fn spawn_damage_popup(
    commands: &mut Commands,
    pos: Vec2,
    damage: i32,
    multiplier: f32,
    color: Color
) {

    let label = if multiplier > 1.0 {
        format!("-{}!", damage)
    } else {
        format!("-{}", damage)
    };

    let font_size = if multiplier > 1.0 {28.0} else {22.0};

    commands.spawn((
        BattleEntity,
        DamagePopup {
            timer: Timer::from_seconds(0.85, TimerMode::Once),
            velocity_y: 45.0,
        },
        Text2d::new(label),
        TextFont {
            font_size: FontSize::Px(font_size),
            ..default()
        },
        TextColor(color),
        Transform::from_xyz(pos.x, pos.y, 10.0),
    ));
}

pub fn update_damage_popups(
    mut commands: Commands,
    time: Res<Time>,
    mut popups: Query<(Entity, &mut DamagePopup, &mut Transform, &mut TextColor)>,
) {
    for (entity, mut popup, mut transform, mut color) in popups.iter_mut() {
        popup.timer.tick(time.delta());

        transform.translation.y += popup.velocity_y * time.delta_secs();

        let progress = popup.timer.fraction();
        let alpha = if progress < 0.5 {
            1.0
        } else {
            1.0 - ((progress - 0.5) / 0.5)
        };

        color.0.set_alpha(alpha.clamp(0.0,1.0));

        if progress >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}