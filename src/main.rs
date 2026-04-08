use bevy::prelude::*;
use cw_bvy::game_plugin;

fn main() {
    App::new().add_plugins(game_plugin).run();
}
