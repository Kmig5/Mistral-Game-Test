use crate::consts::{SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::game::{Game, Screen};
use macroquad::prelude::*;

fn format_time(t: f32) -> String {
    let mins = (t / 60.0) as i32;
    let secs = t % 60.0;
    format!("{:02}:{:04.1}", mins, secs)
}

pub fn draw_background(frames: u32) {
    let t = 0.3 + 0.2 * ((frames as f32) * 0.005).sin();
    clear_background(Color::new(0.5, 0.7 + t * 0.1, 1.0, 1.0));
    for i in 0..3 {
        let cloud_x = ((frames as f32 * 0.5 + i as f32 * 300.0) % 1000.0) - 100.0;
        draw_circle(cloud_x, 80.0 + i as f32 * 40.0, 30.0, WHITE);
        draw_circle(cloud_x + 25.0, 85.0 + i as f32 * 40.0, 20.0, WHITE);
        draw_circle(cloud_x - 25.0, 85.0 + i as f32 * 40.0, 20.0, WHITE);
    }
}

pub fn draw_hud(game: &Game) {
    draw_text(
        &format!(
            "Niveau {}/{} - Pièces : {}/{}",
            game.level_index + 1,
            game.levels.len(),
            game.coins_collected,
            game.total_coins
        ),
        10.0,
        30.0,
        25.0,
        WHITE,
    );
    draw_text(
        &format!("Temps : {}", format_time(game.level_time())),
        SCREEN_WIDTH - 190.0,
        30.0,
        30.0,
        WHITE,
    );
    if let Some(best) = game.best_time {
        draw_text(
            &format!("Record total : {}", format_time(best)),
            SCREEN_WIDTH - 210.0,
            60.0,
            20.0,
            YELLOW,
        );
    }
    if game.super_jump_frames > 0 {
        draw_text(
            "SUPER SAUT !",
            SCREEN_WIDTH / 2.0 - 90.0,
            30.0,
            30.0,
            PURPLE,
        );
    }
    draw_text(
        "Flèches/QD : bouger, Espace : sauter (2x), Échap : pause",
        10.0,
        SCREEN_HEIGHT - 10.0,
        20.0,
        WHITE,
    );
}

pub fn draw_overlay(game: &Game) {
    match game.screen {
        Screen::Paused => {
            draw_rectangle(
                0.0,
                0.0,
                SCREEN_WIDTH,
                SCREEN_HEIGHT,
                Color::new(0.0, 0.0, 0.0, 0.6),
            );
            draw_text(
                "PAUSE",
                SCREEN_WIDTH / 2.0 - 80.0,
                SCREEN_HEIGHT / 2.0 - 60.0,
                50.0,
                WHITE,
            );
            draw_text(
                "Échap : reprendre - R : recommencer - M : menu",
                SCREEN_WIDTH / 2.0 - 230.0,
                SCREEN_HEIGHT / 2.0 + 20.0,
                25.0,
                GRAY,
            );
        }
        Screen::Dead => {
            draw_rectangle(
                0.0,
                0.0,
                SCREEN_WIDTH,
                SCREEN_HEIGHT,
                Color::new(0.4, 0.0, 0.0, 0.6),
            );
            draw_text(
                "GAME OVER",
                SCREEN_WIDTH / 2.0 - 130.0,
                SCREEN_HEIGHT / 2.0 - 30.0,
                50.0,
                RED,
            );
            draw_text(
                "R : réessayer - M : menu",
                SCREEN_WIDTH / 2.0 - 140.0,
                SCREEN_HEIGHT / 2.0 + 40.0,
                25.0,
                WHITE,
            );
        }
        Screen::LevelWon => {
            draw_rectangle(
                0.0,
                0.0,
                SCREEN_WIDTH,
                SCREEN_HEIGHT,
                Color::new(0.0, 0.0, 0.0, 0.6),
            );
            draw_text(
                &format!("NIVEAU {} TERMINÉ !", game.level_index + 1),
                SCREEN_WIDTH / 2.0 - 220.0,
                SCREEN_HEIGHT / 2.0 - 60.0,
                40.0,
                YELLOW,
            );
            draw_text(
                &format!("Temps : {}", format_time(game.level_time())),
                SCREEN_WIDTH / 2.0 - 100.0,
                SCREEN_HEIGHT / 2.0,
                30.0,
                WHITE,
            );
            draw_text(
                &format!("Pièces : {}/{}", game.coins_collected, game.total_coins),
                SCREEN_WIDTH / 2.0 - 120.0,
                SCREEN_HEIGHT / 2.0 + 40.0,
                25.0,
                WHITE,
            );
            draw_text(
                "N ou Entrée : niveau suivant",
                SCREEN_WIDTH / 2.0 - 170.0,
                SCREEN_HEIGHT / 2.0 + 100.0,
                25.0,
                GRAY,
            );
        }
        Screen::AllWon => {
            draw_rectangle(
                0.0,
                0.0,
                SCREEN_WIDTH,
                SCREEN_HEIGHT,
                Color::new(0.0, 0.0, 0.0, 0.6),
            );
            draw_text(
                "TOUS LES NIVEAUX TERMINÉS !",
                SCREEN_WIDTH / 2.0 - 280.0,
                SCREEN_HEIGHT / 2.0 - 80.0,
                40.0,
                YELLOW,
            );
            draw_text(
                &format!("Temps total : {}", format_time(game.total_time())),
                SCREEN_WIDTH / 2.0 - 150.0,
                SCREEN_HEIGHT / 2.0 - 10.0,
                30.0,
                WHITE,
            );
            if game.new_record {
                draw_text(
                    "NOUVEAU RECORD !",
                    SCREEN_WIDTH / 2.0 - 130.0,
                    SCREEN_HEIGHT / 2.0 + 50.0,
                    30.0,
                    GOLD,
                );
            }
            draw_text(
                "R ou Entrée : menu",
                SCREEN_WIDTH / 2.0 - 130.0,
                SCREEN_HEIGHT / 2.0 + 110.0,
                25.0,
                GRAY,
            );
        }
        _ => {}
    }
}

pub fn draw_title(game: &Game) {
    draw_text(
        "PLATEFORMEUR RUST",
        SCREEN_WIDTH / 2.0 - 230.0,
        150.0,
        60.0,
        WHITE,
    );
    draw_text(
        "un jeu macroquad - Mistral Game Test",
        SCREEN_WIDTH / 2.0 - 200.0,
        200.0,
        25.0,
        WHITE,
    );
    let lines = [
        "Flèches ou Q/D : se déplacer",
        "Espace : sauter (double saut possible en l'air)",
        "Échap : pause - R : recommencer - M : menu",
        "",
        "Collecte les pièces, évite les spikes et les ennemis,",
        "atteins le drapeau à droite de chaque niveau !",
        "Les plateformes bleues bougent, les orange disparaissent.",
    ];
    for (i, line) in lines.iter().enumerate() {
        draw_text(
            line,
            SCREEN_WIDTH / 2.0 - 280.0,
            260.0 + i as f32 * 30.0,
            22.0,
            WHITE,
        );
    }
    if let Some(best) = game.best_time {
        draw_text(
            &format!("Meilleur temps total : {}", format_time(best)),
            SCREEN_WIDTH / 2.0 - 180.0,
            520.0,
            25.0,
            YELLOW,
        );
    }
    if (game.frames / 30) % 2 == 0 {
        draw_text(
            "Appuie sur Entrée pour commencer",
            SCREEN_WIDTH / 2.0 - 200.0,
            560.0,
            25.0,
            WHITE,
        );
    }
}
