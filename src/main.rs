mod attack;
mod element;
mod combat;
mod combatant;

use bevy::prelude::*;
use crate::combat::CombatPlugin;

fn main() {
    App::new().add_plugins(DefaultPlugins).add_plugins(CombatPlugin).run();
}
