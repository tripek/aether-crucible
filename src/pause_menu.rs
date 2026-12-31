use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe,Activate,Button, ButtonPlugin};
use crate::{BattlePhase, GameState};

const BUTTON_NORMAL: Color = Color::srgb(0.12, 0.12, 0.12);
const BUTTON_HOVER: Color = Color::srgb(0.24,0.24,0.24);
const BUTTON_PRESSED: Color = Color::srgb(0.48,0.48,0.48);

pub struct PauseMenuPlugin;

#[derive(Resource, Default)]
struct PauseMenu {
    selected: usize,
}

#[derive(Component)]
struct PauseMenuUi;

#[derive(Component, Clone, Copy)]
enum PauseAction {
    Resume,
    ReturnToTitle,
}

impl Plugin for PauseMenuPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ButtonPlugin>() {
            app.add_plugins(ButtonPlugin);
        }


        app.init_resource::<PauseMenu>()
            .add_systems(
                Update,
                toggle_pause_menu.run_if(in_state(GameState::Battle)),
            )
            .add_systems(OnEnter(BattlePhase::Paused), spawn_pause_menu)
            .add_systems(
                Update,
                (
                    navigate_pause_menu,
                    update_pause_button_visuals,
                ).run_if(in_state(BattlePhase::Paused)),
            )
            .add_systems(OnExit(BattlePhase::Paused), despawn_pause_menu);
    }
}

impl PauseAction {
    const ALL: [PauseAction; 2] = [PauseAction::Resume, PauseAction::ReturnToTitle];

    fn index(self) -> usize {
        match self {
            PauseAction::Resume => 0,
            PauseAction::ReturnToTitle => 1,
        }
    }

    fn label(self) -> &'static str {
        match self {
            PauseAction::Resume => "Resume",
            PauseAction::ReturnToTitle => "Return to Title",
        }
    }

    fn trigger(
        self,
        next_phase: &mut NextState<BattlePhase>,
        next_game_state: &mut NextState<GameState>,
    ) {
        match self {
            PauseAction::Resume => next_phase.set(BattlePhase::Active),
            PauseAction::ReturnToTitle => next_game_state.set(GameState::Menu)
        }
    }
}

fn toggle_pause_menu (
    keys: Res<ButtonInput<KeyCode>>,
    phase: Option<Res<State<BattlePhase>>>,
    mut next_phase: Option<ResMut<NextState<BattlePhase>>>,
) {
    let (Some(phase), Some(mut next_phase)) = (phase, next_phase) else {return;};

    if keys.just_pressed(KeyCode::Escape) {
        match phase.get() {
            BattlePhase::Active => next_phase.set(BattlePhase::Paused),
            BattlePhase::Paused => next_phase.set(BattlePhase::Active),
            BattlePhase::Victory | BattlePhase::Transition | BattlePhase::Defeat => {}
        }
    }
}

fn spawn_pause_menu(mut commands: Commands, mut menu: ResMut<PauseMenu>) {
    menu.selected = 0;

    commands.spawn((
        PauseMenuUi,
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
                Text::new("Paused"),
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

            for action in PauseAction::ALL {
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
                        move |_over: On<PointerOver>, mut menu: ResMut<PauseMenu>| {
                            menu.selected = action.index()
                        }),
                    observe(
                        move |_activate: On<Activate>,
                              mut next_phase: ResMut<NextState<BattlePhase>>,
                              mut next_game_state: ResMut<NextState<GameState>>| {
                            action.trigger(&mut next_phase, &mut next_game_state);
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

fn navigate_pause_menu(
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<PauseMenu>,
    mut next_phase: ResMut<NextState<BattlePhase>>,
    mut next_game_state: ResMut<NextState<GameState>>,
) {
    let count = PauseAction::ALL.len();

    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.selected = (menu.selected + count - 1) % count;
    } else if keys.just_pressed(KeyCode::ArrowDown) {
        menu.selected = (menu.selected + 1) % count;
    } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        PauseAction::ALL[menu.selected].trigger(&mut next_phase, &mut next_game_state);
    }
}

fn update_pause_button_visuals(
    menu: Res<PauseMenu>,
    mut button_q: Query<(&PauseAction, Has<Pressed>, &mut BackgroundColor)>,
) {
    for (action, pressed, mut bg) in button_q.iter_mut() {
        bg.0 = if pressed {
            BUTTON_PRESSED
        } else if action.index() == menu.selected {
            BUTTON_HOVER
        } else {
            BUTTON_NORMAL
        };
    }
}

fn despawn_pause_menu(mut commands: Commands, menu_q: Query<Entity, With<PauseMenuUi>> ) {
    for entity in menu_q.iter() {
        commands.entity(entity).despawn();
    }
}