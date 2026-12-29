use macroquad::prelude::*;

const GRAVITY: f32 = 0.6;
const JUMP_FORCE: f32 = -13.0;
const MOVE_SPEED: f32 = 4.0;
const SCREEN_WIDTH: f32 = 800.0;
const SCREEN_HEIGHT: f32 = 600.0;

struct Player {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    vx: f32,
    vy: f32,
    on_ground: bool,
    facing_right: bool,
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
        }
    }

    fn update(&mut self, platforms: &[Rect]) {
        // Horizontal movement
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            self.vx = MOVE_SPEED;
            self.facing_right = true;
        } else if is_key_down(KeyCode::Left) || is_key_down(KeyCode::Q)
            || is_key_down(KeyCode::A)
        {
            self.vx = -MOVE_SPEED;
            self.facing_right = false;
        } else {
            self.vx = 0.0;
        }

        // Jump
        if (is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::Up)
            || is_key_pressed(KeyCode::Z)
            || is_key_pressed(KeyCode::W))
            && self.on_ground
        {
            self.vy = JUMP_FORCE;
            self.on_ground = false;
        }

        // Gravity
        self.vy += GRAVITY;

        // Apply velocity
        self.x += self.vx;
        self.y += self.vy;

        // Keep in screen bounds horizontally
        if self.x < 0.0 {
            self.x = 0.0;
        }
        if self.x + self.width > SCREEN_WIDTH {
            self.x = SCREEN_WIDTH - self.width;
        }

        // Collision with platforms
        self.on_ground = false;
        for platform in platforms {
            if self.intersects(platform) {
                // Coming from above
                if self.vy > 0.0 && self.y + self.height - self.vy <= platform.y {
                    self.y = platform.y - self.height;
                    self.vy = 0.0;
                    self.on_ground = true;
                }
                // Hitting head from below
                else if self.vy < 0.0 {
                    self.y = platform.y + platform.h;
                    self.vy = 0.0;
                }
            }
        }

        // Fall off screen = death/respawn handled by game
        if self.y > SCREEN_HEIGHT + 100.0 {
            self.y = 100.0;
            self.x = 50.0;
            self.vy = 0.0;
        }
    }

    fn intersects(&self, other: &Rect) -> bool {
        self.x < other.x + other.w
            && self.x + self.width > other.x
            && self.y < other.y + other.h
            && self.y + self.height > other.y
    }

    fn draw(&self) {
        let color = if self.facing_right {
            BLUE
        } else {
            PURPLE
        };
        draw_rectangle(self.x, self.y, self.width, self.height, color);
        // Eyes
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

    fn update(&mut self, player: &Player) {
        self.animation += 0.1;
        if self.collected {
            return;
        }
        // Coin is 20x20
        if player.x < self.x + 20.0
            && player.x + player.width > self.x
            && player.y < self.y + 20.0
            && player.y + player.height > self.y
        {
            self.collected = true;
        }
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

struct Game {
    player: Player,
    platforms: Vec<Rect>,
    coins: Vec<Coin>,
    coins_collected: usize,
    total_coins: usize,
    won: bool,
    goal_x: f32,
    goal_y: f32,
    frames: u32,
}

impl Game {
    fn new() -> Self {
        let platforms = vec![
            // Ground
            Rect::new(0.0, 550.0, SCREEN_WIDTH, 50.0),
            // Platforms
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
            won: false,
            goal_x: 720.0,
            goal_y: 90.0,
            frames: 0,
        }
    }

    fn update(&mut self) {
        self.frames += 1;
        if self.won {
            return;
        }

        self.player.update(&self.platforms);

        for coin in &mut self.coins {
            coin.update(&self.player);
            if coin.collected {
                // Count newly collected
            }
        }
        self.coins_collected = self.coins.iter().filter(|c| c.collected).count();

        // Check goal (top-right platform)
        if self.player.x + self.player.width > self.goal_x
            && self.player.y < self.goal_y + 60.0
            && self.player.y + self.player.height > self.goal_y
        {
            self.won = true;
        }
    }

    fn draw(&self) {
        // Sky gradient
        let t = 0.3 + 0.2 * ((self.frames as f32) * 0.005).sin();
        clear_background(Color::new(0.5, 0.7 + t * 0.1, 1.0, 1.0));

        // Clouds (decorative)
        for i in 0..3 {
            let cloud_x = ((self.frames as f32 * 0.5 + i as f32 * 300.0) % 1000.0) - 100.0;
            draw_circle(cloud_x, 80.0 + i as f32 * 40.0, 30.0, WHITE);
            draw_circle(cloud_x + 25.0, 85.0 + i as f32 * 40.0, 20.0, WHITE);
            draw_circle(cloud_x - 25.0, 85.0 + i as f32 * 40.0, 20.0, WHITE);
        }

        // Platforms
        for platform in &self.platforms {
            draw_rectangle(platform.x, platform.y, platform.w, platform.h, GREEN);
            draw_rectangle(platform.x, platform.y, platform.w, 5.0, Color::new(0.2, 0.6, 0.2, 1.0));
        }

        // Goal flag
        draw_line(
            self.goal_x,
            self.goal_y,
            self.goal_x,
            self.goal_y + 60.0,
            3.0,
            BLACK,
        );
        let flag_wave = ((self.frames as f32) * 0.1).sin() * 5.0;
        draw_triangle(
            Vec2::new(self.goal_x, self.goal_y),
            Vec2::new(self.goal_x + 30.0, self.goal_y + 10.0 + flag_wave),
            Vec2::new(self.goal_x, self.goal_y + 25.0),
            RED,
        );

        // Coins
        for coin in &self.coins {
            coin.draw();
        }

        // Player
        self.player.draw();

        // UI
        draw_text(
            &format!("Pièces : {}/{}", self.coins_collected, self.total_coins),
            10.0,
            30.0,
            30.0,
            WHITE,
        );
        draw_text(
            "Flèches/QD pour bouger, Espace pour sauter",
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
                SCREEN_HEIGHT / 2.0,
                40.0,
                YELLOW,
            );
            draw_text(
                &format!("Pièces collectées : {}/{}", self.coins_collected, self.total_coins),
                SCREEN_WIDTH / 2.0 - 180.0,
                SCREEN_HEIGHT / 2.0 + 50.0,
                25.0,
                WHITE,
            );
            draw_text(
                "Ferme la fenêtre pour rejouer",
                SCREEN_WIDTH / 2.0 - 150.0,
                SCREEN_HEIGHT / 2.0 + 90.0,
                20.0,
                GRAY,
            );
        }
    }
}

#[macroquad::main("Plateformeur Rust - Mistral Game Test")]
async fn main() {
    let mut game = Game::new();
    loop {
        game.update();
        game.draw();
        next_frame().await;
    }
}
