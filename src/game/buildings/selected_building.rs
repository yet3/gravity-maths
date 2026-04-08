use crate::{
    game::{GameplaySet, buildings::Building},
    prelude::*,
};

#[derive(Resource, Default)]
pub struct SelectedBuilding {
    pub press_point: Vec2,
    pub entity: Option<Entity>,
}

pub struct SelectedBuildingPlugin;

impl Plugin for SelectedBuildingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SelectedBuilding::default())
            .add_systems(
                FixedUpdate,
                (handle_select_building.before(PhysicsSystems::Writeback))
                    .in_set(GameplaySet::Active),
            );
    }
}

fn handle_select_building(
    time: Res<Time>,
    window: Single<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    mut buildings: Query<
        (Entity, &Position, &mut LinearVelocity),
        (With<Building>, Without<BuildingSelector>),
    >,
    selectors: Query<(&Collider, &Position, &Rotation, &ChildOf), With<BuildingSelector>>,
    mut selection: ResMut<SelectedBuilding>,
) {
    let Ok((camera, camera_transform)) = camera_query.single() else {
        return;
    };

    if !mouse_button_input.pressed(MouseButton::Left) {
        if let Some(entity) = selection.entity {
            if let Ok((_, _, mut vel)) = buildings.get_mut(entity) {
                vel.0 = Vec2::default();
            }
            selection.press_point = Vec2::default();
            selection.entity = None;
        }
        return;
    }

    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };

    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) else {
        return;
    };

    if let Some(entity) = selection.entity {
        if let Ok((_, position, mut vel)) = buildings.get_mut(entity) {
            let new_pos = world_pos - selection.press_point;
            vel.0 = (new_pos - position.0) / time.delta_secs();
        }
    } else {
        for (collider, pos, rot, parent) in selectors {
            if collider.contains_point(*pos, *rot, world_pos) {
                if let Ok((_, pos, _)) = buildings.get(parent.0) {
                    selection.press_point = world_pos - pos.0;
                    selection.entity = Some(parent.0);
                }
            }
        }
    }
}

#[derive(Component)]
#[require(
    Name = Name::new("BuildingSelector"),
)]
pub struct BuildingSelector;

impl BuildingSelector {
    pub fn new(size: Vec2, transform: Transform) -> impl Bundle {
        (
            BuildingSelector,
            transform,
            Collider::rectangle(size.x, size.y),
            DebugRender::default().with_collider_color(Color::srgb(0.0, 1.0, 1.0)),
            Sensor,
        )
    }
}
