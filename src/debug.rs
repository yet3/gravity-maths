use crate::prelude::*;

#[derive(Resource, Default)]
pub struct DebugState {
    pub enabled: bool,
    //
    pub building_output: bool,
    pub building_input: bool,
}

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DebugState {
            enabled: true,
            //
            building_output: true,
            building_input: true,
            ..default()
        });
    }
}
