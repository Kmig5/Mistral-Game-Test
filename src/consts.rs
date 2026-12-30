// Constantes du jeu — side-scroll à plat, mode sombre.
use macroquad::prelude::Rect;

pub const DESIGN_WIDTH: f32 = 800.0;
pub const DESIGN_HEIGHT: f32 = 600.0;

/// Ligne où les pieds touchent la route (surface de marche).
pub const GROUND_Y: f32 = 495.0;

pub const MOVE_SPEED: f32 = 3.4;
pub const ACCEL: f32 = 0.35;

// ---- Joueur ----
pub const PLAYER_MAX_HP: i32 = 6;
pub const PLAYER_SPRITE_SIZE: f32 = 120.0;
pub const PLAYER_WIDTH: f32 = 46.0;
pub const PLAYER_HEIGHT: f32 = 84.0;
pub const PLAYER_ATTACK_RANGE: f32 = 82.0;
pub const PLAYER_ATTACK_DURATION: u32 = 22;
pub const PLAYER_ATTACK_HIT_TIMER: u32 = 12;
pub const PLAYER_ATTACK_COOLDOWN: u32 = 24;
pub const PLAYER_INVULN: u32 = 50;
pub const PLAYER_JUMP_VELOCITY: f32 = 10.5;
pub const GRAVITY: f32 = 0.55;
pub const PLAYER_SPECIAL_MAX: u32 = 240;
pub const PLAYER_SPECIAL_HIT_CHARGE: u32 = 18;
pub const PLAYER_SPECIAL_DAMAGE: i32 = 3;
pub const PLAYER_SPECIAL_SPEED: f32 = 8.0;
pub const PLAYER_SPECIAL_LIFE: u32 = 120;

// ---- Monstres ----
pub const MONSTER_SPRITE_SIZE: f32 = 100.0;
pub const MONSTER_WIDTH: f32 = 44.0;
pub const MONSTER_HEIGHT: f32 = 76.0;

// ---- Boss ----
pub const BOSS_WIDTH: f32 = 120.0;
pub const BOSS_HEIGHT: f32 = 150.0;

// ---- Divers ----
pub const DEAD_REMOVE_FRAMES: u32 = 70;
pub const HIT_STUN: u32 = 14;
pub const KNOCKBACK: f32 = 6.0;

/// Test de collision AABB entre deux rectangles.
pub fn rects_overlap(a: &Rect, b: &Rect) -> bool {
    a.x < b.x + b.w && a.x + a.w > b.x && a.y < b.y + b.h && a.y + a.h > b.y
}
