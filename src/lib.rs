pub mod config;
pub mod helpers;
pub mod wordle;
use bevy::prelude::*;

pub fn game_plugin(app: &mut App) {
    app.add_plugins(DefaultPlugins);
}
