use crate::{
    game::{
        GameplaySet,
        buildings::{Building, building_input::BuildingInput},
        energy::AddEnergy,
        utils::OnlyInGame,
        val::Val,
    },
    prelude::*,
};

#[derive(Resource)]
pub struct ValConsumerSprite(Handle<Image>);

pub struct ValConsumerPlugin;

impl Plugin for ValConsumerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, load_assets)
            .add_systems(FixedUpdate, handle_consuming.in_set(GameplaySet::Active));
    }
}

fn load_assets(mut cmds: Commands, asset_server: Res<AssetServer>) {
    cmds.insert_resource(ValConsumerSprite(asset_server.load("consumer.png")));
}

#[derive(Component)]
pub struct ValConsumer;

pub const VAL_CONSUMER_W: f32 = 500.0 / 3.5;
pub const VAL_CONSUMER_H: f32 = 290.0 / 3.5;

impl ValConsumer {
    pub fn new(transform: Transform, assets: &Res<ValConsumerSprite>) -> impl Bundle {
        (
            Building::new(transform),
            Name::new("ValConsumer"),
            ValConsumer,
            Sprite {
                image: assets.0.clone(),
                custom_size: Some(Vec2::new(VAL_CONSUMER_W, VAL_CONSUMER_H)),
                image_mode: SpriteImageMode::Scale(SpriteScalingMode::FitCenter),
                ..default()
            },
            children![BuildingInput::new(
                Transform::from_xyz(0.0, -10.0, 0.0),
                Vec2::new(100.0, 50.0)
            )],
        )
    }
}

fn handle_consuming(
    mut cmds: Commands,
    mut col_reader: MessageReader<CollisionStart>,
    buildings: Query<Entity, With<ValConsumer>>,
    vals: Query<(Entity, &Val)>,

    mut energy_writer: MessageWriter<AddEnergy>,
) {
    for &CollisionStart { body1, body2, .. } in col_reader.read() {
        let (Some(body1), Some(body2)) = (body1, body2) else {
            continue;
        };

        let hit = if let (Ok(consumer), Ok(val)) = (buildings.get(body1), vals.get(body2)) {
            Some((consumer, val))
        } else if let (Ok(consumer), Ok(val)) = (buildings.get(body2), vals.get(body1)) {
            Some((consumer, val))
        } else {
            None
        };

        if let Some((_, (val_entitiy, val))) = hit {
            energy_writer.write(AddEnergy((val.value).powi(3).floor() as u64));
            cmds.entity(val_entitiy).despawn();
        }
    }
}
