mod consts;
mod entities;
mod game;
mod input;
mod level;
mod particle;
mod player;
mod storage;
mod ui;

use game::Game;
use macroquad::audio::load_sound;
use macroquad::prelude::*;

#[macroquad::main("Plateformeur Rust - Mistral Game Test")]
async fn main() {
    let jump_sound = load_sound("assets/jump.wav").await.unwrap();
    let coin_sound = load_sound("assets/coin.wav").await.unwrap();
    let mut game = Game::new();
    loop {
        game.update(&jump_sound, &coin_sound);
        game.draw();
        next_frame().await;
    }
}
