const HIGHSCORE_FILE: &str = "highscore.txt";

pub fn load_highscore() -> Option<f32> {
    std::fs::read_to_string(HIGHSCORE_FILE)
        .ok()?
        .trim()
        .parse()
        .ok()
}

pub fn save_highscore(time: f32) {
    let _ = std::fs::write(HIGHSCORE_FILE, format!("{:.2}", time));
}
