use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe, Activate, Button, ButtonPlugin};
use crate::attack::{Attack, AttackTarget};
use crate::BattlePhase;
use crate::combat::{BattleEntity, RunState};
use crate::combatant::Combatant;
use crate::element::Element;
use crate::encounter::is_boss_battle;

const BACKDROP: Color = Color::srgba(0.0, 0.0, 0.0, 0.65);
const PANEL_BORDER: Color = Color::srgb(0.32, 0.36, 0.40);
const PANEL_BG: Color = Color::srgb(0.04, 0.05, 0.06);
const CARD_NORMAL: Color = Color::srgb(0.10, 0.11, 0.13);
const CARD_HOVER: Color = Color::srgb(0.20, 0.24, 0.28);
const CARD_PRESSED: Color = Color::srgb(0.38, 0.44, 0.50);
const BADGE_BG: Color = Color::srgb(0.06, 0.07, 0.09);
const REWARD_CHOICES: usize = 3;

pub struct RewardMenuPlugin;

impl Plugin for RewardMenuPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ButtonPlugin>() {
            app.add_plugins(ButtonPlugin);
        }

        app.init_resource::<RewardMenu>()
            .add_message::<SelectRewardCommand>()
            .add_systems(OnEnter(BattlePhase::Reward), setup_reward_menu)
            .add_systems(Update, (
                navigate_reward_menu,
                update_reward_card_visuals,
                handle_select_reward_command
            ).chain().run_if(in_state(BattlePhase::Reward)))
            .add_systems(OnExit(BattlePhase::Reward), cleanup_reward_menu);
    }
}
#[derive(Clone)]
enum Reward {
    MaxHp(i32),
    MaxMana(i32),
    ManaRegen(i32),
    AttackPower(i32),
    ElementBonus(Element, f32),
    Potion(u32),
    FullHeal,
    LearnSpell(Attack),
}

impl Reward {
    fn title(&self) -> String {
        match self {
            Reward::MaxHp(_) => "VITALITY".to_string(),
            Reward::MaxMana(_) => "MANA WELL".to_string(),
            Reward::ManaRegen(_) => "ARCANE FLOW".to_string(),
            Reward::AttackPower(_) => "SHARPEN".to_string(),
            Reward::ElementBonus(el, _) => format!("{} MASTERY", el.tag()),
            Reward::Potion(_) => "HEALTH POTION".to_string(),
            Reward::FullHeal => "SANCTUARY".to_string(),
            Reward::LearnSpell(atk) => atk.name.to_uppercase(),
        }
    }

    fn badge(&self) -> (&'static str, Color) {
        match self {
            Reward::MaxHp(_) | Reward::FullHeal => ("HP", Color::srgb(0.35, 0.95, 0.55)),
            Reward::MaxMana(_) | Reward::ManaRegen(_) => ("MP", Color::srgb(0.35, 0.78, 1.0)),
            Reward::AttackPower(_) => ("ATK", Color::srgb(1.0, 0.55, 0.35)),
            Reward::ElementBonus(el, _) => (el.tag(), el.color()),
            Reward::Potion(_) => ("POTION", Color::srgb(0.35, 0.95, 0.55)),
            Reward::LearnSpell(atk) => (atk.element.tag(), atk.element.color()),
        }
    }

    fn description(&self) -> String {
        match self {
            Reward::MaxHp(v) => format!("+{} Max HP", v),
            Reward::MaxMana(v) => format!("+{} Max MP", v),
            Reward::ManaRegen(v) => format!("+{} MP Regen", v),
            Reward::AttackPower(v) => format!("+{} Damage to all attacks", v),
            Reward::ElementBonus(el, pct) => format!("+{:.0}% {} Damage", pct * 100.0, el.tag()),
            Reward::Potion(n) => format!("+{} Health Potion{}", n, if *n > 1 { "s" } else { "" }),
            Reward::FullHeal => "Restore full HP & MP".to_string(),
            Reward::LearnSpell(atk) => format!("DMG {}  //  {} MP", atk.base_damage, atk.mp_cost),
        }
    }

    fn apply(&self, player: &mut Combatant) {
        match self {
            Reward::MaxHp(v) => {
                player.max_hp += v;
                player.heal(*v);
            }
            Reward::MaxMana(v) => {
                player.max_mana += v;
                player.gain_mana(*v);
            }
            Reward::ManaRegen(v) => {
                player.mana_regen += v;
            }
            Reward::AttackPower(v) => {
                player.add_flat_damage_bonus(*v);
            }
            Reward::ElementBonus(el, pct) => {
                player.add_element_bonus(*el, *pct);
            }
            Reward::Potion(n) => {
                player.add_potions(*n);
            }
            Reward::FullHeal => {
                player.heal(player.max_hp);
                player.gain_mana(player.max_mana);
            }
            Reward::LearnSpell(atk) => {
                if !player.attacks.iter().any(|a| a.name == atk.name) {
                    player.attacks.push(atk.clone());
                }
            }
        }
    }
}

#[derive(Clone)]
struct RewardTemplate {
    tier: usize,
    reward:Reward,
}

impl RewardTemplate {
    fn tier_color(&self) -> Color {
        match self.tier {
            1 => Color::srgb(0.65, 0.70, 0.75),
            2 => Color::srgb(0.35, 0.78, 1.0),
            _ => Color::srgb(1.0, 0.80, 0.25),
        }
    }}

#[derive(Resource, Default)]
struct RewardMenu {
    selected: usize,
    options: Vec<RewardTemplate>,
}
#[derive(Message, Clone, Copy)]
enum SelectRewardCommand {
    Pick(usize),
    Skip
}
#[derive(Component)]
struct RewardMenuUi;
#[derive(Component, Clone, Copy)]
struct RewardedCardButton {
    index: usize,
}

fn setup_reward_menu(
    mut commands: Commands,
    run_state: Res<RunState>,
    mut menu: ResMut<RewardMenu>,
) {
    menu.selected = 0;
    menu.options = generate_reward_options(run_state.saved_player.as_ref(), REWARD_CHOICES, run_state.battle_number);
    let skip_index = menu.options.len();

    commands.spawn((
        BattleEntity,
        RewardMenuUi,
        BackgroundColor(BACKDROP),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(0.0),
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        GlobalZIndex(10)
    )).with_children(|backdrop| {
        backdrop.spawn((
            BackgroundColor(PANEL_BORDER),
            Node {
                width: Val::Percent(68.0),
                max_width: Val::Px(820.0),
                padding: UiRect::all(Val::Px(2.0)),
                ..default()
            }
        )).with_children(|frame| {
            frame.spawn((
                BackgroundColor(PANEL_BG),
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::all(Val::Px(22.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(14.0),
                    ..default()
                }
            )).with_children(|fr| {
                fr.spawn((
                    Text::new("VICTORY"),
                    TextFont {
                        font_size: FontSize::Px(26.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.35,1.0,0.55)),
                ));

                fr.spawn((
                    Text::new("CHOOSE REWARD"),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.75,0.80,0.85)),
                ));

                fr.spawn(
                    Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(14.0),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Stretch,
                        ..default()
                    }
                ).with_children(|row| {
                    for (id, entry) in menu.options.iter().enumerate() {
                        let reward = &entry.reward;
                        let tier_color = entry.tier_color();
                        let (badge_label, badge_color) = reward.badge();

                        row.spawn((
                            Button,
                            RewardedCardButton {index: id},
                            BackgroundColor(CARD_NORMAL),
                            Node {
                                flex_grow: 1.0,
                                flex_basis: Val::Px(0.0),
                                max_width: Val::Px(260.0),
                                min_height: Val::Px(150.0),
                                padding: UiRect::all(Val::Px(14.0)),
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: Val::Px(10.0),
                                ..default()
                            },
                            observe(move |_over: On<PointerOver>, mut menu: ResMut<RewardMenu>| {
                                menu.selected = id;
                            }),
                            observe(move |_activate: On<Activate>, mut menu: ResMut<RewardMenu>, mut cmd: MessageWriter<SelectRewardCommand>| {
                                menu.selected = id;
                                cmd.write(SelectRewardCommand::Pick(id));
                            })
                        )).with_children(|card| {
                            card.spawn((
                                Text::new(reward.title()),
                                TextFont {
                                    font_size: FontSize::Px(18.0),
                                    ..default()
                                },
                                TextColor(tier_color),
                                Pickable::IGNORE,
                            ));

                            card.spawn((
                                BackgroundColor(PANEL_BORDER),
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Px(1.5),
                                    ..default()
                                },
                                Pickable::IGNORE,
                            ));

                            card.spawn((
                                BackgroundColor(BADGE_BG),
                                Node {
                                    padding: UiRect::axes(
                                        Val::Px(10.0),
                                        Val::Px(5.0)
                                    ),
                                    ..default()
                                },
                                Pickable::IGNORE
                            )).with_children(|badge| {
                                badge.spawn((
                                    Text::new(format!("[{}]", badge_label)),
                                    TextFont {
                                        font_size: FontSize::Px(15.0),
                                        ..default()
                                    },
                                    TextColor(badge_color),
                                    Pickable::IGNORE,
                                ));
                            });

                            card.spawn((
                                Text::new(reward.description()),
                                TextFont {
                                    font_size: FontSize::Px(15.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.85,0.88,0.92)),
                                Pickable::IGNORE,
                            ));
                        });
                    }
                });

                fr.spawn((
                    Button,
                    RewardedCardButton {index: skip_index},
                    BackgroundColor(CARD_NORMAL),
                    Node {
                        width: Val::Px(220.0),
                        height: Val::Px(44.0),
                        margin: UiRect::top(Val::Px(4.0)),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    observe(move |_over: On<PointerOver>, mut menu: ResMut<RewardMenu>| {
                        menu.selected = skip_index;
                    }),
                    observe(move |_activate: On<Activate>,
                                  mut menu: ResMut<RewardMenu>,
                                  mut cmd: MessageWriter<SelectRewardCommand>| {
                        menu.selected = skip_index;
                        cmd.write(SelectRewardCommand::Skip);
                    }),
                )).with_children(|btn| {
                    btn.spawn((
                        Text::new("SKIP"),
                        TextFont {
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.75, 0.80, 0.85)),
                        Pickable::IGNORE,
                    ));
                });
            });
        });
    });
}

fn cleanup_reward_menu(mut commands: Commands, q: Query<Entity, With<RewardMenuUi>>) {
    for entity in q.iter() {
        commands.entity(entity).despawn();
    }
}

fn navigate_reward_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<RewardMenu>,
    mut cmd: MessageWriter<SelectRewardCommand>
) {
    let skip_index = menu.options.len();
    let total = skip_index + 1;

    if keys.just_pressed(KeyCode::ArrowLeft)  {
        menu.selected = (menu.selected + total - 1) % total;
    } else if keys.just_pressed(KeyCode::ArrowRight)  {
        menu.selected = (menu.selected + 1) % total;
    } else if keys.just_pressed(KeyCode::ArrowUp)  {
        menu.selected = if menu.selected == skip_index { 0 } else { skip_index };
    } else if keys.just_pressed(KeyCode::ArrowDown)  {
        menu.selected = if menu.selected < skip_index { skip_index } else { 0 };
    } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        if menu.selected == skip_index{
            cmd.write(SelectRewardCommand::Skip);
        } else {
            cmd.write(SelectRewardCommand::Pick(menu.selected));
        }
    }
}

fn update_reward_card_visuals(
    menu: Res<RewardMenu>,
    mut card_q: Query<(&RewardedCardButton, Has<Pressed>, &mut BackgroundColor)>
) {
    for (card, pressed, mut bg) in card_q.iter_mut() {
        let is_selected = card.index == menu.selected;
        bg.0 = if pressed {
            CARD_PRESSED
        } else if is_selected {
            CARD_HOVER
        } else {
            CARD_NORMAL
        }
    }
}

fn handle_select_reward_command(
    menu: Res<RewardMenu>,
    mut cmds: MessageReader<SelectRewardCommand>,
    mut run_state: ResMut<RunState>,
    mut next_phase: ResMut<NextState<BattlePhase>>
) {
    let Some(cmd) = cmds.read().last().copied() else {return;};

    match cmd {
        SelectRewardCommand::Pick(id) => {
            let Some(reward) = menu.options.get(id) else { return; };
            if let Some(player) = run_state.saved_player.as_mut() {
                reward.reward.apply(player);
            }
        }
        SelectRewardCommand::Skip => {}
    }
    next_phase.set(BattlePhase::Victory);
}

fn reward_roster() -> Vec<RewardTemplate> {
    vec![
        RewardTemplate { tier: 1, reward: Reward::MaxHp(15) },
        RewardTemplate { tier: 1, reward: Reward::MaxMana(10) },
        RewardTemplate { tier: 1, reward: Reward::ManaRegen(1) },
        RewardTemplate { tier: 1, reward: Reward::AttackPower(2) },
        RewardTemplate { tier: 1, reward: Reward::Potion(1) },
        RewardTemplate { tier: 1, reward: Reward::ElementBonus(Element::Fire, 0.15) },
        RewardTemplate { tier: 1, reward: Reward::ElementBonus(Element::Ice, 0.15) },
        RewardTemplate { tier: 1, reward: Reward::ElementBonus(Element::Lightning, 0.15) },
        RewardTemplate { tier: 1, reward: Reward::ElementBonus(Element::Water, 0.15) },
        RewardTemplate { tier: 1, reward: Reward::ElementBonus(Element::Physical, 0.15) },
        RewardTemplate {
            tier: 1,
            reward: Reward::LearnSpell(Attack {
                name: "Frost Shard",
                element: Element::Ice,
                target: AttackTarget::Single,
                base_damage: 20,
                mp_cost: 12,
                mp_gain: 0,
            }),
        },
        RewardTemplate {
            tier: 1,
            reward: Reward::LearnSpell(Attack {
                name: "Spark Bolt",
                element: Element::Lightning,
                target: AttackTarget::Single,
                base_damage: 20,
                mp_cost: 12,
                mp_gain: 0,
            }),
        },
        RewardTemplate { tier: 2, reward: Reward::MaxHp(25) },
        RewardTemplate { tier: 2, reward: Reward::MaxMana(20) },
        RewardTemplate { tier: 2, reward: Reward::ManaRegen(2) },
        RewardTemplate { tier: 2, reward: Reward::AttackPower(4) },
        RewardTemplate { tier: 2, reward: Reward::Potion(2) },
        RewardTemplate { tier: 2, reward: Reward::FullHeal },
        RewardTemplate { tier: 2, reward: Reward::ElementBonus(Element::Fire, 0.25) },
        RewardTemplate { tier: 2, reward: Reward::ElementBonus(Element::Ice, 0.25) },
        RewardTemplate { tier: 2, reward: Reward::ElementBonus(Element::Lightning, 0.25) },
        RewardTemplate { tier: 2, reward: Reward::ElementBonus(Element::Water, 0.25) },
        RewardTemplate { tier: 2, reward: Reward::ElementBonus(Element::Physical, 0.25) },
        RewardTemplate {
            tier: 2,
            reward: Reward::LearnSpell(Attack {
                name: "Chain Bolt",
                element: Element::Lightning,
                target: AttackTarget::Single,
                base_damage: 28,
                mp_cost: 16,
                mp_gain: 0,
            }),
        },
        RewardTemplate {
            tier: 2,
            reward: Reward::LearnSpell(Attack {
                name: "Tidal Surge",
                element: Element::Water,
                target: AttackTarget::Single,
                base_damage: 30,
                mp_cost: 18,
                mp_gain: 0,
            }),
        },
        RewardTemplate { tier: 3, reward: Reward::MaxHp(40) },
        RewardTemplate { tier: 3, reward: Reward::MaxMana(30) },
        RewardTemplate { tier: 3, reward: Reward::ManaRegen(4) },
        RewardTemplate { tier: 3, reward: Reward::AttackPower(7) },
        RewardTemplate { tier: 3, reward: Reward::FullHeal },
        RewardTemplate { tier: 3, reward: Reward::ElementBonus(Element::Fire, 0.40) },
        RewardTemplate { tier: 3, reward: Reward::ElementBonus(Element::Ice, 0.40) },
        RewardTemplate { tier: 3, reward: Reward::ElementBonus(Element::Lightning, 0.40) },
        RewardTemplate { tier: 3, reward: Reward::ElementBonus(Element::Water, 0.40) },
        RewardTemplate { tier: 3, reward: Reward::ElementBonus(Element::Physical, 0.40) },
        RewardTemplate {
            tier: 3,
            reward: Reward::LearnSpell(Attack {
                name: "Inferno",
                element: Element::Fire,
                target: AttackTarget::Single,
                base_damage: 42,
                mp_cost: 24,
                mp_gain: 0,
            }),
        },
        RewardTemplate {
            tier: 3,
            reward: Reward::LearnSpell(Attack {
                name: "Blizzard",
                element: Element::Ice,
                target: AttackTarget::Single,
                base_damage: 40,
                mp_cost: 22,
                mp_gain: 0,
            }),
        },
    ]
}

fn generate_reward_options(player: Option<&Combatant>, count: usize, battle_number: usize) -> Vec<RewardTemplate> {
    let roster = reward_roster();
    let (min_tier, max_tier) = reward_tier_range(battle_number);

    let mut pool: Vec<RewardTemplate> = roster
        .iter()
        .filter(|e| e.tier >= min_tier && e.tier <= max_tier && is_available(e, player))
        .cloned()
        .collect();

    if pool.len() < count {
        pool = roster.into_iter().filter(|e| is_available(e, player)).collect();
    }

    let option_count = count.min(pool.len());
    let mut options = Vec::with_capacity(option_count);
    for _ in 0..option_count {
        let id = rand::random_range(0..pool.len());
        options.push(pool.swap_remove(id));
    }

    options
}

fn reward_tier_range(battle_number: usize) -> (usize, usize) {
    if is_boss_battle(battle_number) {
        return (3, 3);
    }

    match battle_number {
        1..=2 => (1, 1),
        3..=4 => (1, 2),
        5..=6 => (2, 2),
        7..=8 => (2, 3),
        _ => (3,3)
    }
}

fn is_available(template: &RewardTemplate, player: Option<&Combatant>) -> bool {
    match &template.reward {
        Reward::LearnSpell(spell) => {
            !player.is_some_and(|p| p.attacks.iter().any(|a| a.name == spell.name))
        }
        Reward::Potion(_) => player.is_some_and(|p| p.potions < p.max_potions),
        _ => true
    }
}