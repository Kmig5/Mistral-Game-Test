use crate::consts::*;
use crate::display;
use crate::input::{
    attack_pressed, jump_pressed, move_input, special_pressed, ControlMap, ControlScheme,
};
use crate::profile::{CharacterKind, Upgrades};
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
    pub character: CharacterKind,
    pub upgrades: Upgrades,
    pub controls: ControlMap,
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
    max_hp: i32,
    speed: f32,
    damage: i32,
    special_damage: i32,
    jump_velocity: f32,
    buff_timer: u32,
}

impl Player {
    pub fn with_loadout(
        x: f32,
        index: usize,
        control: ControlScheme,
        character: CharacterKind,
        upgrades: Upgrades,
        controls: ControlMap,
    ) -> Self {
        let (width, height) = if character == CharacterKind::Tank {
            (PLAYER_WIDTH + 10.0, PLAYER_HEIGHT + 12.0)
        } else {
            (PLAYER_WIDTH, PLAYER_HEIGHT)
        };
        let max_hp = character.max_hp();
        Self {
            x,
            width,
            height,
            hp: max_hp,
            z: 0.0,
            index,
            control,
            character,
            upgrades,
            controls,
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
            max_hp,
            speed: character.speed(),
            damage: character.damage() + upgrades.sword as i32,
            special_damage: character.special_damage() + upgrades.wave as i32 * 2,
            jump_velocity: character.jump_velocity() + upgrades.jump as f32 * 0.8,
            buff_timer: 0,
        }
    }

    pub fn y(&self) -> f32 {
        GROUND_Y - self.height - self.z
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y(), self.width, self.height)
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

    pub fn max_hp(&self) -> i32 {
        self.max_hp
    }

    pub fn damage(&self) -> i32 {
        self.damage + if self.buff_timer > 0 { 1 } else { 0 }
    }

    pub fn special_damage(&self) -> i32 {
        self.special_damage
    }

    pub fn attack_range(&self) -> f32 {
        PLAYER_ATTACK_RANGE
            + self.upgrades.sword as f32 * 8.0
            + if self.character == CharacterKind::Archer {
                50.0
            } else {
                0.0
            }
    }

    pub fn sprite_size(&self) -> f32 {
        match self.character {
            CharacterKind::Tank => 135.0,
            CharacterKind::Mage => 110.0,
            CharacterKind::Archer => 115.0,
            CharacterKind::Swordsman => PLAYER_SPRITE_SIZE,
        }
    }

    pub fn special_count(&self) -> usize {
        if self.character == CharacterKind::Mage {
            3
        } else {
            1
        }
    }

    pub fn activate_buff(&mut self, duration: u32) {
        self.buff_timer = duration;
    }

    pub fn revive(&mut self) {
        self.hp = 2;
        self.invuln_timer = 120;
        self.hurt_timer = 0;
        self.z = 0.0;
        self.vy = 0.0;
    }

    fn attack_cooldown_duration(&self) -> u32 {
        if self.character == CharacterKind::Archer {
            16
        } else {
            PLAYER_ATTACK_COOLDOWN
        }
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
        if self.buff_timer > 0 {
            self.buff_timer -= 1;
        }
        let charge = if self.character == CharacterKind::Mage {
            2
        } else {
            1
        };
        if self.special_charge < PLAYER_SPECIAL_MAX {
            self.special_charge = (self.special_charge + charge).min(PLAYER_SPECIAL_MAX);
        }

        let can_act = self.hurt_timer == 0;
        if can_act && jump_pressed(self.control, &self.controls) && self.z <= 0.0 {
            self.vy = self.jump_velocity;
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
            if special_pressed(self.control, &self.controls)
                && self.special_charge >= PLAYER_SPECIAL_MAX
            {
                self.special_charge = 0;
                self.attack_timer = PLAYER_ATTACK_DURATION;
                self.attack_cooldown = self.attack_cooldown_duration();
                self.special_attack = true;
                special_fired = true;
            } else if attack_pressed(self.control, &self.controls) {
                self.attack_timer = PLAYER_ATTACK_DURATION;
                self.attack_cooldown = self.attack_cooldown_duration();
                self.special_attack = false;
            }
        }

        let target_vx = if can_act && self.attack_timer == 0 {
            move_input(self.control, &self.controls) * self.speed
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
            let actual = if self.character == CharacterKind::Tank {
                (amount * 3 / 4).max(1)
            } else {
                amount
            };
            self.hp -= actual;
            self.invuln_timer = PLAYER_INVULN;
            self.hurt_timer = HIT_STUN;
            let dir = if self.center_x() >= from_x { 1.0 } else { -1.0 };
            let resistance = if self.character == CharacterKind::Tank {
                0.5
            } else {
                1.0
            };
            self.kb_vx = dir * KNOCKBACK * resistance;
        }
    }

    pub fn heal(&mut self, amount: i32) {
        if self.hp > 0 {
            self.hp = (self.hp + amount).min(self.max_hp);
        }
    }

    pub fn attack_hit_frame(&self) -> bool {
        self.attack_timer == PLAYER_ATTACK_HIT_TIMER && !self.special_attack
    }

    pub fn attack_zone(&self) -> Rect {
        let range = self.attack_range();
        let x = if self.facing_right {
            self.x + self.width - 8.0
        } else {
            self.x - range + 8.0
        };
        Rect::new(x, self.y(), range, self.height)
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
        let size = self.sprite_size();

        let mut tint = match self.character {
            CharacterKind::Swordsman => WHITE,
            CharacterKind::Mage => Color::new(0.8, 0.6, 1.0, 1.0),
            CharacterKind::Archer => Color::new(0.6, 1.0, 0.7, 1.0),
            CharacterKind::Tank => Color::new(1.0, 0.75, 0.45, 1.0),
        };
        if self.index == 1 {
            tint = Color::new(0.72, 0.84, 1.0, 1.0);
        }
        if self.buff_timer > 0 {
            tint = Color::new(1.0, 0.9, 0.3, 1.0);
        }
        if self.invuln_timer > 0 && (self.invuln_timer / 4) % 2 == 0 {
            tint = Color::new(1.0, 0.55, 0.55, 1.0);
        }

        if self.is_dead() {
            let frame = ((self.anim_frame / 60.0) * 6.0) as usize % sprites.p_dead.frame_count;
            sprites.p_dead.draw(cx, bottom, size, frame, flip, tint);
            return;
        }
        if self.hurt_timer > 0 {
            let frame = ((self.anim_frame / 60.0) * 12.0) as usize % sprites.p_hurt.frame_count;
            sprites.p_hurt.draw(cx, bottom, size, frame, flip, tint);
            return;
        }
        if self.attack_timer > 0 {
            let progress = 1.0 - self.attack_timer as f32 / PLAYER_ATTACK_DURATION as f32;
            let frame = ((progress * sprites.p_attack.frame_count as f32) as usize)
                .min(sprites.p_attack.frame_count - 1);
            sprites.p_attack.draw(cx, bottom, size, frame, flip, tint);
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
            sheet.draw(cx, bottom, size, frame, flip, tint);
        }

        if show_marker {
            let marker_y = bottom - size - 12.0;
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
