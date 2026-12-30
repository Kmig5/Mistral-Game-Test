use crate::consts::*;
use crate::difficulty::Difficulty;
use crate::display;
use crate::entities::Projectile;
use crate::particle::{spawn_burst, Particle};
use crate::player::Player;
use macroquad::prelude::*;

const SLAM_WINDUP: u32 = 34;
const SLAM_HIT: u32 = 16;
const SLAM_CD: u32 = 130;
const SLAM_RADIUS: f32 = 150.0;
const BOSS_DAMAGE: i32 = 2;

#[derive(Clone, Copy, PartialEq)]
pub enum BossKind {
    Guardian,
    Shadow,
    DarkKing,
}

impl BossKind {
    pub fn name(self) -> &'static str {
        match self {
            BossKind::Guardian => "LE GARDIEN",
            BossKind::Shadow => "LE SEIGNEUR DES OMBRES",
            BossKind::DarkKing => "LE ROI DES TÉNÈBRES",
        }
    }
    pub fn body_color(self) -> Color {
        match self {
            BossKind::Guardian => Color::new(0.35, 0.2, 0.5, 1.0),
            BossKind::Shadow => Color::new(0.5, 0.12, 0.16, 1.0),
            BossKind::DarkKing => Color::new(0.12, 0.22, 0.16, 1.0),
        }
    }
    pub fn eye_color(self) -> Color {
        match self {
            BossKind::Guardian => Color::new(0.8, 0.5, 1.0, 1.0),
            BossKind::Shadow => Color::new(1.0, 0.4, 0.3, 1.0),
            BossKind::DarkKing => Color::new(0.5, 1.0, 0.5, 1.0),
        }
    }
    pub fn max_hp(self) -> i32 {
        match self {
            BossKind::Guardian => 12,
            BossKind::Shadow => 16,
            BossKind::DarkKing => 22,
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            BossKind::Guardian => 1.1,
            BossKind::Shadow => 1.3,
            BossKind::DarkKing => 1.5,
        }
    }
    /// Taille du corps (rayon de base).
    pub fn size(self) -> f32 {
        match self {
            BossKind::Guardian => 150.0,
            BossKind::Shadow => 165.0,
            BossKind::DarkKing => 185.0,
        }
    }
}

pub struct Boss {
    pub kind: BossKind,
    pub x: f32,
    pub width: f32,
    pub height: f32,
    hp: i32,
    kb_vx: f32,
    facing_right: bool,
    anim_frame: f32,
    attack_timer: u32,
    cooldown: u32,
    hurt_timer: u32,
    dead_timer: u32,
    difficulty: Difficulty,
    phase: u8,
    shot_cooldown: u32,
    arena_center: f32,
}

impl Boss {
    pub fn new(kind: BossKind, x: f32, difficulty: Difficulty) -> Self {
        Self {
            kind,
            x,
            width: BOSS_WIDTH,
            height: BOSS_HEIGHT,
            hp: kind.max_hp() + difficulty.boss_hp_bonus(),
            difficulty,
            kb_vx: 0.0,
            facing_right: true,
            anim_frame: 0.0,
            attack_timer: 0,
            cooldown: 60,
            hurt_timer: 0,
            dead_timer: 0,
            phase: 1,
            shot_cooldown: 90,
            arena_center: x,
        }
    }

    pub fn y(&self) -> f32 {
        GROUND_Y - self.height
    }
    pub fn center_x(&self) -> f32 {
        self.x + self.width / 2.0
    }
    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }
    pub fn hp(&self) -> i32 {
        self.hp
    }
    pub fn max_hp(&self) -> i32 {
        self.kind.max_hp() + self.difficulty.boss_hp_bonus()
    }
    pub fn phase(&self) -> u8 {
        self.phase
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y(), self.width, self.height)
    }

    pub fn hit_with_damage(&mut self, from_x: f32, amount: i32) {
        if self.hp <= 0 {
            return;
        }
        self.hp -= amount;
        let previous_phase = self.phase;
        let ratio = self.hp as f32 / self.max_hp() as f32;
        self.phase = if ratio <= 0.34 {
            3
        } else if ratio <= 0.67 {
            2
        } else {
            1
        };
        if self.phase != previous_phase {
            self.shot_cooldown = 0;
            self.cooldown = 0;
        }
        self.hurt_timer = 10;
        let dir = if self.center_x() >= from_x { 1.0 } else { -1.0 };
        self.kb_vx = dir * 3.0;
    }

    pub fn update(
        &mut self,
        players: &mut [Player],
        particles: &mut Vec<Particle>,
        projectiles: &mut Vec<Projectile>,
        stage_width: f32,
    ) -> bool {
        let mut slammed = false;
        self.anim_frame += 1.0;
        if self.cooldown > 0 {
            self.cooldown -= 1;
        }
        if self.shot_cooldown > 0 {
            self.shot_cooldown -= 1;
        }
        if self.hurt_timer > 0 {
            self.hurt_timer -= 1;
        }
        if self.hp <= 0 {
            self.dead_timer += 1;
            return false;
        }

        self.x += self.kb_vx;
        self.kb_vx *= 0.85;
        if self.kb_vx.abs() < 0.1 {
            self.kb_vx = 0.0;
        }
        if self.hurt_timer > 0 {
            self.clamp_x(stage_width);
            return false;
        }

        let mut target_index = None;
        let mut best_distance = f32::INFINITY;
        for (i, player) in players.iter().enumerate() {
            if player.is_dead() {
                continue;
            }
            let distance = (player.center_x() - self.center_x()).abs();
            if distance < best_distance {
                best_distance = distance;
                target_index = Some(i);
            }
        }
        let target_index = match target_index {
            Some(index) => index,
            None => {
                self.clamp_x(stage_width);
                return false;
            }
        };

        let dx = players[target_index].center_x() - self.center_x();
        let adx = dx.abs();
        self.facing_right = dx > 0.0;
        let dir = if dx > 0.0 { 1.0 } else { -1.0 };
        let attack_range = 120.0;

        if self.phase > 1 && self.shot_cooldown == 0 {
            let count = if self.phase >= 3 { 5 } else { 3 };
            let target = &players[target_index];
            let dx = target.center_x() - self.center_x();
            let dy = target.center_y() - (GROUND_Y - 60.0);
            let base_angle = dy.atan2(dx);
            for index in 0..count {
                let spread = (index as f32 - (count - 1) as f32 / 2.0) * 0.25;
                let angle = base_angle + spread;
                projectiles.push(Projectile::new(
                    self.center_x(),
                    GROUND_Y - 60.0,
                    angle.cos() * 4.0,
                    angle.sin() * 4.0,
                    1 + self.difficulty.damage_bonus,
                    true,
                ));
            }
            self.shot_cooldown = if self.phase >= 3 { 70 } else { 100 };
        }

        if self.attack_timer > 0 {
            self.attack_timer -= 1;
            if self.attack_timer == SLAM_HIT {
                slammed = true;
                spawn_burst(
                    particles,
                    self.center_x(),
                    GROUND_Y - 10.0,
                    Color::new(0.9, 0.5, 0.3, 1.0),
                    18,
                );
                for player in players.iter_mut() {
                    if player.is_dead() || player.is_airborne() {
                        continue;
                    }
                    if (player.center_x() - self.center_x()).abs() < SLAM_RADIUS {
                        player.take_damage(
                            self.center_x(),
                            BOSS_DAMAGE + self.difficulty.damage_bonus,
                        );
                    }
                }
            }
            self.clamp_x(stage_width);
            return slammed;
        }

        if adx > attack_range * 0.7 {
            let phase_speed = 1.0 + (self.phase - 1) as f32 * 0.25;
            self.x += dir * (self.kind.speed() + self.difficulty.speed_bonus) * phase_speed;
        }
        if adx < attack_range && self.cooldown == 0 {
            self.attack_timer = SLAM_WINDUP;
            self.cooldown = (SLAM_CD as i32 - (self.phase as i32 - 1) * 20).max(60) as u32;
        }
        self.clamp_x(stage_width);
        slammed
    }

    fn clamp_x(&mut self, stage_width: f32) {
        let min_x = (self.arena_center - 220.0).max(0.0);
        let max_x = (self.arena_center + 220.0).min(stage_width - self.width);
        if self.x < min_x {
            self.x = min_x;
        } else if self.x > max_x {
            self.x = max_x;
        }
    }

    pub fn draw(&self, cam_x: f32) {
        let cx = self.center_x() - cam_x + display::world_width() / 2.0;
        let t = self.anim_frame as f32;
        let hurt = self.hurt_timer > 0;
        let dead = self.hp <= 0;

        if dead {
            // le boss s'effondre en fondu
            let fade = (1.0 - self.dead_timer as f32 / 120.0).clamp(0.0, 1.0);
            if fade <= 0.0 {
                return;
            }
            let c = self.kind.body_color();
            draw_creature(
                cx,
                GROUND_Y,
                self.kind.size() * (0.6 + 0.4 * fade),
                Color::new(c.r, c.g, c.b, fade),
                Color::new(self.kind.eye_color().r, self.kind.eye_color().g, self.kind.eye_color().b, fade),
                t,
                false,
                self.kind,
            );
            return;
        }

        draw_creature(
            cx,
            GROUND_Y,
            self.kind.size(),
            self.kind.body_color(),
            self.kind.eye_color(),
            t,
            hurt,
            self.kind,
        );
    }
}

/// Dessine une créature menaçante en code (cercles, triangles, lignes — aucun rectangle).
fn draw_creature(
    cx: f32,
    feet_y: f32,
    size: f32,
    body: Color,
    eye: Color,
    t: f32,
    hurt: bool,
    kind: BossKind,
) {
    let body_c = if hurt {
        Color::new(1.0, 0.55, 0.55, 1.0)
    } else {
        body
    };
    let cy = feet_y - size * 0.52;

    // Aura pulsante
    let pulse = 1.0 + 0.08 * (t * 0.08).sin();
    draw_circle(
        cx,
        cy,
        size * 0.78 * pulse,
        Color::new(body.r, body.g, body.b, 0.16),
    );

    // Corps (ovale via cercle)
    draw_circle(cx, cy, size * 0.5, body_c);
    // Épaules
    draw_circle(cx - size * 0.42, cy - size * 0.02, size * 0.22, body_c);
    draw_circle(cx + size * 0.42, cy - size * 0.02, size * 0.22, body_c);
    // Bras
    draw_line(
        cx - size * 0.5,
        cy + size * 0.05,
        cx - size * 0.62,
        cy + size * 0.45,
        size * 0.12,
        body_c,
    );
    draw_line(
        cx + size * 0.5,
        cy + size * 0.05,
        cx + size * 0.62,
        cy + size * 0.45,
        size * 0.12,
        body_c,
    );

    // Tête
    let head_y = cy - size * 0.52;
    draw_circle(cx, head_y, size * 0.3, body_c);
    // Cornes
    draw_triangle(
        Vec2::new(cx - size * 0.26, head_y - size * 0.14),
        Vec2::new(cx - size * 0.44, head_y - size * 0.56),
        Vec2::new(cx - size * 0.1, head_y - size * 0.26),
        body_c,
    );
    draw_triangle(
        Vec2::new(cx + size * 0.26, head_y - size * 0.14),
        Vec2::new(cx + size * 0.44, head_y - size * 0.56),
        Vec2::new(cx + size * 0.1, head_y - size * 0.26),
        body_c,
    );
    // Yeux luisants
    let eye_y = head_y - size * 0.02;
    let glow = 0.7 + 0.3 * (t * 0.1).sin();
    draw_circle(cx - size * 0.12, eye_y, size * 0.075, Color::new(eye.r, eye.g, eye.b, glow));
    draw_circle(cx + size * 0.12, eye_y, size * 0.075, Color::new(eye.r, eye.g, eye.b, glow));
    // Gueule
    draw_line(
        cx - size * 0.13,
        head_y + size * 0.17,
        cx + size * 0.13,
        head_y + size * 0.17,
        3.0,
        Color::new(0.05, 0.05, 0.08, 1.0),
    );

    // Couronne pour le roi final
    if kind == BossKind::DarkKing {
        let crown_y = head_y - size * 0.32;
        let cw = size * 0.34;
        draw_triangle(
            Vec2::new(cx - cw, crown_y),
            Vec2::new(cx - cw * 0.5, crown_y - size * 0.16),
            Vec2::new(cx, crown_y),
            Color::new(0.95, 0.8, 0.2, 1.0),
        );
        draw_triangle(
            Vec2::new(cx, crown_y),
            Vec2::new(cx + cw * 0.5, crown_y - size * 0.16),
            Vec2::new(cx + cw, crown_y),
            Color::new(0.95, 0.8, 0.2, 1.0),
        );
        draw_triangle(
            Vec2::new(cx - cw * 0.5, crown_y),
            Vec2::new(cx, crown_y - size * 0.22),
            Vec2::new(cx + cw * 0.5, crown_y),
            Color::new(0.95, 0.8, 0.2, 1.0),
        );
    }
}
