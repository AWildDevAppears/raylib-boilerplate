use raylib::{RaylibHandle, RaylibThread, drawing::RaylibDrawHandle};
use raylib_boilerplate::scenes::constants::SceneAction;

pub struct GameState {
    pub screen_width: i32,
    pub screen_height: i32,
    pub game_name: String,
}

pub struct StateMachine {
    pub state: GameState,
}

impl StateMachine {
    pub fn new() -> Self {
        Self {
            state: GameState {
                screen_width: 640,
                screen_height: 640,
                game_name: "Boilerplate".to_string(),
            },
        }
    }
    pub fn preload(&mut self, _game: &mut RaylibHandle, _thread: &RaylibThread) {}

    pub fn update(&mut self, _game: &mut RaylibHandle) -> SceneAction {
        SceneAction::None
    }

    pub fn draw(&self, _draw: &mut RaylibDrawHandle) {}
}
