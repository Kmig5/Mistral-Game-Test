use macroquad::prelude::*;

pub fn move_input() -> f32 {
    let mut dir = 0.0;
    if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
        dir += 1.0;
    }
    if is_key_down(KeyCode::Left) || is_key_down(KeyCode::Q) || is_key_down(KeyCode::A) {
        dir -= 1.0;
    }
    dir
}

pub fn jump_pressed() -> bool {
    is_key_pressed(KeyCode::Space)
        || is_key_pressed(KeyCode::Up)
        || is_key_pressed(KeyCode::Z)
        || is_key_pressed(KeyCode::W)
}

pub fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
}
