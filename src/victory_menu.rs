use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe, Activate, Button, ButtonPlugin};
use crate::BattlePhase;
use crate::combat::{BattleEntity, RunState};
use crate::encounter::{generate_encounter_options, EncounterOption, is_boss_battle, is_final_boss_upcoming};

const BACKDROP: Color = Color::srgba(0.0, 0.0, 0.0, 0.65);
const PANEL_BORDER: Color = Color::srgb(0.32, 0.36, 0.40);
const PANEL_BG: Color = Color::srgb(0.04, 0.05, 0.06);
const CARD_NORMAL: Color = Color::srgb(0.10, 0.11, 0.13);
const CARD_HOVER: Color = Color::srgb(0.20, 0.24, 0.28);
const CARD_PRESSED: Color = Color::srgb(0.38, 0.44, 0.50);
const BADGE_BG: Color = Color::srgb(0.06, 0.07, 0.09);

pub struct VictoryMenuPlugin;

impl Plugin for VictoryMenuPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ButtonPlugin>() {
            app.add_plugins(ButtonPlugin);
        }

        app.init_resource::<VictoryMenu>()
            .add_message::<NextBattleCommand>()
            .add_systems(OnEnter(BattlePhase::Victory), setup_victory_menu)
            .add_systems(Update, (
                navigate_victory_menu,
                update_victory_card_visuals,
                handle_next_battle_command
            ).chain().run_if(in_state(BattlePhase::Victory)))
            .add_systems(OnExit(BattlePhase::Victory), cleanup_victory_menu);
    }
}

#[derive(Resource, Default)]
struct VictoryMenu {
    selected: usize,
    options: Vec<EncounterOption>,
}
#[derive(Message, Clone, Copy)]
struct NextBattleCommand(usize);
#[derive(Component)]
struct VictoryMenuUi;
#[derive(Component, Clone, Copy)]
struct EncounterCardButton {
    index: usize,
}

fn setup_victory_menu(
    mut commands: Commands,
    run_state: Res<RunState>,
    mut menu: ResMut<VictoryMenu>,
) {
    let next_battle = run_state.battle_number + 1;
    let boss_next = is_boss_battle(next_battle);
    let final_boss_next = is_final_boss_upcoming(next_battle, &run_state.defeated_bosses, run_state.endless_mode);
    menu.selected = 0;
    menu.options = generate_encounter_options(next_battle, &run_state.defeated_bosses, run_state.endless_mode);

    commands.spawn((
        BattleEntity,
        VictoryMenuUi,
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
                                Text::new("VICTORY".to_string()),
                                TextFont {
                                    font_size: FontSize::Px(26.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.35,1.0,0.55)),
                            ));
                                let subtitle = if final_boss_next {
                                    "FINAL BOSS APPROACHING"
                                } else if boss_next {
                                    "BOSS APPROACHING"
                                } else {
                                    "CHOOSE BATTLE"
                                };
                            fr.spawn((
                                Text::new(subtitle),
                                TextFont {
                                    font_size: FontSize::Px(16.0),
                                    ..default()
                                },
                                TextColor(if boss_next {Color::srgb(0.95, 0.35, 0.35)} else {Color::srgb(0.75,0.80,0.85)}),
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
                                for (id, option) in menu.options.iter().enumerate() {
                                    let elements = option.unique_elements();

                                    row.spawn((
                                        Button,
                                        EncounterCardButton {index: id},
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
                                        observe(move |_over: On<PointerOver>, mut menu: ResMut<VictoryMenu>| {
                                            menu.selected = id;
                                        }),
                                        observe(move |_activate: On<Activate>, mut menu: ResMut<VictoryMenu>, mut cmd: MessageWriter<NextBattleCommand>| {
                                            menu.selected = id;
                                            cmd.write(NextBattleCommand(id));
                                        })
                                    )).with_children(|card| {

                                        let card_title = option
                                            .boss_name()
                                            .map(|name| name.to_uppercase())
                                            .unwrap_or_else(|| format!("OPTION {}", id + 1));

                                        let title_color = if option.boss_name().is_some() {
                                            Color::srgb(0.95, 0.35, 0.35)
                                        } else {
                                            Color::srgb(1.0, 0.9, 0.35)
                                        };

                                        card.spawn((
                                            Text::new(card_title),
                                            TextFont {
                                                font_size: FontSize::Px(18.0),
                                                ..default()
                                            },
                                            TextColor(title_color),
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
                                            Text::new("ELEMENTS"),
                                            TextFont {
                                                font_size: FontSize::Px(12.0),
                                                ..default()
                                            },
                                            TextColor(Color::srgb(0.55,0.60,0.65)),
                                            Pickable::IGNORE,
                                        ));

                                        card.spawn((
                                            Node {
                                                width: Val::Percent(100.0),
                                                flex_wrap: FlexWrap::Wrap,
                                                justify_content: JustifyContent::Center,
                                                column_gap: Val::Px(8.0),
                                                row_gap: Val::Px(8.0),
                                                ..default()
                                            },
                                            Pickable::IGNORE,
                                        )).with_children(|badges| {
                                            for element in elements {
                                                badges.spawn((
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
                                                        Text::new(format!("[{}]", element.tag())),
                                                        TextFont {
                                                            font_size: FontSize::Px(15.0),
                                                            ..default()
                                                        },
                                                        TextColor(element.color()),
                                                        Pickable::IGNORE,
                                                    ));
                                                });
                                            }
                                        });
                                    });
                                }
                            });
                        });


                });
        });
}

fn cleanup_victory_menu(mut commands: Commands, q: Query<Entity, With<VictoryMenuUi>>) {
    for entity in q.iter() {
        commands.entity(entity).despawn();
    }
}

fn navigate_victory_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<VictoryMenu>,
    mut cmd: MessageWriter<NextBattleCommand>
) {
    let count = menu.options.len();
    if count == 0 {return;}

    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::ArrowUp) {
        menu.selected = (menu.selected + count - 1) % count;
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::ArrowDown) {
        menu.selected = (menu.selected + 1) % count;
    } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        cmd.write(NextBattleCommand(menu.selected));
    }
}

fn update_victory_card_visuals(
    menu: Res<VictoryMenu>,
    mut card_q: Query<(&EncounterCardButton, Has<Pressed>, &mut BackgroundColor)>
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

fn handle_next_battle_command(
    menu: Res<VictoryMenu>,
    mut cmds: MessageReader<NextBattleCommand>,
    mut run_state: ResMut<RunState>,
    mut next_phase: ResMut<NextState<BattlePhase>>
) {
    let Some(NextBattleCommand(id)) = cmds.read().last().copied() else { return; };
    let Some(option) = menu.options.get(id) else { return; };

    run_state.battle_number += 1;
    run_state.pending_encounter = Some(option.enemies.clone());
    next_phase.set(BattlePhase::Transition);
}