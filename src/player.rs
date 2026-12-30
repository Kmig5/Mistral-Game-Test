use crate::consts::*;
use crate::input::{attack_pressed, move_input};
use crate::sprites::Sprites;
use macroquad::prelude::*;

pub struct Player {
    pub x: f32,
    pub width: f32,
    pub height: f32,
    pub hp: i32,
    vx: f32,
    kb_vx: f32,
    facing_right: bool,
    anim_frame: f32,
    attack_timer: u32,
    attack_cooldown: u32,
    invuln_timer: u32,
    hurt_timer: u32,
}

impl Player {
    pub fn new(x: f32) -> Self {
        Self {
            x,
            width: PLAYER_WIDTH,
            height: PLAYER_HEIGHT,
            hp: PLAYER_MAX_HP,
            vx: 0.0,
            kb_vx: 0.0,
            facing_right: true,
            anim_frame: 0.0,
            attack_timer: 0,
            attack_cooldown: 0,
            invuln_timer: 0,
            hurt_timer: 0,
        }
    }

    pub fn y(&self) -> f32 {
        GROUND_Y - self.height
    }
    pub fn center_x(&self) -> f32 {
        self.x + self.width / 2.0
    }

    pub fn update(&mut self, stage_width: f32) {
        self.anim_frame += 1.0;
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

        let alive = self.hp > 0;
        let can_act = alive && self.hurt_timer == 0;

        if can_act
            && self.attack_timer == 0
            && self.attack_cooldown == 0
            && attack_pressed()
        {
            self.attack_timer = PLAYER_ATTACK_DURATION;
            self.attack_cooldown = PLAYER_ATTACK_COOLDOWN;
        }

        let target_vx = if can_act && self.attack_timer == 0 {
            move_input() * MOVE_SPEED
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
        self.hp = (self.hp + amount).min(PLAYER_MAX_HP);
    }

    pub fn attack_hit_frame(&self) -> bool {
        self.attack_timer == PLAYER_ATTACK_HIT_TIMER
    }

    pub fn attack_zone(&self) -> Rect {
        let x = if self.facing_right {
            self.x + self.width - 8.0
        } else {
            self.x - PLAYER_ATTACK_RANGE + 8.0
        };
        Rect::new(x, self.y(), PLAYER_ATTACK_RANGE, self.height)
    }

    pub fn draw(&self, sprites: &Sprites, cam_x: f32) {
        let cx = self.center_x() - cam_x + SCREEN_WIDTH / 2.0;
        let bottom = GROUND_Y;
        let flip = !self.facing_right;

        let mut tint = WHITE;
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
            return;
        }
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
}
