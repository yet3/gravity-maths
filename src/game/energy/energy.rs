use crate::{game::energy::energy_display::EnergyDisplayPlugin, prelude::*};

#[derive(Resource, Debug)]
pub struct Energy(pub u64);

pub struct EnergyPlugin;

#[derive(Message)]
pub struct AddEnergy(pub u64);

#[derive(Message)]
pub struct RemoveEnergy(pub u64);

impl Plugin for EnergyPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<AddEnergy>()
            .add_message::<RemoveEnergy>()
            .insert_resource(Energy(0))
            .add_plugins(EnergyDisplayPlugin)
            .add_systems(Update, (handle_add_energy, handle_remove_energy));
    }
}

fn handle_add_energy(mut energy: ResMut<Energy>, mut reader: MessageReader<AddEnergy>) {
    for event in reader.read() {
        energy.0 += event.0;
    }
}

fn handle_remove_energy(mut energy: ResMut<Energy>, mut reader: MessageReader<RemoveEnergy>) {
    for event in reader.read() {
        if energy.0 > event.0 {
            energy.0 -= event.0;
        } else {
            energy.0 = 0;
        }
    }
}
