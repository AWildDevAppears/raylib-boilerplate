/**
* Copyright (c) AWildDevAppears
*/
use raylib::{RaylibHandle, RaylibThread, drawing::RaylibDrawHandle};

pub struct GameState {
    pub screen_width: i32,
    pub screen_height: i32,
    pub game_name: String,
}

impl GameState {
    pub fn new() -> Self {
        Self {
            screen_width: 640,
            screen_height: 640,
            game_name: "Boilerplate".to_string(),
        }
    }
    pub fn preload(&mut self, _game: &mut RaylibHandle, _thread: &RaylibThread) {}

    pub fn update(&mut self, _game: &mut RaylibHandle) {}

    pub fn draw(&self, _draw: &mut RaylibDrawHandle) {}
}
