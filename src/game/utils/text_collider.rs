use crate::{game::GameplaySet, prelude::*};
use bevy::text::TextLayoutInfo;

pub struct TextColliderPlugin;

impl Plugin for TextColliderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, fit_collider_to_text.in_set(GameplaySet::Active));
    }
}

#[derive(Component)]
#[require(
    Name = Name::new("TextCollider"),
)]
pub struct TextCollider;

fn fit_collider_to_text(
    mut cmds: Commands,
    query: Query<(Entity, &TextLayoutInfo), (With<TextCollider>, Changed<TextLayoutInfo>)>,
) {
    for (entity, layout) in &query {
        if layout.size == Vec2::ZERO {
            continue;
        }

        cmds.entity(entity)
            .insert((
                Collider::rectangle(layout.size.x * 0.8, layout.size.y * 0.7),
                RigidBody::Dynamic,
            ))
            .remove::<TextCollider>();
    }

    // Cache layout_sizes and resume whenever possible
}
