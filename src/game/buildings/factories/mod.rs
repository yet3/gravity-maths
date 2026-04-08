use crate::{game::buildings::factories::adder_factory::AdderFactoryPlugin, prelude::*};

mod adder_factory;

pub use adder_factory::AdderFactory;

pub struct FactoriesPlugin;

impl Plugin for FactoriesPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(AdderFactoryPlugin);
    }
}
