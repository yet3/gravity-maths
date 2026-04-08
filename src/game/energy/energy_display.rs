use crate::{
    game::{GameplaySet, energy::energy::Energy},
    prelude::*,
};
use std::fmt::Write;

pub struct EnergyDisplayPlugin;

impl Plugin for EnergyDisplayPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            update_energy_display
                .run_if(resource_exists_and_changed::<Energy>)
                .in_set(GameplaySet::Active),
        );
    }
}

#[derive(Component)]
pub struct EnergyDisplay;

impl EnergyDisplay {
    pub fn new() -> impl Bundle {
        (
            EnergyDisplay,
            Node {
                position_type: PositionType::Absolute,
                top: px(16),
                right: px(16),
                ..default()
            },
            Text::new("e:0"),
            TextColor(Color::WHITE),
            TextFont {
                font_size: 24.0,
                ..default()
            },
        )
    }
}

fn update_energy_display(
    res: Res<Energy>,
    mut energy_text: Single<&mut Text, With<EnergyDisplay>>,
) {
    energy_text.0.clear();
    write!(energy_text.0, "e:{}", res.0).unwrap();
}
