use crate::{
    game::{
        GameplaySet,
        buildings::{Building, selected_building::BuildingSelector},
        game::GameLayer,
    },
    prelude::*,
};

pub struct ValLauncherPlugin;

impl Plugin for ValLauncherPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, apply_forces.in_set(GameplaySet::Active));
    }
}

#[derive(Component)]
pub struct ValLauncher;

impl ValLauncher {
    pub fn new(transform: Transform) -> impl Bundle {
        (
            Building::new(transform),
            ValLauncher,
            Sprite {
                color: Color::srgb(1.0, 1.0, 1.0),
                custom_size: Some(Vec2::new(96.0, 16.0)),
                ..default()
            },
            DebugRender::default().with_collider_color(Color::srgb(0.0, 1.0, 0.0)),
            Collider::rectangle(96.0, 16.0),
            CollisionLayers::new(GameLayer::Building, [GameLayer::Val]),
            children![
                BuildingSelector::new(Vec2::new(96.0, 96.0), Transform::default()),
                (
                    Transform::from_xyz(0.0, 16.0, 0.0),
                    DebugRender::default().with_collider_color(Color::srgb(1.0, 0.0, 0.0)),
                    Collider::rectangle(96.0, 16.0),
                    Sensor,
                    CollisionLayers::new(GameLayer::Building, [GameLayer::Val]),
                    CollisionEventsEnabled,
                )
            ],
        )
    }
}

fn apply_forces(
    mut collision_events: MessageReader<CollisionStart>,
    buildings: Query<(Entity, &Transform), With<ValLauncher>>,
    mut vals: Query<(Entity, &mut LinearVelocity)>,
) {
    for &CollisionStart { body1, body2, .. } in collision_events.read() {
        let (Some(body1), Some(body2)) = (body1, body2) else {
            continue;
        };

        let hit = if let (Ok(adder), Ok(val)) = (buildings.get(body1), vals.get_mut(body2)) {
            Some((adder, val))
        } else if let (Ok(adder), Ok(val)) = (buildings.get(body2), vals.get_mut(body1)) {
            Some((adder, val))
        } else {
            None
        };

        if let Some(((_, &launcher_transform), (_, mut vel))) = hit {
            let mut angle = launcher_transform;
            angle.rotate_z(90_f32.to_radians());
            let angle = angle.rotation.to_euler(EulerRot::ZYX).0; // Z axis = 2D rotation
            let cos = angle.cos();
            let sin = angle.sin();

            let v = Vec2::new(400.0 * cos, 400.0 * sin);
            vel.0.y = 0.0;
            vel.0 += v;
        }
    }
}
