mod background;
mod boss;
mod consts;
mod difficulty;
mod display;
mod entities;
mod game;
mod input;
mod particle;
mod player;
mod profile;
mod modes;
mod stage;
mod story;
mod sprites;
mod storage;
mod ui;
#[cfg(target_arch = "wasm32")]
mod web;

use game::Game;
use macroquad::prelude::*;
use sprites::Sprites;

#[macroquad::main("L'Ombre d'Éleveur")]
async fn main() {
    simulate_mouse_with_touch(false);
    set_pc_assets_folder("lib");
    let sprites = Sprites::load().await;
    let mut game = Game::new(sprites);
    loop {
        game.update();
        game.draw();
        next_frame().await;
    }
}
