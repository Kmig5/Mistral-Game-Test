use crate::background::CityBackground;
use crate::boss::Boss;
use crate::consts::*;
use crate::entities::{Monster, Pickup, Projectile};
use crate::input::{confirm_pressed, ControlScheme};
use crate::particle::{draw_particles, spawn_burst, update_particles, Particle};
use crate::player::Player;
use crate::stage::{stages, StageDef};
use crate::storage::{load_highscore, save_highscore};
use crate::story::{self, Cinematic, Page};
use crate::sprites::Sprites;
use crate::ui;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(PartialEq, Clone, Copy)]
pub enum Screen {
    Title,
    Cinematic,
    Playing,
    Paused,
    Dead,
}

#[derive(Clone, Copy)]
pub enum AfterCinematic {
    StartStage(usize),
    Play,
    NextStage,
    Title,
}

pub struct Game {
    pub screen: Screen,
    pub stages: Vec<StageDef>,
    pub stage_index: usize,
    pub players: Vec<Player>,
    pub coop: bool,
    pub monsters: Vec<Monster>,
    pub projectiles: Vec<Projectile>,
    pub sword_projectiles: Vec<Projectile>,
    pub pickups: Vec<Pickup>,
    pub boss: Option<Boss>,
    pub particles: Vec<Particle>,
    pub cam_x: f32,
    pub frames: u32,
    pub stage_frames: u32,
    pub total_frames: u32,
    pub best_time: Option<f32>,
    pub new_record: bool,
    pub sprites: Sprites,
    pub cinematic: Option<Cinematic>,
    after_cinematic: AfterCinematic,
    waves_spawned: Vec<bool>,
    boss_spawned: bool,
    boss_death_timer: u32,
    shake: u32,
}

impl Game {
    pub fn new(sprites: Sprites) -> Self {
        let mut game = Self {
            screen: Screen::Title,
            stages: stages(),
            stage_index: 0,
            players: Vec::new(),
            coop: false,
            monsters: Vec::new(),
            projectiles: Vec::new(),
            sword_projectiles: Vec::new(),
            pickups: Vec::new(),
            boss: None,
            particles: Vec::new(),
            cam_x: SCREEN_WIDTH / 2.0,
            frames: 0,
            stage_frames: 0,
            total_frames: 0,
            best_time: load_highscore(),
            new_record: false,
            sprites,
            cinematic: None,
            after_cinematic: AfterCinematic::Title,
            waves_spawned: Vec::new(),
            boss_spawned: false,
            boss_death_timer: 0,
            shake: 0,
        };
        game.load_stage(0);
        game.screen = Screen::Title;
        game
    }

    fn stage_width(&self) -> f32 {
        self.stages[self.stage_index].width
    }

    fn reset_players(&mut self) {
        self.players = if self.coop {
            vec![
                Player::new(60.0, 0, ControlScheme::Player1),
                Player::new(120.0, 1, ControlScheme::Player2),
            ]
        } else {
            vec![Player::new(60.0, 0, ControlScheme::Solo)]
        };
    }

    fn load_stage(&mut self, index: usize) {
        self.stage_index = index;
        self.reset_players();
        let def = &self.stages[index];
        self.monsters.clear();
        self.projectiles.clear();
        self.sword_projectiles.clear();
        self.pickups.clear();
        self.boss = None;
        self.particles.clear();
        self.waves_spawned = vec![false; def.waves.len()];
        self.boss_spawned = false;
        self.boss_death_timer = 0;
        self.stage_frames = 0;
        self.shake = 0;
        let focus = self.players.iter().map(|p| p.center_x()).sum::<f32>()
            / self.players.len() as f32;
        self.cam_x = focus.clamp(
            SCREEN_WIDTH / 2.0,
            (def.width - SCREEN_WIDTH / 2.0).max(SCREEN_WIDTH / 2.0),
        );
    }

    fn start_cinematic(&mut self, pages: Vec<Page>, after: AfterCinematic) {
        self.cinematic = Some(Cinematic::new(pages));
        self.after_cinematic = after;
        self.screen = Screen::Cinematic;
    }

    fn start_game(&mut self, coop: bool) {
        self.coop = coop;
        self.total_frames = 0;
        self.new_record = false;
        self.load_stage(0);
        let pages = story::intro_pages(coop);
        self.start_cinematic(pages, AfterCinematic::StartStage(0));
    }

    fn apply_after(&mut self, after: AfterCinematic) {
        match after {
            AfterCinematic::Play => self.screen = Screen::Playing,
            AfterCinematic::Title => self.screen = Screen::Title,
            AfterCinematic::StartStage(i) => {
                self.load_stage(i);
                let page = story::stage_intro_page(&self.stages[i], i, self.stages.len());
                self.start_cinematic(vec![page], AfterCinematic::Play);
            }
            AfterCinematic::NextStage => {
                let n = self.stage_index + 1;
                if n < self.stages.len() {
                    self.load_stage(n);
                    let page = story::stage_intro_page(&self.stages[n], n, self.stages.len());
                    self.start_cinematic(vec![page], AfterCinematic::Play);
                } else {
                    let total = self.total_frames as f32 / 60.0;
                    self.new_record = match self.best_time {
                        Some(best) if total >= best => false,
                        _ => {
                            save_highscore(total);
                            self.best_time = Some(total);
                            true
                        }
                    };
                    self.start_cinematic(story::ending_pages(), AfterCinematic::Title);
                }
            }
        }
    }

    pub fn update(&mut self) {
        self.frames += 1;

        match self.screen {
            Screen::Title => {
                let sw = self.stage_width();
                let span = (sw - SCREEN_WIDTH).max(1.0);
                self.cam_x =
                    SCREEN_WIDTH / 2.0 + span * 0.5 * (1.0 - (self.frames as f32 * 0.004).cos());
                if is_key_pressed(KeyCode::Key2) || is_key_pressed(KeyCode::C) {
                    self.start_game(true);
                } else if confirm_pressed() || is_key_pressed(KeyCode::Key1) {
                    self.start_game(false);
                }
                return;
            }
            Screen::Cinematic => {
                if let Some(cin) = &mut self.cinematic {
                    cin.update();
                    if confirm_pressed() && cin.fade > 0.5 {
                        let finished = cin.advance();
                        if finished {
                            let after = self.after_cinematic;
                            self.cinematic = None;
                            self.apply_after(after);
                        }
                    }
                }
                return;
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::Escape) {
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::R) {
                    self.load_stage(self.stage_index);
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::M) {
                    self.screen = Screen::Title;
                }
                return;
            }
            Screen::Dead => {
                if is_key_pressed(KeyCode::R) || confirm_pressed() {
                    self.load_stage(self.stage_index);
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::M) {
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

        self.stage_frames += 1;
        let stage_width = self.stage_width();

        for i in 0..self.players.len() {
            if self.players[i].update(stage_width) {
                let (px, py, dir) = {
                    let player = &self.players[i];
                    let dir = if player.facing_right() { 1.0 } else { -1.0 };
                    (player.center_x() + dir * 28.0, player.center_y(), dir)
                };
                self.sword_projectiles.push(Projectile::sword_wave(
                    px,
                    py,
                    dir * PLAYER_SPECIAL_SPEED,
                    PLAYER_SPECIAL_DAMAGE,
                ));
                spawn_burst(
                    &mut self.particles,
                    px,
                    py,
                    Color::new(0.4, 0.8, 1.0, 1.0),
                    12,
                );
            }
        }
        update_particles(&mut self.particles);

        if self.coop {
            let mut min_x = f32::INFINITY;
            let mut max_x = f32::NEG_INFINITY;
            for player in self.players.iter().filter(|p| !p.is_dead()) {
                min_x = min_x.min(player.center_x());
                max_x = max_x.max(player.center_x());
            }
            if min_x.is_finite() && max_x.is_finite() {
                let middle = (min_x + max_x) / 2.0;
                self.cam_x += (middle - self.cam_x) * 0.15;
            }
        } else if let Some(player) = self.players.first() {
            let deadzone = 130.0;
            if player.center_x() > self.cam_x + deadzone {
                self.cam_x = player.center_x() - deadzone;
            } else if player.center_x() < self.cam_x - deadzone {
                self.cam_x = player.center_x() + deadzone;
            }
        }
        self.cam_x = self.cam_x.clamp(
            SCREEN_WIDTH / 2.0,
            (stage_width - SCREEN_WIDTH / 2.0).max(SCREEN_WIDTH / 2.0),
        );

        if self.coop {
            let left = self.cam_x - SCREEN_WIDTH / 2.0 + 24.0;
            let right = self.cam_x + SCREEN_WIDTH / 2.0 - 24.0;
            for player in &mut self.players {
                if player.center_x() < left {
                    player.x = left - player.width / 2.0;
                }
                if player.center_x() > right {
                    player.x = right - player.width / 2.0;
                }
            }
        }

        for i in 0..self.players.len() {
            if self.players[i].attack_hit_frame() {
                let zone = self.players[i].attack_zone();
                let from_x = self.players[i].center_x();
                let mut hit_any = false;
                for m in &mut self.monsters {
                    if m.is_alive() && rects_overlap(&m.rect(), &zone) {
                        m.hit(from_x);
                        hit_any = true;
                        spawn_burst(&mut self.particles, m.center_x(), GROUND_Y - 40.0, RED, 8);
                        if !m.is_alive() && gen_range(0.0, 1.0) < 0.35 {
                            self.pickups.push(Pickup::new(m.center_x(), GROUND_Y - 30.0));
                        }
                    }
                }
                if let Some(b) = &mut self.boss {
                    if b.is_alive() && rects_overlap(&b.rect(), &zone) {
                        b.hit(from_x);
                        hit_any = true;
                        spawn_burst(&mut self.particles, b.center_x(), GROUND_Y - 60.0, ORANGE, 10);
                    }
                }
                if hit_any {
                    self.players[i].add_special_charge(PLAYER_SPECIAL_HIT_CHARGE);
                }
            }
        }

        {
            let players = &mut self.players;
            let projectiles = &mut self.projectiles;
            for m in &mut self.monsters {
                m.update(players, projectiles, stage_width);
            }
        }
        self.monsters.retain(|m| !m.finished());

        {
            let players = &mut self.players;
            self.projectiles.retain_mut(|p| p.update(players));
        }

        {
            let monsters = &mut self.monsters;
            let boss = &mut self.boss;
            let particles = &mut self.particles;
            self.sword_projectiles.retain_mut(|p| {
                p.advance();
                let projectile_rect = p.rect();
                let mut hit = false;
                for m in monsters.iter_mut() {
                    if m.is_alive() && rects_overlap(&m.rect(), &projectile_rect) {
                        m.hit_with_damage(p.x, p.damage());
                        spawn_burst(
                            particles,
                            m.center_x(),
                            GROUND_Y - 40.0,
                            Color::new(0.4, 0.8, 1.0, 1.0),
                            10,
                        );
                        hit = true;
                        break;
                    }
                }
                if !hit {
                    if let Some(b) = boss.as_mut() {
                        if b.is_alive() && rects_overlap(&b.rect(), &projectile_rect) {
                            b.hit_with_damage(p.x, p.damage());
                            spawn_burst(particles, b.center_x(), GROUND_Y - 60.0, ORANGE, 12);
                            hit = true;
                        }
                    }
                }
                !hit && p.is_alive()
            });
        }

        {
            let players = &mut self.players;
            let particles = &mut self.particles;
            for p in &mut self.pickups {
                for player in players.iter_mut() {
                    if p.update(player) {
                        player.heal(1);
                        spawn_burst(particles, p.x, p.y, GREEN, 10);
                        break;
                    }
                }
            }
        }
        self.pickups.retain(|p| !p.taken);

        let mut slammed = false;
        {
            let players = &mut self.players;
            let particles = &mut self.particles;
            if let Some(b) = &mut self.boss {
                slammed = b.update(players, particles, stage_width);
            }
        }
        if slammed {
            self.shake = 14;
        }
        if self.shake > 0 {
            self.shake -= 1;
        }

        let n_waves = self.stages[self.stage_index].waves.len();
        for i in 0..n_waves {
            if self.waves_spawned[i] {
                continue;
            }
            let trigger = self.stages[self.stage_index].waves[i].trigger_x;
            let reached = self
                .players
                .iter()
                .any(|p| !p.is_dead() && p.x > trigger);
            if reached {
                self.waves_spawned[i] = true;
                let monsters = self.stages[self.stage_index].waves[i].monsters.clone();
                let anchor = self
                    .players
                    .iter()
                    .filter(|p| !p.is_dead())
                    .map(|p| p.x)
                    .fold(0.0, f32::max);
                for (j, kind) in monsters.iter().enumerate() {
                    let sx = (anchor + 300.0 + j as f32 * 70.0)
                        .min(stage_width - MONSTER_WIDTH);
                    self.monsters.push(Monster::new(*kind, sx));
                }
            }
        }

        let boss_x = self.stages[self.stage_index].boss_x;
        let boss_reached = self
            .players
            .iter()
            .any(|p| !p.is_dead() && p.x > boss_x - 360.0);
        if !self.boss_spawned && boss_reached {
            self.boss_spawned = true;
            let bkind = self.stages[self.stage_index].boss;
            self.boss = Some(Boss::new(bkind, boss_x));
            let page = story::boss_intro_page(bkind);
            self.start_cinematic(vec![page], AfterCinematic::Play);
            return;
        }

        if let Some(b) = &self.boss {
            if !b.is_alive() && self.boss_death_timer == 0 {
                self.boss_death_timer = 90;
                spawn_burst(&mut self.particles, b.center_x(), GROUND_Y - 60.0, YELLOW, 30);
            }
        }
        if self.boss_death_timer > 0 {
            self.boss_death_timer -= 1;
            if self.boss_death_timer == 0 {
                self.total_frames += self.stage_frames;
                let page = story::stage_outro_page(&self.stages[self.stage_index]);
                self.start_cinematic(vec![page], AfterCinematic::NextStage);
                return;
            }
        }

        if self.players.iter().all(|p| p.is_dead()) {
            self.screen = Screen::Dead;
        }
    }

    pub fn draw(&self) {
        let cam = if self.shake > 0 {
            self.cam_x + gen_range(-5.0, 5.0)
        } else {
            self.cam_x
        };

        let city = &self.sprites.cities[self.stages[self.stage_index].city];
        let stage_width = self.stages[self.stage_index].width;
        let bg = CityBackground::new(city, stage_width);
        bg.draw(cam);

        if self.screen != Screen::Title {
            for p in &self.pickups {
                p.draw(cam);
            }
            for m in &self.monsters {
                m.draw(&self.sprites, cam);
            }
            if let Some(b) = &self.boss {
                b.draw(cam);
            }
            for player in &self.players {
                player.draw(&self.sprites, cam, self.coop);
            }
            for p in &self.projectiles {
                p.draw(cam);
            }
            for p in &self.sword_projectiles {
                p.draw(cam);
            }
            draw_particles(&self.particles, cam);
        }

        match self.screen {
            Screen::Title => ui::draw_title(self),
            Screen::Cinematic => ui::draw_cinematic(self),
            _ => {
                ui::draw_hud(self);
                ui::draw_overlay(self);
            }
        }
    }
}
