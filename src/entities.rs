use crate::consts::SPIKE_HEIGHT;
use crate::player::Player;
use macroquad::prelude::*;

pub struct Coin {
    pub x: f32,
    pub y: f32,
    collected: bool,
    animation: f32,
}

impl Coin {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            collected: false,
            animation: 0.0,
        }
    }

    pub fn update(&mut self, player: &Player) -> bool {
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

    pub fn draw(&self) {
        if self.collected {
            return;
        }
        let bounce = (self.animation).sin() * 3.0;
        draw_circle(self.x + 10.0, self.y + 10.0 + bounce, 10.0, YELLOW);
        draw_circle(self.x + 10.0, self.y + 10.0 + bounce, 6.0, GOLD);
    }
}

pub struct Enemy {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    vx: f32,
    min_x: f32,
    max_x: f32,
}

impl Enemy {
    pub fn new(x: f32, y: f32, min_x: f32, max_x: f32, vx: f32) -> Self {
        Self {
            x,
            y,
            w: 30.0,
            h: 30.0,
            vx,
            min_x,
            max_x,
        }
    }

    pub fn update(&mut self) {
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

    pub fn hits(&self, player: &Player) -> bool {
        player.x < self.x + self.w
            && player.x + player.width > self.x
            && player.y < self.y + self.h
            && player.y + player.height > self.y
    }

    pub fn draw(&self) {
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

pub struct Spike {
    x: f32,
    y: f32,
    w: f32,
}

impl Spike {
    pub fn new(x: f32, y: f32, w: f32) -> Self {
        Self { x, y, w }
    }

    pub fn hits(&self, player: &Player) -> bool {
        player.x < self.x + self.w
            && player.x + player.width > self.x
            && player.y < self.y + SPIKE_HEIGHT
            && player.y + player.height > self.y + 8.0
    }

    pub fn draw(&self) {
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

pub struct PowerUp {
    pub x: f32,
    pub y: f32,
    taken: bool,
    animation: f32,
}

impl PowerUp {
    pub fn new(x: f32, y: f32) -> Self {
        Self {
            x,
            y,
            taken: false,
            animation: 0.0,
        }
    }

    pub fn update(&mut self, player: &Player) -> bool {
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

    pub fn draw(&self) {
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
