use bevy::prelude::*;

#[derive(Debug, States, PartialEq, Eq, Clone, Hash)]
pub enum GameState {
    LevelInProgress,
    LevelComplete,
}
