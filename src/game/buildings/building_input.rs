use crate::{debug::DebugState, game::game::GameLayer, prelude::*};

pub struct BuildingInputPlugin;

impl Plugin for BuildingInputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            debug_buildings_inputs
                .run_if(|debug: Res<DebugState>| debug.enabled && debug.building_output),
        );
    }
}

#[derive(Component)]
#[require(
    Name = Name::new("BuildingInput"),
)]
pub struct BuildingInput;

impl BuildingInput {
    pub fn new(transform: Transform, size: Vec2) -> impl Bundle {
        (
            BuildingInput,
            transform,
            Collider::rectangle(size.x, size.y),
            CollisionLayers::new(GameLayer::BuildingInput, [GameLayer::Val]),
            Sensor,
            CollisionEventsEnabled,
        )
    }
}

fn debug_buildings_inputs(
    mut cmds: Commands,
    inputs: Query<Entity, (With<BuildingInput>, Without<DebugRender>)>,
) {
    for entity in inputs {
        cmds.entity(entity)
            .insert(DebugRender::default().with_collider_color(Color::srgb(1.0, 0.0, 0.0)));
    }
}
