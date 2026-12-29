use crate::consts::GONE_DURATION;
use crate::player::Player;
use macroquad::prelude::*;
use macroquad::rand::gen_range;

#[derive(Clone, Copy)]
pub struct Mobile {
    dx: f32,
    dy: f32,
    amplitude: f32,
    speed: f32,
}

pub struct Platform {
    pub rect: Rect,
    pub prev_pos: Vec2,
    pub disappearing: bool,
    pub shake: u32,
    pub gone: u32,
    base: Vec2,
    mobile: Option<Mobile>,
}

impl Platform {
    pub fn from_def(def: &PlatformDef) -> Self {
        Self {
            rect: Rect::new(def.x, def.y, def.w, def.h),
            base: vec2(def.x, def.y),
            prev_pos: vec2(def.x, def.y),
            mobile: def.mobile,
            disappearing: def.disappearing,
            shake: 0,
            gone: 0,
        }
    }

    pub fn update(&mut self, time: f32) {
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

    pub fn solid(&self) -> bool {
        self.gone == 0
    }

    pub fn player_standing_on(&self, player: &Player) -> bool {
        (player.y + player.height - self.rect.y).abs() < 4.0
            && player.x + player.width > self.rect.x
            && player.x < self.rect.x + self.rect.w
    }

    pub fn draw(&self) {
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
    }
}

pub struct PlatformDef {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    mobile: Option<Mobile>,
    disappearing: bool,
}

impl PlatformDef {
    pub fn new(x: f32, y: f32, w: f32) -> Self {
        Self {
            x,
            y,
            w,
            h: 20.0,
            mobile: None,
            disappearing: false,
        }
    }

    pub fn mobile(mut self, dx: f32, dy: f32, amplitude: f32, speed: f32) -> Self {
        self.mobile = Some(Mobile {
            dx,
            dy,
            amplitude,
            speed,
        });
        self
    }

    pub fn disappearing(mut self) -> Self {
        self.disappearing = true;
        self
    }
}

pub struct LevelDef {
    pub width: f32,
    pub spawn: (f32, f32),
    pub platforms: Vec<PlatformDef>,
    pub coins: Vec<(f32, f32)>,
    pub spikes: Vec<(f32, f32, f32)>,
    pub enemies: Vec<(f32, f32, f32, f32, f32)>,
    pub powerup: Option<(f32, f32)>,
    pub goal: (f32, f32),
}

pub fn levels() -> Vec<LevelDef> {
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
