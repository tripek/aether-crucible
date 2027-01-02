use bevy::prelude::*;
use crate::attack::{starter_attacks, Attack, AttackTarget};
use crate::combatant::{Combatant, Enemy, Player};
use crate::damage_popup::{spawn_damage_popup, update_damage_popups};
use crate::element::Element;
use crate::{BattlePhase, GameState};
use crate::battle_hud::{spawn_battle_hud, update_battle_hud, UsePotionCommand};
use crate::defeat_menu::DefeatMenuPlugin;
use crate::encounter::{boss_count, generate_encounter, is_final_boss};
use crate::reward_menu::RewardMenuPlugin;
use crate::run_victory_menu::RunVictoryMenuPlugin;
use crate::stat_bar::{spawn_bar, BarType, update_bars};
use crate::spell_menu::{setup_spell_menu, SpellMenuPlugin, PlayerTurnCommand, SpellMenu};
use crate::victory_menu::VictoryMenuPlugin;

pub struct CombatPlugin;
#[derive(Component)]
pub struct BattleEntity;
#[derive(Resource, Default)]
pub struct SelectedTarget(pub Option<Entity>);
#[derive(Resource, Default)]
pub struct RunState {
    pub battle_number: usize,
    pub saved_player: Option<Combatant>,
    pub pending_encounter: Option<Vec<Combatant>>,
    pub defeated_bosses: Vec<&'static str>,
    pub endless_mode: bool,
}
#[derive(Component, Clone, Copy)]
struct EnemySlot(usize);
#[derive(Component)]
struct TargetIndicator(Entity);
const BASE_WIDTH: f32 = 1280.0;
const BASE_HEIGHT: f32 = 720.0;
const MAX_ENEMIES: usize = 3;
const VICTORY_HP_RECOVERY_PCT: f32 = 0.25;
const VICTORY_MP_RECOVERY_PCT: f32 = 0.25;
const POTION_HEAL_PCT: f32 = 0.40;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<SpellMenuPlugin>() {
            app.add_plugins(SpellMenuPlugin);
        }
        if !app.is_plugin_added::<VictoryMenuPlugin>() {
            app.add_plugins(VictoryMenuPlugin);
        }
        if !app.is_plugin_added::<DefeatMenuPlugin>() {
            app.add_plugins(DefeatMenuPlugin);
        }
        if !app.is_plugin_added::<RewardMenuPlugin>() {
            app.add_plugins(RewardMenuPlugin);
        }
        if !app.is_plugin_added::<RunVictoryMenuPlugin>() {
            app.add_plugins(RunVictoryMenuPlugin);
        }

        app
            .init_resource::<SelectedTarget>()
            .init_resource::<RunState>()
            .add_message::<UsePotionCommand>()
            .add_systems(OnEnter(GameState::Battle), (reset_run_state, setup_battle, setup_spell_menu).chain())
            .add_systems(OnEnter(BattlePhase::Transition), (cleanup_battle, setup_battle, setup_spell_menu, enter_active_phase).chain())
            .add_systems(Update, update_viewport_scale)
            .add_systems(
                Update,
                (
                    cycle_target,
                    handle_use_potion,
                    handle_battle_turn,
                    check_battle_victory,
                    update_target_indicator,
                    update_enemy_visuals,
                    update_bars,
                    update_battle_hud,
                    update_damage_popups
                ).chain().run_if(in_state(BattlePhase::Active))
            )
            .add_systems(OnExit(GameState::Battle), (cleanup_battle, reset_run_state));
    }
}

fn setup_battle(mut commands: Commands, mut selected_target: ResMut<SelectedTarget>, mut run_state: ResMut<RunState>) {

    // spawn player with hp and mp bars
    let player_x = -300.0;
    let player_combatant = run_state.saved_player.take().unwrap_or_else(|| {
        Combatant::new(
            "Player",
            100,
            20,
            60,
            5,
            Element::Physical,
            starter_attacks()
        ).with_potions(2,3)
    });

    spawn_battle_hud(&mut commands, run_state.battle_number, &player_combatant);

    let player_id = commands.spawn((
        BattleEntity,
        Player,
        player_combatant,
        Sprite::from_color(Color::srgb(1.0,1.0,1.0), vec2(80.0, 80.0)),
        Transform::from_xyz(player_x, 0.0, 0.0),
    )).id();

    spawn_bar(&mut commands, player_id, BarType::Hp, player_x, 70.0, 110.0, 20.0, Color::srgb(0.2,0.9,0.3), Color::BLACK);
    spawn_bar(&mut commands, player_id, BarType::Mp, player_x, 50.0, 110.0, 16.0, Color::srgb(0.2,0.6,1.0), Color::BLACK);

    let encounter = run_state.pending_encounter.take().unwrap_or_else(|| generate_encounter(run_state.battle_number, &run_state.defeated_bosses, run_state.endless_mode));

    selected_target.0 = None;
    let count = encounter.len().min(MAX_ENEMIES);
    let positions = enemy_positions(count);

    for (slot, enemy_combatant) in encounter.into_iter().take(MAX_ENEMIES).enumerate() {
        let pos = positions[slot];
        let color = enemy_combatant.element.color();
        let is_boss = enemy_combatant.is_boss;

        let sprite_size = if is_boss {vec2(120.0, 120.0)} else {vec2(80.0, 80.0)};
        let indicator_size = sprite_size + vec2(14.0, 14.0);

        let enemy_id = commands.spawn((
            BattleEntity,
            Enemy,
            EnemySlot(slot),
            enemy_combatant,
            Sprite::from_color(color, sprite_size),
            Transform::from_xyz(pos.x, pos.y, 0.0),
            Pickable::default()
        )).observe(on_enemy_clicked).id();

        commands.spawn((
            BattleEntity,
            TargetIndicator(enemy_id),
            Sprite::from_color(Color::srgb(1.0,0.9,0.35), indicator_size),
            Transform::from_xyz(pos.x, pos.y, -1.0),
            Visibility::Hidden
        ));

        if is_boss {
            spawn_bar(
                &mut commands,
                enemy_id,
                BarType::Hp,
                pos.x,
                pos.y + 92.0,
                160.0,
                22.0,
                Color::srgb(0.9, 0.25, 0.25),
                Color::BLACK
            );
            spawn_bar(
                &mut commands,
                enemy_id,
                BarType::Mp,
                pos.x,
                pos.y + 70.0,
                160.0,
                22.0,
                Color::srgb(0.85, 0.35, 1.0),
                Color::BLACK
            );

        } else {
            spawn_bar(
                &mut commands,
                enemy_id,
                BarType::Hp,
                pos.x,
                pos.y + 70.0,
                110.0,
                20.0,
                Color::srgb(0.9, 0.25, 0.25),
                Color::BLACK
            );
        }

        if selected_target.0.is_none() {
            selected_target.0 = Some(enemy_id);
        }
    }
}

fn handle_battle_turn(
    mut commands: Commands,
    mut turn_cmds: MessageReader<PlayerTurnCommand>,
    mut target: ResMut<SelectedTarget>,
    mut player_q: Query<(&mut Combatant, &Transform), (With<Player>, Without<Enemy>)>,
    mut enemy_q: Query<(Entity, &mut Combatant, &Transform, &EnemySlot), (With<Enemy>, Without<Player>)>,
){
    let Some(PlayerTurnCommand(action_id)) = turn_cmds.read().last().copied() else {return;};

    let Ok((mut player, player_tf)) = player_q.single_mut() else {return;};
    if !player.is_alive() {return;}

    let Some(target_entity) = target.0 else {return;};

    let target_alive = enemy_q.get(target_entity).map_or(false, |(_,e,_,_)| e.is_alive());
    if !target_alive {return;}

    let Some(attack) = player.attacks.get(action_id).cloned() else {return;};

    if player.mana < attack.mp_cost {return;}

    player.spend_mana(attack.mp_cost);

    let player_pos = player_tf.translation.truncate();

    execute_turn(&mut commands, &mut player, player_pos, target_entity, &mut target, &mut enemy_q, attack);
}

fn execute_turn(
    commands: &mut Commands,
    player: &mut Combatant,
    player_pos: Vec2,
    target_entity: Entity,
    selected_target: &mut SelectedTarget,
    enemy_q: &mut Query<(Entity, &mut Combatant, &Transform, &EnemySlot), (With<Enemy>, Without<Player>)>,
    attack: Attack
){
    player.gain_mana(attack.mp_gain);

    let target_died = match attack.target {
        AttackTarget::Single => {
            let Ok((_, mut enemy, enemy_tf, _)) = enemy_q.get_mut(target_entity) else {return;};
            let enemy_pos = enemy_tf.translation.truncate();
            let mlt = attack.element.multiplier(enemy.element);
            let dmg = player.calculate_damage(&attack, enemy.element);
            enemy.take_damage(dmg);

            spawn_damage_popup(
                commands,
                enemy_pos + vec2(0.0, 95.0),
                dmg,
                mlt,
                attack.element.color()
            );
            !enemy.is_alive()
        }
        AttackTarget::AllEnemies => {
            let mut selected_died = false;
            for (entity, mut enemy, enemy_tf, _) in enemy_q.iter_mut() {
                if !enemy.is_alive() {
                    continue;
                }

                let enemy_pos = enemy_tf.translation.truncate();
                let mlt = attack.element.multiplier(enemy.element);
                let dmg = player.calculate_damage(&attack, enemy.element);
                enemy.take_damage(dmg);

                spawn_damage_popup(
                    commands,
                    enemy_pos + vec2(0.0, 95.0),
                    dmg,
                    mlt,
                    attack.element.color(),
                );

                if entity == target_entity && !enemy.is_alive() {
                    selected_died = true;
                }
            }

            selected_died
        }
    };

    let mut alive_slots: [Option<(Entity)>; MAX_ENEMIES] = Default::default();

    for (entity, enemy, _, slot) in enemy_q.iter() {
        if enemy.is_alive() && slot.0 < MAX_ENEMIES {
            alive_slots[slot.0] = Some(entity)
        }
    }

    let alive: Vec<Entity> = alive_slots.into_iter().flatten().collect();

    if target_died {
        selected_target.0 = alive.first().copied();
    }

    if alive.is_empty() {
        return;
    }


    for(i, enemy_entity) in alive.iter().enumerate() {
        let Ok((_, mut enemy, _, _)) = enemy_q.get_mut(*enemy_entity) else {continue;};
        let enemy_attack = enemy.choose_enemy_attack();

        player.take_damage(enemy_attack.base_damage);
        spawn_damage_popup(
            commands,
            player_pos + vec2(0.0, 95.0 + i as f32 * 28.0),
            enemy_attack.base_damage,
            1.0,
            enemy_attack.element.color(),
        );
    }

    player.regen_mana();
}

fn update_viewport_scale (window_q: Query<&Window>, mut ui_scale: ResMut<UiScale>) {
    let Ok(window) = window_q.single() else {return;};
    if window.width() <= 0.0 || window.height() <= 0.0 {return;}

    ui_scale.0 = (window.width() / BASE_WIDTH).min(window.height() /  BASE_HEIGHT);
}

fn cleanup_battle(
    mut commands: Commands,
    mut selected_target: ResMut<SelectedTarget>,
    battle_q: Query<Entity, With<BattleEntity>>
) {
    selected_target.0 = None;
    for entity in battle_q.iter() {
        commands.entity(entity).despawn();
    }
}

fn on_enemy_clicked(
    click: On<PointerClick>,
    phase: Option<Res<State<BattlePhase>>>,
    mut target: ResMut<SelectedTarget>,
    enemy_q: Query<&Combatant, With<Enemy>>,
) {
    if click.button != PointerButton::Primary {return;};
    if phase.as_deref().map(|s| s.get()) != Some(&BattlePhase::Active) {return;};

    if let Ok(enemy) = enemy_q.get(click.entity) {
        if enemy.is_alive() {
            target.0 = Some(click.entity);
        }
    }
}

fn enemy_positions(count: usize) -> &'static [Vec2] {
    match count {
        1 => const {&[Vec2::new(300.0,60.0)]},
        2 => const {&[Vec2::new(220.0,100.0), Vec2::new(380.0,20.0)]},
        _ => const {&[Vec2::new(140.0,20.0), Vec2::new(310.0, 125.0), Vec2::new(480.0,20.0)]},
    }
}

fn cycle_target(
    keys: Res<ButtonInput<KeyCode>>,
    mut target: ResMut<SelectedTarget>,
    enemy_q: Query<(Entity, &Combatant, &EnemySlot), With<Enemy>>,
) {
    let mut slots: [Option<Entity>; MAX_ENEMIES] = [None; MAX_ENEMIES];

    for (entity, enemy, slot) in enemy_q.iter() {
        if enemy.is_alive() && slot.0 < MAX_ENEMIES {
            slots[slot.0] = Some(entity);
        }
    }

    let alive: Vec<Entity> = slots.into_iter().flatten().collect();
    if alive.is_empty() {
        target.0 = None;
        return;
    }

    let Some(current) = target.0 else {
        target.0 = Some(alive[0]);
        return;
    };

    let Some(current_id) = alive.iter().position(|&a| a == current) else {
        target.0 = Some(alive[0]);
        return;
    };

    let len = alive.len();
    if keys.just_pressed(KeyCode::ArrowLeft) {
        target.0 = Some(alive[(current_id + len - 1) % len]);
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::Tab) {
        target.0 = Some(alive[(current_id + 1) % len]);
    }
}

fn update_target_indicator(
    target: Res<SelectedTarget>,
    menu: Res<SpellMenu>,
    player_q: Query<&Combatant, (With<Player>, Without<Enemy>)>,
    enemy_q: Query<&Combatant, (With<Enemy>, Without<Player>)>,
    mut indicator_q: Query<(&TargetIndicator, &mut Visibility, &mut Sprite)>,
) {
    let Ok(player) = player_q.single() else {return;};
    let selected_attack = player.attacks.get(menu.selected);
    let is_aoe = selected_attack.is_some_and(|attack| attack.target == AttackTarget::AllEnemies);

    let can_afford = selected_attack.is_some_and(|attack| player.mana >= attack.mp_cost);
    let base_color = selected_attack.map(|attack| attack.element.color()).unwrap_or(Color::srgb(1.0, 0.9, 0.35));

    let indicator_color = if can_afford {
        base_color
    } else {
        base_color.with_alpha(0.25)
    };

    for (indicator, mut visible, mut sprite) in indicator_q.iter_mut() {
        let enemy_alive = enemy_q.get(indicator.0).is_ok_and(|e| e.is_alive());
        let should_show = enemy_alive && (is_aoe || target.0 == Some(indicator.0));

        if should_show {
            sprite.color = indicator_color;
            *visible = Visibility::Visible
        } else {
            *visible = Visibility::Hidden
        }
    }
}

fn update_enemy_visuals(mut enemy_q: Query<(&Combatant, &mut Sprite), With<Enemy>>) {
    for (enemy, mut sprite) in &mut enemy_q {
        if !enemy.is_alive() {
            sprite.color = enemy.element.color().with_alpha(0.2);
        }
    }
}

fn check_battle_victory(
    mut run_state: ResMut<RunState>,
    mut next_phase: ResMut<NextState<BattlePhase>>,
    mut player_q: Query<&mut Combatant, (With<Player>, Without<Enemy>)>,
    enemy_q: Query<&Combatant, (With<Enemy>, Without<Player>)>,
) {
    let Ok(mut player) = player_q.single_mut() else {return;};
    if !player.is_alive() {
        next_phase.set(BattlePhase::Defeat);
        return;
    }
    if enemy_q.is_empty() {return;}

    if !enemy_q.iter().any(|e| e.is_alive()) {
        let mut beat_final_boss= false;

        for enemy in enemy_q.iter() {
            if enemy.is_boss{
                player.add_potions(1);
                if !run_state.defeated_bosses.contains(&enemy.name) {
                    run_state.defeated_bosses.push(enemy.name.clone());
                }
                if is_final_boss(enemy.name) {
                    beat_final_boss = true;
                }
            }
        }

        player.heal_percentage(VICTORY_HP_RECOVERY_PCT);
        player.restore_mana_percentage(VICTORY_MP_RECOVERY_PCT);
        run_state.saved_player = Some(player.clone());

        if beat_final_boss && !run_state.endless_mode {
            next_phase.set(BattlePhase::RunVictory);
        } else {
            if run_state.defeated_bosses.len() >= boss_count() {
                run_state.defeated_bosses.clear();
            }
            next_phase.set(BattlePhase::Reward);
        }
    }
}

fn enter_active_phase(mut next_phase: ResMut<NextState<BattlePhase>>) {
    next_phase.set(BattlePhase::Active);
}

fn reset_run_state( mut run_state: ResMut<RunState>, mut next_phase: ResMut<NextState<BattlePhase>>, ) {
    run_state.battle_number = 1;
    run_state.saved_player = None;
    run_state.pending_encounter = None;
    run_state.defeated_bosses.clear();
    run_state.endless_mode = false;
    next_phase.set(BattlePhase::Active);
}

fn handle_use_potion(
    keys: Res<ButtonInput<KeyCode>>,
    mut potion_cmds: MessageReader<UsePotionCommand>,
    mut player_q: Query<&mut Combatant, With<Player>>,
) {
    let clicked = potion_cmds.read().next().is_some();
    let hotkey = keys.just_pressed(KeyCode::KeyH);
    if !clicked && !hotkey {
        return;
    }

    let Ok(mut player) = player_q.single_mut() else {
        return;
    };

    player.use_potion(POTION_HEAL_PCT);
}