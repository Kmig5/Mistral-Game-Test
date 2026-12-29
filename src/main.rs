use macroquad::audio::{load_sound, play_sound, PlaySoundParams, Sound};
use macroquad::prelude::*;
use macroquad::rand::gen_range;
use std::time::Instant;

const GRAVITY: f32 = 0.6;
const JUMP_FORCE: f32 = -13.0;
const SUPER_JUMP_MULT: f32 = 1.6;
const MOVE_SPEED: f32 = 4.0;
const ACCEL: f32 = 0.25;
const SCREEN_WIDTH: f32 = 800.0;
const SCREEN_HEIGHT: f32 = 600.0;
const HIGHSCORE_FILE: &str = "highscore.txt";
const SUPER_JUMP_DURATION: u32 = 240;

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
        platforms: &[Rect],
        jump_force: f32,
        particles: &mut Vec<Particle>,
        jump_sound: &Sound,
    ) -> bool {
        let target_vx = if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            self.facing_right = true;
            MOVE_SPEED
        } else if is_key_down(KeyCode::Left)
            || is_key_down(KeyCode::Q)
            || is_key_down(KeyCode::A)
        {
            self.facing_right = false;
            -MOVE_SPEED
        } else {
            0.0
        };
        self.vx += (target_vx - self.vx) * ACCEL;

        let jump_pressed = is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up)
            || is_key_pressed(KeyCode::Z)
            || is_key_pressed(KeyCode::W);
        if jump_pressed {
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
        if self.x + self.width > SCREEN_WIDTH {
            self.x = SCREEN_WIDTH - self.width;
        }

        self.on_ground = false;
        for platform in platforms {
            if self.intersects(platform) {
                if self.vy > 0.0 && self.y + self.height - self.vy <= platform.y {
                    self.y = platform.y - self.height;
                    self.vy = 0.0;
                    self.on_ground = true;
                } else if self.vy < 0.0 {
                    self.y = platform.y + platform.h;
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
    player: Player,
    platforms: Vec<Rect>,
    coins: Vec<Coin>,
    coins_collected: usize,
    total_coins: usize,
    enemy: Enemy,
    powerup: PowerUp,
    particles: Vec<Particle>,
    super_jump_frames: u32,
    start: Instant,
    finish_time: f32,
    best_time: Option<f32>,
    new_record: bool,
    won: bool,
    lost: bool,
    goal_x: f32,
    goal_y: f32,
    frames: u32,
}

impl Game {
    fn new() -> Self {
        let platforms = vec![
            Rect::new(0.0, 550.0, SCREEN_WIDTH, 50.0),
            Rect::new(150.0, 450.0, 120.0, 20.0),
            Rect::new(350.0, 380.0, 120.0, 20.0),
            Rect::new(550.0, 450.0, 120.0, 20.0),
            Rect::new(250.0, 280.0, 100.0, 20.0),
            Rect::new(500.0, 250.0, 100.0, 20.0),
            Rect::new(650.0, 150.0, 150.0, 20.0),
        ];

        let coins = vec![
            Coin::new(200.0, 410.0),
            Coin::new(400.0, 340.0),
            Coin::new(600.0, 410.0),
            Coin::new(300.0, 240.0),
            Coin::new(550.0, 210.0),
            Coin::new(700.0, 110.0),
        ];
        let total_coins = coins.len();

        Self {
            player: Player::new(50.0, 500.0),
            platforms,
            coins,
            coins_collected: 0,
            total_coins,
            enemy: Enemy {
                x: 360.0,
                y: 350.0,
                w: 30.0,
                h: 30.0,
                vx: 2.0,
                min_x: 350.0,
                max_x: 470.0,
            },
            powerup: PowerUp {
                x: 290.0,
                y: 245.0,
                taken: false,
                animation: 0.0,
            },
            particles: Vec::new(),
            super_jump_frames: 0,
            start: Instant::now(),
            finish_time: 0.0,
            best_time: load_highscore(),
            new_record: false,
            won: false,
            lost: false,
            goal_x: 720.0,
            goal_y: 90.0,
            frames: 0,
        }
    }

    fn update(&mut self, jump_sound: &Sound, coin_sound: &Sound) {
        self.frames += 1;

        if self.won || self.lost {
            if is_key_pressed(KeyCode::R) {
                *self = Game::new();
            }
            return;
        }

        if self.super_jump_frames > 0 {
            self.super_jump_frames -= 1;
        }
        let jump_force = if self.super_jump_frames > 0 {
            JUMP_FORCE * SUPER_JUMP_MULT
        } else {
            JUMP_FORCE
        };

        let fell = self
            .player
            .update(&self.platforms, jump_force, &mut self.particles, jump_sound);
        update_particles(&mut self.particles);
        self.enemy.update();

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

        if self.powerup.update(&self.player) {
            self.super_jump_frames = SUPER_JUMP_DURATION;
            spawn_burst(
                &mut self.particles,
                self.powerup.x + 10.0,
                self.powerup.y + 15.0,
                PURPLE,
                12,
            );
        }

        if self.enemy.hits(&self.player) || fell {
            self.lost = true;
            self.finish_time = self.start.elapsed().as_secs_f32();
            return;
        }

        if self.player.x + self.player.width > self.goal_x
            && self.player.y < self.goal_y + 60.0
            && self.player.y + self.player.height > self.goal_y
        {
            self.won = true;
            self.finish_time = self.start.elapsed().as_secs_f32();
            self.new_record = match self.best_time {
                Some(best) if self.finish_time >= best => false,
                _ => {
                    save_highscore(self.finish_time);
                    self.best_time = Some(self.finish_time);
                    true
                }
            };
        }
    }

    fn draw(&self) {
        let t = 0.3 + 0.2 * ((self.frames as f32) * 0.005).sin();
        clear_background(Color::new(0.5, 0.7 + t * 0.1, 1.0, 1.0));

        for i in 0..3 {
            let cloud_x = ((self.frames as f32 * 0.5 + i as f32 * 300.0) % 1000.0) - 100.0;
            draw_circle(cloud_x, 80.0 + i as f32 * 40.0, 30.0, WHITE);
            draw_circle(cloud_x + 25.0, 85.0 + i as f32 * 40.0, 20.0, WHITE);
            draw_circle(cloud_x - 25.0, 85.0 + i as f32 * 40.0, 20.0, WHITE);
        }

        for platform in &self.platforms {
            draw_rectangle(platform.x, platform.y, platform.w, platform.h, GREEN);
            draw_rectangle(
                platform.x,
                platform.y,
                platform.w,
                5.0,
                Color::new(0.2, 0.6, 0.2, 1.0),
            );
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
        self.powerup.draw();
        self.enemy.draw();
        self.player.draw();
        draw_particles(&self.particles);

        let elapsed = if self.won || self.lost {
            self.finish_time
        } else {
            self.start.elapsed().as_secs_f32()
        };
        draw_text(
            &format!("Pièces : {}/{}", self.coins_collected, self.total_coins),
            10.0,
            30.0,
            30.0,
            WHITE,
        );
        draw_text(
            &format!("Temps : {}", format_time(elapsed)),
            SCREEN_WIDTH - 190.0,
            30.0,
            30.0,
            WHITE,
        );
        if let Some(best) = self.best_time {
            draw_text(
                &format!("Record : {}", format_time(best)),
                SCREEN_WIDTH - 190.0,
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
            "Flèches/QD : bouger, Espace : sauter (2x possible), R : recommencer",
            10.0,
            SCREEN_HEIGHT - 10.0,
            20.0,
            WHITE,
        );

        if self.won {
            draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_text(
                "BRAVO ! Tu as gagné !",
                SCREEN_WIDTH / 2.0 - 200.0,
                SCREEN_HEIGHT / 2.0 - 60.0,
                40.0,
                YELLOW,
            );
            draw_text(
                &format!("Temps : {}", format_time(self.finish_time)),
                SCREEN_WIDTH / 2.0 - 100.0,
                SCREEN_HEIGHT / 2.0,
                30.0,
                WHITE,
            );
            draw_text(
                &format!("Pièces collectées : {}/{}", self.coins_collected, self.total_coins),
                SCREEN_WIDTH / 2.0 - 180.0,
                SCREEN_HEIGHT / 2.0 + 40.0,
                25.0,
                WHITE,
            );
            if self.new_record {
                draw_text(
                    "NOUVEAU RECORD !",
                    SCREEN_WIDTH / 2.0 - 130.0,
                    SCREEN_HEIGHT / 2.0 + 80.0,
                    30.0,
                    GOLD,
                );
            }
            draw_text(
                "Appuie sur R pour rejouer",
                SCREEN_WIDTH / 2.0 - 140.0,
                SCREEN_HEIGHT / 2.0 + 120.0,
                20.0,
                GRAY,
            );
        }

        if self.lost {
            draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.4, 0.0, 0.0, 0.6));
            draw_text(
                "GAME OVER",
                SCREEN_WIDTH / 2.0 - 130.0,
                SCREEN_HEIGHT / 2.0 - 30.0,
                50.0,
                RED,
            );
            draw_text(
                "Appuie sur R pour réessayer",
                SCREEN_WIDTH / 2.0 - 150.0,
                SCREEN_HEIGHT / 2.0 + 40.0,
                25.0,
                WHITE,
            );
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
