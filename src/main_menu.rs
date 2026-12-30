use bevy::prelude::*;
use crate::GameState;

pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(GameState::Menu), setup_main_menu)
            .add_systems(Update, handle_menu_input.run_if(in_state(GameState::Menu)))
            .add_systems(OnExit(GameState::Menu), cleanup_main_menu);
    }
}

#[derive(Component)]
struct MainMenuUi;

fn setup_main_menu(mut commands: Commands) {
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
            ));

            box_parent.spawn((
                Text::new("Press [Enter] or [Space] to Start"),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::WHITE),
            ));
        });
    });
}

fn handle_menu_input (keys: Res<ButtonInput<KeyCode>>, mut next_state: ResMut<NextState<GameState>>) {
    if keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space) {
        next_state.set(GameState::Battle);
    }
}

fn cleanup_main_menu(mut commands: Commands, menu_q: Query<Entity, With<MainMenuUi>>) {
    for entity in menu_q.iter() {
        commands.entity(entity).despawn();
    }
}