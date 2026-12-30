use crate::input::{ControlMap, KeyBinding};
use crate::profile::{CharacterKind, Profile};
use std::cmp::Ordering;

const HIGHSCORES_FILE: &str = "highscores.txt";
const OLD_HIGHSCORE_FILE: &str = "highscore.txt";
const PROGRESS_FILE: &str = "progress.txt";
const SETTINGS_FILE: &str = "settings.txt";
const PROFILE_FILE: &str = "profile.txt";
const CONTROLS_FILE: &str = "controls.txt";
const CHECKPOINT_FILE: &str = "checkpoint.txt";
const SURVIVAL_SCORES_FILE: &str = "survival_scores.txt";

#[cfg(target_os = "android")]
const ANDROID_STORAGE_DIR: &str = "/sdcard/Android/data/com.mistral.ombres/files";

#[cfg(not(target_arch = "wasm32"))]
fn storage_path(file: &str) -> String {
    #[cfg(target_os = "android")]
    {
        format!("{ANDROID_STORAGE_DIR}/{file}")
    }
    #[cfg(not(target_os = "android"))]
    {
        file.to_string()
    }
}

fn read_text(file: &str) -> std::io::Result<String> {
    #[cfg(target_arch = "wasm32")]
    {
        return crate::web::read_storage(file).ok_or_else(|| {
            std::io::Error::new(std::io::ErrorKind::NotFound, "storage value not found")
        });
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::read_to_string(storage_path(file))
    }
}

fn write_text(file: &str, content: String) {
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::write_storage(file, &content);
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        #[cfg(target_os = "android")]
        let _ = std::fs::create_dir_all(ANDROID_STORAGE_DIR);
        let _ = std::fs::write(storage_path(file), content);
    }
}

#[derive(Clone, Copy)]
pub struct Settings {
    pub screen_shake: bool,
    pub fullscreen: bool,
    pub vibration: bool,
    pub friendly_fire: bool,
    pub controls: ControlMap,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            screen_shake: true,
            fullscreen: false,
            vibration: true,
            friendly_fire: false,
            controls: ControlMap::default(),
        }
    }
}

pub fn load_controls() -> ControlMap {
    let mut controls = ControlMap::default();
    let Ok(text) = read_text(CONTROLS_FILE) else {
        return controls;
    };
    let mut parts = text.split_whitespace();
    controls.left = parts
        .next()
        .and_then(KeyBinding::from_name)
        .unwrap_or(controls.left);
    controls.right = parts
        .next()
        .and_then(KeyBinding::from_name)
        .unwrap_or(controls.right);
    controls.jump = parts
        .next()
        .and_then(KeyBinding::from_name)
        .unwrap_or(controls.jump);
    controls.attack = parts
        .next()
        .and_then(KeyBinding::from_name)
        .unwrap_or(controls.attack);
    controls.special = parts
        .next()
        .and_then(KeyBinding::from_name)
        .unwrap_or(controls.special);
    controls
}

pub fn save_controls(controls: &ControlMap) {
    let content = format!(
        "{} {} {} {} {}",
        controls.left.name(),
        controls.right.name(),
        controls.jump.name(),
        controls.attack.name(),
        controls.special.name()
    );
    write_text(CONTROLS_FILE, content);
}

pub fn load_settings() -> Settings {
    let mut settings = Settings::default();
    if let Ok(text) = read_text(SETTINGS_FILE) {
        let mut parts = text.split_whitespace();
        settings.screen_shake = parts.next().map(|v| v == "1").unwrap_or(true);
        settings.fullscreen = parts.next().map(|v| v == "1").unwrap_or(false);
        settings.vibration = parts.next().map(|v| v == "1").unwrap_or(true);
        settings.friendly_fire = parts.next().map(|v| v == "1").unwrap_or(false);
    }
    settings.controls = load_controls();
    settings
}

pub fn save_settings(settings: &Settings) {
    let content = format!(
        "{} {} {} {}",
        if settings.screen_shake { 1 } else { 0 },
        if settings.fullscreen { 1 } else { 0 },
        if settings.vibration { 1 } else { 0 },
        if settings.friendly_fire { 1 } else { 0 }
    );
    write_text(SETTINGS_FILE, content);
    save_controls(&settings.controls);
}

pub fn load_profile() -> Profile {
    let mut profile = Profile::default();
    let Ok(text) = read_text(PROFILE_FILE) else {
        return profile;
    };
    let mut parts = text.split_whitespace();
    profile.coins = parts
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(profile.coins);
    let character = parts
        .next()
        .and_then(|v| v.parse().ok())
        .map(CharacterKind::from_index)
        .unwrap_or(profile.character);
    profile.unlocked = parts
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(profile.unlocked);
    profile.upgrades.sword = parts
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(profile.upgrades.sword);
    profile.upgrades.wave = parts
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(profile.upgrades.wave);
    profile.upgrades.jump = parts
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(profile.upgrades.jump);
    profile.unlocked |= 1;
    profile.character = if profile.is_unlocked(character) {
        character
    } else {
        CharacterKind::Swordsman
    };
    profile
}

pub fn save_profile(profile: &Profile) {
    let content = format!(
        "{} {} {} {} {} {}",
        profile.coins,
        profile.character.index(),
        profile.unlocked,
        profile.upgrades.sword,
        profile.upgrades.wave,
        profile.upgrades.jump
    );
    write_text(PROFILE_FILE, content);
}

pub fn load_progress() -> (usize, u32) {
    let Ok(text) = read_text(PROGRESS_FILE) else {
        return (0, 0);
    };
    let mut parts = text.split_whitespace();
    let unlocked = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let completed = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    (unlocked, completed)
}

pub fn save_progress(unlocked: usize, completed_mask: u32) {
    write_text(PROGRESS_FILE, format!("{} {}", unlocked, completed_mask));
}

pub fn load_checkpoint() -> usize {
    read_text(CHECKPOINT_FILE)
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .unwrap_or(0)
}

pub fn save_checkpoint(level: usize) {
    write_text(CHECKPOINT_FILE, level.to_string());
}

fn sorted_scores(mut scores: Vec<f32>) -> Vec<f32> {
    scores.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    scores.truncate(5);
    scores
}

fn scores_text(scores: &[f32]) -> String {
    scores
        .iter()
        .map(|score| format!("{:.2}", score))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn load_highscores() -> Vec<f32> {
    let text = read_text(HIGHSCORES_FILE)
        .or_else(|_| read_text(OLD_HIGHSCORE_FILE))
        .unwrap_or_default();
    sorted_scores(
        text.lines()
            .filter_map(|line| line.trim().parse().ok())
            .collect(),
    )
}

pub fn save_highscore(time: f32) {
    let mut scores = load_highscores();
    scores.push(time);
    write_text(HIGHSCORES_FILE, scores_text(&sorted_scores(scores)));
}

fn sorted_survival_scores(mut scores: Vec<f32>) -> Vec<f32> {
    scores.sort_by(|a, b| b.partial_cmp(a).unwrap_or(Ordering::Equal));
    scores.truncate(5);
    scores
}

pub fn load_survival_scores() -> Vec<f32> {
    let text = read_text(SURVIVAL_SCORES_FILE).unwrap_or_default();
    sorted_survival_scores(
        text.lines()
            .filter_map(|line| line.trim().parse().ok())
            .collect(),
    )
}

pub fn save_survival_score(score: f32) {
    let mut scores = load_survival_scores();
    scores.push(score);
    write_text(
        SURVIVAL_SCORES_FILE,
        scores_text(&sorted_survival_scores(scores)),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn survival_scores_keep_the_highest_wave_first() {
        assert_eq!(
            sorted_survival_scores(vec![2.0, 9.0, 4.0]),
            vec![9.0, 4.0, 2.0]
        );
    }
}
