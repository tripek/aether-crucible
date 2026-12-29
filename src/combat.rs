use bevy::prelude::*;
use crate::attack::{starter_attacks, Attack};
use crate::combatant::{Combatant, Enemy, Player};
use crate::element::Element;
use crate::stat_bar::{spawn_bar, BarType, update_bars};
use crate::spell_menu::{navigate_spell_menu, print_menu, SpellMenu};

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpellMenu>().add_systems(Startup, setup_battle).add_systems(Update, (navigate_spell_menu,handle_battle_turn, update_bars));
    }
}

fn setup_battle(mut commands: Commands) {

    commands.spawn(Camera2d);

    // spawn player with hp and mp bars
    let player_x = -300.0;
    let player_combatant = Combatant {
        name: "Player",
        hp: 100,
        max_hp: 100,
        mana: 20,
        max_mana: 60,
        mana_regen: 5,
        element: Element::Physical,
        attacks: starter_attacks()
    };

    print_menu(&player_combatant, 0);

    let player_id = commands.spawn((
        Player,
        player_combatant,
        Sprite::from_color(Color::srgb(1.0,1.0,1.0), vec2(80.0, 80.0)),
        Transform::from_xyz(player_x, 0.0, 0.0),
    )).id();

    spawn_bar(&mut commands, player_id, BarType::Hp, player_x, 65.0, 100.0, 10.0, Color::srgb(0.2,0.9,0.3), Color::BLACK);
    spawn_bar(&mut commands, player_id, BarType::Mp, player_x, 50.0, 100.0, 10.0, Color::srgb(0.2,0.6,1.0), Color::BLACK);

    // spawn enemy with hp and mp bars
    let enemy_x = 300.0;

    let enemy_id = commands.spawn((
        Enemy,
        Combatant {
            name: "Golem",
            hp: 80,
            max_hp: 80,
            mana: 0,
            max_mana: 20,
            mana_regen: 2,
            element: Element::Ice,
            attacks: vec![
                Attack {
                    name: "Slam",
                    element: Element::Ice,
                    base_damage: 10,
                    mp_cost: 0,
                    mp_gain: 0,
                }]
        },
        Sprite::from_color(Color::srgb(0.3,0.7,1.0), vec2(80.0, 80.0)),
        Transform::from_xyz(enemy_x, 0.0, 0.0),
    )).id();

    spawn_bar(&mut commands, enemy_id, BarType::Hp, enemy_x, 65.0, 100.0, 10.0, Color::srgb(0.9,0.25,0.25), Color::BLACK);

    info!("Battle setup done");
}

fn handle_battle_turn(
    keys: Res<ButtonInput<KeyCode>>,
    menu: Res<SpellMenu>,
    mut player_q: Query<&mut Combatant, (With<Player>, Without<Enemy>)>,
    mut enemy_q: Query<&mut Combatant, (With<Enemy>, Without<Player>)>,
){
    let Ok(mut player) = player_q.single_mut() else {return;};
    let Ok(mut enemy) = enemy_q.single_mut() else {return;};

    if !player.is_alive() || !enemy.is_alive() {return;}

    if keys.just_pressed(KeyCode::Space) {
        let attack = player.attacks[0].clone();
        execute_turn(&mut player, &mut enemy, attack, menu.selected)
    } else if keys.just_pressed(KeyCode::Enter) {
        let spell_index = menu.selected + 1;
        let Some(attack) = player.attacks.get(spell_index).cloned() else {return;};

        if player.mana < attack.mp_cost {
            info!("Not enough MP for {} ({}/{})", attack.name, player.mana, attack.mp_cost);
            return;
        }

        player.mana -= attack.mp_cost;
        execute_turn(&mut player, &mut enemy, attack, menu.selected)
    }

}

fn execute_turn(player: &mut Combatant, enemy: &mut Combatant, attack: Attack, selected: usize){
    player.gain_mana(attack.mp_gain);

    let mlt = attack.element.multiplier(enemy.element.clone());
    let dmg = (attack.base_damage as f32 * mlt).round() as i32;
    enemy.take_damage(dmg);

    info!("{} used {} -> {} dmg || {} hp: {}/{}", player.name, attack.name, dmg, enemy.name, enemy.hp, enemy.max_hp);

    if !enemy.is_alive() {
        info!("Victory");
        return;
    }

    let enemy_attack = &enemy.attacks[0];
    player.take_damage(enemy_attack.base_damage);
    player.regen_mana();

    info!("{} used {} -> {} dmg || Player hp: {}/{} || Player mp: {}/{}", enemy.name, enemy_attack.name, enemy_attack.base_damage, player.hp, player.max_hp, player.mana, player.max_mana);

    if !player.is_alive() {
        info!("Game Over");
        return;
    }

    print_menu(&player, selected);
}