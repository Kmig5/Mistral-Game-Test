#[derive(Clone, Copy)]
pub struct Difficulty {
    pub index: usize,
    pub hp_bonus: i32,
    pub speed_bonus: f32,
    pub damage_bonus: i32,
    pub label: &'static str,
}

impl Difficulty {
    pub fn for_level(stage: usize, level: usize) -> Self {
        let index = stage * 10 + level;
        let hp_bonus = (index / 8) as i32;
        let speed_bonus = index as f32 * 0.015;
        let damage_bonus = if index >= 16 { 1 } else { 0 };
        let label = match index {
            0..=7 => "Facile",
            8..=15 => "Moyen",
            16..=23 => "Difficile",
            _ => "Expert",
        };
        Self {
            index,
            hp_bonus,
            speed_bonus,
            damage_bonus,
            label,
        }
    }

    pub fn boss_hp_bonus(self) -> i32 {
        (self.index / 6) as i32
    }
}
