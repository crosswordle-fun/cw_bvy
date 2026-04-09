use bevy::{
    color::palettes::{
        css::{BLACK, WHITE},
        tailwind::GRAY_500,
    },
    input::keyboard::KeyboardInput,
    prelude::*,
};

pub fn input_plugin(app: &mut App) {
    app.add_systems(Startup, create_wordle_input);

    app.add_systems(
        Update,
        (
            toggle_visibility,
            update_letter,
            delete_letter,
            insert_letter,
        )
            .chain(),
    );
}

#[derive(Debug, Component, PartialEq, Eq, PartialOrd, Ord)]
pub struct WordleInputTileId(i32);
#[derive(Component)]
pub struct WordleInputTileLetter(pub Option<char>);

fn create_wordle_input(mut cmd: Commands) {
    let face_wh = 128.;
    let gap_w = face_wh / 20.;
    let base_h = face_wh / 8.;
    let base_y_diff = (face_wh + base_h) / 2.;
    let y_pos = -720. / 3.;

    for i in -2..3 {
        let tile_id = WordleInputTileId(i + 2);
        let tile_letter = WordleInputTileLetter(None);
        let sprite_face = Sprite::from_color(WHITE, Vec2::splat(face_wh));
        let transform = Transform::from_xyz(i as f32 * (face_wh + gap_w), y_pos, 0.);
        let text_2d = Text2d::new("");
        let text_color = TextColor(Color::from(BLACK));
        let font_size = face_wh / 2.;
        let text_size = TextFont::default().with_font_size(font_size);
        let visibility = Visibility::Hidden;

        cmd.spawn((
            tile_id,
            tile_letter,
            sprite_face,
            transform,
            visibility,
            text_2d,
            text_color,
            text_size,
        ))
        .with_children(|child| {
            let sprite_base = Sprite::from_color(GRAY_500, Vec2::new(face_wh, base_h));
            let transform = Transform::from_xyz(0., -base_y_diff, -1.);

            child.spawn((sprite_base, transform));
        });
    }
}

fn insert_letter(
    mut query: Query<(&WordleInputTileId, &mut WordleInputTileLetter)>,
    mut input: MessageReader<KeyboardInput>,
) {
    for key in input.read() {
        let letter_option = key.text.as_ref();
        let Some(smol_str) = letter_option else {
            return;
        };

        if !smol_str.is_ascii() {
            return;
        }

        for (_, mut letter) in query.iter_mut().sort::<&WordleInputTileId>() {
            if letter.0.is_none() {
                letter.0 = smol_str.chars().next();
                return;
            }
        }
    }
}

fn delete_letter(
    mut query: Query<(&WordleInputTileId, &mut WordleInputTileLetter)>,
    button: Res<ButtonInput<KeyCode>>,
) {
    if button.just_pressed(KeyCode::Backspace) {
        for (_, mut letter) in query.iter_mut().sort::<&WordleInputTileId>().rev() {
            if letter.0.is_some() {
                letter.0 = None;
                return;
            }
        }
    }
}

fn update_letter(mut query: Query<(&WordleInputTileId, &WordleInputTileLetter, &mut Text2d)>) {
    for (_, letter, mut text_2d) in query.iter_mut() {
        match letter.0 {
            Some(c) => {
                text_2d.0 = c.to_ascii_uppercase().to_string();
            }
            None => {
                text_2d.0 = "tf".to_string();
            }
        }
    }
}

fn toggle_visibility(mut query: Query<(&WordleInputTileLetter, &mut Visibility)>) {
    for (letter, mut vis) in query.iter_mut() {
        match letter.0 {
            Some(_) => {
                *vis = Visibility::Visible;
            }
            None => {
                *vis = Visibility::Hidden;
            }
        }
    }
}
