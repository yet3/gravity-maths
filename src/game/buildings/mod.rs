use crate::{
    game::buildings::{
        building_input::BuildingInputPlugin, building_output::BuildingOutputPlugin,
        factories::FactoriesPlugin, selected_building::SelectedBuildingPlugin,
        val_consumer::ValConsumerPlugin, val_launcher::ValLauncherPlugin,
        val_spawner::ValSpawnerPlugin,
    },
    prelude::*,
};

pub mod factories;

pub mod selected_building;
pub mod val_launcher;
pub mod val_spawner;

mod val_consumer;
pub use val_consumer::{VAL_CONSUMER_H, VAL_CONSUMER_W, ValConsumer, ValConsumerSprite};

mod building;
mod building_input;
mod building_output;

pub use building::Building;

pub struct BuildingsPlugin;

impl Plugin for BuildingsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            FactoriesPlugin,
            //
            BuildingOutputPlugin,
            BuildingInputPlugin,
            SelectedBuildingPlugin,
            //
            ValSpawnerPlugin,
            ValLauncherPlugin,
            ValConsumerPlugin,
        ));
    }
}
