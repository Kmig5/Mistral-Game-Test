use crate::consts::{
    JUMP_FORCE, SCREEN_HEIGHT, SCREEN_WIDTH, SUPER_JUMP_DURATION, SUPER_JUMP_MULT,
    SHAKE_DURATION,
};
use crate::entities::{Coin, Enemy, PowerUp, Spike};
use crate::input::confirm_pressed;
use crate::level::{levels, LevelDef, Platform};
use crate::particle::{draw_particles, spawn_burst, update_particles, Particle};
use crate::player::Player;
use crate::storage::{load_highscore, save_highscore};
use crate::ui;
use macroquad::audio::{play_sound, PlaySoundParams, Sound};
use macroquad::camera::{set_camera, set_default_camera, Camera2D};
use macroquad::prelude::*;

#[derive(PartialEq)]
pub enum Screen {
    Title,
    Playing,
    Paused,
    Dead,
    LevelWon,
    AllWon,
}

pub struct Game {
    pub screen: Screen,
    pub levels: Vec<LevelDef>,
    pub level_index: usize,
    level_width: f32,
    pub player: Player,
    platforms: Vec<Platform>,
    coins: Vec<Coin>,
    pub coins_collected: usize,
    pub total_coins: usize,
    enemies: Vec<Enemy>,
    spikes: Vec<Spike>,
    powerup: Option<PowerUp>,
    particles: Vec<Particle>,
    pub super_jump_frames: u32,
    level_frames: u32,
    total_frames: u32,
    pub best_time: Option<f32>,
    pub new_record: bool,
    goal_x: f32,
    goal_y: f32,
    camera: Camera2D,
    pub frames: u32,
}

impl Game {
    pub fn new() -> Self {
        let levels = levels();
        let mut game = Self {
            screen: Screen::Title,
            levels,
            level_index: 0,
            level_width: SCREEN_WIDTH,
            player: Player::new(50.0, 500.0),
            platforms: Vec::new(),
            coins: Vec::new(),
            coins_collected: 0,
            total_coins: 0,
            enemies: Vec::new(),
            spikes: Vec::new(),
            powerup: None,
            particles: Vec::new(),
            super_jump_frames: 0,
            level_frames: 0,
            total_frames: 0,
            best_time: load_highscore(),
            new_record: false,
            goal_x: 0.0,
            goal_y: 0.0,
            camera: {
                let mut cam =
                    Camera2D::from_display_rect(Rect::new(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT));
                cam.zoom.y = 2.0 / SCREEN_HEIGHT;
                cam
            },
            frames: 0,
        };
        game.load_level(0);
        game.screen = Screen::Title;
        game
    }

    fn load_level(&mut self, index: usize) {
        let def = &self.levels[index];
        self.level_index = index;
        self.level_width = def.width;
        self.player = Player::new(def.spawn.0, def.spawn.1);
        self.platforms = def.platforms.iter().map(Platform::from_def).collect();
        self.coins = def.coins.iter().map(|&(x, y)| Coin::new(x, y)).collect();
        self.coins_collected = 0;
        self.total_coins = self.coins.len();
        self.enemies = def
            .enemies
            .iter()
            .map(|&(x, y, min_x, max_x, vx)| Enemy::new(x, y, min_x, max_x, vx))
            .collect();
        self.spikes = def
            .spikes
            .iter()
            .map(|&(x, y, w)| Spike::new(x, y, w))
            .collect();
        self.powerup = def.powerup.map(|(x, y)| PowerUp::new(x, y));
        self.particles = Vec::new();
        self.super_jump_frames = 0;
        self.level_frames = 0;
        self.new_record = false;
        self.goal_x = def.goal.0;
        self.goal_y = def.goal.1;
        self.update_camera();
    }

    fn start_run(&mut self) {
        self.total_frames = 0;
        self.load_level(0);
        self.screen = Screen::Playing;
    }

    fn update_camera(&mut self) {
        let target_x = (self.player.x + self.player.width / 2.0).clamp(
            SCREEN_WIDTH / 2.0,
            (self.level_width - SCREEN_WIDTH / 2.0).max(SCREEN_WIDTH / 2.0),
        );
        self.camera.target = vec2(target_x, SCREEN_HEIGHT / 2.0);
    }

    pub fn level_time(&self) -> f32 {
        self.level_frames as f32 / 60.0
    }

    pub fn total_time(&self) -> f32 {
        self.total_frames as f32 / 60.0
    }

    pub fn update(&mut self, jump_sound: &Sound, coin_sound: &Sound) {
        self.frames += 1;

        match self.screen {
            Screen::Title => {
                if confirm_pressed() {
                    self.start_run();
                }
                return;
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::Escape) {
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::R) {
                    self.load_level(self.level_index);
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::M) {
                    self.screen = Screen::Title;
                }
                return;
            }
            Screen::Dead => {
                if is_key_pressed(KeyCode::R) || confirm_pressed() {
                    self.load_level(self.level_index);
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::M) {
                    self.screen = Screen::Title;
                }
                return;
            }
            Screen::LevelWon => {
                if is_key_pressed(KeyCode::N) || confirm_pressed() {
                    let next = self.level_index + 1;
                    self.load_level(next);
                    self.screen = Screen::Playing;
                }
                return;
            }
            Screen::AllWon => {
                if is_key_pressed(KeyCode::R) || confirm_pressed() {
                    self.screen = Screen::Title;
                }
                return;
            }
            Screen::Playing => {}
        }

        if is_key_pressed(KeyCode::Escape) {
            self.screen = Screen::Paused;
            return;
        }

        self.level_frames += 1;
        let time = self.frames as f32 / 60.0;

        for platform in &mut self.platforms {
            platform.update(time);
        }

        if self.player.on_ground {
            for platform in &self.platforms {
                let dx = platform.rect.x - platform.prev_pos.x;
                let dy = platform.rect.y - platform.prev_pos.y;
                if (dx != 0.0 || dy != 0.0) && platform.player_standing_on(&self.player) {
                    self.player.x += dx;
                    self.player.y += dy;
                }
            }
        }

        if self.super_jump_frames > 0 {
            self.super_jump_frames -= 1;
        }
        let jump_force = if self.super_jump_frames > 0 {
            JUMP_FORCE * SUPER_JUMP_MULT
        } else {
            JUMP_FORCE
        };

        let fell = self.player.update(
            &self.platforms,
            self.level_width,
            jump_force,
            &mut self.particles,
            jump_sound,
        );
        update_particles(&mut self.particles);
        self.update_camera();

        for enemy in &mut self.enemies {
            enemy.update();
        }

        if self.player.on_ground {
            for platform in &mut self.platforms {
                if platform.disappearing
                    && platform.shake == 0
                    && platform.gone == 0
                    && platform.player_standing_on(&self.player)
                {
                    platform.shake = SHAKE_DURATION;
                }
            }
        }

        for spike in &self.spikes {
            if spike.hits(&self.player) {
                self.die();
                return;
            }
        }

        for coin in &mut self.coins {
            if coin.update(&self.player) {
                self.coins_collected += 1;
                play_sound(coin_sound, PlaySoundParams::default());
                spawn_burst(
                    &mut self.particles,
                    coin.x + 10.0,
                    coin.y + 10.0,
                    YELLOW,
                    12,
                );
            }
        }

        if let Some(powerup) = &mut self.powerup {
            if powerup.update(&self.player) {
                self.super_jump_frames = SUPER_JUMP_DURATION;
                spawn_burst(
                    &mut self.particles,
                    powerup.x + 10.0,
                    powerup.y + 15.0,
                    PURPLE,
                    12,
                );
            }
        }

        if self.enemies.iter().any(|e| e.hits(&self.player)) || fell {
            self.die();
            return;
        }

        if self.player.x + self.player.width > self.goal_x
            && self.player.y < self.goal_y + 60.0
            && self.player.y + self.player.height > self.goal_y
        {
            self.total_frames += self.level_frames;
            if self.level_index + 1 < self.levels.len() {
                self.screen = Screen::LevelWon;
            } else {
                self.screen = Screen::AllWon;
                let total = self.total_time();
                self.new_record = match self.best_time {
                    Some(best) if total >= best => false,
                    _ => {
                        save_highscore(total);
                        self.best_time = Some(total);
                        true
                    }
                };
            }
        }
    }

    fn die(&mut self) {
        self.screen = Screen::Dead;
    }

    fn draw_world(&self) {
        set_camera(&self.camera);

        for platform in &self.platforms {
            platform.draw();
        }

        for spike in &self.spikes {
            spike.draw();
        }

        draw_line(self.goal_x, self.goal_y, self.goal_x, self.goal_y + 60.0, 3.0, BLACK);
        let flag_wave = ((self.frames as f32) * 0.1).sin() * 5.0;
        draw_triangle(
            Vec2::new(self.goal_x, self.goal_y),
            Vec2::new(self.goal_x + 30.0, self.goal_y + 10.0 + flag_wave),
            Vec2::new(self.goal_x, self.goal_y + 25.0),
            RED,
        );

        for coin in &self.coins {
            coin.draw();
        }
        if let Some(powerup) = &self.powerup {
            powerup.draw();
        }
        for enemy in &self.enemies {
            enemy.draw();
        }
        self.player.draw();
        draw_particles(&self.particles);

        set_default_camera();
    }

    pub fn draw(&self) {
        ui::draw_background(self.frames);
        if self.screen != Screen::Title {
            self.draw_world();
            ui::draw_hud(self);
            ui::draw_overlay(self);
        } else {
            ui::draw_title(self);
        }
    }
}
