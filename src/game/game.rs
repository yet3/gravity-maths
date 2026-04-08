use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};

use crate::debug::DebugState;
use crate::game::buildings::factories::AdderFactory;
use crate::game::buildings::selected_building::BuildingSelector;
use crate::game::buildings::val_spawner::{VAL_SPAWNER_H, ValSpawner, ValSpawnerSprite};
use crate::game::buildings::{Building, BuildingsPlugin, VAL_CONSUMER_H, ValConsumer, ValConsumerSprite};
use crate::game::energy::{EnergyDisplay, EnergyPlugin};
use crate::game::utils::{OnlyInGame, UtilsPlugin};
use crate::prelude::*;
use crate::{
    GameState,
    game::val::{Val, ValPlugin},
};
use std::fmt::Write;

#[derive(PhysicsLayer, Default)]
pub enum GameLayer {
    #[default]
    Default,
    Static,
    Building,
    BuildingInput,
    Val,
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum GameplaySet {
    #[default]
    Active,
}

pub struct GamePlugin;

#[derive(Component, PartialEq)]
struct ValCounter(u64);

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            GameplaySet::Active.run_if(in_state(GameState::Game)),
        );
        app.configure_sets(
            FixedUpdate,
            GameplaySet::Active.run_if(in_state(GameState::Game)),
        );

        app.add_plugins((
            bevy::diagnostic::FrameTimeDiagnosticsPlugin::default(),
            bevy::render::diagnostic::RenderDiagnosticsPlugin,
            PhysicsPlugins::default(),
        ))
        .add_plugins((BuildingsPlugin, ValPlugin, EnergyPlugin, UtilsPlugin))
        .insert_resource(Gravity(Vec2::NEG_Y * 5.0 * 100.0))
        .insert_resource(ClearColor(Color::srgb(0.5, 0.3, 0.8)))
        .add_systems(OnEnter(GameState::Game), setup)
        .add_systems(
            FixedUpdate,
            (count_fps, count_vals).in_set(GameplaySet::Active),
        );

        if cfg!(debug_assertions) && app.world().resource::<DebugState>().enabled {
            app.add_plugins(PhysicsDebugPlugin).insert_gizmo_config(
                PhysicsGizmos {
                    collider_color: None,
                    ..default()
                },
                GizmoConfig::default(),
            );
        }
    }
}

#[derive(Component)]
struct FpsCount;

fn setup(
    mut cmds: Commands,
    window: Single<&Window>,
    spawner_sprite: Res<ValSpawnerSprite>,
    consumer_sprite: Res<ValConsumerSprite>,
) {
    let width = window.resolution.width();
    let height = window.resolution.height();

    let mut z = Transform::from_xyz(0.0, 140.0, 0.0);
    z.rotate_z(-45.0);
    cmds.spawn((
        Building::new(z),
        CollisionLayers::new(GameLayer::Building, [GameLayer::Val]),
        DebugRender::default().with_collider_color(Color::srgb(0.0, 1.0, 0.0)),
        Collider::rectangle(64.0, 12.0),
        children![BuildingSelector::new(
            Vec2::new(96.0, 96.0),
            Transform::default()
        ),],
    ));

    cmds.spawn(AdderFactory::new(Transform::from_xyz(60.0, 0.0, 0.0)));

    cmds.spawn(ValSpawner::new(
        Transform::from_xyz(0.0, height / 2.0 - VAL_SPAWNER_H / 2.0, 100.0),
        &spawner_sprite,
    ));

    cmds.spawn(ValConsumer::new(
        Transform::from_xyz(0.0, -height / 2.0 + VAL_CONSUMER_H / 2.0, 100.0),
        &consumer_sprite,
    ));

    cmds.spawn(EnergyDisplay::new());

    cmds.spawn((
        OnlyInGame,
        ValCounter(0),
        Node {
            top: px(16),
            left: px(16),
            ..default()
        },
        Text::new("0"),
        TextColor(Color::WHITE),
        TextFont {
            font_size: 32.0,
            ..default()
        },
    ));

    cmds.spawn((
        FpsCount,
        Node {
            top: px(64),
            left: px(16),
            ..default()
        },
        Text::new("0"),
        TextColor(Color::WHITE),
        TextFont {
            font_size: 48.0,
            ..default()
        },
    ));
}

fn count_fps(mut counter: Single<&mut Text, With<FpsCount>>, diag_store: Res<DiagnosticsStore>) {
    if let Some(diag) = diag_store.get(&FrameTimeDiagnosticsPlugin::FPS) {
        if let Some(fps) = diag.average() {
            counter.0.clear();
            write!(counter.0, "{:.2}", fps).unwrap();
        }
    }
}

fn count_vals(mut text_query: Single<(&mut Text, &mut ValCounter)>, vals_query: Query<&Val>) {
    let len = vals_query.iter().len() as u64;

    if len != text_query.1.0 {
        text_query.1.0 = len;
        text_query.0.0.clear();
        write!(text_query.0.0, "{}", len).unwrap();
    }
}
