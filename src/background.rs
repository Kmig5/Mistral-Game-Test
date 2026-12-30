use crate::consts::DESIGN_HEIGHT;
use crate::display;
use crate::sprites::CityBg;
use macroquad::prelude::*;

/// Teinte "nuit" (mode sombre) appliquée aux backgrounds.
const NIGHT_TINT: Color = Color::new(0.52, 0.57, 0.74, 1.0);
/// Haut de la route (bordure du trottoir).
pub const ROAD_TOP: f32 = 425.0;

pub struct CityBackground<'a> {
    pub city: &'a CityBg,
    pub stage_width: f32,
    pub repeats: usize,
}

impl<'a> CityBackground<'a> {
    pub fn new(city: &'a CityBg, stage_width: f32, repeats: usize) -> Self {
        Self {
            city,
            stage_width,
            repeats,
        }
    }

    pub fn draw(&self, cam_x: f32) {
        self.draw_far(cam_x);
        self.draw_road(cam_x);
    }

    /// Backdrop ville ajusté à la zone visible, sans débordement horizontal.
    fn draw_far(&self, cam_x: f32) {
        let tex = &self.city.far;
        let view_width = display::world_width();
        let tile_height = DESIGN_HEIGHT;
        let tile_width = tile_height * tex.width() / tex.height();
        let tile_y = DESIGN_HEIGHT - tile_height;
        let top = display::world_top();
        let screen_left = -cam_x + view_width / 2.0;

        if top < 0.0 {
            draw_texture_ex(
                tex,
                screen_left,
                top,
                NIGHT_TINT,
                DrawTextureParams {
                    dest_size: Some(Vec2::new(view_width, -top)),
                    source: Some(Rect::new(0.0, 0.0, tex.width(), tex.height() * 0.25)),
                    ..Default::default()
                },
            );
        }

        let first = ((cam_x - view_width / 2.0) / tile_width).floor() as i32 - 1;
        let last = ((cam_x + view_width / 2.0) / tile_width).ceil() as i32 + 1;
        let repeats = self.repeats.max(1) as i32;
        for index in first..=last {
            let x = index as f32 * tile_width - cam_x + view_width / 2.0;
            let pattern = index.rem_euclid(repeats);
            draw_texture_ex(
                tex,
                x,
                tile_y,
                NIGHT_TINT,
                DrawTextureParams {
                    dest_size: Some(Vec2::new(tile_width, tile_height)),
                    flip_x: pattern % 2 == 1,
                    ..Default::default()
                },
            );
        }
    }

    /// Route procédurale ancrée au monde (les pointillés défilent avec le joueur,
    /// aucun glissement des pieds).
    fn draw_road(&self, cam_x: f32) {
        let screen_left = -cam_x + display::world_width() / 2.0;
        let w = self.stage_width;
        let view_width = display::world_width();

        // Corps de la route : dégradé en bandes (asphalte sombre).
        let bands: [(f32, Color); 3] = [
            (ROAD_TOP, Color::new(0.17, 0.18, 0.22, 1.0)),
            (ROAD_TOP + 34.0, Color::new(0.13, 0.14, 0.18, 1.0)),
            (ROAD_TOP + 78.0, Color::new(0.09, 0.1, 0.14, 1.0)),
        ];
        for i in 0..bands.len() {
            let y = bands[i].0;
            let y2 = if i + 1 < bands.len() {
                bands[i + 1].0
            } else {
                DESIGN_HEIGHT
            };
            draw_rectangle(screen_left, y, w, y2 - y, bands[i].1);
        }

        // Bordure / trottoir (ligne claire en haut de la route).
        draw_rectangle(
            screen_left,
            ROAD_TOP - 7.0,
            w,
            7.0,
            Color::new(0.36, 0.37, 0.42, 1.0),
        );

        // Pointillés de chaussée, périodiques et ancrés au monde.
        let dash_w = 44.0;
        let period = 96.0;
        let k_start = ((cam_x - view_width) / period).floor() as i32 - 1;
        let k_end = ((cam_x + view_width * 2.0) / period).ceil() as i32 + 1;
        for k in k_start..=k_end {
            let wx = k as f32 * period;
            let sx = wx - cam_x + view_width / 2.0;
            if sx > -dash_w && sx < view_width {
                draw_rectangle(
                    sx,
                    ROAD_TOP + 50.0,
                    dash_w,
                    6.0,
                    Color::new(0.72, 0.72, 0.6, 0.85),
                );
            }
        }

        // Textures d'asphalte : petites taches sombres/claires (ancrées au monde).
        let period = 37.0;
        let k_start = ((cam_x - view_width) / period).floor() as i32 - 1;
        let k_end = ((cam_x + view_width * 2.0) / period).ceil() as i32 + 1;
        for k in k_start..=k_end {
            let wx = k as f32 * period + 11.0;
            let sx = wx - cam_x + view_width / 2.0;
            if sx > -8.0 && sx < view_width + 8.0 {
                let yy = ROAD_TOP + 20.0 + ((k * 53) % 90) as f32;
                let c = if k % 2 == 0 {
                    Color::new(0.22, 0.23, 0.27, 0.6)
                } else {
                    Color::new(0.06, 0.07, 0.1, 0.6)
                };
                draw_circle(sx, yy, 2.5, c);
            }
        }
    }
}
