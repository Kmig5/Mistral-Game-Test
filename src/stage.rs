use crate::boss::BossKind;
use crate::entities::MonsterKind;

pub struct Wave {
    pub trigger_x: f32,
    pub monsters: Vec<MonsterKind>,
}

pub struct StageDef {
    pub name: &'static str,
    pub city: usize, // index dans sprites.cities
    pub width: f32,  // longueur du stage (unités monde)
    pub waves: Vec<Wave>,
    pub boss: BossKind,
    pub boss_x: f32, // position d'apparition du boss
    pub intro: &'static str,
    pub outro: &'static str,
}

pub fn stages() -> Vec<StageDef> {
    use MonsterKind::*;
    vec![
        StageDef {
            name: "Les Ruines",
            city: 0,
            width: 1500.0,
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
            boss_x: 1360.0,
            intro: "Les ruines d'Éleveur. Les monstres surgissent des pierres.",
            outro: "Le Gardien tombe. La route vers la cité s'ouvre.",
        },
        StageDef {
            name: "La Cité",
            city: 1,
            width: 1700.0,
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
            boss_x: 1560.0,
            intro: "La cité s'embrume. L'ombre s'étends entre les immeubles.",
            outro: "Les ombres se dissipent. Il ne reste que le Roi.",
        },
        StageDef {
            name: "Les Ténèbres",
            city: 3,
            width: 1900.0,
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
            boss_x: 1760.0,
            intro: "Les Ténèbres. Le Roi des Ténèbres t'attend au bout de la route.",
            outro: "",
        },
    ]
}
