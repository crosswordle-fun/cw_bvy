use crate::wordle::{CWGameState, Progress};
use bevy::{
    color::palettes::{css::*, tailwind::*},
    prelude::*,
};

pub fn wordle_plugin(app: &mut App) {
    app.insert_resource(CWGameState::new());
    app.add_systems(
        Update,
        (render_guesses, push_guess_tiles)
            .chain()
            .run_if(resource_changed::<CWGameState>),
    );
}

fn get_color_from_progress(progress: &Progress) -> (Color, Color) {
    match progress {
        Progress::Absent => (SLATE_400.into(), SLATE_600.into()),
        Progress::Present => (YELLOW_400.into(), YELLOW_600.into()),
        Progress::Correct => (GREEN_400.into(), GREEN_600.into()),
    }
}

#[derive(Component)]
struct GuessTile;

fn push_guess_tiles(mut query: Query<&mut Transform, With<GuessTile>>) {
    for mut t in query.iter_mut() {
        let face_wh = 128.;
        let gap_w = face_wh / 20.;
        let base_h = face_wh / 8.;

        t.translation.y += face_wh + gap_w + base_h;
    }
}

fn render_guesses(mut cmd: Commands, game_state: Res<CWGameState>) {
    let face_wh = 128.;
    let gap_w = face_wh / 20.;
    let base_h = face_wh / 8.;
    let base_y_diff = (face_wh + base_h) / 2.;
    let y_pos = -720. / 3.;

    let last_progress = game_state.wordle.curr_level.guess_progress.last();
    let last_letters = game_state.wordle.curr_level.guess_letter.last();

    match (last_letters, last_progress) {
        (Some(l_arr), Some(p_arr)) => {
            for (i, (l, p)) in l_arr.iter().zip(p_arr.iter()).enumerate() {
                let x_pos = i as f32 - 2.;
                let (face_c, base_c) = get_color_from_progress(p);
                let sprite_face = Sprite::from_color(face_c, Vec2::splat(face_wh));
                let transform = Transform::from_xyz(x_pos * (face_wh + gap_w), y_pos, 1.);
                let text_2d = Text2d::new(l.to_string());
                let text_color = TextColor(Color::from(BLACK));
                let font_size = face_wh / 2.;
                let text_size = TextFont::default().with_font_size(font_size);
                let guess_tile = GuessTile;

                cmd.spawn((
                    sprite_face,
                    transform,
                    text_2d,
                    text_color,
                    text_size,
                    guess_tile,
                ))
                .with_children(|child| {
                    let sprite_base = Sprite::from_color(base_c, Vec2::new(face_wh, base_h));
                    let transform = Transform::from_xyz(0., -base_y_diff, -1.);

                    child.spawn((sprite_base, transform));
                });
            }
        }
        _ => {}
    }
}

// fn create_wordle_input(mut cmd: Commands) {
//     let face_wh = 128.;
//     let gap_w = face_wh / 20.;
//     let base_h = face_wh / 8.;
//     let base_y_diff = (face_wh + base_h) / 2.;
//     let y_pos = -720. / 3.;

//     for i in -2..3 {
//         let tile_id = WordleInputTileId(i + 2);
//         let sprite_face = Sprite::from_color(WHITE, Vec2::splat(face_wh));
//         let transform = Transform::from_xyz(i as f32 * (face_wh + gap_w), y_pos, 0.);
//         let text_2d = Text2d::new("");
//         let text_color = TextColor(Color::from(BLACK));
//         let font_size = face_wh / 2.;
//         let text_size = TextFont::default().with_font_size(font_size);

//         cmd.spawn((
//             tile_id,
//             sprite_face,
//             transform,
//             text_2d,
//             text_color,
//             text_size,
//         ))
//         .with_children(|child| {
//             let sprite_base = Sprite::from_color(GRAY_500, Vec2::new(face_wh, base_h));
//             let transform = Transform::from_xyz(0., -base_y_diff, -1.);

//             child.spawn((sprite_base, transform));
//         });

//         let slot_sprite = Sprite::from_color(WHITE, Vec2::splat(face_wh));
//         let slot_transform = Transform::from_xyz(i as f32 * (face_wh + gap_w), y_pos - base_h, -2.);
//         cmd.spawn((slot_sprite, slot_transform));
//     }
// }
