use crate::consts::PLAYER_SPECIAL_MAX;
use crate::display;
use crate::game::{Game, Screen};
use crate::input::{self, ControlAction, ControlScheme, TouchAction, TouchDirection};
use crate::modes::GameMode;
use crate::player::Player;
use crate::profile::{CharacterKind, UpgradeKind};
use crate::stage::LEVELS_PER_STAGE;
use macroquad::prelude as mq;
use macroquad::prelude::{Color, Rect, Vec2, GRAY, RED, WHITE, YELLOW};

pub const MENU_ITEMS: [&str; 8] = [
    "JOUER SOLO",
    "JOUER EN COOP",
    "MODES DE JEU",
    "CARTE DES NIVEAUX",
    "PERSONNAGES",
    "AMÉLIORATIONS",
    "MEILLEURS SCORES",
    "PARAMÈTRES",
];

pub const SETTINGS_ITEMS: [&str; 6] = [
    "Secouer l'écran",
    "Plein écran",
    "Vibration",
    "Friendly fire",
    "Commandes",
    "Retour",
];

fn view_width() -> f32 {
    display::ui_size().x
}

fn view_height() -> f32 {
    display::ui_size().y
}

fn draw_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) {
    let scale = display::ui_scale();
    mq::draw_text(
        text,
        x * scale,
        y * scale,
        display::ui_font_size(size),
        color,
    );
}

fn text_width(text: &str, size: f32) -> f32 {
    let scale = display::ui_scale();
    mq::measure_text(text, None, display::ui_font_size(size) as u16, 1.0).width / scale
}

fn fit_text_size(text: &str, size: f32, max_width: f32) -> f32 {
    let width = text_width(text, size);
    if width > max_width && width > 0.0 {
        (size * max_width / width).max(10.0 / display::ui_scale())
    } else {
        size
    }
}

fn draw_text_center(text: &str, cx: f32, y: f32, size: f32, color: Color) {
    let size = fit_text_size(text, size, (view_width() - 24.0).max(80.0));
    let w = text_width(text, size);
    draw_text(text, cx - w / 2.0, y, size, color);
}

fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, color: Color) {
    let scale = display::ui_scale();
    mq::draw_rectangle(x * scale, y * scale, w * scale, h * scale, color);
}

fn draw_circle(x: f32, y: f32, radius: f32, color: Color) {
    let scale = display::ui_scale();
    mq::draw_circle(x * scale, y * scale, radius * scale, color);
}

fn draw_triangle(a: Vec2, b: Vec2, c: Vec2, color: Color) {
    let scale = display::ui_scale();
    mq::draw_triangle(a * scale, b * scale, c * scale, color);
}

fn format_time(t: f32) -> String {
    let mins = (t / 60.0) as i32;
    let secs = t % 60.0;
    format!("{:02}:{:04.1}", mins, secs)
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
    let size = fit_text_size(label, 20.0, (rect.w - 16.0).max(40.0));
    draw_text_center(
        label,
        rect.x + rect.w / 2.0,
        rect.y + (rect.h - size) / 2.0,
        size,
        text_color,
    );
}

fn draw_direction_button(scheme: ControlScheme, direction: TouchDirection) {
    let rect = input::direction_rect(scheme, direction);
    draw_rectangle(
        rect.x - 2.0,
        rect.y - 2.0,
        rect.w + 4.0,
        rect.h + 4.0,
        Color::new(0.8, 0.65, 0.25, 0.9),
    );
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.08, 0.1, 0.16, 0.92),
    );
    let cx = rect.x + rect.w / 2.0;
    let cy = rect.y + rect.h / 2.0;
    let arrow = rect.h * 0.28;
    let (a, b, c) = match direction {
        TouchDirection::Left => (
            Vec2::new(cx + arrow * 0.55, cy - arrow),
            Vec2::new(cx + arrow * 0.55, cy + arrow),
            Vec2::new(cx - arrow * 0.65, cy),
        ),
        TouchDirection::Right => (
            Vec2::new(cx - arrow * 0.55, cy - arrow),
            Vec2::new(cx - arrow * 0.55, cy + arrow),
            Vec2::new(cx + arrow * 0.65, cy),
        ),
    };
    draw_triangle(a, b, c, Color::new(0.95, 0.82, 0.45, 1.0));
}

fn draw_action_button(scheme: ControlScheme, action: TouchAction, label: &str) {
    let rect = input::action_rect(scheme, action);
    draw_rectangle(
        rect.x - 2.0,
        rect.y - 2.0,
        rect.w + 4.0,
        rect.h + 4.0,
        Color::new(0.8, 0.65, 0.25, 0.9),
    );
    draw_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        Color::new(0.08, 0.1, 0.16, 0.92),
    );
    let size = fit_text_size(label, 14.0 / display::ui_scale(), rect.w - 8.0);
    draw_text_center(
        label,
        rect.x + rect.w / 2.0,
        rect.y + (rect.h - size) / 2.0,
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
            draw_direction_button(scheme, TouchDirection::Left);
            draw_direction_button(scheme, TouchDirection::Right);
            let left = input::direction_rect(scheme, TouchDirection::Left);
            let right = input::direction_rect(scheme, TouchDirection::Right);
            let label = if scheme == ControlScheme::Player1 {
                "P1"
            } else {
                "P2"
            };
            let label_y = if view_width() < 600.0 {
                input::action_rect(scheme, TouchAction::Jump).y - 24.0
            } else {
                left.y - 24.0
            };
            draw_text_center(
                label,
                (left.x + right.x + right.w) / 2.0,
                label_y,
                16.0 / display::ui_scale(),
                YELLOW,
            );
            draw_action_button(scheme, TouchAction::Jump, "SAUT");
            draw_action_button(scheme, TouchAction::Attack, "ÉPÉE");
            draw_action_button(scheme, TouchAction::Special, "ONDE");
        }
    } else {
        draw_direction_button(ControlScheme::Solo, TouchDirection::Left);
        draw_direction_button(ControlScheme::Solo, TouchDirection::Right);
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
        Color::new(0.08, 0.1, 0.16, 0.92),
    );
    draw_text_center(
        "PAUSE",
        rect.x + rect.w / 2.0,
        rect.y + (rect.h - 14.0 / display::ui_scale()) / 2.0,
        14.0 / display::ui_scale(),
        WHITE,
    );
}

fn menu_button_height() -> f32 {
    (44.0 / display::ui_scale()).max(40.0)
}

fn menu_button_width() -> f32 {
    let available = (view_width() - 24.0).max(160.0);
    (view_width() * 0.72).clamp(220.0, 420.0).min(available)
}

fn menu_columns() -> usize {
    if view_height() < 650.0 {
        2
    } else {
        1
    }
}

fn main_menu_button_width() -> f32 {
    if menu_columns() == 2 {
        ((view_width() - 36.0) / 2.0).clamp(120.0, 300.0)
    } else {
        menu_button_width()
    }
}

fn menu_metrics() -> (f32, f32, f32) {
    let gap = 8.0;
    let columns = menu_columns();
    let rows = MENU_ITEMS.len().div_ceil(columns);
    let default_height = menu_button_height();
    let available = (view_height() - 170.0).max(160.0);
    let height =
        (((available - gap * (rows - 1) as f32) / rows as f32).min(default_height)).max(32.0);
    let total = height * rows as f32 + gap * (rows - 1) as f32;
    let start = if view_height() < 600.0 {
        80.0
    } else {
        ((view_height() - total) / 2.0).max(100.0)
    };
    (start, height, gap)
}

pub fn menu_button_rect(index: usize) -> Rect {
    let (start, height, gap) = menu_metrics();
    let columns = menu_columns();
    let width = main_menu_button_width();
    let total_width = width * columns as f32 + gap * (columns - 1) as f32;
    let start_x = (view_width() - total_width) / 2.0;
    let column = index % columns;
    let row = index / columns;
    Rect::new(
        start_x + column as f32 * (width + gap),
        start + row as f32 * (height + gap),
        width,
        height,
    )
}

pub fn option_button_rect(index: usize, count: usize) -> Rect {
    let count = count.max(1);
    let gap = 12.0;
    let default_height = (48.0 / display::ui_scale()).max(44.0);
    let available = (view_height() - 160.0).max(140.0);
    let height =
        (((available - gap * (count - 1) as f32) / count as f32).min(default_height)).max(28.0);
    let total = height * count as f32 + gap * (count - 1) as f32;
    let start = ((view_height() - total) / 2.0).max(70.0);
    let width = menu_button_width();
    Rect::new(
        (view_width() - width) / 2.0,
        start + index as f32 * (height + gap),
        width,
        height,
    )
}

pub fn settings_button_rect(index: usize) -> Rect {
    option_button_rect(index, SETTINGS_ITEMS.len())
}

pub fn overlay_button_rect(index: usize, count: usize) -> Rect {
    let count = count.max(1);
    let gap = 12.0;
    let available = (view_width() - 48.0).max(120.0);
    let width = ((available - gap * (count - 1) as f32) / count as f32).clamp(80.0, 220.0);
    let total = width * count as f32 + gap * (count - 1) as f32;
    let height = (48.0 / display::ui_scale()).max(44.0);
    Rect::new(
        (view_width() - total) / 2.0 + index as f32 * (width + gap),
        view_height() * 0.68,
        width,
        height,
    )
}

pub fn back_button_rect() -> Rect {
    let height = (48.0 / display::ui_scale()).max(44.0);
    Rect::new(
        (view_width() - 200.0) / 2.0,
        view_height() - height - 24.0,
        200.0,
        height,
    )
}

fn map_action_buttons() -> (Rect, Rect, Rect) {
    let height = (48.0 / display::ui_scale()).max(44.0);
    if view_width() >= 650.0 {
        let gap = 12.0;
        let widths = [150.0, 180.0, 180.0];
        let total = widths.iter().sum::<f32>() + gap * 2.0;
        let x = (view_width() - total) / 2.0;
        let y = view_height() - height - 24.0;
        (
            Rect::new(x, y, widths[0], height),
            Rect::new(x + widths[0] + gap, y, widths[1], height),
            Rect::new(x + widths[0] + widths[1] + gap * 2.0, y, widths[2], height),
        )
    } else {
        let gap = 12.0;
        let width = (view_width() - 36.0 - gap) / 2.0;
        let y = view_height() - height - 20.0;
        (
            Rect::new(
                (view_width() - 200.0) / 2.0,
                y - height - 12.0,
                200.0,
                height,
            ),
            Rect::new(12.0, y, width, height),
            Rect::new(24.0 + width, y, width, height),
        )
    }
}

pub fn map_back_button_rect() -> Rect {
    map_action_buttons().0
}

pub fn map_solo_button_rect() -> Rect {
    map_action_buttons().1
}

pub fn map_coop_button_rect() -> Rect {
    map_action_buttons().2
}

fn map_layout() -> (f32, f32, f32, f32, f32) {
    let width = view_width();
    let height = view_height();
    let label_width = if width < 700.0 { 42.0 } else { 70.0 };
    let spacing_x = ((width - label_width - 32.0) / LEVELS_PER_STAGE as f32).clamp(36.0, 62.0);
    let node_size = (spacing_x - 8.0).clamp(28.0, 52.0);
    let total_width = label_width + spacing_x * LEVELS_PER_STAGE as f32;
    let start_x = (width - total_width) / 2.0 + label_width;
    let reserved_bottom = if width >= 650.0 { 130.0 } else { 200.0 };
    let spacing_y = ((height - reserved_bottom - 90.0) / 3.0).clamp(70.0, 150.0);
    (start_x, 90.0, spacing_x, spacing_y, node_size)
}

pub fn map_node_rect(stage: usize, level: usize) -> Rect {
    let (start_x, start_y, spacing_x, spacing_y, node_size) = map_layout();
    Rect::new(
        start_x + level as f32 * spacing_x,
        start_y + stage as f32 * spacing_y,
        node_size,
        node_size,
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
    for i in 0..player.max_hp() {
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
    let stage_text = format!(
        "Stage {} · Niveau {}/{} — {}",
        level.stage_index + 1,
        level.level_index + 1,
        LEVELS_PER_STAGE,
        stage.name
    );
    let stage_size = fit_text_size(&stage_text, 16.0, view_width() - 20.0);
    draw_text(&stage_text, 10.0, stage_y, stage_size, WHITE);
    draw_text(
        format!("Difficulté : {}", level.difficulty.label),
        10.0,
        stage_y + 22.0,
        14.0,
        GRAY,
    );
    let time = format!("Temps : {}", format_time(game.level_frames as f32 / 60.0));
    let time_width = text_width(&time, 18.0);
    draw_text(
        &time,
        (view_width() - time_width - 10.0).max(10.0),
        if input::touch_enabled() { 80.0 } else { 30.0 },
        18.0,
        WHITE,
    );
    let info = if game.mode == GameMode::Survival {
        format!(
            "Vague {} · {} pièces",
            game.survival_wave, game.profile.coins
        )
    } else {
        format!("{} · {} pièces", game.mode.name(), game.profile.coins)
    };
    draw_text(&info, 10.0, stage_y + 44.0, 12.0, YELLOW);
    if game.coop && game.players.iter().any(|player| player.is_dead()) {
        draw_text_center(
            "Reste près de ton allié pour le ranimer",
            view_width() / 2.0,
            view_height() * 0.25,
            16.0,
            YELLOW,
        );
    }
    if let Some(b) = &game.boss {
        if b.is_alive() {
            let reserved = if input::touch_enabled() { 220.0 } else { 40.0 };
            let bw = 320.0_f32.min((view_width() - reserved).max(140.0));
            let bx = view_width() / 2.0 - bw / 2.0;
            let by = 20.0;
            draw_rectangle(bx, by, bw, 16.0, Color::new(0.08, 0.08, 0.1, 0.85));
            let frac = b.hp() as f32 / b.max_hp() as f32;
            draw_rectangle(bx, by, bw * frac, 16.0, Color::new(0.85, 0.2, 0.25, 1.0));
            draw_text_center(
                b.kind.name(),
                view_width() / 2.0,
                by - 6.0,
                16.0,
                Color::new(0.95, 0.8, 0.4, 1.0),
            );
            draw_text(format!("Phase {}", b.phase()), bx, by + 20.0, 12.0, YELLOW);
        }
    }
}

pub fn draw_overlay(game: &Game) {
    match game.screen {
        Screen::Paused => {
            draw_rectangle(
                0.0,
                0.0,
                view_width(),
                view_height(),
                Color::new(0.0, 0.0, 0.0, 0.6),
            );
            draw_text_center(
                "PAUSE",
                view_width() / 2.0,
                view_height() / 2.0 - 40.0,
                46.0,
                WHITE,
            );
            draw_text_center(
                "Échap : reprendre   R : recommencer   M : menu",
                view_width() / 2.0,
                view_height() / 2.0 + 20.0,
                20.0,
                GRAY,
            );
            let labels = ["Reprendre", "Recommencer", "Menu", "Checkpoint"];
            for (i, label) in labels.iter().enumerate() {
                draw_button(overlay_button_rect(i, labels.len()), label, false);
            }
        }
        Screen::Dead => {
            draw_rectangle(
                0.0,
                0.0,
                view_width(),
                view_height(),
                Color::new(0.35, 0.0, 0.0, 0.6),
            );
            draw_text_center(
                "GAME OVER",
                view_width() / 2.0,
                view_height() / 2.0 - 30.0,
                46.0,
                RED,
            );
            draw_text_center(
                "R ou Entrée : réessayer   M : menu",
                view_width() / 2.0,
                view_height() / 2.0 + 30.0,
                20.0,
                WHITE,
            );
            let labels = ["Réessayer", "Checkpoint", "Menu"];
            for (i, label) in labels.iter().enumerate() {
                draw_button(overlay_button_rect(i, labels.len()), label, false);
            }
        }
        Screen::LevelComplete => {
            draw_rectangle(
                0.0,
                0.0,
                view_width(),
                view_height(),
                Color::new(0.0, 0.0, 0.0, 0.55),
            );
            draw_text_center(
                "NIVEAU TERMINÉ",
                view_width() / 2.0,
                view_height() * 0.3,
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
                    view_width() / 2.0,
                    view_height() * 0.42,
                    22.0,
                    WHITE,
                );
            } else {
                draw_text_center(
                    "Dernier boss vaincu !",
                    view_width() / 2.0,
                    view_height() * 0.42,
                    22.0,
                    WHITE,
                );
            }
            draw_text_center(
                "Transition automatique…",
                view_width() / 2.0,
                view_height() * 0.52,
                18.0,
                GRAY,
            );
        }
        Screen::Victory => {
            draw_rectangle(
                0.0,
                0.0,
                view_width(),
                view_height(),
                Color::new(0.0, 0.0, 0.0, 0.7),
            );
            draw_text_center(
                "MISSION ACCOMPLIE",
                view_width() / 2.0,
                view_height() * 0.22,
                44.0,
                Color::new(0.95, 0.8, 0.4, 1.0),
            );
            draw_text_center(
                &format!(
                    "Temps total : {}",
                    format_time(game.total_frames as f32 / 60.0)
                ),
                view_width() / 2.0,
                view_height() * 0.34,
                24.0,
                WHITE,
            );
            if game.new_record {
                draw_text_center(
                    "NOUVEAU RECORD !",
                    view_width() / 2.0,
                    view_height() * 0.43,
                    24.0,
                    YELLOW,
                );
            }
            draw_text_center(
                "Entrée : menu   R : rejouer",
                view_width() / 2.0,
                view_height() * 0.52,
                20.0,
                WHITE,
            );
            let labels = ["Menu", "Rejouer"];
            for (i, label) in labels.iter().enumerate() {
                draw_button(overlay_button_rect(i, labels.len()), label, false);
            }
        }
        _ => {}
    }
}

pub fn draw_title(game: &Game) {
    draw_rectangle(
        0.0,
        0.0,
        view_width(),
        view_height(),
        Color::new(0.02, 0.03, 0.06, 0.78),
    );
    let (menu_start, _, _) = menu_metrics();
    let compact = view_height() < 600.0;
    let show_details = view_height() >= 650.0;
    let title_y = if compact {
        (menu_start - 88.0).max(12.0)
    } else {
        (menu_start - 105.0).max(18.0)
    };
    let title_size = (view_width() * 0.065).clamp(28.0, 46.0);
    draw_text_center(
        "L'OMBRE D'ÉLEVEUR",
        view_width() / 2.0,
        title_y,
        title_size,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    draw_text_center(
        "30 NIVEAUX · 3 STAGES · 3 BOSS",
        view_width() / 2.0,
        title_y + if compact { 42.0 } else { 52.0 },
        20.0,
        WHITE,
    );
    if show_details {
        draw_text_center(
            &format!(
                "Progression : {}/30",
                game.completed_mask.count_ones() as usize
            ),
            view_width() / 2.0,
            title_y + if compact { 64.0 } else { 78.0 },
            18.0,
            GRAY,
        );
    }
    for (i, label) in MENU_ITEMS.iter().enumerate() {
        draw_button(menu_button_rect(i), label, i == game.menu_index);
    }
    if show_details {
        if let Some(best) = game.best_scores.first() {
            draw_text_center(
                &format!("Meilleur temps : {}", format_time(*best)),
                view_width() / 2.0,
                view_height() - 64.0,
                20.0,
                YELLOW,
            );
        }
        draw_text_center(
            if input::touch_enabled() {
                "Touchez un bouton"
            } else {
                "↑/↓ + Entrée ou clic"
            },
            view_width() / 2.0,
            view_height() - 30.0,
            16.0,
            WHITE,
        );
    }
}

pub fn draw_map(game: &Game) {
    draw_rectangle(
        0.0,
        0.0,
        view_width(),
        view_height(),
        Color::new(0.02, 0.03, 0.06, 0.85),
    );
    draw_text_center(
        "CARTE DES NIVEAUX",
        view_width() / 2.0,
        30.0,
        32.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    let stage_names = ["RUINES", "CITÉ", "TÉNÈBRES"];
    let (start_x, _, _, _, node_size) = map_layout();
    let label_width = if view_width() < 700.0 { 42.0 } else { 70.0 };
    for (stage, stage_name) in stage_names.iter().enumerate() {
        let y = 90.0 + stage as f32 * map_layout().3;
        let label_size = if label_width < 50.0 { 11.0 } else { 16.0 };
        draw_text(
            *stage_name,
            (start_x - label_width + 4.0).max(4.0),
            y + node_size / 2.0,
            label_size,
            WHITE,
        );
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
                draw_rectangle(
                    rect.x - 3.0,
                    rect.y - 3.0,
                    rect.w + 6.0,
                    rect.h + 6.0,
                    YELLOW,
                );
            }
            draw_rectangle(rect.x, rect.y, rect.w, rect.h, color);
            draw_text_center(
                &(level + 1).to_string(),
                rect.x + rect.w / 2.0,
                rect.y + rect.h * 0.25,
                18.0,
                if unlocked { WHITE } else { GRAY },
            );
            if boss {
                draw_text_center(
                    "B",
                    rect.x + rect.w / 2.0,
                    rect.y + rect.h * 0.65,
                    12.0,
                    YELLOW,
                );
            }
        }
    }
    let selected = &game.levels[game.map_selection];
    let stage = &game.stages[selected.stage_index];
    let buttons = map_action_buttons();
    let details_y = buttons.0.y - 40.0;
    draw_text_center(
        &format!(
            "{} · Niveau {} — {}",
            stage.name,
            selected.level_index + 1,
            selected.difficulty.label
        ),
        view_width() / 2.0,
        details_y,
        20.0,
        WHITE,
    );
    draw_button(buttons.0, "Menu", false);
    draw_button(buttons.1, "Jouer solo", false);
    draw_button(buttons.2, "Jouer coop", false);
}

pub fn draw_scores(game: &Game) {
    draw_rectangle(
        0.0,
        0.0,
        view_width(),
        view_height(),
        Color::new(0.02, 0.03, 0.06, 0.85),
    );
    draw_text_center(
        "MEILLEURS SCORES",
        view_width() / 2.0,
        60.0,
        36.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    if game.best_scores.is_empty() {
        draw_text_center(
            "Aucun score pour le moment.",
            view_width() / 2.0,
            view_height() * 0.4,
            22.0,
            WHITE,
        );
    } else {
        for (i, score) in game.best_scores.iter().enumerate() {
            draw_text_center(
                &format!("{}.  {}", i + 1, format_time(*score)),
                view_width() / 2.0,
                view_height() * 0.22 + i as f32 * 50.0,
                24.0,
                if i == 0 { YELLOW } else { WHITE },
            );
        }
    }
    if let Some(score) = game.survival_scores.first() {
        draw_text_center(
            &format!("Survival : vague {}", *score as u32),
            view_width() / 2.0,
            view_height() * 0.65,
            20.0,
            YELLOW,
        );
    }
    draw_button(back_button_rect(), "Retour", false);
}

pub fn draw_settings(game: &Game) {
    draw_rectangle(
        0.0,
        0.0,
        view_width(),
        view_height(),
        Color::new(0.02, 0.03, 0.06, 0.85),
    );
    draw_text_center(
        "PARAMÈTRES",
        view_width() / 2.0,
        25.0,
        36.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
    let labels = [
        format!(
            "Secouer l'écran : {}",
            if game.settings.screen_shake {
                "ON"
            } else {
                "OFF"
            }
        ),
        format!(
            "Plein écran : {}",
            if game.settings.fullscreen {
                "ON"
            } else {
                "OFF"
            }
        ),
        format!(
            "Vibration : {}",
            if game.settings.vibration { "ON" } else { "OFF" }
        ),
        format!(
            "Friendly fire : {}",
            if game.settings.friendly_fire {
                "ON"
            } else {
                "OFF"
            }
        ),
        "Commandes".to_string(),
        "Retour".to_string(),
    ];
    for (i, label) in labels.iter().enumerate() {
        draw_button(settings_button_rect(i), label, i == game.settings_index);
    }
    draw_text_center(
        "↑/↓ + Entrée ou clic · Échap : retour",
        view_width() / 2.0,
        view_height() - 40.0,
        18.0,
        GRAY,
    );
}

fn draw_submenu_title(title: &str) {
    draw_rectangle(
        0.0,
        0.0,
        view_width(),
        view_height(),
        Color::new(0.02, 0.03, 0.06, 0.88),
    );
    draw_text_center(
        title,
        view_width() / 2.0,
        25.0,
        34.0,
        Color::new(0.95, 0.8, 0.4, 1.0),
    );
}

pub fn draw_modes(game: &Game) {
    draw_submenu_title("MODES DE JEU");
    let labels = [
        "Campagne",
        "Survival",
        "Speedrun",
        "Défi quotidien",
        "Éditeur",
        "Retour",
    ];
    for (index, label) in labels.iter().enumerate() {
        draw_button(
            option_button_rect(index, labels.len()),
            label,
            index == game.submenu_index,
        );
    }
    if game.submenu_index < GameMode::ALL.len() {
        draw_text_center(
            GameMode::ALL[game.submenu_index].description(),
            view_width() / 2.0,
            view_height() - 55.0,
            16.0,
            GRAY,
        );
    }
}

pub fn draw_characters(game: &Game) {
    draw_submenu_title(&format!("PERSONNAGES · {} PIÈCES", game.profile.coins));
    let mut labels = Vec::new();
    for character in CharacterKind::ALL {
        let label = if game.profile.is_unlocked(character) {
            if game.profile.character == character {
                format!("{} · CHOISI", character.name())
            } else {
                format!("{} · CHOISIR", character.name())
            }
        } else {
            format!("{} · {} PIÈCES", character.name(), character.unlock_cost())
        };
        labels.push(label);
    }
    labels.push("Retour".to_string());
    for (index, label) in labels.iter().enumerate() {
        draw_button(
            option_button_rect(index, labels.len()),
            label,
            index == game.submenu_index,
        );
    }
}

pub fn draw_upgrades(game: &Game) {
    draw_submenu_title(&format!("AMÉLIORATIONS · {} PIÈCES", game.profile.coins));
    let mut labels = Vec::new();
    for kind in UpgradeKind::ALL {
        let level = game.profile.upgrades.level(kind);
        let label = if level >= 3 {
            format!("{} · NIVEAU MAX", kind.name())
        } else {
            format!(
                "{} · NIVEAU {} · {} PIÈCES",
                kind.name(),
                level,
                game.profile.upgrades.cost(kind)
            )
        };
        labels.push(label);
    }
    labels.push("Retour".to_string());
    for (index, label) in labels.iter().enumerate() {
        draw_button(
            option_button_rect(index, labels.len()),
            label,
            index == game.submenu_index,
        );
    }
}

pub fn draw_controls(game: &Game) {
    draw_submenu_title("COMMANDES");
    let names = ["Gauche", "Droite", "Saut", "Attaque", "Onde"];
    let mut labels = Vec::new();
    for (index, action) in ControlAction::ALL.iter().enumerate() {
        let binding = match action {
            ControlAction::Left => game.settings.controls.left,
            ControlAction::Right => game.settings.controls.right,
            ControlAction::Jump => game.settings.controls.jump,
            ControlAction::Attack => game.settings.controls.attack,
            ControlAction::Special => game.settings.controls.special,
        };
        labels.push(format!("{} : {}", names[index], binding.name()));
    }
    labels.push("Retour".to_string());
    for (index, label) in labels.iter().enumerate() {
        draw_button(
            option_button_rect(index, labels.len()),
            label,
            index == game.submenu_index,
        );
    }
    draw_text_center(
        "Entrée ou clic pour changer la touche",
        view_width() / 2.0,
        view_height() - 45.0,
        16.0,
        GRAY,
    );
}

pub fn draw_editor(game: &Game) {
    draw_submenu_title("ÉDITEUR PROCÉDURAL");
    draw_text_center(
        &format!("Graine : {}", game.editor_seed),
        view_width() / 2.0,
        view_height() * 0.18,
        24.0,
        WHITE,
    );
    let labels = ["Générer", "Jouer", "Retour"];
    for (index, label) in labels.iter().enumerate() {
        draw_button(
            option_button_rect(index, labels.len()),
            label,
            index == game.submenu_index,
        );
    }
    draw_text_center(
        "Gauche/droite pour changer la graine",
        view_width() / 2.0,
        view_height() - 45.0,
        16.0,
        GRAY,
    );
}

pub fn draw_cinematic(game: &Game) {
    draw_rectangle(
        0.0,
        0.0,
        view_width(),
        view_height(),
        Color::new(0.02, 0.03, 0.05, 0.82),
    );
    if let Some(cin) = &game.cinematic {
        let page = cin.current();
        let a = cin.fade;
        let title_c = Color::new(0.95, 0.8, 0.4, a);
        let text_c = Color::new(0.9, 0.92, 0.95, a);
        draw_text_center(
            &page.title,
            view_width() / 2.0,
            view_height() * 0.2,
            40.0,
            title_c,
        );
        let mut y = view_height() * 0.36;
        for line in &page.lines {
            draw_text_center(line, view_width() / 2.0, y, 22.0, text_c);
            y += 34.0;
        }
        draw_text_center(
            "Entrée pour passer · avance automatique",
            view_width() / 2.0,
            view_height() - 70.0,
            18.0,
            Color::new(0.7, 0.7, 0.75, a),
        );
    }
}
