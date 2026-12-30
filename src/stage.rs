use crate::boss::BossKind;
use crate::difficulty::Difficulty;
use crate::entities::MonsterKind;

pub const LEVELS_PER_STAGE: usize = 10;

pub struct Wave {
    pub trigger_x: f32,
    pub monsters: Vec<MonsterKind>,
}

pub struct StageDef {
    pub name: &'static str,
    pub city: usize,
    pub waves: Vec<Wave>,
    pub boss: BossKind,
}

pub struct LevelDef {
    pub stage_index: usize,
    pub level_index: usize,
    pub width: f32,
    pub background_repeats: usize,
    pub waves: Vec<Wave>,
    pub boss: Option<BossKind>,
    pub boss_x: f32,
    pub difficulty: Difficulty,
}

impl LevelDef {
    pub fn is_boss(&self) -> bool {
        self.boss.is_some()
    }
}

pub fn stages() -> Vec<StageDef> {
    use MonsterKind::*;
    vec![
        StageDef {
            name: "Les Ruines",
            city: 0,
            waves: vec![
                Wave {
                    trigger_x: 360.0,
                    monsters: vec![Warrior],
                },
                Wave {
                    trigger_x: 680.0,
                    monsters: vec![Berserk, Warrior],
                },
                Wave {
                    trigger_x: 980.0,
                    monsters: vec![Warrior, Berserk],
                },
            ],
            boss: BossKind::Guardian,
        },
        StageDef {
            name: "La Cité",
            city: 1,
            waves: vec![
                Wave {
                    trigger_x: 360.0,
                    monsters: vec![Warrior, Archer],
                },
                Wave {
                    trigger_x: 720.0,
                    monsters: vec![Berserk, Berserk],
                },
                Wave {
                    trigger_x: 1060.0,
                    monsters: vec![Shaman, Warrior],
                },
                Wave {
                    trigger_x: 1320.0,
                    monsters: vec![Archer, Berserk],
                },
            ],
            boss: BossKind::Shadow,
        },
        StageDef {
            name: "Les Ténèbres",
            city: 3,
            waves: vec![
                Wave {
                    trigger_x: 360.0,
                    monsters: vec![Berserk, Berserk],
                },
                Wave {
                    trigger_x: 720.0,
                    monsters: vec![Shaman, Warrior],
                },
                Wave {
                    trigger_x: 1080.0,
                    monsters: vec![Archer, Berserk, Warrior],
                },
                Wave {
                    trigger_x: 1420.0,
                    monsters: vec![Shaman, Shaman, Berserk],
                },
            ],
            boss: BossKind::DarkKing,
        },
    ]
}

pub fn generate_levels(stages: &[StageDef]) -> Vec<LevelDef> {
    generate_levels_seeded(stages, 0)
}

pub fn generate_levels_seeded(stages: &[StageDef], seed: u64) -> Vec<LevelDef> {
    let mut levels = Vec::new();
    let mut random = seed.max(1);
    for (stage_index, stage) in stages.iter().enumerate() {
        for level_index in 0..LEVELS_PER_STAGE {
            let difficulty = Difficulty::for_level(stage_index, level_index);
            let is_boss = level_index == LEVELS_PER_STAGE - 1;
            let (background_repeats, width) = if seed == 0 {
                let repeats = 2 + (level_index % 3);
                let width = repeats as f32 * 900.0
                    + stage_index as f32 * 300.0
                    + if is_boss { 450.0 } else { 0.0 };
                (repeats, width)
            } else {
                random = random
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                let variation = (random % 7) as usize;
                let repeats = 2 + ((level_index + variation) % 3);
                let width = repeats as f32 * 900.0
                    + stage_index as f32 * 300.0
                    + variation as f32 * 140.0
                    + if is_boss { 450.0 } else { 0.0 };
                (repeats, width)
            };
            let waves = if is_boss {
                Vec::new()
            } else {
                let count = 1 + level_index / 3;
                let mut waves = Vec::new();
                for wave_index in 0..count {
                    let base = &stage.waves[wave_index % stage.waves.len()];
                    let trigger_x = 220.0
                        + wave_index as f32 * ((width - 360.0) / count as f32);
                    let mut monsters = base.monsters.clone();
                    if seed != 0 && !monsters.is_empty() {
                        random = random
                            .wrapping_mul(6_364_136_223_846_793_005)
                            .wrapping_add(1_442_695_040_888_963_407);
                        monsters[0] = MonsterKind::ALL[(random as usize) % MonsterKind::ALL.len()];
                    }
                    if difficulty.index >= 12 && monsters.len() < 3 {
                        monsters.push(base.monsters[0]);
                    }
                    waves.push(Wave {
                        trigger_x,
                        monsters,
                    });
                }
                waves
            };
            let boss = if is_boss { Some(stage.boss) } else { None };
            let boss_x = if is_boss { width - 160.0 } else { 0.0 };
            levels.push(LevelDef {
                stage_index,
                level_index,
                width,
                background_repeats,
                waves,
                boss,
                boss_x,
                difficulty,
            });
        }
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_ten_levels_and_one_boss_per_stage() {
        let stage_defs = stages();
        let levels = generate_levels(&stage_defs);
        assert_eq!(levels.len(), 30);
        for stage in 0..stage_defs.len() {
            let stage_levels: Vec<_> = levels
                .iter()
                .filter(|level| level.stage_index == stage)
                .collect();
            assert_eq!(stage_levels.len(), LEVELS_PER_STAGE);
            assert_eq!(stage_levels.iter().filter(|level| level.is_boss()).count(), 1);
            assert!(stage_levels.last().unwrap().is_boss());
        }
    }

    #[test]
    fn levels_have_long_variable_walking_distances() {
        let levels = generate_levels(&stages());
        let shortest = levels.iter().map(|level| level.width).fold(f32::INFINITY, f32::min);
        let longest = levels.iter().map(|level| level.width).fold(0.0, f32::max);
        assert!(shortest >= 1800.0);
        assert!(longest >= 3600.0);
        assert!(levels[0].width < levels[2].width);
        assert!(levels.iter().all(|level| level.background_repeats >= 2));
    }

    #[test]
    fn seeded_levels_are_deterministic_and_varied() {
        let stage_defs = stages();
        let first = generate_levels_seeded(&stage_defs, 42);
        let second = generate_levels_seeded(&stage_defs, 42);
        let different = generate_levels_seeded(&stage_defs, 43);
        assert_eq!(first[0].width, second[0].width);
        assert!(first
            .iter()
            .zip(different.iter())
            .any(|(a, b)| a.width != b.width));
    }

    #[test]
    fn difficulty_scales_with_level() {
        let easy = Difficulty::for_level(0, 0);
        let hard = Difficulty::for_level(2, 9);
        assert!(hard.hp_bonus > easy.hp_bonus);
        assert!(hard.speed_bonus > easy.speed_bonus);
        assert_eq!(hard.label, "Expert");
    }
}
