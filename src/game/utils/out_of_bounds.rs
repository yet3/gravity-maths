use crate::{game::GameplaySet, prelude::*};

pub struct OutOfBoundsPlugin;

impl Plugin for OutOfBoundsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(FixedUpdate, check.in_set(GameplaySet::Active));
    }
}

#[derive(Component)]
pub struct OutOfBounds;

const BY: f32 = 500.0;
fn check(
    mut cmds: Commands,
    win: Single<&Window>,
    query: Query<(&Transform, Entity), With<OutOfBounds>>,
) {
    let win_width = win.resolution.width();
    let win_height = win.resolution.height();

    for (transform, entity) in query {
        let pos = transform.translation;
        if pos.x > win_width / 2.0 + BY
            || pos.x < -(win_width / 2.0 + BY)
            || pos.y > win_height / 2.0 + BY
            || pos.y < -(win_height / 2.0 + BY)
        {
            cmds.entity(entity).despawn();
        }
    }
}
