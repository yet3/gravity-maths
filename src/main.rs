use bevy::prelude::*;
pub mod debug;
mod game;
mod main_menu;
pub mod prelude;
mod splash;
use game::GamePlugin;
use main_menu::MainMenuPlugin;
use splash::SplashPlugin;

use crate::debug::DebugPlugin;

#[derive(Clone, Copy, Default, Eq, PartialEq, Debug, Hash, States)]
pub enum GameState {
    #[default]
    Splash,
    Menu,
    Game,
    //
    GoToMainMenu,
}

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, DebugPlugin))
        .init_state::<GameState>()
        .add_systems(Startup, setup)
        .add_plugins((SplashPlugin, MainMenuPlugin, GamePlugin))
        .run();
}

fn setup(mut cmds: Commands) {
    cmds.spawn(Camera2d);
}
