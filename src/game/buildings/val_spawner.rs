use crate::{
    game::{GameplaySet, utils::OnlyInGame, val::Val},
    prelude::*,
};
use rand::RngExt;

#[derive(Resource)]
pub struct ValSpawnerSprite(Handle<Image>);

pub struct ValSpawnerPlugin;

impl Plugin for ValSpawnerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_assets)
            .add_systems(FixedUpdate, handle_spawning.in_set(GameplaySet::Active));
    }
}

fn load_assets(mut cmds: Commands, asset_server: Res<AssetServer>) {
    cmds.insert_resource(ValSpawnerSprite(asset_server.load("spawner.png")));
}

#[derive(Component)]
pub struct ValSpawner {
    pub timer: Timer,
}

pub const VAL_SPAWNER_W: f32 = 500.0 / 3.5;
pub const VAL_SPAWNER_H: f32 = 175.0 / 3.5;

impl ValSpawner {
    pub fn new(transform: Transform, assets: &Res<ValSpawnerSprite>) -> impl Bundle {
        (
            OnlyInGame,
            Name::new("ValSpawner"),
            ValSpawner {
                timer: Timer::from_seconds(0.3, TimerMode::Repeating),
            },
            Sprite {
                image: assets.0.clone(),
                custom_size: Some(Vec2::new(VAL_SPAWNER_W, VAL_SPAWNER_H)),
                image_mode: SpriteImageMode::Scale(SpriteScalingMode::FitCenter),
                ..default()
            },
            transform,
        )
    }
}

fn handle_spawning(
    mut cmds: Commands,
    time: Res<Time>,
    spawners: Query<(&Transform, &mut ValSpawner)>,
) {
    for (&transform, mut spawner) in spawners {
        if spawner.timer.tick(time.delta()).is_finished() {
            for _ in 0..1 {
                let mut t = transform;
                t.translation.z = 0.0;
                t.translation.y += 48.0;
                t.translation.x += rand::rng().random_range(-3.0..3.0);
                t.translation.y -= rand::rng().random_range(-3.0..3.0);
                cmds.spawn(Val::new(1.0, t));
            }
        }
    }
}
