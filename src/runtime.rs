/**
* Copyright (c) AWildDevAppears
*/
use raylib::prelude::*;

use crate::gamestate::GameState;

pub fn setup() -> GameState {
    GameState::new()
}

pub fn preload(_state: &mut GameState) {}

pub fn update(_state: &mut GameState, _game: &RaylibHandle) {}

pub fn draw(_state: &mut GameState, _game: &mut RaylibHandle, _thread: &RaylibThread) {}
