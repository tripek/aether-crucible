use bevy::prelude::*;
use crate::attack::{starter_attacks, Attack};
use crate::combatant::{Combatant, Enemy, Player};
use crate::damage_popup::{spawn_damage_popup, update_damage_popups};
use crate::element::Element;
use crate::{BattlePhase, GameState};
use crate::stat_bar::{spawn_bar, BarType, update_bars};
use crate::spell_menu::{navigate_spell_menu, SpellMenu, update_spell_menu_ui, setup_spell_menu};

pub struct CombatPlugin;
#[derive(Component)]
pub struct BattleEntity;

const BASE_WIDTH: f32 = 1280.0;
const BASE_HEIGHT: f32 = 720.0;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpellMenu>()
            .add_systems(OnEnter(GameState::Battle), (setup_battle, setup_spell_menu))
            .add_systems(Update, update_viewport_scale)
            .add_systems(
                Update,
                (
                    navigate_spell_menu,
                    handle_battle_turn,
                    update_spell_menu_ui,
                    update_bars,
                    update_damage_popups
                ).run_if(in_state(BattlePhase::Active))
            )
            .add_systems(OnExit(GameState::Battle), cleanup_battle);
    }
}

fn setup_battle(mut commands: Commands, mut menu: ResMut<SpellMenu>) {
    menu.selected = 0;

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

    let player_id = commands.spawn((
        BattleEntity,
        Player,
        player_combatant,
        Sprite::from_color(Color::srgb(1.0,1.0,1.0), vec2(80.0, 80.0)),
        Transform::from_xyz(player_x, 0.0, 0.0),
    )).id();

    spawn_bar(&mut commands, player_id, BarType::Hp, player_x, 70.0, 110.0, 20.0, Color::srgb(0.2,0.9,0.3), Color::BLACK);
    spawn_bar(&mut commands, player_id, BarType::Mp, player_x, 50.0, 110.0, 16.0, Color::srgb(0.2,0.6,1.0), Color::BLACK);

    // spawn enemy with hp and mp bars
    let enemy_x = 300.0;

    let enemy_id = commands.spawn((
        BattleEntity,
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

    spawn_bar(&mut commands, enemy_id, BarType::Hp, enemy_x, 70.0, 110.0, 20.0, Color::srgb(0.9,0.25,0.25), Color::BLACK);
}

fn handle_battle_turn(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    menu: Res<SpellMenu>,
    mut player_q: Query<(&mut Combatant, &Transform), (With<Player>, Without<Enemy>)>,
    mut enemy_q: Query<(&mut Combatant, &Transform), (With<Enemy>, Without<Player>)>,
){
    let Ok((mut player, player_tf)) = player_q.single_mut() else {return;};
    let Ok((mut enemy, enemy_tf)) = enemy_q.single_mut() else {return;};

    if !player.is_alive() || !enemy.is_alive() {return;}

    let player_pos = player_tf.translation.truncate();
    let enemy_pos = enemy_tf.translation.truncate();

    if keys.just_pressed(KeyCode::Space) {
        let attack = player.attacks[0].clone();
        execute_turn(&mut commands, &mut player, player_pos, &mut enemy, enemy_pos, attack)
    } else if keys.just_pressed(KeyCode::Enter) {
        let spell_index = menu.selected + 1;
        let Some(attack) = player.attacks.get(spell_index).cloned() else {return;};

        if player.mana < attack.mp_cost { return; }

        player.mana -= attack.mp_cost;
        execute_turn(&mut commands, &mut player, player_pos, &mut enemy, enemy_pos, attack)
    }

}

fn execute_turn(
    commands: &mut Commands,
    player: &mut Combatant,
    player_pos: Vec2,
    enemy: &mut Combatant,
    enemy_pos: Vec2,
    attack: Attack
){
    player.gain_mana(attack.mp_gain);

    let mlt = attack.element.clone().multiplier(enemy.element.clone());
    let dmg = (attack.base_damage as f32 * mlt).round() as i32;
    enemy.take_damage(dmg);

    spawn_damage_popup(
        commands,
        enemy_pos + vec2(0.0, 95.0),
        dmg,
        mlt,
        attack.element.color()
    );

    if !enemy.is_alive() { return; }

    let enemy_attack = &enemy.attacks[0];
    player.take_damage(enemy_attack.base_damage);
    player.regen_mana();

    spawn_damage_popup(
        commands,
        player_pos + vec2(0.0, 95.0),
        enemy_attack.base_damage,
        1.0,
        enemy_attack.element.color(),
    );

    if !player.is_alive() { return; }

}

fn update_viewport_scale (window_q: Query<&Window>, mut ui_scale: ResMut<UiScale>) {
    let Ok(window) = window_q.single() else {return;};
    if window.width() <= 0.0 || window.height() <= 0.0 {return;}

    ui_scale.0 = (window.width() / BASE_WIDTH).min(window.height() /  BASE_HEIGHT);
}

fn cleanup_battle(mut commands: Commands, battle_q: Query<Entity, With<BattleEntity>>) {
    for entity in battle_q.iter() {
        commands.entity(entity).despawn();
    }
}