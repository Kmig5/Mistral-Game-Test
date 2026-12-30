use macroquad::prelude::*;

pub struct SpriteSheet {
    texture: Texture2D,
    frame_size: f32,
    pub frame_count: usize,
}

impl SpriteSheet {
    pub async fn load(path: &str, frame_size: u32) -> Self {
        let texture = load_texture(path).await.unwrap();
        let frame_count = (texture.width() / frame_size as f32) as usize;
        Self {
            texture,
            frame_size: frame_size as f32,
            frame_count,
        }
    }

    /// Dessine une frame centrée horizontalement, avec les pieds en `bottom_y`.
    pub fn draw(&self, center_x: f32, bottom_y: f32, size: f32, frame: usize, flip_x: bool, tint: Color) {
        let frame = frame % self.frame_count;
        let source = Rect::new(
            frame as f32 * self.frame_size,
            0.0,
            self.frame_size,
            self.frame_size,
        );
        draw_texture_ex(
            &self.texture,
            center_x - size / 2.0,
            bottom_y - size,
            tint,
            DrawTextureParams {
                dest_size: Some(Vec2::new(size, size)),
                source: Some(source),
                rotation: 0.0,
                flip_x,
                flip_y: false,
                pivot: None,
            },
        );
    }
}

pub struct MonsterSheets {
    pub run: SpriteSheet,
    pub attack: SpriteSheet,
    pub hurt: SpriteSheet,
    pub dead: SpriteSheet,
}

pub struct CityBg {
    /// Scène composite (ciel + bâtiments) — couche lointaine en parallaxe.
    pub far: Texture2D,
}

pub struct Sprites {
    // Joueur (Swordsman)
    pub p_idle: SpriteSheet,
    pub p_run: SpriteSheet,
    pub p_attack: SpriteSheet,
    pub p_hurt: SpriteSheet,
    pub p_dead: SpriteSheet,
    // Monstres : [Warrior, Berserk, Shaman, Archer]
    pub m: [MonsterSheets; 4],
    // Backgrounds City : [City1, City2, City3, City4]
    pub cities: [CityBg; 4],
}

impl Sprites {
    pub async fn load() -> Self {
        let p_idle = SpriteSheet::load("lib/Swordsman/Idle.png", 128).await;
        let p_run = SpriteSheet::load("lib/Swordsman/Run.png", 128).await;
        let p_attack = SpriteSheet::load("lib/Swordsman/Attack_1.png", 128).await;
        let p_hurt = SpriteSheet::load("lib/Swordsman/Hurt.png", 128).await;
        let p_dead = SpriteSheet::load("lib/Swordsman/Dead.png", 128).await;

        let m = [
            MonsterSheets {
                run: SpriteSheet::load("lib/Orc_Warrior/Run.png", 96).await,
                attack: SpriteSheet::load("lib/Orc_Warrior/Attack_1.png", 96).await,
                hurt: SpriteSheet::load("lib/Orc_Warrior/Hurt.png", 96).await,
                dead: SpriteSheet::load("lib/Orc_Warrior/Dead.png", 96).await,
            },
            MonsterSheets {
                run: SpriteSheet::load("lib/Orc_Berserk/Run.png", 96).await,
                attack: SpriteSheet::load("lib/Orc_Berserk/Attack_1.png", 96).await,
                hurt: SpriteSheet::load("lib/Orc_Berserk/Hurt.png", 96).await,
                dead: SpriteSheet::load("lib/Orc_Berserk/Dead.png", 96).await,
            },
            MonsterSheets {
                run: SpriteSheet::load("lib/Orc_Shaman/Run.png", 96).await,
                attack: SpriteSheet::load("lib/Orc_Shaman/Attack_1.png", 96).await,
                hurt: SpriteSheet::load("lib/Orc_Shaman/Hurt.png", 96).await,
                dead: SpriteSheet::load("lib/Orc_Shaman/Dead.png", 96).await,
            },
            MonsterSheets {
                run: SpriteSheet::load("lib/Archer/Run.png", 128).await,
                attack: SpriteSheet::load("lib/Archer/Attack_1.png", 128).await,
                hurt: SpriteSheet::load("lib/Archer/Hurt.png", 128).await,
                dead: SpriteSheet::load("lib/Archer/Dead.png", 128).await,
            },
        ];

        let cities = [
            CityBg {
                far: load_texture("lib/Background/City1/Bright/City1.png").await.unwrap(),
            },
            CityBg {
                far: load_texture("lib/Background/City2/Bright/City2.png").await.unwrap(),
            },
            CityBg {
                far: load_texture("lib/Background/City3/Bright/City3.png").await.unwrap(),
            },
            CityBg {
                far: load_texture("lib/Background/City4/Bright/City4.png").await.unwrap(),
            },
        ];

        Self {
            p_idle,
            p_run,
            p_attack,
            p_hurt,
            p_dead,
            m,
            cities,
        }
    }
}
