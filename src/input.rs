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

#[derive(Clone, Copy, PartialEq)]
pub enum KeyBinding {
    A,
    D,
    W,
    S,
    Left,
    Right,
    Up,
    Down,
    Space,
    F,
    G,
    J,
    K,
    L,
    R,
    M,
    Escape,
}

impl KeyBinding {
    pub const ALL: [Self; 17] = [
        Self::A,
        Self::D,
        Self::W,
        Self::S,
        Self::Left,
        Self::Right,
        Self::Up,
        Self::Down,
        Self::Space,
        Self::F,
        Self::G,
        Self::J,
        Self::K,
        Self::L,
        Self::R,
        Self::M,
        Self::Escape,
    ];

    pub fn key_code(self) -> KeyCode {
        match self {
            Self::A => KeyCode::A,
            Self::D => KeyCode::D,
            Self::W => KeyCode::W,
            Self::S => KeyCode::S,
            Self::Left => KeyCode::Left,
            Self::Right => KeyCode::Right,
            Self::Up => KeyCode::Up,
            Self::Down => KeyCode::Down,
            Self::Space => KeyCode::Space,
            Self::F => KeyCode::F,
            Self::G => KeyCode::G,
            Self::J => KeyCode::J,
            Self::K => KeyCode::K,
            Self::L => KeyCode::L,
            Self::R => KeyCode::R,
            Self::M => KeyCode::M,
            Self::Escape => KeyCode::Escape,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::D => "D",
            Self::W => "W",
            Self::S => "S",
            Self::Left => "Gauche",
            Self::Right => "Droite",
            Self::Up => "Haut",
            Self::Down => "Bas",
            Self::Space => "Espace",
            Self::F => "F",
            Self::G => "G",
            Self::J => "J",
            Self::K => "K",
            Self::L => "L",
            Self::R => "R",
            Self::M => "M",
            Self::Escape => "Échap",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|binding| binding.name() == name)
    }

    pub fn next(self) -> Self {
        let index = Self::ALL
            .iter()
            .position(|binding| *binding == self)
            .unwrap_or(0);
        Self::ALL[(index + 1) % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ControlAction {
    Left,
    Right,
    Jump,
    Attack,
    Special,
}

impl ControlAction {
    pub const ALL: [Self; 5] = [
        Self::Left,
        Self::Right,
        Self::Jump,
        Self::Attack,
        Self::Special,
    ];
}

#[derive(Clone, Copy)]
pub struct ControlMap {
    pub left: KeyBinding,
    pub right: KeyBinding,
    pub jump: KeyBinding,
    pub attack: KeyBinding,
    pub special: KeyBinding,
}

impl Default for ControlMap {
    fn default() -> Self {
        Self {
            left: KeyBinding::A,
            right: KeyBinding::D,
            jump: KeyBinding::W,
            attack: KeyBinding::F,
            special: KeyBinding::G,
        }
    }
}

impl ControlMap {
    pub fn cycle(&mut self, action: ControlAction) {
        match action {
            ControlAction::Left => self.left = self.left.next(),
            ControlAction::Right => self.right = self.right.next(),
            ControlAction::Jump => self.jump = self.jump.next(),
            ControlAction::Attack => self.attack = self.attack.next(),
            ControlAction::Special => self.special = self.special.next(),
        }
    }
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

pub fn move_input(scheme: ControlScheme, controls: &ControlMap) -> f32 {
    let mut dir = 0.0;
    match scheme {
        ControlScheme::Solo => {
            if is_key_down(controls.right.key_code())
                || is_key_down(KeyCode::Right)
                || is_key_down(KeyCode::D)
            {
                dir += 1.0;
            }
            if is_key_down(controls.left.key_code())
                || is_key_down(KeyCode::Left)
                || is_key_down(KeyCode::Q)
                || is_key_down(KeyCode::A)
            {
                dir -= 1.0;
            }
        }
        ControlScheme::Player1 => {
            if is_key_down(controls.right.key_code()) {
                dir += 1.0;
            }
            if is_key_down(controls.left.key_code()) {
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

pub fn jump_pressed(scheme: ControlScheme, controls: &ControlMap) -> bool {
    let keyboard = match scheme {
        ControlScheme::Solo => {
            is_key_pressed(controls.jump.key_code())
                || is_key_pressed(KeyCode::Up)
                || is_key_pressed(KeyCode::Space)
        }
        ControlScheme::Player1 => is_key_pressed(controls.jump.key_code()),
        ControlScheme::Player2 => is_key_pressed(KeyCode::Up),
    };
    keyboard || touch_pressed_in(action_rect(scheme, TouchAction::Jump))
}

pub fn attack_pressed(scheme: ControlScheme, controls: &ControlMap) -> bool {
    let keyboard = match scheme {
        ControlScheme::Solo => {
            is_key_pressed(controls.attack.key_code())
                || is_key_pressed(KeyCode::J)
                || is_mouse_button_pressed(MouseButton::Left)
        }
        ControlScheme::Player1 => is_key_pressed(controls.attack.key_code()),
        ControlScheme::Player2 => is_key_pressed(KeyCode::K),
    };
    keyboard || touch_pressed_in(action_rect(scheme, TouchAction::Attack))
}

pub fn special_pressed(scheme: ControlScheme, controls: &ControlMap) -> bool {
    let keyboard = match scheme {
        ControlScheme::Solo => {
            is_key_pressed(controls.special.key_code())
                || is_mouse_button_pressed(MouseButton::Right)
        }
        ControlScheme::Player1 => is_key_pressed(controls.special.key_code()),
        ControlScheme::Player2 => is_key_pressed(KeyCode::L),
    };
    keyboard || touch_pressed_in(action_rect(scheme, TouchAction::Special))
}

pub fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
}
