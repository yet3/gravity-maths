use crate::{debug::DebugState, prelude::*};

pub struct BuildingOutputPlugin;

impl Plugin for BuildingOutputPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            debug_buildings_outpus
                .run_if(|debug: Res<DebugState>| debug.enabled && debug.building_output),
        );
    }
}

#[derive(Component)]
#[require(
    Name = Name::new("BuildingOutput"),
)]
pub struct BuildingOutput;

impl BuildingOutput {
    pub fn new(transform: Transform) -> impl Bundle {
        (BuildingOutput, transform)
    }
}

#[derive(Component)]
pub struct BuildingOutputDebug;

impl BuildingOutputDebug {
    pub fn new() -> impl Bundle {
        (
            BuildingOutputDebug,
            children![
                (
                    Transform::from_xyz(0.0, 0.0, 999.0),
                    Sprite {
                        color: Color::srgb(1.0, 0.0, 0.0),
                        custom_size: Some(Vec2::new(1.0, 6.0)),
                        ..default()
                    },
                ),
                (Sprite {
                    color: Color::srgb(1.0, 0.0, 0.0),
                    custom_size: Some(Vec2::new(6.0, 1.0)),
                    ..default()
                })
            ],
        )
    }
}

fn debug_buildings_outpus(
    mut cmds: Commands,
    building_outputs: Query<Entity, (With<BuildingOutput>, Without<BuildingOutputDebug>)>,
) {
    for entity in building_outputs {
        cmds.entity(entity).insert(BuildingOutputDebug::new());
    }
}
