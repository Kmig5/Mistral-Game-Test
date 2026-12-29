use crate::consts::{ACCEL, GRAVITY, MOVE_SPEED, SCREEN_HEIGHT};
use crate::input::{jump_pressed, move_input};
use crate::level::Platform;
use crate::particle::{spawn_burst, Particle};
use macroquad::audio::{play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub on_ground: bool,
    vx: f32,
    vy: f32,
    facing_right: bool,
    jumps_left: u8,
}

impl Player {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            width: 40.0,
            height: 50.0,
            vx: 0.0,
            vy: 0.0,
            on_ground: false,
            facing_right: true,
            jumps_left: 1,
        }
    }

    pub fn update(
        &mut self,
        platforms: &[Platform],
        level_width: f32,
        jump_force: f32,
        particles: &mut Vec<Particle>,
        jump_sound: &Sound,
    ) -> bool {
        let target_vx = move_input() * MOVE_SPEED;
        if target_vx > 0.0 {
            self.facing_right = true;
        } else if target_vx < 0.0 {
            self.facing_right = false;
        }
        self.vx += (target_vx - self.vx) * ACCEL;

        if jump_pressed() {
            if self.on_ground {
                self.vy = jump_force;
                self.on_ground = false;
                self.jumps_left = 1;
                play_sound(jump_sound, PlaySoundParams::default());
                spawn_burst(
                    particles,
                    self.x + self.width / 2.0,
                    self.y + self.height,
                    WHITE,
                    5,
                );
            } else if self.jumps_left > 0 {
                self.vy = jump_force * 0.9;
                self.jumps_left -= 1;
                play_sound(jump_sound, PlaySoundParams::default());
                spawn_burst(
                    particles,
                    self.x + self.width / 2.0,
                    self.y + self.height,
                    BLUE,
                    8,
                );
            }
        }

        self.vy += GRAVITY;
        self.x += self.vx;
        self.y += self.vy;

        if self.x < 0.0 {
            self.x = 0.0;
        }
        if self.x + self.width > level_width {
            self.x = level_width - self.width;
        }

        self.on_ground = false;
        for platform in platforms {
            if !platform.solid() {
                continue;
            }
            let rect = platform.rect;
            if self.intersects(&rect) {
                if self.vy > 0.0 && self.y + self.height - self.vy <= rect.y {
                    self.y = rect.y - self.height;
                    self.vy = 0.0;
                    self.on_ground = true;
                } else if self.vy < 0.0 {
                    self.y = rect.y + rect.h;
                    self.vy = 0.0;
                }
            }
        }
        if self.on_ground {
            self.jumps_left = 1;
        }

        self.y > SCREEN_HEIGHT + 100.0
    }

    fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.width > other.x
            && self.y < other.y + other.h
            && self.y + self.height > other.y
    }

    pub fn draw(&self) {
        let color = if self.facing_right { BLUE } else { PURPLE };
        draw_rectangle(self.x, self.y, self.width, self.height, color);
        let eye_x = if self.facing_right {
            self.x + self.width - 12.0
        } else {
            self.x + 6.0
        };
        draw_circle(eye_x, self.y + 12.0, 4.0, WHITE);
        draw_circle(eye_x + 2.0, self.y + 12.0, 2.0, BLACK);
    }
}
