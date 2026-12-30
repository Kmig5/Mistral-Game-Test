use std::cmp::Ordering;

const HIGHSCORES_FILE: &str = "highscores.txt";
const OLD_HIGHSCORE_FILE: &str = "highscore.txt";
const PROGRESS_FILE: &str = "progress.txt";
const SETTINGS_FILE: &str = "settings.txt";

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
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            screen_shake: true,
            fullscreen: false,
        }
    }
}

pub fn load_settings() -> Settings {
    let mut settings = Settings::default();
    if let Ok(text) = read_text(SETTINGS_FILE) {
        let mut parts = text.split_whitespace();
        settings.screen_shake = parts.next().map(|v| v == "1").unwrap_or(true);
        settings.fullscreen = parts.next().map(|v| v == "1").unwrap_or(false);
    }
    settings
}

pub fn save_settings(settings: &Settings) {
    let content = format!(
        "{} {}",
        if settings.screen_shake { 1 } else { 0 },
        if settings.fullscreen { 1 } else { 0 }
    );
    write_text(SETTINGS_FILE, content);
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

pub fn load_highscores() -> Vec<f32> {
    let text = read_text(HIGHSCORES_FILE)
        .or_else(|_| read_text(OLD_HIGHSCORE_FILE))
        .unwrap_or_default();
    let mut scores: Vec<f32> = text
        .lines()
        .filter_map(|line| line.trim().parse().ok())
        .collect();
    scores.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    scores.truncate(5);
    scores
}

pub fn save_highscore(time: f32) {
    let mut scores = load_highscores();
    scores.push(time);
    scores.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    scores.truncate(5);
    let content = scores
        .iter()
        .map(|score| format!("{:.2}", score))
        .collect::<Vec<_>>()
        .join("\n");
    write_text(HIGHSCORES_FILE, content);
}
