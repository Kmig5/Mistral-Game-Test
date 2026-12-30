use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ControlScheme {
    Solo,
    Player1,
    Player2,
}

pub fn move_input(scheme: ControlScheme) -> f32 {
    let mut dir = 0.0;
    match scheme {
        ControlScheme::Solo => {
            if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
                dir += 1.0;
            }
            if is_key_down(KeyCode::Left) || is_key_down(KeyCode::Q) || is_key_down(KeyCode::A) {
                dir -= 1.0;
            }
        }
        ControlScheme::Player1 => {
            if is_key_down(KeyCode::D) {
                dir += 1.0;
            }
            if is_key_down(KeyCode::Q) || is_key_down(KeyCode::A) {
                dir -= 1.0;
            }
        }
        ControlScheme::Player2 => {
            if is_key_down(KeyCode::Right) {
                dir += 1.0;
            }
            if is_key_down(KeyCode::Left) {
                dir -= 1.0;
            }
        }
    }
    dir
}

pub fn jump_pressed(scheme: ControlScheme) -> bool {
    match scheme {
        ControlScheme::Solo => {
            is_key_pressed(KeyCode::W)
                || is_key_pressed(KeyCode::Up)
                || is_key_pressed(KeyCode::Space)
        }
        ControlScheme::Player1 => is_key_pressed(KeyCode::W),
        ControlScheme::Player2 => is_key_pressed(KeyCode::Up),
    }
}

pub fn attack_pressed(scheme: ControlScheme) -> bool {
    match scheme {
        ControlScheme::Solo => {
            is_key_pressed(KeyCode::F)
                || is_key_pressed(KeyCode::J)
                || is_mouse_button_pressed(MouseButton::Left)
        }
        ControlScheme::Player1 => is_key_pressed(KeyCode::F),
        ControlScheme::Player2 => is_key_pressed(KeyCode::K),
    }
}

pub fn special_pressed(scheme: ControlScheme) -> bool {
    match scheme {
        ControlScheme::Solo => {
            is_key_pressed(KeyCode::G) || is_mouse_button_pressed(MouseButton::Right)
        }
        ControlScheme::Player1 => is_key_pressed(KeyCode::G),
        ControlScheme::Player2 => is_key_pressed(KeyCode::L),
    }
}

pub fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
}
