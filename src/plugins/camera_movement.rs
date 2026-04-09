use bevy::prelude::*;

pub fn camera_movement_plugin(app: &mut App) {
    app.add_systems(Update, snap_camera_movement);
}

fn snap_camera_movement(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    let face_wh = 128.;
    let gap_w = face_wh / 20.;
    let mut delta = Vec3::ZERO;
    let step = face_wh + gap_w;

    if keyboard_input.just_pressed(KeyCode::ArrowUp) {
        delta.y += step;
    }
    if keyboard_input.just_pressed(KeyCode::ArrowDown) {
        delta.y -= step;
    }
    if keyboard_input.just_pressed(KeyCode::ArrowLeft) {
        delta.x -= step;
    }
    if keyboard_input.just_pressed(KeyCode::ArrowRight) {
        delta.x += step;
    }

    camera.translation += delta;
}
