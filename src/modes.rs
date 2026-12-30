#[derive(Clone, Copy, PartialEq)]
pub enum GameMode {
    Campaign,
    Survival,
    Speedrun,
    Daily,
}

impl GameMode {
    pub const ALL: [Self; 4] = [Self::Campaign, Self::Survival, Self::Speedrun, Self::Daily];

    pub fn name(self) -> &'static str {
        match self {
            Self::Campaign => "Campagne",
            Self::Survival => "Survival",
            Self::Speedrun => "Speedrun",
            Self::Daily => "Défi quotidien",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Campaign => "Les 30 niveaux classiques",
            Self::Survival => "Des vagues sans fin",
            Self::Speedrun => "Le plus rapide possible",
            Self::Daily => "Le même défi pour tout le monde",
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn daily_seed() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs() / 86_400)
        .unwrap_or(0)
}

#[cfg(target_arch = "wasm32")]
pub fn daily_seed() -> u64 {
    crate::web::daily_seed() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modes_have_distinct_names() {
        assert_ne!(GameMode::Campaign.name(), GameMode::Survival.name());
        assert_eq!(GameMode::ALL.len(), 4);
    }
}
