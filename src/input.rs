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

#[derive(Clone, Copy, PartialEq)]
pub enum TouchDirection {
    Left,
    Right,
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

fn touch_down_in(rect: Rect) -> bool {
    touch_enabled()
        && touches().iter().any(|touch| {
            !matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled)
                && point_in_rect(logical_touch_position(touch), rect)
        })
}

pub fn touch_any_pressed() -> bool {
    touch_enabled()
        && touches()
            .iter()
            .any(|touch| touch.phase == TouchPhase::Started)
}

fn direction_size() -> Vec2 {
    vec2(
        64.0 / display::ui_scale(),
        (56.0 / display::ui_scale()).max(48.0),
    )
}

pub fn direction_rect(scheme: ControlScheme, direction: TouchDirection) -> Rect {
    let view = display::ui_size();
    let size = direction_size();
    let gap = 12.0;
    let margin = if scheme == ControlScheme::Solo {
        24.0
    } else {
        16.0
    };
    let group_width = size.x * 2.0 + gap;
    let x = match scheme {
        ControlScheme::Solo | ControlScheme::Player1 => margin,
        ControlScheme::Player2 => view.x - margin - group_width,
    };
    let y = view.y - margin - size.y;
    let offset = match direction {
        TouchDirection::Left => 0.0,
        TouchDirection::Right => size.x + gap,
    };
    Rect::new(x + offset, y, size.x, size.y)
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
        let direction = direction_rect(scheme, TouchDirection::Left);
        let x = match scheme {
            ControlScheme::Player1 => view.x * 0.25 - size.x / 2.0,
            ControlScheme::Player2 => view.x * 0.75 - size.x / 2.0,
            ControlScheme::Solo => unreachable!(),
        };
        let y = direction.y - 12.0 - total_height + row * (size.y + gap);
        return Rect::new(x, y, size.x, size.y);
    }

    let x = match scheme {
        ControlScheme::Solo => view.x - bottom_margin - size.x,
        ControlScheme::Player1 => {
            let right = direction_rect(scheme, TouchDirection::Right);
            right.x + right.w + 12.0
        }
        ControlScheme::Player2 => {
            let left = direction_rect(scheme, TouchDirection::Left);
            left.x - 12.0 - size.x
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

pub fn touch_move(scheme: ControlScheme) -> f32 {
    let left = touch_down_in(direction_rect(scheme, TouchDirection::Left));
    let right = touch_down_in(direction_rect(scheme, TouchDirection::Right));
    match (left, right) {
        (true, false) => -1.0,
        (false, true) => 1.0,
        _ => 0.0,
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
