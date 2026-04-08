use crate::prelude::*;

use crate::GameState;

#[derive(Component)]
#[require(
    DespawnOnExit<GameState> = DespawnOnExit(GameState::Game)
)]
pub struct OnlyInGame;

