mod attack;
mod element;
mod combat;
mod combatant;
mod stat_bar;
mod spell_menu;
mod damage_popup;
mod main_menu;
mod pause_menu;
mod encounter;
mod victory_menu;
mod defeat_menu;
mod reward_menu;
mod battle_hud;
mod run_victory_menu;

use bevy::camera::ScalingMode;
use bevy::prelude::*;
use crate::combat::CombatPlugin;
use crate::main_menu::MainMenuPlugin;
use crate::pause_menu::PauseMenuPlugin;

#[derive(Default, States, Clone, Eq, PartialEq, Hash, Debug)]
pub enum GameState {
    #[default]
    Menu,
    Battle
}

#[derive(Default, SubStates, Clone, Eq, PartialEq, Hash, Debug)]
#[source(GameState = GameState::Battle)]
pub enum BattlePhase {
    #[default]
    Active,
    Paused,
    Reward,
    Victory,
    RunVictory,
    Defeat,
    Transition
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        .add_sub_state::<BattlePhase>()
        .add_systems(Startup, setup_camera)
        .add_plugins((MainMenuPlugin, CombatPlugin, PauseMenuPlugin))
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 1280.0,
                min_height: 720.0
            },
            ..OrthographicProjection::default_2d()
        })
    ));
}