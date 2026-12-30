use crate::background::CityBackground;
use crate::boss::Boss;
use crate::consts::*;
use crate::entities::{Monster, Pickup, Projectile};
use crate::input::confirm_pressed;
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
    pub player: Player,
    pub monsters: Vec<Monster>,
    pub projectiles: Vec<Projectile>,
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
            player: Player::new(60.0),
            monsters: Vec::new(),
            projectiles: Vec::new(),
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

    fn load_stage(&mut self, index: usize) {
        self.stage_index = index;
        let def = &self.stages[index];
        self.player = Player::new(60.0);
        self.monsters.clear();
        self.projectiles.clear();
        self.pickups.clear();
        self.boss = None;
        self.particles.clear();
        self.waves_spawned = vec![false; def.waves.len()];
        self.boss_spawned = false;
        self.boss_death_timer = 0;
        self.stage_frames = 0;
        self.shake = 0;
        self.cam_x = self
            .player
            .center_x()
            .clamp(SCREEN_WIDTH / 2.0, (def.width - SCREEN_WIDTH / 2.0).max(SCREEN_WIDTH / 2.0));
    }

    fn start_cinematic(&mut self, pages: Vec<Page>, after: AfterCinematic) {
        self.cinematic = Some(Cinematic::new(pages));
        self.after_cinematic = after;
        self.screen = Screen::Cinematic;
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
                    // dernier stage terminé : record + générique de fin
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
                if confirm_pressed() {
                    self.total_frames = 0;
                    self.new_record = false;
                    self.start_cinematic(story::intro_pages(), AfterCinematic::StartStage(0));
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

        // caméra avec zone morte (le joueur peut bouger à l'écran)
        let deadzone = 130.0;
        if self.player.center_x() > self.cam_x + deadzone {
            self.cam_x = self.player.center_x() - deadzone;
        } else if self.player.center_x() < self.cam_x - deadzone {
            self.cam_x = self.player.center_x() + deadzone;
        }
        self.cam_x = self.cam_x.clamp(
            SCREEN_WIDTH / 2.0,
            (stage_width - SCREEN_WIDTH / 2.0).max(SCREEN_WIDTH / 2.0),
        );

        // joueur
        self.player.update(stage_width);
        update_particles(&mut self.particles);

        // attaque du joueur -> monstres & boss
        if self.player.attack_hit_frame() {
            let zone = self.player.attack_zone();
            for m in &mut self.monsters {
                if m.is_alive() && rects_overlap(&m.rect(), &zone) {
                    m.hit(self.player.center_x());
                    spawn_burst(&mut self.particles, m.center_x(), GROUND_Y - 40.0, RED, 8);
                    if !m.is_alive() && gen_range(0.0, 1.0) < 0.35 {
                        self.pickups.push(Pickup::new(m.center_x(), GROUND_Y - 30.0));
                    }
                }
            }
            if let Some(b) = &mut self.boss {
                if b.is_alive() && rects_overlap(&b.rect(), &zone) {
                    b.hit(self.player.center_x());
                    spawn_burst(&mut self.particles, b.center_x(), GROUND_Y - 60.0, ORANGE, 10);
                }
            }
        }

        // monstres
        for m in &mut self.monsters {
            m.update(&mut self.player, &mut self.projectiles, stage_width);
        }
        self.monsters.retain(|m| !m.finished());

        // projectiles
        self.projectiles.retain_mut(|p| p.update(&mut self.player));

        // pickups
        for p in &mut self.pickups {
            if p.update(&self.player) {
                self.player.heal(1);
                spawn_burst(&mut self.particles, p.x, p.y, GREEN, 10);
            }
        }
        self.pickups.retain(|p| !p.taken);

        // boss
        let mut slammed = false;
        if let Some(b) = &mut self.boss {
            slammed = b.update(&mut self.player, &mut self.particles, stage_width);
        }
        if slammed {
            self.shake = 14;
        }
        if self.shake > 0 {
            self.shake -= 1;
        }

        // apparition des vagues de monstres (au fur et à mesure que l'on avance)
        let n_waves = self.stages[self.stage_index].waves.len();
        for i in 0..n_waves {
            if self.waves_spawned[i] {
                continue;
            }
            let trigger = self.stages[self.stage_index].waves[i].trigger_x;
            if self.player.x > trigger {
                self.waves_spawned[i] = true;
                let monsters = self.stages[self.stage_index].waves[i].monsters.clone();
                for (j, kind) in monsters.iter().enumerate() {
                    let sx = self.player.x + 300.0 + j as f32 * 70.0;
                    self.monsters.push(Monster::new(*kind, sx));
                }
            }
        }

        // apparition du boss
        if !self.boss_spawned && self.player.x > self.stages[self.stage_index].boss_x - 360.0 {
            self.boss_spawned = true;
            let bkind = self.stages[self.stage_index].boss;
            let bx = self.stages[self.stage_index].boss_x;
            self.boss = Some(Boss::new(bkind, bx));
            let page = story::boss_intro_page(bkind);
            self.start_cinematic(vec![page], AfterCinematic::Play);
            return;
        }

        // mort du boss -> cinématique de fin de stage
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

        // mort du joueur
        if self.player.is_dead() {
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
            self.player.draw(&self.sprites, cam);
            for p in &self.projectiles {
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
