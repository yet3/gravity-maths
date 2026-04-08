use crate::{
    game::{
        GameplaySet,
        buildings::{
            Building, building_input::BuildingInput, building_output::BuildingOutput,
            selected_building::BuildingSelector,
        },
        game::GameLayer,
        val::Val,
    },
    prelude::*,
};

pub struct AdderFactoryPlugin;

impl Plugin for AdderFactoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            handle_building_val_collision.in_set(GameplaySet::Active),
        );
    }
}

#[derive(Component)]
pub struct AdderFactoryOutput;

#[derive(Component, Debug)]
pub struct AdderFactory {
    last_value: f64,
}

impl AdderFactory {
    pub fn new(transform: Transform) -> impl Bundle {
        (
            Building::new(transform),
            AdderFactory { last_value: 0.0 },
            Sprite {
                color: Color::srgb(1.0, 0.0, 1.0),
                custom_size: Some(Vec2::new(64.0, 64.0)),
                ..default()
            },
            DebugRender::default().with_collider_color(Color::srgb(0.0, 1.0, 0.0)),
            Collider::rectangle(64.0, 64.0),
            CollisionLayers::new(GameLayer::Building, [GameLayer::Val]),
            children![
                BuildingSelector::new(Vec2::new(96.0, 96.0), Transform::default()),
                (
                    // Left Input Collider
                    Transform::from_xyz(-24.0 + 0.5, 32.0 + 12.0, 0.0),
                    Collider::rectangle(1.0, 24.0),
                    DebugRender::default().with_collider_color(Color::srgb(0.0, 1.0, 0.0)),
                    CollisionLayers::new(GameLayer::Building, [GameLayer::Val]),
                ),
                (
                    // Right Input Collider
                    Transform::from_xyz(24.0 - 0.5, 32.0 + 12.0, 0.0),
                    Collider::rectangle(1.0, 24.0),
                    DebugRender::default().with_collider_color(Color::srgb(0.0, 1.0, 0.0)),
                    CollisionLayers::new(GameLayer::Building, [GameLayer::Val]),
                ),
                BuildingInput::new(
                    Transform::from_xyz(0.0, 32.0 + 6.0, 0.0),
                    Vec2::new(42.0, 12.0)
                ),
                (
                    Transform::from_xyz(0.0, 32.0 + 12.0, 10.0),
                    Sprite {
                        color: Color::srgb(0.3, 0.3, 0.3),
                        custom_size: Some(Vec2::new(48.0, 24.0)),
                        ..default()
                    },
                ),
                (
                    Transform::from_xyz(0.0, -32.0 - 16.0, 10.0),
                    Sprite {
                        color: Color::srgb(0.6, 0.6, 0.6),
                        custom_size: Some(Vec2::new(36.0, 32.0)),
                        ..default()
                    },
                ),
                (
                    AdderFactoryOutput,
                    BuildingOutput::new(Transform::from_xyz(0.0, -32.0 - 12.0, 0.0))
                )
            ],
        )
    }
}

fn handle_building_val_collision(
    mut cmds: Commands,
    mut collision_events: MessageReader<CollisionStart>,
    mut buildings: Query<(Entity, &mut AdderFactory, &Transform, &Children)>,
    outputs: Query<(Entity, &Transform, &BuildingOutput), With<AdderFactoryOutput>>,
    vals: Query<(Entity, &Val)>,
) {
    for &CollisionStart { body1, body2, .. } in collision_events.read() {
        let (Some(body1), Some(body2)) = (body1, body2) else {
            continue;
        };

        let hit = if let (Ok(adder), Ok(val)) = (buildings.get_mut(body1), vals.get(body2)) {
            Some((adder, val))
        } else if let (Ok(adder), Ok(val)) = (buildings.get_mut(body2), vals.get(body1)) {
            Some((adder, val))
        } else {
            None
        };

        if let Some(((_, mut factory, &factory_transform, children), (val_entity, val))) = hit {
            let output = children.iter().find_map(|child| outputs.get(child).ok());

            let Some((_, &output_transform, _)) = output else {
                continue;
            };

            cmds.entity(val_entity).despawn();
            if factory.last_value > 0.0 {
                let mut t = output_transform;
                t.translation += factory_transform.translation;
                t.rotate(t.rotation + factory_transform.rotation);
                cmds.spawn(Val::new(factory.last_value + val.value, t));
                factory.last_value = 0.0;
            } else {
                factory.last_value = val.value;
            }
        }
    }
}
