use crate::game::game::GameLayer;
use crate::game::utils::{OnlyInGame, OutOfBounds, TextCollider};
use crate::prelude::*;
use bevy::sprite::Text2dShadow;
use rand::RngExt;

pub struct ValPlugin;

impl Plugin for ValPlugin {
    fn build(&self, app: &mut App) {}
}

#[derive(Component)]
pub struct Val {
    pub value: f64,
}

impl Val {
    pub fn new(value: f64, transform: Transform) -> impl Bundle {
        (
            OnlyInGame,
            Name::new("Val"),
            Val { value: value },
            Text2d::new(value.to_string()),
            TextFont {
                font_size: 32.0,
                weight: FontWeight::BOLD,
                ..default()
            },
            TextColor(Color::srgb(1.0, 1.0, 1.0)),
            Text2dShadow::default(),
            TextCollider,
            DebugRender::default().with_collider_color(Color::srgb(0.0, 1.0, 0.0)),
            SleepingDisabled,
            CollisionLayers::new(
                GameLayer::Val,
                [
                    GameLayer::Static,
                    GameLayer::Building,
                    GameLayer::BuildingInput,
                ],
            ),
            OutOfBounds,
            AngularVelocity(rand::rng().random_range(-0.5..0.5)),
            transform,
        )
    }
}
