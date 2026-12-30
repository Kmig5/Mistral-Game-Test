use crate::background::CityBackground;
use crate::boss::Boss;
use crate::consts::*;
use crate::display;
use crate::entities::{Monster, Pickup, Projectile};
use crate::input::{
    confirm_pressed, pause_rect, touch_any_pressed, touch_pressed_in, ControlScheme,
};
use crate::particle::{draw_particles, spawn_burst, update_particles, Particle};
use crate::player::Player;
use crate::stage::{generate_levels, stages, LevelDef, StageDef, LEVELS_PER_STAGE};
use crate::storage::{
    load_highscores, load_progress, load_settings, save_highscore, save_progress, save_settings,
    Settings,
};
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
    LevelComplete,
    Victory,
    Map,
    Scores,
    Settings,
}

#[derive(Clone, Copy)]
pub enum AfterCinematic {
    Play,
    Title,
}

pub struct Game {
    pub screen: Screen,
    pub stages: Vec<StageDef>,
    pub levels: Vec<LevelDef>,
    pub level_index: usize,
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
    pub level_frames: u32,
    pub total_frames: u32,
    pub best_scores: Vec<f32>,
    pub new_record: bool,
    pub sprites: Sprites,
    pub cinematic: Option<Cinematic>,
    pub unlocked_level: usize,
    pub completed_mask: u32,
    pub map_selection: usize,
    pub menu_index: usize,
    pub settings_index: usize,
    pub settings: Settings,
    after_cinematic: AfterCinematic,
    waves_spawned: Vec<bool>,
    boss_spawned: bool,
    boss_death_timer: u32,
    level_complete_timer: u32,
    shake: u32,
}

impl Game {
    pub fn new(sprites: Sprites) -> Self {
        let stage_defs = stages();
        let levels = generate_levels(&stage_defs);
        let settings = load_settings();
        let (unlocked_level, completed_mask) = load_progress();
        let best_scores = load_highscores();
        let mut game = Self {
            screen: Screen::Title,
            stages: stage_defs,
            levels,
            level_index: 0,
            players: Vec::new(),
            coop: false,
            monsters: Vec::new(),
            projectiles: Vec::new(),
            sword_projectiles: Vec::new(),
            pickups: Vec::new(),
            boss: None,
            particles: Vec::new(),
            cam_x: display::world_width() / 2.0,
            frames: 0,
            level_frames: 0,
            total_frames: 0,
            best_scores,
            new_record: false,
            sprites,
            cinematic: None,
            unlocked_level,
            completed_mask,
            map_selection: 0,
            menu_index: 0,
            settings_index: 0,
            settings,
            after_cinematic: AfterCinematic::Title,
            waves_spawned: Vec::new(),
            boss_spawned: false,
            boss_death_timer: 0,
            level_complete_timer: 0,
            shake: 0,
        };
        game.load_level(0);
        game.screen = Screen::Title;
        if game.settings.fullscreen {
            set_fullscreen(true);
        }
        game
    }

    fn current_level(&self) -> &LevelDef {
        &self.levels[self.level_index]
    }

    fn level_width(&self) -> f32 {
        self.current_level().width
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

    fn load_level(&mut self, index: usize) {
        self.level_index = index;
        self.reset_players();
        let def = &self.levels[index];
        self.monsters.clear();
        self.projectiles.clear();
        self.sword_projectiles.clear();
        self.pickups.clear();
        self.boss = None;
        self.particles.clear();
        self.waves_spawned = vec![false; def.waves.len()];
        self.boss_spawned = false;
        self.boss_death_timer = 0;
        self.level_complete_timer = 0;
        self.level_frames = 0;
        self.shake = 0;
        let focus = self.players.iter().map(|p| p.center_x()).sum::<f32>()
            / self.players.len() as f32;
        self.cam_x = focus.clamp(
            display::world_width() / 2.0,
            (def.width - display::world_width() / 2.0).max(display::world_width() / 2.0),
        );
    }

    fn start_cinematic(&mut self, pages: Vec<Page>, after: AfterCinematic) {
        self.cinematic = Some(Cinematic::new(pages));
        self.after_cinematic = after;
        self.screen = Screen::Cinematic;
    }

    fn start_game(&mut self, coop: bool, level_index: usize, with_intro: bool) {
        self.coop = coop;
        self.total_frames = 0;
        self.new_record = false;
        self.load_level(level_index);
        if with_intro {
            let pages = story::intro_pages(coop);
            self.start_cinematic(pages, AfterCinematic::Play);
        } else {
            self.screen = Screen::Playing;
        }
    }

    fn apply_after(&mut self, after: AfterCinematic) {
        match after {
            AfterCinematic::Play => self.screen = Screen::Playing,
            AfterCinematic::Title => self.screen = Screen::Title,
        }
    }

    fn activate_menu(&mut self) {
        let last_level = self.levels.len() - 1;
        match self.menu_index {
            0 => {
                let level = self.unlocked_level.min(last_level);
                self.start_game(false, level, level == 0);
            }
            1 => {
                let level = self.unlocked_level.min(last_level);
                self.start_game(true, level, level == 0);
            }
            2 => {
                self.map_selection = self.unlocked_level.min(last_level);
                self.screen = Screen::Map;
            }
            3 => {
                self.best_scores = load_highscores();
                self.screen = Screen::Scores;
            }
            4 => {
                self.settings_index = 0;
                self.screen = Screen::Settings;
            }
            _ => {}
        }
    }

    fn update_home(&mut self) {
        let count = ui::MENU_ITEMS.len();
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.menu_index = (self.menu_index + count - 1) % count;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.menu_index = (self.menu_index + 1) % count;
        }
        let (mouse_x, mouse_y) = mouse_position();
        let mouse = display::pointer_to_ui(vec2(mouse_x, mouse_y));
        for i in 0..count {
            let rect = ui::menu_button_rect(i);
            if mouse.x >= rect.x
                && mouse.x <= rect.x + rect.w
                && mouse.y >= rect.y
                && mouse.y <= rect.y + rect.h
            {
                self.menu_index = i;
                if is_mouse_button_pressed(MouseButton::Left) {
                    self.activate_menu();
                    return;
                }
            }
            if touch_pressed_in(rect) {
                self.menu_index = i;
                self.activate_menu();
                return;
            }
        }
        if confirm_pressed() {
            self.activate_menu();
        }
    }

    fn update_map(&mut self) {
        if is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::M)
            || is_key_pressed(KeyCode::Back)
        {
            self.screen = Screen::Title;
            return;
        }
        let stage = self.map_selection / LEVELS_PER_STAGE;
        let level = self.map_selection % LEVELS_PER_STAGE;
        if is_key_pressed(KeyCode::Left) && level > 0 {
            self.map_selection -= 1;
        }
        if is_key_pressed(KeyCode::Right) && level + 1 < LEVELS_PER_STAGE {
            self.map_selection += 1;
        }
        if is_key_pressed(KeyCode::Up) && stage > 0 {
            self.map_selection -= LEVELS_PER_STAGE;
        }
        if is_key_pressed(KeyCode::Down) && stage + 1 < self.stages.len() {
            self.map_selection += LEVELS_PER_STAGE;
        }
        if touch_pressed_in(ui::map_back_button_rect()) {
            self.screen = Screen::Title;
            return;
        }
        if touch_pressed_in(ui::map_solo_button_rect()) && self.map_selection <= self.unlocked_level {
            self.start_game(false, self.map_selection, false);
            return;
        }
        if touch_pressed_in(ui::map_coop_button_rect()) && self.map_selection <= self.unlocked_level {
            self.start_game(true, self.map_selection, false);
            return;
        }
        for stage in 0..self.stages.len() {
            for level in 0..LEVELS_PER_STAGE {
                if touch_pressed_in(ui::map_node_rect(stage, level)) {
                    self.map_selection = stage * LEVELS_PER_STAGE + level;
                    return;
                }
            }
        }
        if self.map_selection <= self.unlocked_level {
            if confirm_pressed() {
                self.start_game(false, self.map_selection, false);
            } else if is_key_pressed(KeyCode::Key2) {
                self.start_game(true, self.map_selection, false);
            }
        }
    }

    fn activate_setting(&mut self) {
        match self.settings_index {
            0 => {
                self.settings.screen_shake = !self.settings.screen_shake;
                save_settings(&self.settings);
            }
            1 => {
                self.settings.fullscreen = !self.settings.fullscreen;
                set_fullscreen(self.settings.fullscreen);
                save_settings(&self.settings);
            }
            _ => self.screen = Screen::Title,
        }
    }

    fn update_settings(&mut self) {
        let count = 3;
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.settings_index = (self.settings_index + count - 1) % count;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.settings_index = (self.settings_index + 1) % count;
        }
        let (mouse_x, mouse_y) = mouse_position();
        let mouse = display::pointer_to_ui(vec2(mouse_x, mouse_y));
        for i in 0..count {
            let rect = ui::settings_button_rect(i);
            if mouse.x >= rect.x
                && mouse.x <= rect.x + rect.w
                && mouse.y >= rect.y
                && mouse.y <= rect.y + rect.h
            {
                self.settings_index = i;
                if is_mouse_button_pressed(MouseButton::Left) {
                    self.activate_setting();
                    return;
                }
            }
            if touch_pressed_in(rect) {
                self.settings_index = i;
                self.activate_setting();
                return;
            }
        }
        if confirm_pressed() {
            self.activate_setting();
        } else if is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::M)
            || is_key_pressed(KeyCode::Back)
        {
            self.screen = Screen::Title;
        }
    }

    fn begin_level_complete(&mut self) {
        let index = self.level_index;
        self.completed_mask |= 1u32 << index;
        let next = (index + 1).min(self.levels.len() - 1);
        self.unlocked_level = self.unlocked_level.max(next);
        save_progress(self.unlocked_level, self.completed_mask);
        self.total_frames += self.level_frames;
        self.level_complete_timer = 90;
        self.screen = Screen::LevelComplete;
    }

    fn advance_level(&mut self) {
        if self.level_index + 1 < self.levels.len() {
            let next = self.level_index + 1;
            self.load_level(next);
            self.screen = Screen::Playing;
        } else {
            let total = self.total_frames as f32 / 60.0;
            self.new_record = match self.best_scores.first() {
                Some(best) if total >= *best => false,
                _ => {
                    save_highscore(total);
                    self.best_scores = load_highscores();
                    true
                }
            };
            self.screen = Screen::Victory;
        }
    }

    pub fn update(&mut self) {
        self.frames += 1;

        match self.screen {
            Screen::Title => {
                let sw = self.level_width();
                let span = (sw - display::world_width()).max(1.0);
                self.cam_x = display::world_width() / 2.0
                    + span * 0.5 * (1.0 - (self.frames as f32 * 0.004).cos());
                self.update_home();
                return;
            }
            Screen::Cinematic => {
                if let Some(cin) = &mut self.cinematic {
                    cin.update();
                    let auto_advance = cin.timer >= 150;
                    if cin.fade > 0.5 && (confirm_pressed() || auto_advance || touch_any_pressed()) {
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
            Screen::Map => {
                self.update_map();
                return;
            }
            Screen::Scores => {
                if confirm_pressed()
                    || is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::M)
                    || is_key_pressed(KeyCode::Back)
                    || touch_pressed_in(ui::back_button_rect())
                {
                    self.screen = Screen::Title;
                }
                return;
            }
            Screen::Settings => {
                self.update_settings();
                return;
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Back)
                    || touch_pressed_in(ui::overlay_button_rect(0, 3))
                {
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::R)
                    || touch_pressed_in(ui::overlay_button_rect(1, 3))
                {
                    self.load_level(self.level_index);
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::M)
                    || touch_pressed_in(ui::overlay_button_rect(2, 3))
                {
                    self.screen = Screen::Title;
                }
                return;
            }
            Screen::Dead => {
                if is_key_pressed(KeyCode::R)
                    || confirm_pressed()
                    || touch_pressed_in(ui::overlay_button_rect(0, 2))
                {
                    self.load_level(self.level_index);
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::M)
                    || is_key_pressed(KeyCode::Back)
                    || touch_pressed_in(ui::overlay_button_rect(1, 2))
                {
                    self.screen = Screen::Title;
                }
                return;
            }
            Screen::LevelComplete => {
                if self.level_complete_timer > 0 {
                    self.level_complete_timer -= 1;
                }
                if self.level_complete_timer == 0 {
                    self.advance_level();
                }
                return;
            }
            Screen::Victory => {
                if confirm_pressed()
                    || is_key_pressed(KeyCode::M)
                    || touch_pressed_in(ui::overlay_button_rect(0, 2))
                {
                    self.screen = Screen::Title;
                } else if is_key_pressed(KeyCode::R)
                    || touch_pressed_in(ui::overlay_button_rect(1, 2))
                {
                    self.start_game(self.coop, 0, false);
                }
                return;
            }
            Screen::Playing => {}
        }

        if is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::Back)
            || touch_pressed_in(pause_rect())
        {
            self.screen = Screen::Paused;
            return;
        }

        self.level_frames += 1;
        let stage_width = self.level_width();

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
            display::world_width() / 2.0,
            (stage_width - display::world_width() / 2.0).max(display::world_width() / 2.0),
        );

        if self.coop {
            let left = self.cam_x - display::world_width() / 2.0 + 24.0;
            let right = self.cam_x + display::world_width() / 2.0 - 24.0;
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

        let n_waves = self.current_level().waves.len();
        let difficulty = self.current_level().difficulty;
        for i in 0..n_waves {
            if self.waves_spawned[i] {
                continue;
            }
            let trigger = self.levels[self.level_index].waves[i].trigger_x;
            let reached = self
                .players
                .iter()
                .any(|p| !p.is_dead() && p.x > trigger);
            if reached {
                self.waves_spawned[i] = true;
                let monsters = self.levels[self.level_index].waves[i].monsters.clone();
                let anchor = self
                    .players
                    .iter()
                    .filter(|p| !p.is_dead())
                    .map(|p| p.x)
                    .fold(0.0, f32::max);
                for (j, kind) in monsters.iter().enumerate() {
                    let sx = (anchor + 300.0 + j as f32 * 70.0)
                        .min(stage_width - MONSTER_WIDTH);
                    self.monsters.push(Monster::new(*kind, sx, difficulty));
                }
            }
        }

        let (boss_kind, boss_x, boss_difficulty) = {
            let def = self.current_level();
            (def.boss, def.boss_x, def.difficulty)
        };
        if let Some(kind) = boss_kind {
            let reached = self
                .players
                .iter()
                .any(|p| !p.is_dead() && p.x > boss_x - 360.0);
            if !self.boss_spawned && reached {
                self.boss_spawned = true;
                self.boss = Some(Boss::new(kind, boss_x, boss_difficulty));
            }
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
                self.begin_level_complete();
                return;
            }
        }

        let (width, has_boss) = {
            let def = self.current_level();
            (def.width, def.is_boss())
        };
        if !has_boss {
            let all_waves_spawned = self.waves_spawned.iter().all(|spawned| *spawned);
            let all_monsters_dead = self.monsters.iter().all(|m| !m.is_alive());
            let at_exit = self
                .players
                .iter()
                .any(|p| !p.is_dead() && p.x >= width - 100.0);
            if all_waves_spawned && all_monsters_dead && at_exit {
                self.begin_level_complete();
                return;
            }
        }

        if self.players.iter().all(|p| p.is_dead()) {
            self.screen = Screen::Dead;
        }
    }

    pub fn draw(&self) {
        clear_background(Color::new(0.02, 0.03, 0.06, 1.0));
        display::set_world_camera();
        let cam = if self.shake > 0 && self.settings.screen_shake {
            self.cam_x + gen_range(-5.0, 5.0)
        } else {
            self.cam_x
        };

        let city_index = self.stages[self.current_level().stage_index].city;
        let city = &self.sprites.cities[city_index];
        let stage_width = self.level_width();
        let bg = CityBackground::new(city, stage_width, self.current_level().background_repeats);
        bg.draw(cam);

        let show_world = !matches!(
            self.screen,
            Screen::Title | Screen::Map | Screen::Scores | Screen::Settings
        );
        if show_world {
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

        display::set_ui_camera();
        match self.screen {
            Screen::Title => ui::draw_title(self),
            Screen::Map => ui::draw_map(self),
            Screen::Scores => ui::draw_scores(self),
            Screen::Settings => ui::draw_settings(self),
            Screen::Cinematic => ui::draw_cinematic(self),
            _ => {
                ui::draw_hud(self);
                if self.screen == Screen::Playing {
                    ui::draw_touch_controls(self);
                }
                ui::draw_overlay(self);
            }
        }
    }
}
