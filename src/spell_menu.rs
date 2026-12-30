use bevy::prelude::*;
use crate::combatant::{Combatant, Enemy, Player};
use crate::combat::BattleEntity;

#[derive(Resource, Default)]
pub struct SpellMenu {
    pub selected: usize,
}

#[derive(Component)]
pub struct SpellMenuUi;

pub fn navigate_spell_menu(keys: Res<ButtonInput<KeyCode>>, mut menu: ResMut<SpellMenu>, player_q: Query<&Combatant, With<Player>>) {
    let Ok(player) = player_q.single() else {return;};
    if !player.is_alive() {return;}

    let spell_count = player.attacks.len().saturating_sub(1);
    if spell_count == 0 {return;}

    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.selected = (menu.selected + spell_count - 1) % spell_count;
    } else if keys.just_pressed(KeyCode::ArrowDown) {
        menu.selected = (menu.selected + 1) % spell_count;
    }
}

pub fn setup_spell_menu(mut commands: Commands) {
    commands.spawn((
        BattleEntity,
        SpellMenuUi,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(18.0),
            ..default()
        },
        TextColor::WHITE,
        BackgroundColor(Color::BLACK),
        Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(24.0),
            left: Val::Px(24.0),
            right: Val::Px(24.0),
            min_height: Val::Px(150.0),
            padding: UiRect::all(Val::Px(14.0)),
            ..default()
        }
    ));
}

pub fn update_spell_menu_ui(
    menu: Res<SpellMenu>,
    player_q: Query<&Combatant, (With<Player>, Without<Enemy>)>,
    enemy_q: Query<&Combatant, (With<Enemy>, Without<Player>)>,
    mut text_q: Query<&mut Text, With<SpellMenuUi>>
) {
    let Ok(player) = player_q.single() else {return;};
    let Ok(enemy) = enemy_q.single() else {return;};
    let Ok(mut text) = text_q.single_mut() else {return;};

    if !enemy.is_alive() {
        text.0 = format!("Victory");
        return;
    }

    if !player.is_alive() {
        text.0 = format!("Game Over");
        return;
    }

    let basic = &player.attacks[0];
    let mut lines = format!("HP: {}/{} || MP: {}/{}\n [SPACE] {}\n [UP/DOWN + ENTER] Spells:\n", player.hp, player.max_hp, player.mana, player.max_mana, basic.name);

    for (i, spell) in player.attacks.iter().skip(1).enumerate() {
        let cursor = if i == menu.selected { ">" } else { " " };
        lines.push_str(&format!("{} {} ({} MP)\n", cursor, spell.name, spell.mp_cost));
    }

    text.0 = lines;
}
