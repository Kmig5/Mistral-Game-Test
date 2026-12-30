use crate::consts::{PLAYER_MAX_HP, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::game::{Game, Screen};
use macroquad::prelude::*;

fn format_time(t: f32) -> String {
    let mins = (t / 60.0) as i32;
    let secs = t % 60.0;
    format!("{:02}:{:04.1}", mins, secs)
}

fn text_width(text: &str, size: f32) -> f32 {
    measure_text(text, None, size as u16, 1.0).width
}

fn draw_text_center(text: &str, cx: f32, y: f32, size: f32, color: Color) {
    let w = text_width(text, size);
    draw_text(text, cx - w / 2.0, y, size, color);
}

/// Cœur dessiné en formes (deux cercles + un triangle), pas de rectangle.
fn draw_heart(cx: f32, cy: f32, size: f32, color: Color) {
    let r = size * 0.32;
    draw_circle(cx - r * 0.6, cy - r * 0.3, r, color);
    draw_circle(cx + r * 0.6, cy - r * 0.3, r, color);
    draw_triangle(
        Vec2::new(cx - r * 1.25, cy - r * 0.05),
        Vec2::new(cx + r * 1.25, cy - r * 0.05),
        Vec2::new(cx, cy + r * 1.35),
        color,
    );
}

pub fn draw_hud(game: &Game) {
    // vies en cœurs
    for i in 0..PLAYER_MAX_HP {
        let filled = i < game.player.hp;
        let c = if filled {
            Color::new(0.9, 0.2, 0.3, 1.0)
        } else {
            Color::new(0.25, 0.27, 0.3, 1.0)
        };
        draw_heart(24.0 + i as f32 * 26.0, 30.0, 20.0, c);
    }
    // stage
    let stage = &game.stages[game.stage_index];
    draw_text(
        &format!(
            "Stage {}/{} — {}",
            game.stage_index + 1,
            game.stages.len(),
            stage.name
        ),
        10.0,
        64.0,
        18.0,
        WHITE,
    );
    // temps
    draw_text(
        &format!("Temps : {}", format_time(game.stage_frames as f32 / 60.0)),
        SCREEN_WIDTH - 150.0,
        30.0,
        18.0,
        WHITE,
    );
    // barre de boss
    if let Some(b) = &game.boss {
        if b.is_alive() {
            let bw = 320.0;
            let bx = SCREEN_WIDTH / 2.0 - bw / 2.0;
            let by = 20.0;
            draw_rectangle(bx, by, bw, 16.0, Color::new(0.08, 0.08, 0.1, 0.85));
            let frac = b.hp() as f32 / b.max_hp() as f32;
            draw_rectangle(bx, by, bw * frac, 16.0, Color::new(0.85, 0.2, 0.25, 1.0));
            draw_text_center(
                b.kind.name(),
                SCREEN_WIDTH / 2.0,
                by - 6.0,
                16.0,
                Color::new(0.95, 0.8, 0.4, 1.0),
            );
        }
    }
}

pub fn draw_overlay(game: &Game) {
    match game.screen {
        Screen::Paused => {
            draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.6));
            draw_text_center("PAUSE", SCREEN_WIDTH / 2.0, SCREEN_HEIGHT / 2.0 - 40.0, 46.0, WHITE);
            draw_text_center(
                "Échap : reprendre   R : recommencer   M : menu",
                SCREEN_WIDTH / 2.0,
                SCREEN_HEIGHT / 2.0 + 20.0,
                20.0,
                GRAY,
            );
        }
        Screen::Dead => {
            draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.35, 0.0, 0.0, 0.6));
            draw_text_center(
                "GAME OVER",
                SCREEN_WIDTH / 2.0,
                SCREEN_HEIGHT / 2.0 - 30.0,
                46.0,
                RED,
            );
            draw_text_center(
                "R ou Entrée : réessayer   M : menu",
                SCREEN_WIDTH / 2.0,
                SCREEN_HEIGHT / 2.0 + 30.0,
                20.0,
                WHITE,
            );
        }
        _ => {}
    }
}

pub fn draw_title(game: &Game) {
    // voile sombre pour lisibilité
    draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.02, 0.03, 0.06, 0.55));
    draw_text_center(
        "L'Ombre d'Éleveur",
        SCREEN_WIDTH / 2.0,
        150.0,
        52.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    draw_text_center(
        "un side-scroll sombre — Rust / macroquad",
        SCREEN_WIDTH / 2.0,
        200.0,
        20.0,
        WHITE,
    );
    let lines = [
        "← → ou Q/D : marcher      F / J / clic : attaquer",
        "Échap : pause",
        "",
        "Avance sur la route, vaincs les monstres qui surgissent,",
        "et affrontes le boss de chaque stage.",
    ];
    let mut y = 280.0;
    for line in &lines {
        draw_text_center(line, SCREEN_WIDTH / 2.0, y, 20.0, WHITE);
        y += 30.0;
    }
    if let Some(best) = game.best_time {
        draw_text_center(
            &format!("Meilleur temps : {}", format_time(best)),
            SCREEN_WIDTH / 2.0,
            470.0,
            22.0,
            YELLOW,
        );
    }
    if (game.frames / 30) % 2 == 0 {
        draw_text_center(
            "Entrée pour commencer",
            SCREEN_WIDTH / 2.0,
            540.0,
            24.0,
            WHITE,
        );
    }
}

pub fn draw_cinematic(game: &Game) {
    // voile sombre cinématique
    draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.02, 0.03, 0.05, 0.82));
    if let Some(cin) = &game.cinematic {
        let page = cin.current();
        let a = cin.fade;
        let title_c = Color::new(0.95, 0.8, 0.4, a);
        let text_c = Color::new(0.9, 0.92, 0.95, a);
        draw_text_center(&page.title, SCREEN_WIDTH / 2.0, 180.0, 40.0, title_c);
        let mut y = 260.0;
        for line in &page.lines {
            draw_text_center(line, SCREEN_WIDTH / 2.0, y, 22.0, text_c);
            y += 34.0;
        }
        if (game.frames / 30) % 2 == 0 {
            draw_text_center(
                "Entrée ▸",
                SCREEN_WIDTH / 2.0,
                SCREEN_HEIGHT - 70.0,
                20.0,
                Color::new(0.7, 0.7, 0.75, a),
            );
        }
    }
}
