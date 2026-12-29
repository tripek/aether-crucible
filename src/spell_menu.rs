use bevy::prelude::*;
use crate::combatant::{Combatant, Player};

#[derive(Resource, Default)]
pub struct SpellMenu {
    pub selected: usize,
}

pub fn print_menu(player: &Combatant, selected: usize) {
    let basic = &player.attacks[0];
    info!("HP: {}/{} || MP: {}/{}", player.hp, player.max_hp, player.mana, player.max_mana);
    info!("[SPACE] {}", basic.name);
    info!("[UP/DOWN + ENTER] Spells:");
    for (i, spell) in player.attacks.iter().skip(1).enumerate() {
        let cursor = if i == selected { ">" } else { " " };
        info!("{} {} ({} MP)", cursor, spell.name, spell.mp_cost);
    }
}

pub fn navigate_spell_menu(keys: Res<ButtonInput<KeyCode>>, mut menu: ResMut<SpellMenu>, player_q: Query<&Combatant, With<Player>>) {
    let Ok(player) = player_q.single() else {return;};
    if !player.is_alive() {return;}

    let spell_count = player.attacks.len().saturating_sub(1);
    if spell_count == 0 {return;}

    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.selected = (menu.selected + spell_count - 1) % spell_count;
        print_menu(&player, menu.selected);
    } else if keys.just_pressed(KeyCode::ArrowDown) {
        menu.selected = (menu.selected + 1) % spell_count;
        print_menu(&player, menu.selected);
    }
}
