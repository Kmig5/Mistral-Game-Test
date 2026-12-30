#[derive(Clone, Copy, PartialEq)]
pub enum CharacterKind {
    Swordsman,
    Mage,
    Archer,
    Tank,
}

impl CharacterKind {
    pub const ALL: [Self; 4] = [Self::Swordsman, Self::Mage, Self::Archer, Self::Tank];

    pub fn index(self) -> usize {
        match self {
            Self::Swordsman => 0,
            Self::Mage => 1,
            Self::Archer => 2,
            Self::Tank => 3,
        }
    }

    pub fn from_index(index: usize) -> Self {
        Self::ALL.get(index).copied().unwrap_or(Self::Swordsman)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Swordsman => "Épée",
            Self::Mage => "Magie",
            Self::Archer => "Arc",
            Self::Tank => "Tank",
        }
    }

    pub fn unlock_cost(self) -> u32 {
        match self {
            Self::Swordsman => 0,
            Self::Mage => 300,
            Self::Archer => 500,
            Self::Tank => 800,
        }
    }

    pub fn max_hp(self) -> i32 {
        match self {
            Self::Swordsman => 6,
            Self::Mage => 5,
            Self::Archer => 6,
            Self::Tank => 9,
        }
    }

    pub fn speed(self) -> f32 {
        match self {
            Self::Swordsman => 3.4,
            Self::Mage => 3.8,
            Self::Archer => 3.6,
            Self::Tank => 2.8,
        }
    }

    pub fn damage(self) -> i32 {
        match self {
            Self::Tank => 2,
            _ => 1,
        }
    }

    pub fn special_damage(self) -> i32 {
        match self {
            Self::Mage => 4,
            Self::Tank => 5,
            _ => 3,
        }
    }

    pub fn jump_velocity(self) -> f32 {
        match self {
            Self::Mage => 11.2,
            Self::Archer => 10.8,
            Self::Tank => 9.5,
            Self::Swordsman => 10.5,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum UpgradeKind {
    Sword,
    Wave,
    Jump,
}

impl UpgradeKind {
    pub const ALL: [Self; 3] = [Self::Sword, Self::Wave, Self::Jump];

    pub fn name(self) -> &'static str {
        match self {
            Self::Sword => "Épée",
            Self::Wave => "Onde",
            Self::Jump => "Saut",
        }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Upgrades {
    pub sword: u8,
    pub wave: u8,
    pub jump: u8,
}

impl Upgrades {
    pub fn level(self, kind: UpgradeKind) -> u8 {
        match kind {
            UpgradeKind::Sword => self.sword,
            UpgradeKind::Wave => self.wave,
            UpgradeKind::Jump => self.jump,
        }
    }

    fn set_level(&mut self, kind: UpgradeKind, level: u8) {
        match kind {
            UpgradeKind::Sword => self.sword = level,
            UpgradeKind::Wave => self.wave = level,
            UpgradeKind::Jump => self.jump = level,
        }
    }

    pub fn cost(self, kind: UpgradeKind) -> u32 {
        100 + self.level(kind) as u32 * 100
    }
}

#[derive(Clone, Copy)]
pub struct Profile {
    pub coins: u32,
    pub character: CharacterKind,
    pub unlocked: u32,
    pub upgrades: Upgrades,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            coins: 400,
            character: CharacterKind::Swordsman,
            unlocked: 1,
            upgrades: Upgrades::default(),
        }
    }
}

impl Profile {
    pub fn is_unlocked(self, character: CharacterKind) -> bool {
        self.unlocked & (1 << character.index()) != 0
    }

    pub fn select(&mut self, character: CharacterKind) -> bool {
        if !self.is_unlocked(character) {
            return false;
        }
        self.character = character;
        true
    }

    pub fn unlock(&mut self, character: CharacterKind) -> bool {
        if self.is_unlocked(character) {
            return self.select(character);
        }
        let cost = character.unlock_cost();
        if self.coins < cost {
            return false;
        }
        self.coins -= cost;
        self.unlocked |= 1 << character.index();
        self.character = character;
        true
    }

    pub fn buy_upgrade(&mut self, kind: UpgradeKind) -> bool {
        let level = self.upgrades.level(kind);
        if level >= 3 {
            return false;
        }
        let cost = self.upgrades.cost(kind);
        if self.coins < cost {
            return false;
        }
        self.coins -= cost;
        self.upgrades.set_level(kind, level + 1);
        true
    }

    pub fn add_coins(&mut self, amount: u32) {
        self.coins = self.coins.saturating_add(amount);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlocks_and_upgrades_spend_coins() {
        let mut profile = Profile::default();
        assert!(profile.unlock(CharacterKind::Mage));
        assert_eq!(profile.coins, 100);
        assert!(profile.select(CharacterKind::Mage));
        assert!(profile.buy_upgrade(UpgradeKind::Sword));
        assert_eq!(profile.upgrades.sword, 1);
        assert_eq!(profile.coins, 0);
    }
}
