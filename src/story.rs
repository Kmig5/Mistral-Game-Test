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
    pub timer: u32,
}

impl Cinematic {
    pub fn new(pages: Vec<Page>) -> Self {
        Self {
            pages,
            index: 0,
            fade: 0.0,
            timer: 0,
        }
    }
    pub fn current(&self) -> &Page {
        &self.pages[self.index.min(self.pages.len() - 1)]
    }
    pub fn update(&mut self) {
        self.fade = (self.fade + 0.06).min(1.0);
        self.timer += 1;
    }
    pub fn advance(&mut self) -> bool {
        self.index += 1;
        self.fade = 0.0;
        self.timer = 0;
        self.index >= self.pages.len()
    }
}

pub fn intro_pages(coop: bool) -> Vec<Page> {
    let controls: Vec<&str> = if coop {
        vec![
            "P1 : A/D · W saut · F épée · G onde",
            "P2 : ←/→ · ↑ saut · K épée · L onde",
            "Avancez ensemble : la mission est commune.",
        ]
    } else {
        vec![
            "A/D ou flèches : marcher · Espace/W/↑ : sauter",
            "F/J/clic : épée · G/clic droit : onde",
            "Atteignez la sortie après avoir éliminé les monstres.",
        ]
    };
    vec![
        Page::new(
            "L'Ombre grandit",
            &[
                "Dans un monde où la nuit ne finit jamais,",
                "l'ombre s'étends sur la cité d'Éleveur.",
                "",
                "30 niveaux. 3 stages. 3 boss. À toi de jouer.",
            ],
        ),
        Page::new("Contrôles", &controls),
    ]
}
