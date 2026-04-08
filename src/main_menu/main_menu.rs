use super::menu_button::{MenuBtn, MenuBtnKind};
use crate::GameState;
use bevy::app::AppExit;
use bevy::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, States, Debug)]
pub enum MenuState {
    Main,
    Settings,
    #[default]
    Load,
}

pub struct MainMenuPlugin;

impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<MenuState>()
            .add_systems(OnEnter(GameState::Menu), menu_load)
            .add_systems(OnEnter(MenuState::Main), menu_setup)
            .add_systems(OnEnter(MenuState::Settings), settings_setup)
            .add_systems(Update, menu_interactions.run_if(in_state(GameState::Menu)));
    }
}

fn menu_load(mut menu_state: ResMut<NextState<MenuState>>) {
    menu_state.set(MenuState::Main);
}

fn menu_setup(mut cmds: Commands) {
    cmds.spawn((
        DespawnOnExit(GameState::Menu),
        DespawnOnExit(MenuState::Main),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,

            ..default()
        },
        BackgroundColor(Color::srgb(0.5, 0.5, 0.8)),
        children![
            (
                Node {
                    margin: UiRect::bottom(px(24)),
                    ..default()
                },
                Text::new("A video game"),
                TextFont {
                    font_size: 32.0,
                    ..default()
                }
            ),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::all(px(16)),
                    row_gap: px(16),
                    ..default()
                },
                BackgroundColor(Color::srgb(1.0, 0.8, 0.0)),
                children![
                    MenuBtn::new("Start", MenuBtnKind::Start),
                    MenuBtn::new("Settings", MenuBtnKind::Settings),
                    MenuBtn::new("Quit", MenuBtnKind::Quit)
                ]
            )
        ],
    ));
}

fn settings_setup(mut cmds: Commands) {
    cmds.spawn((
        DespawnOnExit(GameState::Menu),
        DespawnOnExit(MenuState::Settings),
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            flex_direction: FlexDirection::Column,

            ..default()
        },
        BackgroundColor(Color::srgb(0.5, 0.5, 0.8)),
        children![
            (
                Node {
                    position_type: PositionType::Absolute,
                    top: px(16),
                    left: px(16),
                    ..default()
                },
                children![MenuBtn::new("Back", MenuBtnKind::GoToMainMenu)]
            ),
            (
                Node {
                    margin: UiRect::bottom(px(24)),
                    ..default()
                },
                Text::new("Settings"),
                TextFont {
                    font_size: 32.0,
                    ..default()
                }
            ),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    padding: UiRect::all(px(16)),
                    row_gap: px(16),
                    ..default()
                },
                BackgroundColor(Color::srgb(1.0, 0.8, 0.0)),
                children![(
                    Text::new("Some Settings"),
                    TextFont {
                        font_size: 32.0,
                        ..default()
                    }
                )]
            )
        ],
    ));
}

fn menu_interactions(
    mut menu_state: ResMut<NextState<MenuState>>,
    mut game_state: ResMut<NextState<GameState>>,
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, &MenuBtnKind),
        (Changed<Interaction>, With<MenuBtn>),
    >,
    mut app_exit_events: MessageWriter<AppExit>,
) {
    for (interaction, mut background_color, kind) in &mut interaction_query {
        *background_color = match *interaction {
            Interaction::Pressed => {
                match kind {
                    MenuBtnKind::Start => {
                        game_state.set(GameState::Game);
                    }
                    MenuBtnKind::Settings => {
                        menu_state.set(MenuState::Settings);
                    }
                    MenuBtnKind::Quit => {
                        app_exit_events.write(AppExit::Success);
                    }
                    //
                    // Settings
                    MenuBtnKind::GoToMainMenu => {
                        menu_state.set(MenuState::Main);
                    }
                }
                Color::srgb(0.1, 0.1, 0.1).into()
            }
            Interaction::Hovered => Color::srgb(0.25, 0.25, 0.25).into(),
            Interaction::None => Color::srgb(0.15, 0.15, 0.15).into(),
        }
    }
}
