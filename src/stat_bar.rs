use bevy::prelude::*;
use crate::combatant::Combatant;
use crate::combat::BattleEntity;

#[derive(Clone, Copy)]
pub enum BarType {
    Hp,
    Mp
}
#[derive(Component)]
pub struct StatBar {
    target: Entity,
    bar_type: BarType,
    base_x: f32,
    width: f32,
    height: f32,
}

#[derive(Component)]
pub struct StatBarText {
    target: Entity,
    bar_type: BarType,
}

pub fn spawn_bar(commands: &mut Commands, target: Entity, bar_type: BarType, pos_x: f32, pos_y: f32, width: f32, height: f32, color: Color, background: Color) {
    commands.spawn((
        BattleEntity,
        Sprite::from_color(background, vec2(width, height)),
        Transform::from_xyz(pos_x, pos_y, 1.0),
    ));

    commands.spawn((
        BattleEntity,
        StatBar {target, bar_type, base_x: pos_x, width, height},
        Sprite::from_color(color, vec2(width, height)),
        Transform::from_xyz(pos_x, pos_y, 2.0),
    ));

    commands.spawn((
        BattleEntity,
        StatBarText {target, bar_type},
        Text2d::new(""),
        TextFont {
            font_size: FontSize::Px((height * 0.85).max(10.0)),
            ..default()
        },
        TextColor::WHITE,
        Transform::from_xyz(pos_x,pos_y,3.0),
    ));
}

pub fn update_bars(combatants: Query<&Combatant>, mut bars: Query<(&StatBar, &mut Sprite, &mut Transform)>, mut bar_texts: Query<(&StatBarText, &mut Text2d)>) {
    for (bar, mut sprite, mut transform) in bars.iter_mut() {
        let Ok(unit) = combatants.get(bar.target) else {continue};

        let ratio = match bar.bar_type {
            BarType::Hp => unit.hp as f32 / unit.max_hp as f32,
            BarType::Mp => unit.mana as f32 / unit.max_mana as f32,
        }.clamp(0.0, 1.0);

        let new_width = bar.width * ratio;
        sprite.custom_size = Some(vec2(new_width, bar.height));
        transform.translation.x = bar.base_x - (bar.width - new_width) / 2.0;
    }

    for (bar_text, mut text) in &mut bar_texts {
        let Ok(unit) = combatants.get(bar_text.target) else {continue};

        text.0 = match bar_text.bar_type {
            BarType::Hp => format!("{}/{}", unit.hp, unit.max_hp),
            BarType::Mp => format!("{}/{}", unit.mana, unit.max_mana),
        };
    }
}