use crate::consts::{PLAYER_MAX_HP, PLAYER_SPECIAL_MAX, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::game::{Game, Screen};
use crate::player::Player;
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

fn draw_player_hud(player: &Player, y: f32, label: &str) {
    let hearts_x = if label.is_empty() { 24.0 } else { 58.0 };
    if !label.is_empty() {
        let label_color = if player.index == 0 {
            Color::new(1.0, 0.8, 0.3, 1.0)
        } else {
            Color::new(0.4, 0.8, 1.0, 1.0)
        };
        draw_text(label, 10.0, y + 6.0, 16.0, label_color);
    }
    for i in 0..PLAYER_MAX_HP {
        let filled = i < player.hp;
        let c = if filled {
            Color::new(0.9, 0.2, 0.3, 1.0)
        } else {
            Color::new(0.25, 0.27, 0.3, 1.0)
        };
        draw_heart(hearts_x + i as f32 * 26.0, y, 20.0, c);
    }

    let gauge_x = hearts_x;
    let gauge_y = y + 16.0;
    let gauge_w = 150.0;
    let gauge_h = 7.0;
    draw_rectangle(
        gauge_x,
        gauge_y,
        gauge_w,
        gauge_h,
        Color::new(0.08, 0.09, 0.12, 0.9),
    );
    let fraction = (player.special_charge() as f32 / PLAYER_SPECIAL_MAX as f32).clamp(0.0, 1.0);
    let gauge_color = if fraction >= 1.0 {
        YELLOW
    } else {
        Color::new(0.3, 0.65, 1.0, 1.0)
    };
    draw_rectangle(gauge_x, gauge_y, gauge_w * fraction, gauge_h, gauge_color);

    if player.is_dead() {
        draw_text("K.O.", gauge_x + gauge_w + 8.0, gauge_y + 8.0, 12.0, RED);
    } else if fraction >= 1.0 {
        draw_text(
            "ONDE PRÊTE",
            gauge_x + gauge_w + 8.0,
            gauge_y + 8.0,
            12.0,
            YELLOW,
        );
    }
}

pub fn draw_hud(game: &Game) {
    if game.coop {
        if let Some(player) = game.players.first() {
            draw_player_hud(player, 30.0, "P1");
        }
        if let Some(player) = game.players.get(1) {
            draw_player_hud(player, 82.0, "P2");
        }
    } else if let Some(player) = game.players.first() {
        draw_player_hud(player, 30.0, "");
    }

    let stage = &game.stages[game.stage_index];
    let stage_y = if game.coop { 124.0 } else { 64.0 };
    draw_text(
        &format!(
            "Stage {}/{} — {}",
            game.stage_index + 1,
            game.stages.len(),
            stage.name
        ),
        10.0,
        stage_y,
        18.0,
        WHITE,
    );
    draw_text(
        &format!("Temps : {}", format_time(game.stage_frames as f32 / 60.0)),
        SCREEN_WIDTH - 150.0,
        30.0,
        18.0,
        WHITE,
    );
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
    draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.02, 0.03, 0.06, 0.55));
    draw_text_center(
        "L'Ombre d'Éleveur",
        SCREEN_WIDTH / 2.0,
        130.0,
        52.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    draw_text_center(
        "un side-scroll sombre — Rust / macroquad",
        SCREEN_WIDTH / 2.0,
        180.0,
        20.0,
        WHITE,
    );
    draw_text_center(
        "Entrée : solo        2 : coopératif local",
        SCREEN_WIDTH / 2.0,
        240.0,
        24.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    let lines = [
        "Solo : A/D ou flèches pour marcher · Espace : saut",
        "F/J/clic : épée · G/clic droit : onde si la jauge est pleine",
        "P1 : A/D · W · F · G     P2 : ←/→ · ↑ · K · L",
        "Coop : avancez ensemble et esquivez les flèches.",
    ];
    let mut y = 290.0;
    for line in &lines {
        draw_text_center(line, SCREEN_WIDTH / 2.0, y, 18.0, WHITE);
        y += 30.0;
    }
    if let Some(best) = game.best_time {
        draw_text_center(
            &format!("Meilleur temps : {}", format_time(best)),
            SCREEN_WIDTH / 2.0,
            450.0,
            22.0,
            YELLOW,
        );
    }
    if (game.frames / 30) % 2 == 0 {
        draw_text_center(
            "Entrée pour solo — 2 pour deux joueurs",
            SCREEN_WIDTH / 2.0,
            540.0,
            24.0,
            WHITE,
        );
    }
}

pub fn draw_cinematic(game: &Game) {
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
