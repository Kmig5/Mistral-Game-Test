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
    display::pointer_to_ui(touch.position / screen_dpi_scale())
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
    touch_enabled()
        && touches()
            .iter()
            .any(|touch| touch.phase == TouchPhase::Started)
}

pub fn joystick_radius(scheme: ControlScheme) -> f32 {
    let native_radius = match scheme {
        ControlScheme::Solo => 56.0,
        ControlScheme::Player1 | ControlScheme::Player2 => 48.0,
    };
    (native_radius / display::ui_scale()).max(36.0)
}

pub fn joystick_center(scheme: ControlScheme) -> Vec2 {
    let view = display::ui_size();
    let radius = joystick_radius(scheme);
    let margin = if scheme == ControlScheme::Solo {
        24.0
    } else {
        16.0
    };
    let y = view.y - margin - radius;
    match scheme {
        ControlScheme::Solo | ControlScheme::Player1 => vec2(margin + radius, y),
        ControlScheme::Player2 => vec2(view.x - margin - radius, y),
    }
}

fn action_size(scheme: ControlScheme) -> Vec2 {
    let native_width = if scheme == ControlScheme::Solo {
        64.0
    } else {
        56.0
    };
    vec2(
        native_width / display::ui_scale(),
        (48.0 / display::ui_scale()).max(44.0),
    )
}

fn action_row(action: TouchAction) -> usize {
    match action {
        TouchAction::Jump => 0,
        TouchAction::Attack => 1,
        TouchAction::Special => 2,
    }
}

pub fn action_rect(scheme: ControlScheme, action: TouchAction) -> Rect {
    let view = display::ui_size();
    let size = action_size(scheme);
    let gap = 12.0;
    let row = action_row(action) as f32;
    let total_height = size.y * 3.0 + gap * 2.0;
    let bottom_margin = if scheme == ControlScheme::Solo {
        24.0
    } else {
        16.0
    };

    if scheme != ControlScheme::Solo && view.x < 600.0 {
        let center = joystick_center(scheme);
        let radius = joystick_radius(scheme);
        let x = match scheme {
            ControlScheme::Player1 => view.x * 0.25 - size.x / 2.0,
            ControlScheme::Player2 => view.x * 0.75 - size.x / 2.0,
            ControlScheme::Solo => unreachable!(),
        };
        let y = center.y - radius - 12.0 - total_height + row * (size.y + gap);
        return Rect::new(x, y, size.x, size.y);
    }

    let x = match scheme {
        ControlScheme::Solo => view.x - bottom_margin - size.x,
        ControlScheme::Player1 => {
            let center = joystick_center(scheme);
            center.x + joystick_radius(scheme) + 12.0
        }
        ControlScheme::Player2 => {
            let center = joystick_center(scheme);
            center.x - joystick_radius(scheme) - 12.0 - size.x
        }
    };
    let y = view.y - bottom_margin - total_height + row * (size.y + gap);
    Rect::new(x, y, size.x, size.y)
}

pub fn pause_rect() -> Rect {
    let view = display::ui_size();
    let width = (80.0 / display::ui_scale()).max(60.0);
    let height = (44.0 / display::ui_scale()).max(36.0);
    Rect::new(view.x - width - 12.0, 12.0, width, height)
}

pub fn touch_joystick_vector(scheme: ControlScheme) -> Vec2 {
    if !touch_enabled() {
        return Vec2::ZERO;
    }
    let center = joystick_center(scheme);
    let radius = joystick_radius(scheme);
    let mut closest: Option<(f32, Vec2)> = None;
    for touch in touches() {
        if matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
            continue;
        }
        let position = logical_touch_position(&touch);
        let over_action = [TouchAction::Jump, TouchAction::Attack, TouchAction::Special]
            .iter()
            .any(|action| point_in_rect(position, action_rect(scheme, *action)));
        if over_action {
            continue;
        }
        let delta = position - center;
        let distance = (delta.x * delta.x + delta.y * delta.y).sqrt();
        if distance > radius * 1.5 {
            continue;
        }
        let vector = if distance > radius {
            delta / distance * radius
        } else {
            delta
        };
        if closest.map(|(best, _)| distance < best).unwrap_or(true) {
            closest = Some((distance, vector));
        }
    }
    closest.map(|(_, vector)| vector).unwrap_or(Vec2::ZERO)
}

pub fn touch_move(scheme: ControlScheme) -> f32 {
    let vector = touch_joystick_vector(scheme);
    let x = (vector.x / joystick_radius(scheme)).clamp(-1.0, 1.0);
    if x.abs() < 0.15 {
        0.0
    } else {
        x
    }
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
    if touch_dir != 0.0 {
        touch_dir
    } else {
        dir
    }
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
