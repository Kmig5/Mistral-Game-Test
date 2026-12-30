use crate::consts::{SCREEN_HEIGHT, SCREEN_WIDTH};
use macroquad::prelude::*;

fn metrics() -> (f32, f32, f32, f32) {
    let scale = (screen_width() / SCREEN_WIDTH)
        .min(screen_height() / SCREEN_HEIGHT)
        .max(0.001);
    let width = SCREEN_WIDTH * scale;
    let height = SCREEN_HEIGHT * scale;
    (
        (screen_width() - width) / 2.0,
        (screen_height() - height) / 2.0,
        width,
        height,
    )
}

pub fn set_design_camera() {
    let (offset_x, offset_y, width, height) = metrics();
    let camera = Camera2D {
        target: vec2(SCREEN_WIDTH / 2.0, SCREEN_HEIGHT / 2.0),
        zoom: vec2(2.0 / SCREEN_WIDTH, 2.0 / SCREEN_HEIGHT),
        offset: vec2(0.0, 0.0),
        rotation: 0.0,
        render_target: None,
        viewport: Some((
            offset_x as i32,
            offset_y as i32,
            (width as i32).max(1),
            (height as i32).max(1),
        )),
    };
    set_camera(&camera);
}

pub fn pointer_to_design(position: Vec2) -> Vec2 {
    let scale = (screen_width() / SCREEN_WIDTH)
        .min(screen_height() / SCREEN_HEIGHT)
        .max(0.001);
    let (offset_x, offset_y, _, _) = metrics();
    Vec2::new(
        (position.x - offset_x) / scale,
        (position.y - offset_y) / scale,
    )
}
