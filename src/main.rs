use macroquad::audio::{load_sound, play_sound, PlaySoundParams, Sound};
use macroquad::camera::{set_camera, set_default_camera, Camera2D};
use macroquad::prelude::*;
use macroquad::rand::gen_range;

const GRAVITY: f32 = 0.6;
const JUMP_FORCE: f32 = -13.0;
const SUPER_JUMP_MULT: f32 = 1.6;
const MOVE_SPEED: f32 = 4.0;
const ACCEL: f32 = 0.25;
const SCREEN_WIDTH: f32 = 800.0;
const SCREEN_HEIGHT: f32 = 600.0;
const HIGHSCORE_FILE: &str = "highscore.txt";
const SUPER_JUMP_DURATION: u32 = 240;
const SHAKE_DURATION: u32 = 30;
const GONE_DURATION: u32 = 240;
const SPIKE_HEIGHT: f32 = 20.0;

#[derive(PartialEq)]
enum Screen {
    Title,
    Playing,
    Paused,
    Dead,
    LevelWon,
    AllWon,
}

fn move_input() -> f32 {
    let mut dir = 0.0;
    if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
        dir += 1.0;
    }
    if is_key_down(KeyCode::Left) || is_key_down(KeyCode::Q) || is_key_down(KeyCode::A) {
        dir -= 1.0;
    }
    dir
}

fn jump_pressed() -> bool {
    is_key_pressed(KeyCode::Space)
        || is_key_pressed(KeyCode::Up)
        || is_key_pressed(KeyCode::Z)
        || is_key_pressed(KeyCode::W)
}

fn confirm_pressed() -> bool {
    is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space)
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
    max_life: f32,
    color: Color,
    size: f32,
}

fn spawn_burst(particles: &mut Vec<Particle>, x: f32, y: f32, color: Color, count: i32) {
    for _ in 0..count {
        particles.push(Particle {
            x,
            y,
            vx: gen_range(-3.0, 3.0),
            vy: gen_range(-4.0, 1.0),
            life: 30.0,
            max_life: 30.0,
            color,
            size: gen_range(2.0, 5.0),
        });
    }
}

fn update_particles(particles: &mut Vec<Particle>) {
    particles.retain_mut(|p| {
        p.x += p.vx;
        p.y += p.vy;
        p.vy += 0.15;
        p.life -= 1.0;
        p.life > 0.0
    });
}

fn draw_particles(particles: &[Particle]) {
    for p in particles {
        let c = Color::new(p.color.r, p.color.g, p.color.b, p.life / p.max_life);
        draw_circle(p.x, p.y, p.size, c);
    }
}

#[derive(Clone, Copy)]
struct Mobile {
    dx: f32,
    dy: f32,
    amplitude: f32,
    speed: f32,
}

struct Platform {
    rect: Rect,
    base: Vec2,
    prev_pos: Vec2,
    mobile: Option<Mobile>,
    disappearing: bool,
    shake: u32,
    gone: u32,
}

impl Platform {
    fn update(&mut self, time: f32) {
        self.prev_pos = Vec2::new(self.rect.x, self.rect.y);
        if let Some(m) = &self.mobile {
            let offset = (time * m.speed).sin() * m.amplitude;
            self.rect.x = self.base.x + m.dx * offset;
            self.rect.y = self.base.y + m.dy * offset;
        }
        if self.disappearing {
            if self.shake > 0 {
                self.shake -= 1;
                if self.shake == 0 {
                    self.gone = GONE_DURATION;
                }
            } else if self.gone > 0 {
                self.gone -= 1;
            }
        }
    }

    fn solid(&self) -> bool {
        self.gone == 0
    }

    fn player_standing_on(&self, player: &Player) -> bool {
        (player.y + player.height - self.rect.y).abs() < 4.0
            && player.x + player.width > self.rect.x
            && player.x < self.rect.x + self.rect.w
    }

    fn draw(&self, time: f32) {
        if self.gone > 0 {
            return;
        }
        let shake_offset = if self.shake > 0 {
            gen_range(-2.0, 2.0)
        } else {
            0.0
        };
        let color = if self.mobile.is_some() {
            Color::new(0.2, 0.5, 0.8, 1.0)
        } else if self.disappearing {
            Color::new(0.8, 0.5, 0.2, 1.0)
        } else {
            GREEN
        };
        draw_rectangle(
            self.rect.x + shake_offset,
            self.rect.y,
            self.rect.w,
            self.rect.h,
            color,
        );
        let _ = time;
    }
}

struct PlatformDef {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    mobile: Option<Mobile>,
    disappearing: bool,
}

impl PlatformDef {
    fn new(x: f32, y: f32, w: f32) -> Self {
        Self {
            x,
            y,
            w,
            h: 20.0,
            mobile: None,
            disappearing: false,
        }
    }

    fn mobile(mut self, dx: f32, dy: f32, amplitude: f32, speed: f32) -> Self {
        self.mobile = Some(Mobile {
            dx,
            dy,
            amplitude,
            speed,
        });
        self
    }

    fn disappearing(mut self) -> Self {
        self.disappearing = true;
        self
    }
}

struct LevelDef {
    width: f32,
    spawn: (f32, f32),
    platforms: Vec<PlatformDef>,
    coins: Vec<(f32, f32)>,
    spikes: Vec<(f32, f32, f32)>,
    enemies: Vec<(f32, f32, f32, f32, f32)>,
    powerup: Option<(f32, f32)>,
    goal: (f32, f32),
}

fn levels() -> Vec<LevelDef> {
    vec![
        LevelDef {
            width: 1600.0,
            spawn: (50.0, 500.0),
            platforms: vec![
                PlatformDef::new(0.0, 550.0, 1600.0),
                PlatformDef::new(150.0, 450.0, 120.0),
                PlatformDef::new(350.0, 380.0, 120.0),
                PlatformDef::new(550.0, 450.0, 120.0).disappearing(),
                PlatformDef::new(750.0, 360.0, 100.0).mobile(1.0, 0.0, 60.0, 1.5),
                PlatformDef::new(950.0, 280.0, 100.0),
                PlatformDef::new(1150.0, 380.0, 120.0).mobile(0.0, 1.0, 50.0, 2.0),
                PlatformDef::new(1300.0, 260.0, 100.0),
                PlatformDef::new(1400.0, 150.0, 200.0),
            ],
            coins: vec![
                (200.0, 410.0),
                (400.0, 340.0),
                (600.0, 410.0),
                (800.0, 320.0),
                (1000.0, 240.0),
                (1500.0, 110.0),
            ],
            spikes: vec![(280.0, 530.0, 60.0), (700.0, 530.0, 80.0), (1100.0, 530.0, 60.0)],
            enemies: vec![(360.0, 350.0, 350.0, 470.0, 2.0)],
            powerup: Some((980.0, 245.0)),
            goal: (1500.0, 90.0),
        },
        LevelDef {
            width: 2000.0,
            spawn: (50.0, 500.0),
            platforms: vec![
                PlatformDef::new(0.0, 550.0, 2000.0),
                PlatformDef::new(120.0, 460.0, 100.0),
                PlatformDef::new(300.0, 380.0, 100.0).disappearing(),
                PlatformDef::new(500.0, 300.0, 100.0).mobile(0.0, 1.0, 40.0, 2.0),
                PlatformDef::new(700.0, 380.0, 120.0),
                PlatformDef::new(900.0, 460.0, 100.0).disappearing(),
                PlatformDef::new(1100.0, 380.0, 100.0).mobile(1.0, 0.0, 70.0, 1.8),
                PlatformDef::new(1300.0, 300.0, 100.0),
                PlatformDef::new(1500.0, 220.0, 100.0),
                PlatformDef::new(1700.0, 140.0, 300.0),
            ],
            coins: vec![
                (170.0, 420.0),
                (350.0, 340.0),
                (550.0, 260.0),
                (760.0, 340.0),
                (950.0, 420.0),
                (1150.0, 340.0),
                (1350.0, 260.0),
                (1800.0, 100.0),
            ],
            spikes: vec![
                (250.0, 530.0, 60.0),
                (650.0, 530.0, 80.0),
                (1000.0, 530.0, 60.0),
                (1450.0, 530.0, 80.0),
            ],
            enemies: vec![
                (710.0, 350.0, 700.0, 820.0, 2.5),
                (1550.0, 520.0, 1550.0, 1700.0, 2.0),
            ],
            powerup: Some((1330.0, 265.0)),
            goal: (1800.0, 80.0),
        },
        LevelDef {
            width: 2200.0,
            spawn: (40.0, 500.0),
            platforms: vec![
                PlatformDef::new(0.0, 550.0, 2200.0),
                PlatformDef::new(100.0, 450.0, 90.0),
                PlatformDef::new(260.0, 360.0, 90.0).disappearing(),
                PlatformDef::new(430.0, 270.0, 90.0).mobile(1.0, 0.0, 50.0, 2.2),
                PlatformDef::new(620.0, 360.0, 100.0),
                PlatformDef::new(800.0, 450.0, 90.0).disappearing(),
                PlatformDef::new(960.0, 360.0, 90.0).mobile(0.0, 1.0, 60.0, 2.0),
                PlatformDef::new(1140.0, 270.0, 90.0),
                PlatformDef::new(1320.0, 360.0, 100.0),
                PlatformDef::new(1500.0, 450.0, 90.0).disappearing(),
                PlatformDef::new(1660.0, 360.0, 90.0).mobile(1.0, 0.0, 60.0, 2.0),
                PlatformDef::new(1840.0, 270.0, 90.0),
                PlatformDef::new(2000.0, 150.0, 200.0),
            ],
            coins: vec![
                (145.0, 410.0),
                (305.0, 320.0),
                (475.0, 230.0),
                (670.0, 320.0),
                (1005.0, 320.0),
                (1185.0, 230.0),
                (1365.0, 320.0),
                (2050.0, 110.0),
            ],
            spikes: vec![
                (200.0, 530.0, 60.0),
                (560.0, 530.0, 80.0),
                (900.0, 530.0, 60.0),
                (1250.0, 530.0, 80.0),
                (1600.0, 530.0, 60.0),
                (1900.0, 530.0, 80.0),
            ],
            enemies: vec![
                (630.0, 330.0, 620.0, 720.0, 2.5),
                (1330.0, 330.0, 1320.0, 1420.0, 3.0),
            ],
            powerup: Some((1170.0, 235.0)),
            goal: (2080.0, 90.0),
        },
    ]
}

struct Player {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    vx: f32,
    vy: f32,
    on_ground: bool,
    facing_right: bool,
    jumps_left: u8,
}

impl Player {
    fn new(x: f32, y: f32) -> Self {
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

    fn update(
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

    fn draw(&self) {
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

struct Coin {
    x: f32,
    y: f32,
    collected: bool,
    animation: f32,
}

impl Coin {
    fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            collected: false,
            animation: 0.0,
        }
    }

    fn update(&mut self, player: &Player) -> bool {
        self.animation += 0.1;
        if self.collected {
            return false;
        }
        if player.x < self.x + 20.0
            && player.x + player.width > self.x
            && player.y < self.y + 20.0
            && player.y + player.height > self.y
        {
            self.collected = true;
            return true;
        }
        false
    }

    fn draw(&self) {
        if self.collected {
            return;
        }
        let bounce = (self.animation).sin() * 3.0;
        draw_circle(self.x + 10.0, self.y + 10.0 + bounce, 10.0, YELLOW);
        draw_circle(self.x + 10.0, self.y + 10.0 + bounce, 6.0, GOLD);
    }
}

struct Enemy {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    vx: f32,
    min_x: f32,
    max_x: f32,
}

impl Enemy {
    fn update(&mut self) {
        self.x += self.vx;
        if self.x < self.min_x {
            self.x = self.min_x;
            self.vx = -self.vx;
        }
        if self.x + self.w > self.max_x {
            self.x = self.max_x - self.w;
            self.vx = -self.vx;
        }
    }

    fn hits(&self, player: &Player) -> bool {
        player.x < self.x + self.w
            && player.x + player.width > self.x
            && player.y < self.y + self.h
            && player.y + player.height > self.y
    }

    fn draw(&self) {
        draw_rectangle(self.x, self.y, self.w, self.h, RED);
        draw_circle(self.x + 8.0, self.y + 10.0, 3.0, WHITE);
        draw_circle(self.x + self.w - 8.0, self.y + 10.0, 3.0, WHITE);
        draw_line(self.x + 5.0, self.y + 5.0, self.x + 12.0, self.y + 8.0, 2.0, BLACK);
        draw_line(
            self.x + self.w - 5.0,
            self.y + 5.0,
            self.x + self.w - 12.0,
            self.y + 8.0,
            2.0,
            BLACK,
        );
    }
}

struct Spike {
    x: f32,
    y: f32,
    w: f32,
}

impl Spike {
    fn hits(&self, player: &Player) -> bool {
        player.x < self.x + self.w
            && player.x + player.width > self.x
            && player.y < self.y + SPIKE_HEIGHT
            && player.y + player.height > self.y + 8.0
    }

    fn draw(&self) {
        let count = (self.w / 20.0) as i32;
        for i in 0..count {
            let x = self.x + i as f32 * 20.0;
            draw_triangle(
                Vec2::new(x, self.y + SPIKE_HEIGHT),
                Vec2::new(x + 10.0, self.y),
                Vec2::new(x + 20.0, self.y + SPIKE_HEIGHT),
                Color::new(0.6, 0.6, 0.65, 1.0),
            );
        }
    }
}

struct PowerUp {
    x: f32,
    y: f32,
    taken: bool,
    animation: f32,
}

impl PowerUp {
    fn update(&mut self, player: &Player) -> bool {
        self.animation += 0.1;
        if self.taken {
            return false;
        }
        if player.x < self.x + 20.0
            && player.x + player.width > self.x
            && player.y < self.y + 35.0
            && player.y + player.height > self.y
        {
            self.taken = true;
            return true;
        }
        false
    }

    fn draw(&self) {
        if self.taken {
            return;
        }
        let bounce = (self.animation).sin() * 3.0;
        let y = self.y + bounce;
        draw_rectangle(self.x + 5.0, y, 10.0, 8.0, GRAY);
        draw_rectangle(self.x, y + 8.0, 20.0, 27.0, PURPLE);
        draw_rectangle(self.x + 3.0, y + 14.0, 14.0, 12.0, Color::new(0.8, 0.4, 1.0, 1.0));
    }
}

fn load_highscore() -> Option<f32> {
    std::fs::read_to_string(HIGHSCORE_FILE)
        .ok()?
        .trim()
        .parse()
        .ok()
}

fn save_highscore(time: f32) {
    let _ = std::fs::write(HIGHSCORE_FILE, format!("{:.2}", time));
}

fn format_time(t: f32) -> String {
    let mins = (t / 60.0) as i32;
    let secs = t % 60.0;
    format!("{:02}:{:04.1}", mins, secs)
}

struct Game {
    screen: Screen,
    levels: Vec<LevelDef>,
    level_index: usize,
    level_width: f32,
    player: Player,
    platforms: Vec<Platform>,
    coins: Vec<Coin>,
    coins_collected: usize,
    total_coins: usize,
    enemies: Vec<Enemy>,
    spikes: Vec<Spike>,
    powerup: Option<PowerUp>,
    particles: Vec<Particle>,
    super_jump_frames: u32,
    level_frames: u32,
    total_frames: u32,
    best_time: Option<f32>,
    new_record: bool,
    goal_x: f32,
    goal_y: f32,
    camera: Camera2D,
    frames: u32,
}

impl Game {
    fn new() -> Self {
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
        self.platforms = def
            .platforms
            .iter()
            .map(|p| Platform {
                rect: Rect::new(p.x, p.y, p.w, p.h),
                base: vec2(p.x, p.y),
                prev_pos: vec2(p.x, p.y),
                mobile: p.mobile,
                disappearing: p.disappearing,
                shake: 0,
                gone: 0,
            })
            .collect();
        self.coins = def.coins.iter().map(|&(x, y)| Coin::new(x, y)).collect();
        self.coins_collected = 0;
        self.total_coins = self.coins.len();
        self.enemies = def
            .enemies
            .iter()
            .map(|&(x, y, min_x, max_x, vx)| Enemy {
                x,
                y,
                w: 30.0,
                h: 30.0,
                vx,
                min_x,
                max_x,
            })
            .collect();
        self.spikes = def
            .spikes
            .iter()
            .map(|&(x, y, w)| Spike { x, y, w })
            .collect();
        self.powerup = def.powerup.map(|(x, y)| PowerUp {
            x,
            y,
            taken: false,
            animation: 0.0,
        });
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
        let target_x = (self.player.x + self.player.width / 2.0)
            .clamp(SCREEN_WIDTH / 2.0, (self.level_width - SCREEN_WIDTH / 2.0).max(SCREEN_WIDTH / 2.0));
        self.camera.target = vec2(target_x, SCREEN_HEIGHT / 2.0);
    }

    fn level_time(&self) -> f32 {
        self.level_frames as f32 / 60.0
    }

    fn total_time(&self) -> f32 {
        self.total_frames as f32 / 60.0
    }

    fn update(&mut self, jump_sound: &Sound, coin_sound: &Sound) {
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

        // Porter le joueur sur les plateformes mobiles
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

        // Activer les plateformes qui disparaissent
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

        // Collisions avec les spikes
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

    fn draw_background(&self) {
        let t = 0.3 + 0.2 * ((self.frames as f32) * 0.005).sin();
        clear_background(Color::new(0.5, 0.7 + t * 0.1, 1.0, 1.0));
        for i in 0..3 {
            let cloud_x = ((self.frames as f32 * 0.5 + i as f32 * 300.0) % 1000.0) - 100.0;
            draw_circle(cloud_x, 80.0 + i as f32 * 40.0, 30.0, WHITE);
            draw_circle(cloud_x + 25.0, 85.0 + i as f32 * 40.0, 20.0, WHITE);
            draw_circle(cloud_x - 25.0, 85.0 + i as f32 * 40.0, 20.0, WHITE);
        }
    }

    fn draw_world(&self) {
        set_camera(&self.camera);

        for platform in &self.platforms {
            platform.draw(self.frames as f32 / 60.0);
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

    fn draw_hud(&self) {
        draw_text(
            &format!(
                "Niveau {}/{} - Pièces : {}/{}",
                self.level_index + 1,
                self.levels.len(),
                self.coins_collected,
                self.total_coins
            ),
            10.0,
            30.0,
            25.0,
            WHITE,
        );
        draw_text(
            &format!("Temps : {}", format_time(self.level_time())),
            SCREEN_WIDTH - 190.0,
            30.0,
            30.0,
            WHITE,
        );
        if let Some(best) = self.best_time {
            draw_text(
                &format!("Record total : {}", format_time(best)),
                SCREEN_WIDTH - 210.0,
                60.0,
                20.0,
                YELLOW,
            );
        }
        if self.super_jump_frames > 0 {
            draw_text(
                "SUPER SAUT !",
                SCREEN_WIDTH / 2.0 - 90.0,
                30.0,
                30.0,
                PURPLE,
            );
        }
        draw_text(
            "Flèches/QD : bouger, Espace : sauter (2x), Échap : pause",
            10.0,
            SCREEN_HEIGHT - 10.0,
            20.0,
            WHITE,
        );
    }

    fn draw_overlay(&self) {
        match self.screen {
            Screen::Paused => {
                draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_text("PAUSE", SCREEN_WIDTH / 2.0 - 80.0, SCREEN_HEIGHT / 2.0 - 60.0, 50.0, WHITE);
                draw_text(
                    "Échap : reprendre - R : recommencer - M : menu",
                    SCREEN_WIDTH / 2.0 - 230.0,
                    SCREEN_HEIGHT / 2.0 + 20.0,
                    25.0,
                    GRAY,
                );
            }
            Screen::Dead => {
                draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.4, 0.0, 0.0, 0.6));
                draw_text(
                    "GAME OVER",
                    SCREEN_WIDTH / 2.0 - 130.0,
                    SCREEN_HEIGHT / 2.0 - 30.0,
                    50.0,
                    RED,
                );
                draw_text(
                    "R : réessayer - M : menu",
                    SCREEN_WIDTH / 2.0 - 140.0,
                    SCREEN_HEIGHT / 2.0 + 40.0,
                    25.0,
                    WHITE,
                );
            }
            Screen::LevelWon => {
                draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_text(
                    &format!("NIVEAU {} TERMINÉ !", self.level_index + 1),
                    SCREEN_WIDTH / 2.0 - 220.0,
                    SCREEN_HEIGHT / 2.0 - 60.0,
                    40.0,
                    YELLOW,
                );
                draw_text(
                    &format!("Temps : {}", format_time(self.level_time())),
                    SCREEN_WIDTH / 2.0 - 100.0,
                    SCREEN_HEIGHT / 2.0,
                    30.0,
                    WHITE,
                );
                draw_text(
                    &format!("Pièces : {}/{}", self.coins_collected, self.total_coins),
                    SCREEN_WIDTH / 2.0 - 120.0,
                    SCREEN_HEIGHT / 2.0 + 40.0,
                    25.0,
                    WHITE,
                );
                draw_text(
                    "N ou Entrée : niveau suivant",
                    SCREEN_WIDTH / 2.0 - 170.0,
                    SCREEN_HEIGHT / 2.0 + 100.0,
                    25.0,
                    GRAY,
                );
            }
            Screen::AllWon => {
                draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.6));
                draw_text(
                    "TOUS LES NIVEAUX TERMINÉS !",
                    SCREEN_WIDTH / 2.0 - 280.0,
                    SCREEN_HEIGHT / 2.0 - 80.0,
                    40.0,
                    YELLOW,
                );
                draw_text(
                    &format!("Temps total : {}", format_time(self.total_time())),
                    SCREEN_WIDTH / 2.0 - 150.0,
                    SCREEN_HEIGHT / 2.0 - 10.0,
                    30.0,
                    WHITE,
                );
                if self.new_record {
                    draw_text(
                        "NOUVEAU RECORD !",
                        SCREEN_WIDTH / 2.0 - 130.0,
                        SCREEN_HEIGHT / 2.0 + 50.0,
                        30.0,
                        GOLD,
                    );
                }
                draw_text(
                    "R ou Entrée : menu",
                    SCREEN_WIDTH / 2.0 - 130.0,
                    SCREEN_HEIGHT / 2.0 + 110.0,
                    25.0,
                    GRAY,
                );
            }
            _ => {}
        }
    }

    fn draw_title(&self) {
        draw_text(
            "PLATEFORMEUR RUST",
            SCREEN_WIDTH / 2.0 - 230.0,
            150.0,
            60.0,
            WHITE,
        );
        draw_text(
            "un jeu macroquad - Mistral Game Test",
            SCREEN_WIDTH / 2.0 - 200.0,
            200.0,
            25.0,
            WHITE,
        );
        let lines = [
            "Flèches ou Q/D : se déplacer",
            "Espace : sauter (double saut possible en l'air)",
            "Échap : pause - R : recommencer - M : menu",
            "",
            "Collecte les pièces, évite les spikes et les ennemis,",
            "atteins le drapeau à droite de chaque niveau !",
            "Les plateformes bleues bougent, les orange disparaissent.",
        ];
        for (i, line) in lines.iter().enumerate() {
            draw_text(line, SCREEN_WIDTH / 2.0 - 280.0, 260.0 + i as f32 * 30.0, 22.0, WHITE);
        }
        if let Some(best) = self.best_time {
            draw_text(
                &format!("Meilleur temps total : {}", format_time(best)),
                SCREEN_WIDTH / 2.0 - 180.0,
                520.0,
                25.0,
                YELLOW,
            );
        }
        if (self.frames / 30) % 2 == 0 {
            draw_text(
                "Appuie sur Entrée pour commencer",
                SCREEN_WIDTH / 2.0 - 200.0,
                560.0,
                25.0,
                WHITE,
            );
        }
    }

    fn draw(&self) {
        self.draw_background();
        if self.screen != Screen::Title {
            self.draw_world();
            self.draw_hud();
            self.draw_overlay();
        } else {
            self.draw_title();
        }
    }
}

#[macroquad::main("Plateformeur Rust - Mistral Game Test")]
async fn main() {
    let jump_sound = load_sound("assets/jump.wav").await.unwrap();
    let coin_sound = load_sound("assets/coin.wav").await.unwrap();
    let mut game = Game::new();
    loop {
        game.update(&jump_sound, &coin_sound);
        game.draw();
        next_frame().await;
    }
}
