use crate::background::CityBackground;
use crate::boss::Boss;
use crate::consts::*;
use crate::difficulty::Difficulty;
use crate::display;
use crate::entities::{Element, Monster, MonsterKind, Pickup, PickupKind, Projectile};
use crate::input::{
    confirm_pressed, pause_rect, touch_any_pressed, touch_pressed_in, ControlAction, ControlScheme,
};
use crate::modes::{daily_seed, GameMode};
use crate::particle::{draw_particles, spawn_burst, update_particles, Particle};
use crate::player::Player;
use crate::profile::{CharacterKind, Profile, UpgradeKind};
use crate::sprites::Sprites;
use crate::stage::{
    generate_levels, generate_levels_seeded, stages, LevelDef, StageDef, LEVELS_PER_STAGE,
};
use crate::storage::{
    load_checkpoint, load_highscores, load_profile, load_progress, load_settings,
    load_survival_scores, save_checkpoint, save_highscore, save_profile, save_progress,
    save_settings, save_survival_score, Settings,
};
use crate::story::{self, Cinematic, Page};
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
    Modes,
    Characters,
    Upgrades,
    Controls,
    Editor,
}

#[derive(Clone, Copy)]
pub enum AfterCinematic {
    Play,
    Title,
}

fn monster_loot(x: f32) -> Pickup {
    let roll = gen_range(0.0, 1.0);
    let kind = if roll < 0.25 {
        PickupKind::Coin
    } else if roll < 0.35 {
        PickupKind::Buff
    } else {
        PickupKind::Health
    };
    Pickup::with_kind(x, GROUND_Y - 30.0, kind)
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
    pub submenu_index: usize,
    pub settings: Settings,
    pub profile: Profile,
    pub mode: GameMode,
    pub survival_wave: u32,
    pub survival_timer: u32,
    pub survival_scores: Vec<f32>,
    pub checkpoint_level: usize,
    pub editor_seed: u64,
    levels_seed: u64,
    revive_timers: [u32; 2],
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
        let profile = load_profile();
        let (unlocked_level, completed_mask) = load_progress();
        let best_scores = load_highscores();
        let survival_scores = load_survival_scores();
        let checkpoint_level = load_checkpoint().min(levels.len() - 1);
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
            submenu_index: 0,
            settings,
            profile,
            mode: GameMode::Campaign,
            survival_wave: 0,
            survival_timer: 0,
            survival_scores,
            checkpoint_level,
            editor_seed: daily_seed(),
            levels_seed: 0,
            revive_timers: [0; 2],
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
        let character = self.profile.character;
        let upgrades = self.profile.upgrades;
        let controls = self.settings.controls;
        self.players = if self.coop {
            vec![
                Player::with_loadout(
                    60.0,
                    0,
                    ControlScheme::Player1,
                    character,
                    upgrades,
                    controls,
                ),
                Player::with_loadout(
                    120.0,
                    1,
                    ControlScheme::Player2,
                    CharacterKind::Swordsman,
                    upgrades,
                    Default::default(),
                ),
            ]
        } else {
            vec![Player::with_loadout(
                60.0,
                0,
                ControlScheme::Solo,
                character,
                upgrades,
                controls,
            )]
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
        let focus =
            self.players.iter().map(|p| p.center_x()).sum::<f32>() / self.players.len() as f32;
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
        self.start_mode(GameMode::Campaign, coop, level_index, with_intro);
    }

    fn start_mode(&mut self, mode: GameMode, coop: bool, level_index: usize, with_intro: bool) {
        let previous_seed = self.levels_seed;
        self.mode = mode;
        if mode == GameMode::Daily {
            let seed = daily_seed();
            self.levels = generate_levels_seeded(&self.stages, seed);
            self.levels_seed = seed;
        } else if previous_seed != 0 {
            self.levels = generate_levels(&self.stages);
            self.levels_seed = 0;
        }
        self.coop = coop;
        self.total_frames = 0;
        self.new_record = false;
        self.survival_wave = 0;
        self.survival_timer = 0;
        self.revive_timers = [0; 2];
        if matches!(mode, GameMode::Campaign | GameMode::Speedrun) {
            self.checkpoint_level = level_index;
            save_checkpoint(level_index);
        }
        self.load_level(level_index);
        if mode == GameMode::Survival {
            self.boss = None;
            self.waves_spawned = vec![true; self.waves_spawned.len()];
        }
        if with_intro && mode == GameMode::Campaign {
            let pages = story::intro_pages(coop);
            self.start_cinematic(pages, AfterCinematic::Play);
        } else {
            self.screen = Screen::Playing;
        }
    }

    fn start_generated(&mut self, seed: u64, coop: bool) {
        self.editor_seed = seed;
        self.start_mode(GameMode::Campaign, coop, 0, false);
        self.levels = generate_levels_seeded(&self.stages, seed);
        self.levels_seed = seed;
        self.load_level(0);
        self.screen = Screen::Playing;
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
                self.submenu_index = 0;
                self.screen = Screen::Modes;
            }
            3 => {
                self.map_selection = self.unlocked_level.min(last_level);
                self.screen = Screen::Map;
            }
            4 => {
                self.submenu_index = 0;
                self.screen = Screen::Characters;
            }
            5 => {
                self.submenu_index = 0;
                self.screen = Screen::Upgrades;
            }
            6 => {
                self.best_scores = load_highscores();
                self.screen = Screen::Scores;
            }
            7 => {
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
        if touch_pressed_in(ui::map_solo_button_rect()) && self.map_selection <= self.unlocked_level
        {
            self.start_game(false, self.map_selection, false);
            return;
        }
        if touch_pressed_in(ui::map_coop_button_rect()) && self.map_selection <= self.unlocked_level
        {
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
            2 => {
                self.settings.vibration = !self.settings.vibration;
                save_settings(&self.settings);
            }
            3 => {
                self.settings.friendly_fire = !self.settings.friendly_fire;
                save_settings(&self.settings);
            }
            4 => {
                self.submenu_index = 0;
                self.screen = Screen::Controls;
            }
            _ => self.screen = Screen::Title,
        }
    }

    fn update_settings(&mut self) {
        let count = ui::SETTINGS_ITEMS.len();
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

    fn submenu_action(&mut self, count: usize) -> Option<usize> {
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.submenu_index = (self.submenu_index + count - 1) % count;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.submenu_index = (self.submenu_index + 1) % count;
        }
        let (mouse_x, mouse_y) = mouse_position();
        let mouse = display::pointer_to_ui(vec2(mouse_x, mouse_y));
        for index in 0..count {
            let rect = ui::option_button_rect(index, count);
            if mouse.x >= rect.x
                && mouse.x <= rect.x + rect.w
                && mouse.y >= rect.y
                && mouse.y <= rect.y + rect.h
            {
                self.submenu_index = index;
                if is_mouse_button_pressed(MouseButton::Left) || touch_pressed_in(rect) {
                    return Some(index);
                }
            }
        }
        if confirm_pressed() {
            Some(self.submenu_index)
        } else {
            None
        }
    }

    fn leave_submenu_with_escape() -> bool {
        is_key_pressed(KeyCode::Escape)
            || is_key_pressed(KeyCode::M)
            || is_key_pressed(KeyCode::Back)
    }

    fn update_modes(&mut self) {
        if Self::leave_submenu_with_escape() {
            self.screen = Screen::Title;
            return;
        }
        let count = GameMode::ALL.len() + 2;
        if let Some(action) = self.submenu_action(count) {
            if action < GameMode::ALL.len() {
                let mode = GameMode::ALL[action];
                self.start_mode(mode, false, 0, false);
            } else if action == GameMode::ALL.len() {
                self.submenu_index = 0;
                self.screen = Screen::Editor;
            } else {
                self.screen = Screen::Title;
            }
        }
    }

    fn update_characters(&mut self) {
        if Self::leave_submenu_with_escape() {
            self.screen = Screen::Title;
            return;
        }
        let count = CharacterKind::ALL.len() + 1;
        if let Some(action) = self.submenu_action(count) {
            if action < CharacterKind::ALL.len() {
                let character = CharacterKind::ALL[action];
                if self.profile.is_unlocked(character) {
                    self.profile.select(character);
                } else {
                    self.profile.unlock(character);
                }
                save_profile(&self.profile);
            } else {
                self.screen = Screen::Title;
            }
        }
    }

    fn update_upgrades(&mut self) {
        if Self::leave_submenu_with_escape() {
            self.screen = Screen::Title;
            return;
        }
        let count = UpgradeKind::ALL.len() + 1;
        if let Some(action) = self.submenu_action(count) {
            if action < UpgradeKind::ALL.len() {
                self.profile.buy_upgrade(UpgradeKind::ALL[action]);
                save_profile(&self.profile);
            } else {
                self.screen = Screen::Title;
            }
        }
    }

    fn update_controls(&mut self) {
        if Self::leave_submenu_with_escape() {
            self.screen = Screen::Settings;
            return;
        }
        let count = ControlAction::ALL.len() + 1;
        if let Some(action) = self.submenu_action(count) {
            if action < ControlAction::ALL.len() {
                self.settings.controls.cycle(ControlAction::ALL[action]);
                save_settings(&self.settings);
            } else {
                self.screen = Screen::Settings;
            }
        }
    }

    fn update_editor(&mut self) {
        if Self::leave_submenu_with_escape() {
            self.screen = Screen::Title;
            return;
        }
        if is_key_pressed(KeyCode::Left) {
            self.editor_seed = self.editor_seed.wrapping_sub(1);
        }
        if is_key_pressed(KeyCode::Right) {
            self.editor_seed = self.editor_seed.wrapping_add(1);
        }
        if let Some(action) = self.submenu_action(3) {
            match action {
                0 => {
                    self.levels = generate_levels_seeded(&self.stages, self.editor_seed);
                    self.load_level(0);
                    self.screen = Screen::Editor;
                }
                1 => self.start_generated(self.editor_seed, false),
                _ => self.screen = Screen::Title,
            }
        }
    }

    fn vibrate(&self, duration: u32) {
        if !self.settings.vibration {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        crate::web::vibrate(duration);
        #[cfg(not(target_arch = "wasm32"))]
        let _ = duration;
    }

    fn begin_level_complete(&mut self) {
        let index = self.level_index;
        self.completed_mask |= 1u32 << index;
        let next = (index + 1).min(self.levels.len() - 1);
        self.unlocked_level = self.unlocked_level.max(next);
        save_progress(self.unlocked_level, self.completed_mask);
        self.profile.add_coins(100 + index as u32 * 5);
        save_profile(&self.profile);
        if matches!(self.mode, GameMode::Campaign | GameMode::Speedrun) {
            self.checkpoint_level = next;
            save_checkpoint(next);
        }
        self.vibrate(80);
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

    fn retry_checkpoint(&mut self) {
        if self.mode == GameMode::Survival {
            self.start_mode(GameMode::Survival, self.coop, 0, false);
            return;
        }
        let index = self.checkpoint_level.min(self.levels.len() - 1);
        self.load_level(index);
        self.screen = Screen::Playing;
    }

    fn update_revives(&mut self) {
        if !self.coop || self.players.len() < 2 {
            return;
        }
        for index in 0..self.players.len() {
            if !self.players[index].is_dead() {
                self.revive_timers[index] = 0;
                continue;
            }
            let other = 1 - index;
            let nearby = !self.players[other].is_dead()
                && (self.players[other].center_x() - self.players[index].center_x()).abs() < 90.0;
            if nearby {
                self.revive_timers[index] += 1;
                if self.revive_timers[index] >= 120 {
                    self.players[index].revive();
                    self.revive_timers[index] = 0;
                    self.vibrate(40);
                }
            } else {
                self.revive_timers[index] = 0;
            }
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
                    if cin.fade > 0.5 && (confirm_pressed() || auto_advance || touch_any_pressed())
                    {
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
            Screen::Modes => {
                self.update_modes();
                return;
            }
            Screen::Characters => {
                self.update_characters();
                return;
            }
            Screen::Upgrades => {
                self.update_upgrades();
                return;
            }
            Screen::Controls => {
                self.update_controls();
                return;
            }
            Screen::Editor => {
                self.update_editor();
                return;
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Back)
                    || touch_pressed_in(ui::overlay_button_rect(0, 4))
                {
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::R)
                    || touch_pressed_in(ui::overlay_button_rect(1, 4))
                {
                    self.load_level(self.level_index);
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::C)
                    || touch_pressed_in(ui::overlay_button_rect(3, 4))
                {
                    self.retry_checkpoint();
                } else if is_key_pressed(KeyCode::M)
                    || touch_pressed_in(ui::overlay_button_rect(2, 4))
                {
                    self.screen = Screen::Title;
                }
                return;
            }
            Screen::Dead => {
                if is_key_pressed(KeyCode::R)
                    || confirm_pressed()
                    || touch_pressed_in(ui::overlay_button_rect(0, 3))
                {
                    self.load_level(self.level_index);
                    self.screen = Screen::Playing;
                } else if is_key_pressed(KeyCode::C)
                    || touch_pressed_in(ui::overlay_button_rect(1, 3))
                {
                    self.retry_checkpoint();
                } else if is_key_pressed(KeyCode::M)
                    || is_key_pressed(KeyCode::Back)
                    || touch_pressed_in(ui::overlay_button_rect(2, 3))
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
                let count = self.players[i].special_count();
                let damage = self.players[i].special_damage();
                for index in 0..count {
                    let offset = (index as f32 - (count - 1) as f32 / 2.0) * 20.0;
                    self.sword_projectiles.push(Projectile::sword_wave(
                        px,
                        py + offset,
                        dir * PLAYER_SPECIAL_SPEED,
                        damage,
                    ));
                }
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
                let damage = self.players[i].damage();
                let mut hit_any = false;
                for m in &mut self.monsters {
                    if m.is_alive() && rects_overlap(&m.rect(), &zone) {
                        m.hit_with_damage(from_x, damage);
                        hit_any = true;
                        spawn_burst(&mut self.particles, m.center_x(), GROUND_Y - 40.0, RED, 8);
                        if !m.is_alive() {
                            self.pickups.push(monster_loot(m.center_x()));
                        }
                    }
                }
                if let Some(b) = &mut self.boss {
                    if b.is_alive() && rects_overlap(&b.rect(), &zone) {
                        b.hit_with_damage(from_x, damage);
                        hit_any = true;
                        spawn_burst(
                            &mut self.particles,
                            b.center_x(),
                            GROUND_Y - 60.0,
                            ORANGE,
                            10,
                        );
                    }
                }
                if self.settings.friendly_fire && self.coop {
                    for other in 0..self.players.len() {
                        if other != i && rects_overlap(&self.players[other].rect(), &zone) {
                            self.players[other].take_damage(from_x, 1);
                            hit_any = true;
                        }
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
            let pickups = &mut self.pickups;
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
                        if !m.is_alive() {
                            pickups.push(monster_loot(m.center_x()));
                        }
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
            let profile = &mut self.profile;
            for p in &mut self.pickups {
                for player in players.iter_mut() {
                    if p.update(player) {
                        let color = match p.kind {
                            PickupKind::Health => {
                                player.heal(1);
                                GREEN
                            }
                            PickupKind::Coin => {
                                profile.add_coins(5);
                                save_profile(profile);
                                YELLOW
                            }
                            PickupKind::Buff => {
                                player.activate_buff(600);
                                Color::new(0.7, 0.4, 1.0, 1.0)
                            }
                        };
                        spawn_burst(particles, p.x, p.y, color, 10);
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
            let projectiles = &mut self.projectiles;
            if let Some(b) = &mut self.boss {
                slammed = b.update(players, particles, projectiles, stage_width);
            }
        }
        if slammed {
            self.shake = 14;
            self.vibrate(120);
        }
        if self.shake > 0 {
            self.shake -= 1;
        }

        if self.mode == GameMode::Survival {
            self.survival_timer += 1;
            if self.survival_timer >= 240 {
                self.survival_timer = 0;
                self.survival_wave += 1;
                let count = 1 + (self.survival_wave / 3) as usize;
                let difficulty = Difficulty::for_level(2, (self.survival_wave as usize).min(9));
                let anchor = self
                    .players
                    .iter()
                    .filter(|player| !player.is_dead())
                    .map(|player| player.x)
                    .fold(0.0, f32::max);
                for index in 0..count {
                    let kind = MonsterKind::ALL
                        [(self.survival_wave as usize + index) % MonsterKind::ALL.len()];
                    let element = match (self.survival_wave as usize + index) % 4 {
                        1 => Element::Fire,
                        2 => Element::Ice,
                        3 => Element::Poison,
                        _ => Element::Normal,
                    };
                    let x = (anchor + 300.0 + index as f32 * 70.0).min(stage_width - MONSTER_WIDTH);
                    self.monsters
                        .push(Monster::new(kind, x, difficulty).with_element(element));
                }
            }
            self.update_revives();
            if self.players.iter().all(|player| player.is_dead()) {
                let score = self.survival_wave as f32;
                save_survival_score(score);
                self.survival_scores = load_survival_scores();
                self.screen = Screen::Dead;
            }
            return;
        }

        let n_waves = self.current_level().waves.len();
        let difficulty = self.current_level().difficulty;
        for i in 0..n_waves {
            if self.waves_spawned[i] {
                continue;
            }
            let trigger = self.levels[self.level_index].waves[i].trigger_x;
            let reached = self.players.iter().any(|p| !p.is_dead() && p.x > trigger);
            if reached {
                self.waves_spawned[i] = true;
                let monsters = self.levels[self.level_index].waves[i].monsters.clone();
                let anchor = self
                    .players
                    .iter()
                    .filter(|p| !p.is_dead())
                    .map(|p| p.x)
                    .fold(0.0, f32::max);
                for (j, base_kind) in monsters.iter().enumerate() {
                    let kind = match (difficulty.index + j) % 7 {
                        0 if difficulty.index >= 4 => MonsterKind::Brute,
                        1 if difficulty.index >= 8 => MonsterKind::Wisp,
                        _ => *base_kind,
                    };
                    let sx = (anchor + 300.0 + j as f32 * 70.0).min(stage_width - MONSTER_WIDTH);
                    let element = match (difficulty.index + j) % 4 {
                        1 => Element::Fire,
                        2 => Element::Ice,
                        3 => Element::Poison,
                        _ => Element::Normal,
                    };
                    self.monsters
                        .push(Monster::new(kind, sx, difficulty).with_element(element));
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
                spawn_burst(
                    &mut self.particles,
                    b.center_x(),
                    GROUND_Y - 60.0,
                    YELLOW,
                    30,
                );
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

        self.update_revives();
        if self.players.iter().all(|p| p.is_dead()) {
            self.vibrate(160);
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
            Screen::Title
                | Screen::Map
                | Screen::Scores
                | Screen::Settings
                | Screen::Modes
                | Screen::Characters
                | Screen::Upgrades
                | Screen::Controls
                | Screen::Editor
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
            Screen::Modes => ui::draw_modes(self),
            Screen::Characters => ui::draw_characters(self),
            Screen::Upgrades => ui::draw_upgrades(self),
            Screen::Controls => ui::draw_controls(self),
            Screen::Editor => ui::draw_editor(self),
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
