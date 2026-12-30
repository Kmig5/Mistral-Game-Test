use crate::consts::{PLAYER_MAX_HP, PLAYER_SPECIAL_MAX, SCREEN_HEIGHT, SCREEN_WIDTH};
use crate::game::{Game, Screen};
use crate::input::{self, ControlScheme, TouchAction};
use crate::player::Player;
use crate::stage::LEVELS_PER_STAGE;
use macroquad::prelude::*;

pub const MENU_ITEMS: [&str; 5] = [
    "JOUER SOLO",
    "JOUER EN COOP",
    "CARTE DES NIVEAUX",
    "MEILLEURS SCORES",
    "PARAMÈTRES",
];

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

fn draw_button(rect: Rect, label: &str, selected: bool) {
    let fill = if selected {
        Color::new(0.85, 0.65, 0.2, 0.95)
    } else {
        Color::new(0.08, 0.1, 0.16, 0.92)
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    let text_color = if selected {
        Color::new(0.05, 0.05, 0.08, 1.0)
    } else {
        WHITE
    };
    draw_text_center(label, rect.x + rect.w / 2.0, rect.y + 13.0, 20.0, text_color);
}

fn draw_joystick(scheme: ControlScheme) {
    let center = input::joystick_center(scheme);
    let radius = input::joystick_radius(scheme);
    let vector = input::touch_joystick_vector(scheme);
    draw_circle(
        center.x,
        center.y,
        radius,
        Color::new(0.1, 0.12, 0.18, 0.45),
    );
    draw_circle(
        center.x,
        center.y,
        radius * 0.82,
        Color::new(0.2, 0.25, 0.35, 0.35),
    );
    let knob = center + vector;
    draw_circle(
        knob.x,
        knob.y,
        radius * 0.35,
        Color::new(0.9, 0.8, 0.4, 0.85),
    );
}

fn draw_action_button(scheme: ControlScheme, action: TouchAction, label: &str) {
    let rect = input::action_rect(scheme, action);
    draw_rectangle(
        rect.x - 2.0,
        rect.y - 2.0,
        rect.w + 4.0,
        rect.h + 4.0,
        Color::new(0.8, 0.65, 0.25, 0.8),
    );
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.08, 0.1, 0.16, 0.85),
    );
    let size = if rect.w < 80.0 { 11.0 } else { 14.0 };
    draw_text_center(
        label,
        rect.x + rect.w / 2.0,
        rect.y + rect.h / 2.0 - size / 2.0,
        size,
        WHITE,
    );
}

pub fn draw_touch_controls(game: &Game) {
    if !input::touch_enabled() {
        return;
    }
    if game.coop {
        for scheme in [ControlScheme::Player1, ControlScheme::Player2] {
            draw_joystick(scheme);
            let center = input::joystick_center(scheme);
            let label = if scheme == ControlScheme::Player1 {
                "P1"
            } else {
                "P2"
            };
            draw_text_center(
                label,
                center.x,
                center.y - input::joystick_radius(scheme) - 24.0,
                16.0,
                YELLOW,
            );
            draw_action_button(scheme, TouchAction::Jump, "SAUT");
            draw_action_button(scheme, TouchAction::Attack, "ÉPÉE");
            draw_action_button(scheme, TouchAction::Special, "ONDE");
        }
    } else {
        draw_joystick(ControlScheme::Solo);
        draw_action_button(ControlScheme::Solo, TouchAction::Jump, "SAUT");
        draw_action_button(ControlScheme::Solo, TouchAction::Attack, "ÉPÉE");
        draw_action_button(ControlScheme::Solo, TouchAction::Special, "ONDE");
    }
    let rect = input::pause_rect();
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.08, 0.1, 0.16, 0.85),
    );
    draw_text_center(
        "PAUSE",
        rect.x + rect.w / 2.0,
        rect.y + 8.0,
        14.0,
        WHITE,
    );
}

pub fn menu_button_rect(index: usize) -> Rect {
    Rect::new(250.0, 205.0 + index as f32 * 58.0, 300.0, 44.0)
}

pub fn settings_button_rect(index: usize) -> Rect {
    Rect::new(250.0, 220.0 + index as f32 * 64.0, 300.0, 48.0)
}

pub fn overlay_button_rect(index: usize) -> Rect {
    Rect::new(120.0 + index as f32 * 200.0, 380.0, 180.0, 48.0)
}

pub fn back_button_rect() -> Rect {
    Rect::new(300.0, 520.0, 200.0, 48.0)
}

pub fn map_back_button_rect() -> Rect {
    Rect::new(10.0, 530.0, 150.0, 48.0)
}

pub fn map_solo_button_rect() -> Rect {
    Rect::new(200.0, 530.0, 180.0, 48.0)
}

pub fn map_coop_button_rect() -> Rect {
    Rect::new(420.0, 530.0, 180.0, 48.0)
}

pub fn map_node_rect(stage: usize, level: usize) -> Rect {
    Rect::new(
        100.0 + level as f32 * 62.0,
        90.0 + stage as f32 * 125.0,
        52.0,
        52.0,
    )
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

    let level = &game.levels[game.level_index];
    let stage = &game.stages[level.stage_index];
    let stage_y = if game.coop { 124.0 } else { 64.0 };
    draw_text(
        &format!(
            "Stage {} · Niveau {}/{} — {}",
            level.stage_index + 1,
            level.level_index + 1,
            LEVELS_PER_STAGE,
            stage.name
        ),
        10.0,
        stage_y,
        16.0,
        WHITE,
    );
    draw_text(
        &format!("Difficulté : {}", level.difficulty.label),
        10.0,
        stage_y + 22.0,
        14.0,
        GRAY,
    );
    draw_text(
        &format!("Temps : {}", format_time(game.level_frames as f32 / 60.0)),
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
            for (i, label) in ["Reprendre", "Recommencer", "Menu"].iter().enumerate() {
                draw_button(overlay_button_rect(i), label, false);
            }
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
            for (i, label) in ["Réessayer", "Menu"].iter().enumerate() {
                draw_button(overlay_button_rect(i), label, false);
            }
        }
        Screen::LevelComplete => {
            draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.55));
            draw_text_center(
                "NIVEAU TERMINÉ",
                SCREEN_WIDTH / 2.0,
                240.0,
                42.0,
                Color::new(0.95, 0.8, 0.4, 1.0),
            );
            let next = game.level_index + 1;
            if next < game.levels.len() {
                let next_level = &game.levels[next];
                let next_stage = &game.stages[next_level.stage_index];
                draw_text_center(
                    &format!(
                        "Prochain : {} · Niveau {}",
                        next_stage.name,
                        next_level.level_index + 1
                    ),
                    SCREEN_WIDTH / 2.0,
                    300.0,
                    22.0,
                    WHITE,
                );
            } else {
                draw_text_center(
                    "Dernier boss vaincu !",
                    SCREEN_WIDTH / 2.0,
                    300.0,
                    22.0,
                    WHITE,
                );
            }
            draw_text_center(
                "Transition automatique…",
                SCREEN_WIDTH / 2.0,
                350.0,
                18.0,
                GRAY,
            );
        }
        Screen::Victory => {
            draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.0, 0.0, 0.0, 0.7));
            draw_text_center(
                "MISSION ACCOMPLIE",
                SCREEN_WIDTH / 2.0,
                200.0,
                44.0,
                Color::new(0.95, 0.8, 0.4, 1.0),
            );
            draw_text_center(
                &format!("Temps total : {}", format_time(game.total_frames as f32 / 60.0)),
                SCREEN_WIDTH / 2.0,
                270.0,
                24.0,
                WHITE,
            );
            if game.new_record {
                draw_text_center(
                    "NOUVEAU RECORD !",
                    SCREEN_WIDTH / 2.0,
                    320.0,
                    24.0,
                    YELLOW,
                );
            }
            draw_text_center(
                "Entrée : menu   R : rejouer",
                SCREEN_WIDTH / 2.0,
                350.0,
                20.0,
                WHITE,
            );
            for (i, label) in ["Menu", "Rejouer"].iter().enumerate() {
                draw_button(overlay_button_rect(i), label, false);
            }
        }
        _ => {}
    }
}

pub fn draw_title(game: &Game) {
    draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.02, 0.03, 0.06, 0.78));
    draw_text_center(
        "L'OMBRE D'ÉLEVEUR",
        SCREEN_WIDTH / 2.0,
        65.0,
        46.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    draw_text_center(
        "30 NIVEAUX · 3 STAGES · 3 BOSS",
        SCREEN_WIDTH / 2.0,
        120.0,
        20.0,
        WHITE,
    );
    draw_text_center(
        &format!(
            "Progression : {}/30",
            game.completed_mask.count_ones() as usize
        ),
        SCREEN_WIDTH / 2.0,
        155.0,
        18.0,
        GRAY,
    );
    for (i, label) in MENU_ITEMS.iter().enumerate() {
        draw_button(menu_button_rect(i), label, i == game.menu_index);
    }
    if let Some(best) = game.best_scores.first() {
        draw_text_center(
            &format!("Meilleur temps : {}", format_time(*best)),
            SCREEN_WIDTH / 2.0,
            515.0,
            20.0,
            YELLOW,
        );
    }
    draw_text_center(
        "↑/↓ + Entrée ou clic",
        SCREEN_WIDTH / 2.0,
        560.0,
        16.0,
        WHITE,
    );
}

pub fn draw_map(game: &Game) {
    draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.02, 0.03, 0.06, 0.85));
    draw_text_center(
        "CARTE DES NIVEAUX",
        SCREEN_WIDTH / 2.0,
        35.0,
        32.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    let stage_names = ["RUINES", "CITÉ", "TÉNÈBRES"];
    for stage in 0..stage_names.len() {
        let y = 90.0 + stage as f32 * 125.0;
        draw_text(stage_names[stage], 10.0, y + 28.0, 16.0, WHITE);
        for level in 0..LEVELS_PER_STAGE {
            let index = stage * LEVELS_PER_STAGE + level;
            let rect = map_node_rect(stage, level);
            let completed = game.completed_mask & (1u32 << index) != 0;
            let unlocked = index <= game.unlocked_level;
            let selected = index == game.map_selection;
            let boss = level == LEVELS_PER_STAGE - 1;
            let mut color = if completed {
                Color::new(0.2, 0.7, 0.35, 1.0)
            } else if unlocked {
                Color::new(0.2, 0.45, 0.75, 1.0)
            } else {
                Color::new(0.18, 0.18, 0.22, 1.0)
            };
            if boss && unlocked {
                color = Color::new(0.65, 0.2, 0.25, 1.0);
            }
            if selected {
                draw_rectangle(rect.x - 3.0, rect.y - 3.0, rect.w + 6.0, rect.h + 6.0, YELLOW);
            }
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
            draw_text_center(
                &(level + 1).to_string(),
                rect.x + rect.w / 2.0,
                rect.y + 17.0,
                18.0,
                if unlocked { WHITE } else { GRAY },
            );
            if boss {
                draw_text_center(
                    "B",
                    rect.x + rect.w / 2.0,
                    rect.y + 36.0,
                    12.0,
                    YELLOW,
                );
            }
        }
    }
    let selected = &game.levels[game.map_selection];
    let stage = &game.stages[selected.stage_index];
    draw_text_center(
        &format!(
            "{} · Niveau {} — {}",
            stage.name,
            selected.level_index + 1,
            selected.difficulty.label
        ),
        SCREEN_WIDTH / 2.0,
        500.0,
        20.0,
        WHITE,
    );
    draw_button(map_back_button_rect(), "Menu", false);
    draw_button(map_solo_button_rect(), "Jouer solo", false);
    draw_button(map_coop_button_rect(), "Jouer coop", false);
}

pub fn draw_scores(game: &Game) {
    draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.02, 0.03, 0.06, 0.85));
    draw_text_center(
        "MEILLEURS SCORES",
        SCREEN_WIDTH / 2.0,
        80.0,
        36.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    if game.best_scores.is_empty() {
        draw_text_center(
            "Aucun score pour le moment.",
            SCREEN_WIDTH / 2.0,
            260.0,
            22.0,
            WHITE,
        );
    } else {
        for (i, score) in game.best_scores.iter().enumerate() {
            draw_text_center(
                &format!("{}.  {}", i + 1, format_time(*score)),
                SCREEN_WIDTH / 2.0,
                180.0 + i as f32 * 50.0,
                24.0,
                if i == 0 { YELLOW } else { WHITE },
            );
        }
    }
    draw_button(back_button_rect(), "Retour", false);
}

pub fn draw_settings(game: &Game) {
    draw_rectangle(0.0, 0.0, SCREEN_WIDTH, SCREEN_HEIGHT, Color::new(0.02, 0.03, 0.06, 0.85));
    draw_text_center(
        "PARAMÈTRES",
        SCREEN_WIDTH / 2.0,
        80.0,
        36.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    let labels = [
        format!(
            "Secouer l'écran : {}",
            if game.settings.screen_shake { "ON" } else { "OFF" }
        ),
        format!(
            "Plein écran : {}",
            if game.settings.fullscreen { "ON" } else { "OFF" }
        ),
        "Retour".to_string(),
    ];
    for (i, label) in labels.iter().enumerate() {
        draw_button(settings_button_rect(i), label, i == game.settings_index);
    }
    draw_text_center(
        "↑/↓ + Entrée ou clic · Échap : retour",
        SCREEN_WIDTH / 2.0,
        500.0,
        18.0,
        GRAY,
    );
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
        draw_text_center(
            "Entrée pour passer · avance automatique",
            SCREEN_WIDTH / 2.0,
            SCREEN_HEIGHT - 70.0,
            18.0,
            Color::new(0.7, 0.7, 0.75, a),
        );
    }
}
