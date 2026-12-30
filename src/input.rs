use crate::display;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum ControlScheme {
    Solo,
    Player1,
    Player2,
}

#[derive(Clone, Copy, PartialEq)]
pub enum TouchAction {
    Jump,
    Attack,
    Special,
}

pub fn touch_enabled() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        return crate::web::touch_device();
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        cfg!(any(target_os = "android", target_os = "ios"))
            || touches()
                .iter()
                .any(|touch| !matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled))
    }
}

fn logical_touch_position(touch: &Touch) -> Vec2 {
    display::pointer_to_design(touch.position / screen_dpi_scale())
}

fn point_in_rect(point: Vec2, rect: Rect) -> bool {
    point.x >= rect.x
        && point.x <= rect.x + rect.w
        && point.y >= rect.y
        && point.y <= rect.y + rect.h
}

pub fn touch_pressed_in(rect: Rect) -> bool {
    touch_enabled()
        && touches().iter().any(|touch| {
            touch.phase == TouchPhase::Started && point_in_rect(logical_touch_position(touch), rect)
        })
}

pub fn touch_any_pressed() -> bool {
    touch_enabled() && touches().iter().any(|touch| touch.phase == TouchPhase::Started)
}

pub fn joystick_center(scheme: ControlScheme) -> Vec2 {
    match scheme {
        ControlScheme::Solo => vec2(120.0, 440.0),
        ControlScheme::Player1 => vec2(90.0, 440.0),
        ControlScheme::Player2 => vec2(710.0, 440.0),
    }
}

pub fn joystick_radius(scheme: ControlScheme) -> f32 {
    match scheme {
        ControlScheme::Solo => 70.0,
        ControlScheme::Player1 | ControlScheme::Player2 => 55.0,
    }
}

pub fn action_rect(scheme: ControlScheme, action: TouchAction) -> Rect {
    match (scheme, action) {
        (ControlScheme::Solo, TouchAction::Jump) => Rect::new(580.0, 340.0, 90.0, 54.0),
        (ControlScheme::Solo, TouchAction::Attack) => Rect::new(690.0, 430.0, 90.0, 54.0),
        (ControlScheme::Solo, TouchAction::Special) => Rect::new(580.0, 520.0, 90.0, 54.0),
        (ControlScheme::Player1, TouchAction::Jump) => Rect::new(180.0, 340.0, 76.0, 48.0),
        (ControlScheme::Player1, TouchAction::Attack) => Rect::new(180.0, 430.0, 76.0, 48.0),
        (ControlScheme::Player1, TouchAction::Special) => Rect::new(180.0, 520.0, 76.0, 48.0),
        (ControlScheme::Player2, TouchAction::Jump) => Rect::new(544.0, 340.0, 76.0, 48.0),
        (ControlScheme::Player2, TouchAction::Attack) => Rect::new(544.0, 430.0, 76.0, 48.0),
        (ControlScheme::Player2, TouchAction::Special) => Rect::new(544.0, 520.0, 76.0, 48.0),
    }
}

pub fn pause_rect() -> Rect {
    Rect::new(10.0, 560.0, 70.0, 30.0)
}

pub fn touch_joystick_vector(scheme: ControlScheme) -> Vec2 {
    if !touch_enabled() {
        return Vec2::ZERO;
    }
    let center = joystick_center(scheme);
    let radius = joystick_radius(scheme);
    for touch in touches() {
        if matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            continue;
        }
        let delta = logical_touch_position(&touch) - center;
        let distance = (delta.x * delta.x + delta.y * delta.y).sqrt();
        if distance <= radius * 1.6 {
            if distance > radius {
                return delta / distance * radius;
            }
            return delta;
        }
    }
    Vec2::ZERO
}

pub fn touch_move(scheme: ControlScheme) -> f32 {
    let vector = touch_joystick_vector(scheme);
    let x = (vector.x / joystick_radius(scheme)).clamp(-1.0, 1.0);
    if x.abs() < 0.15 { 0.0 } else { x }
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
    let touch_dir = touch_move(scheme);
    if touch_dir != 0.0 { touch_dir } else { dir }
}

pub fn jump_pressed(scheme: ControlScheme) -> bool {
    let keyboard = match scheme {
        ControlScheme::Solo => {
            is_key_pressed(KeyCode::W)
                || is_key_pressed(KeyCode::Up)
                || is_key_pressed(KeyCode::Space)
        }
        ControlScheme::Player1 => is_key_pressed(KeyCode::W),
        ControlScheme::Player2 => is_key_pressed(KeyCode::Up),
    };
    keyboard || touch_pressed_in(action_rect(scheme, TouchAction::Jump))
}

pub fn attack_pressed(scheme: ControlScheme) -> bool {
    let keyboard = match scheme {
        ControlScheme::Solo => {
            is_key_pressed(KeyCode::F)
                || is_key_pressed(KeyCode::J)
                || is_mouse_button_pressed(MouseButton::Left)
        }
        ControlScheme::Player1 => is_key_pressed(KeyCode::F),
        ControlScheme::Player2 => is_key_pressed(KeyCode::K),
    };
    keyboard || touch_pressed_in(action_rect(scheme, TouchAction::Attack))
}

pub fn special_pressed(scheme: ControlScheme) -> bool {
    let keyboard = match scheme {
        ControlScheme::Solo => {
            is_key_pressed(KeyCode::G) || is_mouse_button_pressed(MouseButton::Right)
        }
        ControlScheme::Player1 => is_key_pressed(KeyCode::G),
        ControlScheme::Player2 => is_key_pressed(KeyCode::L),
    };
    keyboard || touch_pressed_in(action_rect(scheme, TouchAction::Special))
}

pub fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
}
