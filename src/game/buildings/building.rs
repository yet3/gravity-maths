use crate::{game::utils::OnlyInGame, prelude::*};

#[derive(Component, Default)]
#[require(
    Name = Name::new("Building"),
)]
pub struct Building;

impl Building {
    pub fn new(transform: Transform) -> impl Bundle {
        (OnlyInGame, Building, RigidBody::Kinematic, transform)
    }
}
