use crate::{
    game::utils::{out_of_bounds::OutOfBoundsPlugin, text_collider::TextColliderPlugin},
    prelude::*,
};

mod only_in_game;
mod out_of_bounds;
mod text_collider;

pub use only_in_game::OnlyInGame;
pub use out_of_bounds::OutOfBounds;
pub use text_collider::TextCollider;

pub struct UtilsPlugin;

impl Plugin for UtilsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((OutOfBoundsPlugin, TextColliderPlugin));
    }
}
