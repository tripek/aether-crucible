use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe, Activate, Button, ButtonPlugin};
use crate::{BattlePhase, GameState};
use crate::combat::{BattleEntity, RunState};

const BACKDROP: Color = Color::srgba(0.0, 0.0, 0.0, 0.65);
const PANEL_BORDER: Color = Color::srgb(0.32, 0.36, 0.40);
const PANEL_BG: Color = Color::srgb(0.04, 0.05, 0.06);
const CARD_NORMAL: Color = Color::srgb(0.10, 0.11, 0.13);
const CARD_HOVER: Color = Color::srgb(0.20, 0.24, 0.28);
const CARD_PRESSED: Color = Color::srgb(0.38, 0.44, 0.50);
const BADGE_BG: Color = Color::srgb(0.06, 0.07, 0.09);
const ACTIONS: [(RunVictoryCommand, &str, &str, Color); 3] = [
    (
        RunVictoryCommand::EnterEndless,
        "ENDLESS MODE",
        "Claim boss reward & keep fighting",
        Color::srgb(0.85, 0.45, 1.0),
    ),
    (
        RunVictoryCommand::PlayAgain,
        "PLAY AGAIN",
        "Start a fresh run from Battle 1",
        Color::srgb(0.35, 0.95, 0.55),
    ),
    (
        RunVictoryCommand::MainMenu,
        "END RUN",
        "Return to the title screen",
        Color::srgb(0.75, 0.80, 0.85),
    ),
];
pub struct RunVictoryMenuPlugin;

impl Plugin for RunVictoryMenuPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ButtonPlugin>() {
            app.add_plugins(ButtonPlugin);
        }

        app.init_resource::<RunVictoryMenu>()
            .add_message::<RunVictoryCommand>()
            .add_systems(OnEnter(BattlePhase::RunVictory), setup_run_victory_menu)
            .add_systems(Update, (
                navigate_run_victory_menu,
                update_run_victory_button_visuals,
                handle_run_victory_command
            ).chain().run_if(in_state(BattlePhase::RunVictory)))
            .add_systems(OnExit(BattlePhase::RunVictory), cleanup_run_victory_menu);
    }
}

#[derive(Resource, Default)]
struct RunVictoryMenu {
    selected: usize,
}
#[derive(Message, Clone, Copy)]
enum RunVictoryCommand {
    EnterEndless,
    PlayAgain,
    MainMenu
}
#[derive(Component)]
struct RunVictoryMenuUi;
#[derive(Component, Clone, Copy)]
struct RunVictoryButton {
    index: usize,
}

fn setup_run_victory_menu(
    mut commands: Commands,
    run_state: Res<RunState>,
    mut menu: ResMut<RunVictoryMenu>,
) {
    menu.selected = 0;

    let (hp_text, mp_text) = run_state.saved_player.as_ref().map(|p| {
        (
            format!("HP {}/{}", p.hp, p.max_hp),
            format!("MP {}/{}", p.mana, p.max_mana),
        )
    }).unwrap_or_else(|| ("HP -".to_string(), "MP -".to_string()));

    commands.spawn((
        BattleEntity,
        RunVictoryMenuUi,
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
                    Text::new("RUN COMPLETE".to_string()),
                    TextFont {
                        font_size: FontSize::Px(26.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0,0.85,0.30)),
                ));

                fr.spawn((
                    Text::new("ALL 5 BOSSES DEFEATED"),
                    TextFont {
                        font_size: FontSize::Px(16.0),
                        ..default()
                    },
                    TextColor(Color::srgb(0.75, 0.80, 0.85)),
                ));

                fr.spawn(
                    Node {
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        column_gap: Val::Px(10.0),
                        ..default()
                    }).with_children(|stats| {
                        for (label, color) in [
                        (
                            format!("BATTLE {}", run_state.battle_number),
                            Color::srgb(1.0, 0.9, 0.35),
                        ),
                        (hp_text, Color::srgb(0.35, 0.95, 0.55)),
                        (mp_text, Color::srgb(0.35, 0.78, 1.0)),
                    ] {
                        stats
                            .spawn((
                                BackgroundColor(BADGE_BG),
                                Node {
                                    padding: UiRect::axes(
                                        Val::Px(12.0),
                                        Val::Px(6.0),
                                    ),
                                    ..default()
                                },
                            ))
                            .with_children(|badge| {
                                badge.spawn((
                                    Text::new(label),
                                    TextFont {
                                        font_size: FontSize::Px(14.0),
                                        ..default()
                                    },
                                    TextColor(color),
                                ));
                            });
                        }
                    });
                    fr.spawn(
                        Node {
                            width: Val::Percent(100.0),
                            margin: UiRect::top(Val::Px(6.0)),
                            column_gap: Val::Px(14.0),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Stretch,
                            ..default()
                        }).with_children(|row| {
                            for (id, (action, title, desc, color)) in ACTIONS.into_iter().enumerate() {
                                row.spawn((
                                    Button,
                                    RunVictoryButton {index: id},
                                    BackgroundColor(CARD_NORMAL),
                                    Node {
                                        flex_grow: 1.0,
                                        flex_basis: Val::Px(0.0),
                                        max_width: Val::Px(250.0),
                                        min_height: Val::Px(130.0),
                                        padding: UiRect::all(Val::Px(14.0)),
                                        flex_direction: FlexDirection::Column,
                                        align_items: AlignItems::Center,
                                        justify_content: JustifyContent::Center,
                                        row_gap: Val::Px(10.0),
                                        ..default()
                                    },
                                    observe (move |_over: On<PointerOver>, mut menu: ResMut<RunVictoryMenu>| {
                                        menu.selected = id;
                                    }),
                                    observe (move |_activate: On<Activate>,
                                                   mut menu: ResMut<RunVictoryMenu>,
                                                   mut cmd: MessageWriter<RunVictoryCommand>| {
                                        menu.selected = id;
                                        cmd.write(action);
                                    }),
                                )).with_children(|card| {
                                    card.spawn((
                                        Text::new(title),
                                        TextFont {
                                            font_size: FontSize::Px(18.0),
                                            ..default()
                                        },
                                        TextColor(color),
                                        Pickable::IGNORE,
                                    ));

                                    card.spawn((
                                        BackgroundColor(color),
                                        Node {
                                            width: Val::Percent(100.0),
                                            height: Val::Px(1.5),
                                            ..default()
                                        },
                                        Pickable::IGNORE,
                                    ));

                                    card.spawn((
                                        Text::new(desc),
                                        TextFont {
                                            font_size: FontSize::Px(12.0),
                                            ..default()
                                        },
                                        TextColor(Color::srgb(0.82, 0.85, 0.90)),
                                        Pickable::IGNORE,
                                    ));
                                });
                            }
                        });
                });
            });
        });
}

fn cleanup_run_victory_menu(mut commands: Commands, q: Query<Entity, With<RunVictoryMenuUi>>) {
    for entity in q.iter() {
        commands.entity(entity).despawn();
    }
}

fn navigate_run_victory_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<RunVictoryMenu>,
    mut cmd: MessageWriter<RunVictoryCommand>
) {
    let count = ACTIONS.len();

    if keys.just_pressed(KeyCode::ArrowLeft) || keys.just_pressed(KeyCode::ArrowUp) {
        menu.selected = (menu.selected + count - 1) % count;
    } else if keys.just_pressed(KeyCode::ArrowRight) || keys.just_pressed(KeyCode::ArrowDown) {
        menu.selected = (menu.selected + 1) % count;
    } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        cmd.write(ACTIONS[menu.selected].0);
    }
}

fn update_run_victory_button_visuals(
    menu: Res<RunVictoryMenu>,
    mut card_q: Query<(&RunVictoryButton, Has<Pressed>, &mut BackgroundColor)>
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

fn handle_run_victory_command(
    mut cmds: MessageReader<RunVictoryCommand>,
    mut run_state: ResMut<RunState>,
    mut next_phase: ResMut<NextState<BattlePhase>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    let Some(cmd) = cmds.read().last().copied() else { return; };

    match cmd {
        RunVictoryCommand::EnterEndless => {
            run_state.endless_mode = true;
            run_state.defeated_bosses.clear();
            next_phase.set(BattlePhase::Reward);
        }
        RunVictoryCommand::PlayAgain => {
            run_state.battle_number = 1;
            run_state.saved_player = None;
            run_state.pending_encounter = None;
            run_state.defeated_bosses.clear();
            run_state.endless_mode = false;
            next_phase.set(BattlePhase::Transition);
        }
        RunVictoryCommand::MainMenu => {
            next_game_state.set(GameState::Menu);
        }
    }
}