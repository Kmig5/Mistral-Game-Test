use crate::consts::*;
use crate::difficulty::Difficulty;
use crate::display;
use crate::player::Player;
use crate::sprites::Sprites;
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub enum MonsterKind {
    Warrior,
    Berserk,
    Shaman,
    Archer,
    Brute,
    Wisp,
}

impl MonsterKind {
    pub const ALL: [Self; 6] = [
        Self::Warrior,
        Self::Berserk,
        Self::Shaman,
        Self::Archer,
        Self::Brute,
        Self::Wisp,
    ];

    pub fn index(self) -> usize {
        match self {
            MonsterKind::Warrior => 0,
            MonsterKind::Berserk => 1,
            MonsterKind::Shaman => 2,
            MonsterKind::Archer => 3,
            MonsterKind::Brute => 0,
            MonsterKind::Wisp => 2,
        }
    }
    pub fn is_ranged(self) -> bool {
        matches!(
            self,
            MonsterKind::Shaman | MonsterKind::Archer | MonsterKind::Wisp
        )
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Element {
    Normal,
    Fire,
    Ice,
    Poison,
}

struct Stats {
    hp: i32,
    speed: f32,
    damage: i32,
    attack_range: f32,
    attack_dur: u32,
    attack_cd: u32,
    shoot_cd: u32,
    keep: f32,
    proj_speed: f32,
}

fn stats(kind: MonsterKind) -> Stats {
    match kind {
        MonsterKind::Warrior => Stats {
            hp: 3,
            speed: 1.4,
            damage: 1,
            attack_range: 62.0,
            attack_dur: 22,
            attack_cd: 90,
            shoot_cd: 0,
            keep: 0.0,
            proj_speed: 0.0,
        },
        MonsterKind::Berserk => Stats {
            hp: 2,
            speed: 2.3,
            damage: 1,
            attack_range: 56.0,
            attack_dur: 16,
            attack_cd: 55,
            shoot_cd: 0,
            keep: 0.0,
            proj_speed: 0.0,
        },
        MonsterKind::Shaman => Stats {
            hp: 2,
            speed: 1.1,
            damage: 1,
            attack_range: 0.0,
            attack_dur: 18,
            attack_cd: 0,
            shoot_cd: 120,
            keep: 230.0,
            proj_speed: 4.2,
        },
        MonsterKind::Archer => Stats {
            hp: 2,
            speed: 1.3,
            damage: 1,
            attack_range: 0.0,
            attack_dur: 16,
            attack_cd: 0,
            shoot_cd: 95,
            keep: 270.0,
            proj_speed: 5.5,
        },
        MonsterKind::Brute => Stats {
            hp: 6,
            speed: 1.0,
            damage: 2,
            attack_range: 72.0,
            attack_dur: 28,
            attack_cd: 120,
            shoot_cd: 0,
            keep: 0.0,
            proj_speed: 0.0,
        },
        MonsterKind::Wisp => Stats {
            hp: 2,
            speed: 1.5,
            damage: 1,
            attack_range: 0.0,
            attack_dur: 14,
            attack_cd: 0,
            shoot_cd: 80,
            keep: 210.0,
            proj_speed: 5.0,
        },
    }
}

pub struct Monster {
    pub kind: MonsterKind,
    pub element: Element,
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
}

impl Monster {
    pub fn new(kind: MonsterKind, x: f32, difficulty: Difficulty) -> Self {
        let s = stats(kind);
        Self {
            kind,
            element: Element::Normal,
            x,
            width: MONSTER_WIDTH,
            height: MONSTER_HEIGHT,
            hp: s.hp + difficulty.hp_bonus,
            difficulty,
            kb_vx: 0.0,
            facing_right: true,
            anim_frame: 0.0,
            attack_timer: 0,
            cooldown: 30,
            hurt_timer: 0,
            dead_timer: 0,
        }
    }

    pub fn with_element(mut self, element: Element) -> Self {
        self.element = element;
        self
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
    pub fn finished(&self) -> bool {
        self.hp <= 0 && self.dead_timer > DEAD_REMOVE_FRAMES
    }
    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y(), self.width, self.height)
    }

    pub fn hit_with_damage(&mut self, from_x: f32, amount: i32) {
        if self.hp <= 0 {
            return;
        }
        self.hp -= amount;
        self.hurt_timer = HIT_STUN;
        let dir = if self.center_x() >= from_x { 1.0 } else { -1.0 };
        self.kb_vx = dir * KNOCKBACK;
    }

    pub fn update(
        &mut self,
        players: &mut [Player],
        projectiles: &mut Vec<Projectile>,
        stage_width: f32,
    ) {
        self.anim_frame += 1.0;
        if self.cooldown > 0 {
            self.cooldown -= 1;
        }
        if self.attack_timer > 0 {
            self.attack_timer -= 1;
        }
        if self.hurt_timer > 0 {
            self.hurt_timer -= 1;
        }

        if self.element == Element::Poison && self.anim_frame as u32 % 60 == 0 {
            self.hp -= 1;
        }
        if self.hp <= 0 {
            self.dead_timer += 1;
            return;
        }

        self.x += self.kb_vx;
        self.kb_vx *= 0.82;
        if self.kb_vx.abs() < 0.1 {
            self.kb_vx = 0.0;
        }

        if self.hurt_timer > 0 {
            self.clamp_x(stage_width);
            return;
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
                return;
            }
        };
        let player = &mut players[target_index];

        let mut s = stats(self.kind);
        s.speed += self.difficulty.speed_bonus;
        s.damage += self.difficulty.damage_bonus;
        match self.element {
            Element::Normal => {}
            Element::Fire => s.damage += 1,
            Element::Ice => s.speed *= 0.65,
            Element::Poison => s.speed *= 0.9,
        }
        let dx = player.center_x() - self.center_x();
        let adx = dx.abs();
        self.facing_right = dx > 0.0;
        let dir = if dx > 0.0 { 1.0 } else { -1.0 };

        if s.speed > 0.0 || self.kind.is_ranged() {
            if self.kind.is_ranged() {
                if adx < s.keep * 0.7 {
                    self.x -= dir * s.speed;
                } else if adx > s.keep * 1.25 {
                    self.x += dir * s.speed;
                }
                if self.cooldown == 0 && adx < s.keep * 1.6 && adx > 50.0 {
                    let px = self.center_x();
                    let py = GROUND_Y - 46.0;
                    let target_y = if self.kind == MonsterKind::Archer {
                        GROUND_Y - 46.0
                    } else {
                        player.y() + player.height * 0.4
                    };
                    let dy = target_y - py;
                    let dist = (dx * dx + dy * dy).sqrt().max(1.0);
                    let vx = dx / dist * s.proj_speed;
                    let vy = dy / dist * s.proj_speed;
                    projectiles.push(Projectile::new(
                        px,
                        py,
                        vx,
                        vy,
                        s.damage,
                        matches!(self.kind, MonsterKind::Shaman | MonsterKind::Wisp),
                    ));
                    self.cooldown = s.shoot_cd;
                    self.attack_timer = s.attack_dur;
                }
            } else {
                if self.attack_timer > 0 {
                    if self.attack_timer == s.attack_dur / 2
                        && adx < s.attack_range + 24.0
                        && !player.is_airborne()
                    {
                        player.take_damage(self.center_x(), s.damage);
                    }
                } else {
                    if adx > s.attack_range * 0.8 {
                        self.x += dir * s.speed;
                    }
                    if adx < s.attack_range && self.cooldown == 0 {
                        self.attack_timer = s.attack_dur;
                        self.cooldown = s.attack_cd;
                    }
                }
            }
        }

        self.clamp_x(stage_width);
    }

    fn clamp_x(&mut self, stage_width: f32) {
        if self.x < 0.0 {
            self.x = 0.0;
        }
        let max_x = stage_width - self.width;
        if self.x > max_x {
            self.x = max_x;
        }
    }

    pub fn draw(&self, sprites: &Sprites, cam_x: f32) {
        let cx = self.center_x() - cam_x + display::world_width() / 2.0;
        let bottom = GROUND_Y;
        let flip = !self.facing_right;
        let sheets = &sprites.m[self.kind.index()];

        let mut tint = match self.kind {
            MonsterKind::Brute => Color::new(1.0, 0.65, 0.4, 1.0),
            MonsterKind::Wisp => Color::new(0.75, 0.55, 1.0, 1.0),
            _ => WHITE,
        };
        if self.element != Element::Normal {
            tint = match self.element {
                Element::Fire => Color::new(1.0, 0.55, 0.3, 1.0),
                Element::Ice => Color::new(0.55, 0.8, 1.0, 1.0),
                Element::Poison => Color::new(0.55, 1.0, 0.45, 1.0),
                Element::Normal => tint,
            };
        }
        if self.hurt_timer > 0 {
            tint = Color::new(1.0, 0.6, 0.6, 1.0);
        }

        if self.hp <= 0 {
            let frame = ((self.dead_timer as f32 / 60.0) * 6.0) as usize % sheets.dead.frame_count;
            sheets
                .dead
                .draw(cx, bottom, MONSTER_SPRITE_SIZE, frame, flip, tint);
            return;
        }
        if self.hurt_timer > 0 {
            let frame = ((self.anim_frame / 60.0) * 12.0) as usize % sheets.hurt.frame_count;
            sheets
                .hurt
                .draw(cx, bottom, MONSTER_SPRITE_SIZE, frame, flip, tint);
            return;
        }
        if self.attack_timer > 0 {
            let dur = stats(self.kind).attack_dur.max(1) as f32;
            let progress = 1.0 - self.attack_timer as f32 / dur;
            let frame = ((progress * sheets.attack.frame_count as f32) as usize)
                .min(sheets.attack.frame_count - 1);
            sheets
                .attack
                .draw(cx, bottom, MONSTER_SPRITE_SIZE, frame, flip, tint);
            return;
        }
        let frame = ((self.anim_frame / 60.0) * 10.0) as usize % sheets.run.frame_count;
        sheets
            .run
            .draw(cx, bottom, MONSTER_SPRITE_SIZE, frame, flip, tint);
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ProjectileKind {
    Arrow,
    Magic,
    SwordWave,
}

pub struct Projectile {
    pub x: f32,
    pub y: f32,
    vx: f32,
    vy: f32,
    damage: i32,
    kind: ProjectileKind,
    life: u32,
}

impl Projectile {
    pub fn new(x: f32, y: f32, vx: f32, vy: f32, damage: i32, magic: bool) -> Self {
        Self {
            x,
            y,
            vx,
            vy,
            damage,
            kind: if magic {
                ProjectileKind::Magic
            } else {
                ProjectileKind::Arrow
            },
            life: 240,
        }
    }

    pub fn sword_wave(x: f32, y: f32, vx: f32, damage: i32) -> Self {
        Self {
            x,
            y,
            vx,
            vy: 0.0,
            damage,
            kind: ProjectileKind::SwordWave,
            life: PLAYER_SPECIAL_LIFE,
        }
    }

    pub fn advance(&mut self) {
        self.x += self.vx;
        self.y += self.vy;
        if self.life > 0 {
            self.life -= 1;
        }
    }

    pub fn rect(&self) -> Rect {
        let radius = if self.kind == ProjectileKind::SwordWave {
            14.0
        } else {
            6.0
        };
        Rect::new(self.x - radius, self.y - radius, radius * 2.0, radius * 2.0)
    }

    pub fn damage(&self) -> i32 {
        self.damage
    }

    pub fn is_alive(&self) -> bool {
        self.life > 0
            && self.x > -60.0
            && self.x < 100000.0
            && self.y > -60.0
            && self.y < DESIGN_HEIGHT + 80.0
    }

    pub fn update(&mut self, players: &mut [Player]) -> bool {
        self.advance();
        if self.kind == ProjectileKind::SwordWave {
            return self.is_alive();
        }
        let projectile_rect = self.rect();
        for player in players.iter_mut() {
            if player.is_dead() {
                continue;
            }
            let player_rect = Rect::new(player.x, player.y(), player.width, player.height);
            if rects_overlap(&player_rect, &projectile_rect) {
                player.take_damage(self.x, self.damage);
                return false;
            }
        }
        self.is_alive()
    }

    pub fn draw(&self, cam_x: f32) {
        let sx = self.x - cam_x + display::world_width() / 2.0;
        match self.kind {
            ProjectileKind::Magic => {
                draw_circle(sx, self.y, 7.0, Color::new(0.7, 0.4, 1.0, 0.9));
                draw_circle(sx, self.y, 3.5, Color::new(0.95, 0.85, 1.0, 1.0));
            }
            ProjectileKind::Arrow => {
                let dir = if self.vx >= 0.0 { 1.0 } else { -1.0 };
                draw_line(
                    sx - 10.0 * dir,
                    self.y,
                    sx + 10.0 * dir,
                    self.y,
                    3.0,
                    Color::new(0.8, 0.7, 0.5, 1.0),
                );
                draw_triangle(
                    Vec2::new(sx + 10.0 * dir, self.y),
                    Vec2::new(sx + 4.0 * dir, self.y - 4.0),
                    Vec2::new(sx + 4.0 * dir, self.y + 4.0),
                    Color::new(0.9, 0.85, 0.7, 1.0),
                );
            }
            ProjectileKind::SwordWave => {
                let dir = if self.vx >= 0.0 { 1.0 } else { -1.0 };
                draw_circle(sx, self.y, 16.0, Color::new(0.25, 0.65, 1.0, 0.25));
                draw_circle(sx, self.y, 9.0, Color::new(0.95, 0.8, 0.25, 0.9));
                draw_line(
                    sx - 20.0 * dir,
                    self.y,
                    sx + 20.0 * dir,
                    self.y,
                    3.0,
                    Color::new(0.85, 0.95, 1.0, 1.0),
                );
                draw_triangle(
                    Vec2::new(sx + 20.0 * dir, self.y),
                    Vec2::new(sx + 10.0 * dir, self.y - 6.0),
                    Vec2::new(sx + 10.0 * dir, self.y + 6.0),
                    Color::new(0.95, 0.9, 0.55, 1.0),
                );
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum PickupKind {
    Health,
    Coin,
    Buff,
}

pub struct Pickup {
    pub x: f32,
    pub y: f32,
    pub taken: bool,
    pub kind: PickupKind,
    anim: f32,
}

impl Pickup {
    pub fn with_kind(x: f32, y: f32, kind: PickupKind) -> Self {
        Self {
            x,
            y,
            taken: false,
            kind,
            anim: 0.0,
        }
    }

    pub fn update(&mut self, player: &Player) -> bool {
        self.anim += 0.1;
        if self.taken || player.is_dead() {
            return false;
        }
        let pr = Rect::new(player.x, player.y(), player.width, player.height);
        let pr2 = Rect::new(self.x - 12.0, self.y - 12.0, 24.0, 24.0);
        if rects_overlap(&pr, &pr2) {
            self.taken = true;
            return true;
        }
        false
    }

    pub fn draw(&self, cam_x: f32) {
        if self.taken {
            return;
        }
        let sx = self.x - cam_x + display::world_width() / 2.0;
        let bounce = self.anim.sin() * 4.0;
        let y = self.y + bounce;
        let (outer, inner) = match self.kind {
            PickupKind::Health => (
                Color::new(0.2, 0.9, 0.4, 0.25),
                Color::new(0.3, 0.95, 0.5, 0.9),
            ),
            PickupKind::Coin => (
                Color::new(0.95, 0.75, 0.2, 0.25),
                Color::new(1.0, 0.85, 0.25, 0.95),
            ),
            PickupKind::Buff => (
                Color::new(0.7, 0.4, 1.0, 0.25),
                Color::new(0.85, 0.55, 1.0, 0.95),
            ),
        };
        draw_circle(sx, y, 13.0, outer);
        draw_circle(sx, y, 9.0, inner);
        match self.kind {
            PickupKind::Health => {
                draw_rectangle(sx - 2.0, y - 6.0, 4.0, 12.0, WHITE);
                draw_rectangle(sx - 6.0, y - 2.0, 12.0, 4.0, WHITE);
            }
            PickupKind::Coin => draw_circle(sx, y, 4.0, Color::new(0.45, 0.3, 0.05, 1.0)),
            PickupKind::Buff => draw_triangle(
                Vec2::new(sx, y - 6.0),
                Vec2::new(sx - 5.0, y + 5.0),
                Vec2::new(sx + 5.0, y + 5.0),
                WHITE,
            ),
        }
    }
}
