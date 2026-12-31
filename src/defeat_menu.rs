use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe,Activate,Button, ButtonPlugin};
use crate::combat::RunState;
use crate::{BattlePhase, GameState};

const BUTTON_NORMAL: Color = Color::srgb(0.12, 0.12, 0.12);
const BUTTON_HOVER: Color = Color::srgb(0.24,0.24,0.24);
const BUTTON_PRESSED: Color = Color::srgb(0.48,0.48,0.48);

pub struct DefeatMenuPlugin;
#[derive(Resource, Default)]
struct DefeatMenu {
    selected: usize
}

#[derive(Component)]
struct DefeatMenuUi;

#[derive(Component, Clone, Copy)]
enum DefeatAction {
    PlayAgain,
    ReturnToTitle
}

impl Plugin for DefeatMenuPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ButtonPlugin>() {
            app.add_plugins(ButtonPlugin);
        }


        app.init_resource::<DefeatMenu>()
            .add_systems(OnEnter(BattlePhase::Defeat), spawn_defeat_menu)
            .add_systems(
                Update,
                (
                    handle_defeat_menu_input,
                    update_defeat_button_visuals,
                ).run_if(in_state(BattlePhase::Defeat)),
            )
            .add_systems(OnExit(BattlePhase::Defeat), despawn_defeat_menu);
    }
}

impl DefeatAction {
    const ALL: [DefeatAction; 2] = [DefeatAction::PlayAgain, DefeatAction::ReturnToTitle];

    fn index(self) -> usize {
        match self {
            DefeatAction::PlayAgain => 0,
            DefeatAction::ReturnToTitle => 1,
        }
    }

    fn label(self) -> &'static str {
        match self {
            DefeatAction::PlayAgain => "Play Again",
            DefeatAction::ReturnToTitle => "Return to Title",
        }
    }

    fn trigger(
        self,
        run_state: &mut RunState,
        next_phase: &mut NextState<BattlePhase>,
        next_game_state: &mut NextState<GameState>,
    ) {
        match self {
            DefeatAction::PlayAgain => {
                run_state.battle_number = 1;
                run_state.saved_player = None;
                run_state.pending_encounter = None;
                next_phase.set(BattlePhase::Transition);
            }
            DefeatAction::ReturnToTitle => next_game_state.set(GameState::Menu),
        }
    }
}

fn spawn_defeat_menu(mut commands: Commands, run_state: Res<RunState>, mut menu: ResMut<DefeatMenu>) {
    menu.selected = 0;

    commands.spawn((
        DefeatMenuUi,
        GlobalZIndex(10),
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0,0.65)),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        }
    )).with_children(|parent| {
        parent.spawn((
            BackgroundColor(Color::BLACK),
            Node {
                padding: UiRect::axes(Val::Px(48.0), Val::Px(36.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(16.0),
                ..default()
            }
        )).with_children(|box_parent| {
            box_parent.spawn((
                Text::new("DEFEAT"),
                TextFont {
                    font_size: FontSize::Px(32.0),
                    ..default()
                },
                TextColor(Color::srgb(1.0,0.9,0.25)),
                Node {
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                }
            ));

            box_parent.spawn((
                Text::new(format!("REACHED BATTLE {}", run_state.battle_number)),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(0.75,0.80,0.85)),
                Node {
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                }
            ));

            for action in DefeatAction::ALL {
                box_parent.spawn((
                    Button,
                    action,
                    BackgroundColor(BUTTON_NORMAL),
                    Node {
                        width: Val::Px(260.0),
                        height: Val::Px(48.0),
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    observe(
                        move |_over: On<PointerOver>, mut menu: ResMut<DefeatMenu>| {
                            menu.selected = action.index();
                        }
                    ),
                    observe(
                        move |_activate: On<Activate>,
                              mut run_state: ResMut<RunState>,
                              mut next_phase: ResMut<NextState<BattlePhase>>,
                              mut next_game_state: ResMut<NextState<GameState>>| {
                            action.trigger(&mut run_state, &mut next_phase, &mut next_game_state);
                        }),
                ))
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(action.label()),
                            TextFont {
                                font_size: FontSize::Px(20.0),
                                ..default()
                            },
                            TextColor::WHITE,
                            Pickable::IGNORE
                        ));
                    });
            }
        });
    });
}

fn handle_defeat_menu_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        next_game_state.set(GameState::Menu);
    }
}

fn update_defeat_button_visuals(
    menu: Res<DefeatMenu>,
    mut button_q: Query<(&DefeatAction, Has<Pressed>, &mut BackgroundColor)>,
) {
    for (action, pressed, mut bg) in button_q.iter_mut() {
        bg.0 = if pressed {
            BUTTON_PRESSED
        } else if action.index() == menu.selected {
            BUTTON_HOVER
        } else {
            BUTTON_NORMAL
        }
    }
}

fn despawn_defeat_menu(mut commands: Commands, menu_q: Query<Entity, With<DefeatMenuUi>> ) {
    for entity in menu_q.iter() {
        commands.entity(entity).despawn();
    }
}