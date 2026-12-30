use crate::consts::*;
use crate::display;
use crate::input::{
    attack_pressed, jump_pressed, move_input, special_pressed, ControlScheme,
};
use crate::sprites::Sprites;
use macroquad::prelude::*;

pub struct Player {
    pub x: f32,
    pub width: f32,
    pub height: f32,
    pub hp: i32,
    pub z: f32,
    pub index: usize,
    pub control: ControlScheme,
    vx: f32,
    vy: f32,
    kb_vx: f32,
    facing_right: bool,
    anim_frame: f32,
    attack_timer: u32,
    attack_cooldown: u32,
    special_attack: bool,
    invuln_timer: u32,
    hurt_timer: u32,
    special_charge: u32,
}

impl Player {
    pub fn new(x: f32, index: usize, control: ControlScheme) -> Self {
        Self {
            x,
            width: PLAYER_WIDTH,
            height: PLAYER_HEIGHT,
            hp: PLAYER_MAX_HP,
            z: 0.0,
            index,
            control,
            vx: 0.0,
            vy: 0.0,
            kb_vx: 0.0,
            facing_right: true,
            anim_frame: 0.0,
            attack_timer: 0,
            attack_cooldown: 0,
            special_attack: false,
            invuln_timer: 0,
            hurt_timer: 0,
            special_charge: 0,
        }
    }

    pub fn y(&self) -> f32 {
        GROUND_Y - self.height - self.z
    }
    pub fn center_x(&self) -> f32 {
        self.x + self.width / 2.0
    }
    pub fn center_y(&self) -> f32 {
        self.y() + self.height * 0.45
    }
    pub fn is_airborne(&self) -> bool {
        self.z > 1.0
    }

    pub fn update(&mut self, stage_width: f32) -> bool {
        self.anim_frame += 1.0;
        if self.hp <= 0 {
            self.z = 0.0;
            self.vy = 0.0;
            return false;
        }
        if self.invuln_timer > 0 {
            self.invuln_timer -= 1;
        }
        if self.attack_cooldown > 0 {
            self.attack_cooldown -= 1;
        }
        if self.attack_timer > 0 {
            self.attack_timer -= 1;
        }
        if self.hurt_timer > 0 {
            self.hurt_timer -= 1;
        }
        if self.special_charge < PLAYER_SPECIAL_MAX {
            self.special_charge += 1;
        }

        let can_act = self.hurt_timer == 0;
        if can_act && jump_pressed(self.control) && self.z <= 0.0 {
            self.vy = PLAYER_JUMP_VELOCITY;
        }
        if self.z > 0.0 || self.vy.abs() > 0.001 {
            self.z += self.vy;
            self.vy -= GRAVITY;
            if self.z <= 0.0 {
                self.z = 0.0;
                self.vy = 0.0;
            }
        }

        let mut special_fired = false;
        if can_act && self.attack_timer == 0 && self.attack_cooldown == 0 {
            if special_pressed(self.control) && self.special_charge >= PLAYER_SPECIAL_MAX {
                self.special_charge = 0;
                self.attack_timer = PLAYER_ATTACK_DURATION;
                self.attack_cooldown = PLAYER_ATTACK_COOLDOWN;
                self.special_attack = true;
                special_fired = true;
            } else if attack_pressed(self.control) {
                self.attack_timer = PLAYER_ATTACK_DURATION;
                self.attack_cooldown = PLAYER_ATTACK_COOLDOWN;
                self.special_attack = false;
            }
        }

        let target_vx = if can_act && self.attack_timer == 0 {
            move_input(self.control) * MOVE_SPEED
        } else {
            0.0
        };
        if target_vx > 0.1 {
            self.facing_right = true;
        } else if target_vx < -0.1 {
            self.facing_right = false;
        }
        self.vx += (target_vx - self.vx) * ACCEL;

        self.x += self.vx + self.kb_vx;
        self.kb_vx *= 0.82;
        if self.kb_vx.abs() < 0.1 {
            self.kb_vx = 0.0;
        }

        if self.x < 0.0 {
            self.x = 0.0;
            self.vx = 0.0;
        }
        let max_x = stage_width - self.width;
        if self.x > max_x {
            self.x = max_x;
            self.vx = 0.0;
        }
        special_fired
    }

    pub fn is_dead(&self) -> bool {
        self.hp <= 0
    }

    pub fn take_damage(&mut self, from_x: f32, amount: i32) {
        if self.invuln_timer == 0 && self.hp > 0 {
            self.hp -= amount;
            self.invuln_timer = PLAYER_INVULN;
            self.hurt_timer = HIT_STUN;
            let dir = if self.center_x() >= from_x { 1.0 } else { -1.0 };
            self.kb_vx = dir * KNOCKBACK;
        }
    }

    pub fn heal(&mut self, amount: i32) {
        if self.hp > 0 {
            self.hp = (self.hp + amount).min(PLAYER_MAX_HP);
        }
    }

    pub fn attack_hit_frame(&self) -> bool {
        self.attack_timer == PLAYER_ATTACK_HIT_TIMER && !self.special_attack
    }

    pub fn attack_zone(&self) -> Rect {
        let x = if self.facing_right {
            self.x + self.width - 8.0
        } else {
            self.x - PLAYER_ATTACK_RANGE + 8.0
        };
        Rect::new(x, self.y(), PLAYER_ATTACK_RANGE, self.height)
    }

    pub fn facing_right(&self) -> bool {
        self.facing_right
    }

    pub fn add_special_charge(&mut self, amount: u32) {
        self.special_charge = (self.special_charge + amount).min(PLAYER_SPECIAL_MAX);
    }

    pub fn special_charge(&self) -> u32 {
        self.special_charge
    }

    pub fn draw(&self, sprites: &Sprites, cam_x: f32, show_marker: bool) {
        let cx = self.center_x() - cam_x + display::world_width() / 2.0;
        let bottom = GROUND_Y - self.z;
        let flip = !self.facing_right;

        let mut tint = if self.index == 1 {
            Color::new(0.72, 0.84, 1.0, 1.0)
        } else {
            WHITE
        };
        if self.invuln_timer > 0 && (self.invuln_timer / 4) % 2 == 0 {
            tint = Color::new(1.0, 0.55, 0.55, 1.0);
        }

        if self.is_dead() {
            let frame = ((self.anim_frame / 60.0) * 6.0) as usize % sprites.p_dead.frame_count;
            sprites
                .p_dead
                .draw(cx, bottom, PLAYER_SPRITE_SIZE, frame, flip, tint);
            return;
        }
        if self.hurt_timer > 0 {
            let frame = ((self.anim_frame / 60.0) * 12.0) as usize % sprites.p_hurt.frame_count;
            sprites
                .p_hurt
                .draw(cx, bottom, PLAYER_SPRITE_SIZE, frame, flip, tint);
            return;
        }
        if self.attack_timer > 0 {
            let progress = 1.0 - self.attack_timer as f32 / PLAYER_ATTACK_DURATION as f32;
            let frame = ((progress * sprites.p_attack.frame_count as f32) as usize)
                .min(sprites.p_attack.frame_count - 1);
            sprites
                .p_attack
                .draw(cx, bottom, PLAYER_SPRITE_SIZE, frame, flip, tint);
        } else {
            let moving = self.vx.abs() > 0.5;
            let (sheet, frame) = if moving {
                (
                    &sprites.p_run,
                    ((self.anim_frame / 60.0) * 12.0) as usize % sprites.p_run.frame_count,
                )
            } else {
                (
                    &sprites.p_idle,
                    ((self.anim_frame / 60.0) * 6.0) as usize % sprites.p_idle.frame_count,
                )
            };
            sheet.draw(cx, bottom, PLAYER_SPRITE_SIZE, frame, flip, tint);
        }

        if show_marker {
            let marker_y = bottom - PLAYER_SPRITE_SIZE - 12.0;
            let color = if self.index == 0 {
                Color::new(1.0, 0.8, 0.3, 1.0)
            } else {
                Color::new(0.4, 0.8, 1.0, 1.0)
            };
            draw_triangle(
                Vec2::new(cx, marker_y + 8.0),
                Vec2::new(cx - 6.0, marker_y),
                Vec2::new(cx + 6.0, marker_y),
                color,
            );
        }
    }
}
