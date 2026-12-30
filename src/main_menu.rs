use bevy::prelude::*;
use bevy::ui::Pressed;
use bevy::ui_widgets::{observe, Button, ButtonPlugin, Activate};
use crate::GameState;

const BUTTON_NORMAL: Color = Color::srgb(0.12, 0.12, 0.12);
const BUTTON_HOVER: Color = Color::srgb(0.24,0.24,0.24);
const BUTTON_PRESSED: Color = Color::srgb(0.48,0.48,0.48);

pub struct MainMenuPlugin;

#[derive(Component)]
struct MainMenuUi;
#[derive(Resource, Default)]
struct  MainMenu {
    selected: usize
}
#[derive(Component, Clone, Copy)]
enum MainMenuAction {
    Start,
    Quit
}

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<ButtonPlugin>() {
            app.add_plugins(ButtonPlugin);
        }

        app
            .init_resource::<MainMenu>()
            .add_systems(OnEnter(GameState::Menu), setup_main_menu)
            .add_systems(Update, (
                navigate_main_menu,
                update_main_menu_button_visuals
            ).run_if(in_state(GameState::Menu)))
            .add_systems(OnExit(GameState::Menu), cleanup_main_menu);
    }
}

impl MainMenuAction {
    const ALL: [MainMenuAction; 2] = [MainMenuAction::Start, MainMenuAction::Quit];

    fn index(self) -> usize {
        match self {
            MainMenuAction::Start => 0,
            MainMenuAction::Quit => 1
        }
    }

    fn label(self) -> &'static str {
        match self {
            MainMenuAction::Start => "Start",
            MainMenuAction::Quit => "Quit"
        }
    }

    fn trigger(
        self,
        next_game_state: &mut NextState<GameState>,
        exit: &mut MessageWriter<AppExit>,
    ) {
        match self {
            MainMenuAction::Start => next_game_state.set(GameState::Battle),
            MainMenuAction::Quit => {exit.write(AppExit::Success);}
        }
    }
}

fn setup_main_menu(mut commands: Commands, mut menu: ResMut<MainMenu>) {
    menu.selected = 0;
    commands.spawn((
        MainMenuUi,
        Node {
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
                row_gap: Val::Px(20.0),
                ..default()
            }
        )).with_children(|box_parent| {
            box_parent.spawn((
                Text::new("Aether Crucible"),
                TextFont {
                    font_size: FontSize::Px(36.0),
                    ..default()
                },
                TextColor(Color::WHITE),
                Node {
                    margin: UiRect::bottom(Val::Px(8.0)),
                    ..default()
                }
            ));

            for action in MainMenuAction::ALL {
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
                        move |_over: On<PointerOver>, mut menu: ResMut<MainMenu>| {
                            menu.selected = action.index()
                        }),
                    observe(
                        move |_activate: On<Activate>,
                              mut next_game_state: ResMut<NextState<GameState>>,
                              mut exit: MessageWriter<AppExit>| {
                            action.trigger(&mut next_game_state, &mut exit);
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

fn navigate_main_menu (
    keys: Res<ButtonInput<KeyCode>>,
    mut menu: ResMut<MainMenu>,
    mut next_game_state: ResMut<NextState<GameState>>,
    mut exit: MessageWriter<AppExit>,
) {
    let count = MainMenuAction::ALL.len();

    if keys.just_pressed(KeyCode::ArrowUp) {
        menu.selected = (menu.selected + count - 1) % count;
    } else if keys.just_pressed(KeyCode::ArrowDown) {
        menu.selected = (menu.selected + 1) % count;
    } else if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        MainMenuAction::ALL[menu.selected].trigger(&mut next_game_state, &mut exit);
    }
}

fn update_main_menu_button_visuals(
    menu: Res<MainMenu>,
    mut button_q: Query<(&MainMenuAction, Has<Pressed>, &mut BackgroundColor)>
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

fn cleanup_main_menu(mut commands: Commands, menu_q: Query<Entity, With<MainMenuUi>>) {
    for entity in menu_q.iter() {
        commands.entity(entity).despawn();
    }
}