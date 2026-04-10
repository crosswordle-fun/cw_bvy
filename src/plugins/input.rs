use crate::{
    plugins::states::GameState,
    wordle::{CWGameState, Progress},
};
use bevy::{
    color::palettes::{css::BLACK, tailwind::*},
    input::keyboard::KeyboardInput,
    prelude::*,
};

pub fn input_plugin(app: &mut App) {
    app.add_systems(Startup, create_wordle_input);
    app.insert_resource(WordleInput::default());
    app.insert_state(GameState::LevelInProgress);

    app.add_systems(
        Update,
        (update_letter.run_if(resource_changed::<WordleInput>),).chain(),
    );

    app.add_systems(
        Update,
        (insert_letter, delete_letter, submit_letters)
            .chain()
            .run_if(in_state(GameState::LevelInProgress)),
    );

    app.add_systems(
        Update,
        next_level.run_if(in_state(GameState::LevelComplete)),
    );
}

#[derive(Resource, Default)]
struct WordleInput([Option<char>; 5]);

fn insert_letter(
    mut wordle_input: ResMut<WordleInput>,
    mut keyboard_input: MessageReader<KeyboardInput>,
) {
    for key in keyboard_input.read() {
        let Some(smol_str) = key.text.as_ref() else {
            return;
        };

        for l in wordle_input.0.iter_mut() {
            let c = smol_str.chars().next().unwrap();
            if l.is_none() && c.is_ascii_alphabetic() {
                *l = Some(c.to_ascii_uppercase());
                return;
            }
        }
    }
}

fn delete_letter(mut wordle_input: ResMut<WordleInput>, button: Res<ButtonInput<KeyCode>>) {
    if button.just_pressed(KeyCode::Backspace) {
        for l in wordle_input.0.iter_mut().rev() {
            if l.is_some() {
                *l = None;
                return;
            }
        }
    }
}

fn submit_letters(
    mut wordle_input: ResMut<WordleInput>,
    mut game_state: ResMut<CWGameState>,
    mut next_state: ResMut<NextState<GameState>>,
    button: Res<ButtonInput<KeyCode>>,
) {
    if button.just_pressed(KeyCode::Enter) && wordle_input.0.iter().all(|l| l.is_some()) {
        let mut guess = ['1'; 5];
        for i in 0..5 {
            guess[i] = wordle_input.0[i].unwrap();
        }

        game_state.wordle_submit_guess(guess);
        println!("{:?}", game_state.wordle.curr_level.guess_letter);
        wordle_input.0 = [None; 5];
    }

    if game_state
        .wordle
        .curr_level
        .guess_progress
        .ends_with(&[[Progress::Correct; 5]])
    {
        next_state.set(GameState::LevelComplete);
    }
}

fn next_level(
    mut game_state: ResMut<CWGameState>,
    mut next_state: ResMut<NextState<GameState>>,
    button: Res<ButtonInput<KeyCode>>,
) {
    if button.just_pressed(KeyCode::Enter) {
        game_state.next_level();
        next_state.set(GameState::LevelInProgress);
    }
}

fn update_letter(
    mut query: Query<(&WordleInputTileId, &mut Text2d, &mut Visibility)>,
    wordle_input: Res<WordleInput>,
) {
    for (id, mut text_2d, mut vis) in query.iter_mut() {
        match wordle_input.0[id.0 as usize] {
            Some(c) => {
                text_2d.0 = c.to_ascii_uppercase().to_string();
                *vis = Visibility::Visible;
            }
            None => {
                text_2d.0 = String::new();
                *vis = Visibility::Hidden;
            }
        }
    }
}

#[derive(Debug, Component, PartialEq, Eq, PartialOrd, Ord)]
pub struct WordleInputTileId(i32);

fn create_wordle_input(mut cmd: Commands) {
    let face_wh = 128.;
    let gap_w = face_wh / 20.;
    let base_h = face_wh / 8.;
    let base_y_diff = (face_wh + base_h) / 2.;
    let y_pos = -720. / 3.;

    let face_c = SLATE_200;
    let base_c = SLATE_400;
    let text_c = BLACK;

    for i in -2..3 {
        let tile_id = WordleInputTileId(i + 2);
        let sprite_face = Sprite::from_color(face_c, Vec2::splat(face_wh));
        let transform = Transform::from_xyz(i as f32 * (face_wh + gap_w), y_pos, 0.);
        let text_2d = Text2d::new("");
        let text_color = TextColor(Color::from(text_c));
        let font_size = face_wh / 2.;
        let text_size = TextFont::default().with_font_size(font_size);

        cmd.spawn((
            tile_id,
            sprite_face,
            transform,
            text_2d,
            text_color,
            text_size,
        ))
        .with_children(|child| {
            let sprite_base = Sprite::from_color(base_c, Vec2::new(face_wh, base_h));
            let transform = Transform::from_xyz(0., -base_y_diff, -1.);

            child.spawn((sprite_base, transform));
        });

        let slot_sprite = Sprite::from_color(face_c, Vec2::splat(face_wh));
        let slot_transform = Transform::from_xyz(i as f32 * (face_wh + gap_w), y_pos - base_h, -2.);
        cmd.spawn((slot_sprite, slot_transform));
    }
}
