use crate::boss::BossKind;
use crate::stage::StageDef;

pub struct Page {
    pub title: String,
    pub lines: Vec<String>,
}

impl Page {
    pub fn new(title: &str, lines: &[&str]) -> Self {
        Self {
            title: title.to_string(),
            lines: lines.iter().map(|s| s.to_string()).collect(),
        }
    }
}

pub struct Cinematic {
    pub pages: Vec<Page>,
    pub index: usize,
    pub fade: f32,
}

impl Cinematic {
    pub fn new(pages: Vec<Page>) -> Self {
        Self {
            pages,
            index: 0,
            fade: 0.0,
        }
    }
    pub fn current(&self) -> &Page {
        &self.pages[self.index.min(self.pages.len() - 1)]
    }
    pub fn update(&mut self) {
        self.fade = (self.fade + 0.06).min(1.0);
    }
    /// Avance à la page suivante. Retourne true si la cinématique est terminée.
    pub fn advance(&mut self) -> bool {
        self.index += 1;
        self.fade = 0.0;
        self.index >= self.pages.len()
    }
}

pub fn intro_pages(coop: bool) -> Vec<Page> {
    let controls: Vec<&str> = if coop {
        vec![
            "P1 : A/D · W saut · F épée · G onde",
            "P2 : ←/→ · ↑ saut · K épée · L onde",
            "Avancez ensemble : la mission est commune.",
            "Si l’un tombe, l’autre continue ; retour au prochain stage.",
        ]
    } else {
        vec![
            "A/D ou flèches : marcher",
            "Espace / W / ↑ : sauter",
            "F / J / clic : épée · G / clic droit : onde",
            "La jauge se recharge avec le temps et les coups portés.",
        ]
    };
    vec![
        Page::new(
            "L'Ombre grandit",
            &[
                "Dans un monde où la nuit ne finit jamais,",
                "l'ombre s'étends sur la cité d'Éleveur.",
                "",
                "Des guerriers tiennent encore la ligne.",
            ],
        ),
        Page::new(
            "Ta mission",
            &[
                "Avance sur la route, vaincs les monstres",
                "qui surgissent à ton passage.",
                "",
                "À la fin de chaque stage, un boss t'attend.",
            ],
        ),
        Page::new("Contrôles", &controls),
        Page::new(
            "Prêt ?",
            &["Appuie sur Entrée pour commencer.", "Échap : pause en jeu."],
        ),
    ]
}

pub fn stage_intro_page(stage: &StageDef, index: usize, total: usize) -> Page {
    Page::new(
        &format!("Stage {} / {} — {}", index + 1, total, stage.name),
        &[stage.intro],
    )
}

pub fn boss_intro_page(boss: BossKind) -> Page {
    Page::new(
        boss.name(),
        &[
            &format!("— {}", boss.title()),
            "",
            "Il surgit de l'ombre pour te barrer la route.",
        ],
    )
}

pub fn stage_outro_page(stage: &StageDef) -> Page {
    Page::new("Stage terminé", &[stage.outro])
}

pub fn ending_pages() -> Vec<Page> {
    vec![
        Page::new(
            "Le Roi est vaincu",
            &[
                "Le Roi des Ténèbres s'effondre.",
                "L'aube se lève enfin sur la cité d'Éleveur.",
            ],
        ),
        Page::new(
            "Fin",
            &[
                "Merci d'avoir joué.",
                "",
                "Appuie sur Entrée pour revenir au menu.",
            ],
        ),
    ]
}
