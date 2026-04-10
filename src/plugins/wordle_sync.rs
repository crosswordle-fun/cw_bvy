use crate::{config::WORD_LENGTH, wordle::CWGameState};
use bevy::prelude::*;

pub fn wordle_sync_plugin(app: &mut App) {}

// first have a system that reads resource
// then this system spawns components on startup after resource loads.
// then have another system that syncs as resource changes
// add unique marker components for these components so bevy knows to render them
// another system that adds all render related components as it sees components

#[derive(Component)]
struct WordleGuessTile {
    level: u32,
    attempt: u32,
    position: u8,
}

fn spawn_guess_tiles(game_state: Res<CWGameState>, query: Query<&WordleGuessTile>) {
    let bevy_tiles = query.iter().len();
    let mut gs_tiles = 0;
    for prev_level in game_state.wordle.prev_levels.iter() {
        for prev_guess in prev_level.guess_letter.iter() {
            gs_tiles += prev_guess.len();
        }
    }
    for curr_guess in game_state.wordle.curr_level.guess_letter.iter() {
        gs_tiles += curr_guess.len();
    }

    if gs_tiles == bevy_tiles {
        return;
    }
}
