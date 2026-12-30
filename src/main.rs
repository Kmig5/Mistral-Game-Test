mod background;
mod boss;
mod consts;
mod difficulty;
mod entities;
mod game;
mod input;
mod particle;
mod player;
mod stage;
mod story;
mod sprites;
mod storage;
mod ui;

use game::Game;
use macroquad::prelude::*;
use sprites::Sprites;

#[macroquad::main("L'Ombre d'Éleveur")]
async fn main() {
    let sprites = Sprites::load().await;
    let mut game = Game::new(sprites);
    loop {
        game.update();
        game.draw();
        next_frame().await;
    }
}
