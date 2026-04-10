pub mod config;
pub mod helpers;
pub mod plugins;
pub mod wordle;

use crate::plugins::{
    camera_movement::camera_movement_plugin, input::input_plugin, wordle::wordle_plugin,
    wordle_sync::wordle_sync_plugin,
};
use bevy::{color::palettes::tailwind::*, prelude::*};

pub fn game_plugin(app: &mut App) {
    app.add_plugins(DefaultPlugins);
    app.add_plugins(input_plugin);
    app.add_plugins(wordle_plugin);
    app.add_plugins(wordle_sync_plugin);
    app.add_plugins(camera_movement_plugin);

    app.add_systems(Startup, setup_2d);
}

fn setup_2d(mut cmd: Commands) {
    cmd.insert_resource(ClearColor(Color::from(SLATE_900)));
    cmd.spawn(Camera2d);
}
