use crate::consts::{DESIGN_HEIGHT, DESIGN_WIDTH};
use macroquad::prelude::*;

pub struct WorldMetrics {
    pub scale: f32,
    pub width: f32,
    pub height: f32,
    pub target_y: f32,
}

fn world_metrics_for(window: Vec2) -> WorldMetrics {
    let scale = (window.x / DESIGN_WIDTH)
        .min(window.y / DESIGN_HEIGHT)
        .max(0.001);
    let width = window.x / scale;
    let height = window.y / scale;
    WorldMetrics {
        scale,
        width,
        height,
        target_y: DESIGN_HEIGHT - height / 2.0,
    }
}

fn world_metrics() -> WorldMetrics {
    world_metrics_for(vec2(screen_width(), screen_height()))
}

pub fn world_width() -> f32 {
    world_metrics().width
}

pub fn world_height() -> f32 {
    world_metrics().height
}

pub fn world_top() -> f32 {
    DESIGN_HEIGHT - world_height()
}

fn ui_scale_for(window: Vec2) -> f32 {
    world_metrics_for(window).scale.clamp(0.75, 1.5)
}

pub fn ui_scale() -> f32 {
    ui_scale_for(vec2(screen_width(), screen_height()))
}

pub fn ui_font_size(size: f32) -> f32 {
    (size * ui_scale()).max(12.0)
}

fn ui_size_for(window: Vec2) -> Vec2 {
    let scale = ui_scale_for(window);
    vec2(window.x / scale, window.y / scale)
}

pub fn ui_size() -> Vec2 {
    ui_size_for(vec2(screen_width(), screen_height()))
}

pub fn set_world_camera() {
    let metrics = world_metrics();
    let camera = Camera2D {
        target: vec2(metrics.width / 2.0, metrics.target_y),
        zoom: vec2(2.0 / metrics.width, 2.0 / metrics.height),
        offset: vec2(0.0, 0.0),
        rotation: 0.0,
        render_target: None,
        viewport: None,
    };
    set_camera(&camera);
}

pub fn set_ui_camera() {
    let width = screen_width().max(0.001);
    let height = screen_height().max(0.001);
    let camera = Camera2D {
        target: vec2(width / 2.0, height / 2.0),
        zoom: vec2(2.0 / width, 2.0 / height),
        offset: vec2(0.0, 0.0),
        rotation: 0.0,
        render_target: None,
        viewport: None,
    };
    set_camera(&camera);
}

pub fn pointer_to_ui(position: Vec2) -> Vec2 {
    position / ui_scale()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landscape_world_fills_the_window_without_changing_scale() {
        let metrics = world_metrics_for(vec2(1600.0, 900.0));
        assert!((metrics.scale - 1.5).abs() < 0.001);
        assert!((metrics.width - 1066.666).abs() < 0.01);
        assert!((metrics.height - 600.0).abs() < 0.001);
        assert!((metrics.target_y - 300.0).abs() < 0.001);
    }

    #[test]
    fn portrait_world_extends_above_the_game_plane() {
        let metrics = world_metrics_for(vec2(400.0, 800.0));
        assert!((metrics.scale - 0.5).abs() < 0.001);
        assert!((metrics.width - 800.0).abs() < 0.001);
        assert!((metrics.height - 1600.0).abs() < 0.001);
        assert!((metrics.target_y + 200.0).abs() < 0.001);
    }

    #[test]
    fn ui_scale_keeps_text_readable_on_small_screens() {
        assert!((ui_scale_for(vec2(400.0, 800.0)) - 0.75).abs() < 0.001);
        assert!((ui_scale_for(vec2(1600.0, 900.0)) - 1.5).abs() < 0.001);
    }
}
