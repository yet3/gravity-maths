use bevy::prelude::*;
const TEXT_COLOR: Color = Color::srgb(0.9, 0.9, 0.9);

#[derive(Component)]
pub enum MenuBtnKind {
    Start,
    Settings,
    Quit,
    //
    GoToMainMenu
}

#[derive(Component)]
#[require(
    Button,
    Node = menu_button_node(),
    BackgroundColor = menu_button_bg(),
)]
pub struct MenuBtn;

impl MenuBtn {
    pub fn new(label: impl Into<String>, t: MenuBtnKind) -> impl Bundle {
        (
            MenuBtn,
            t,
            children![(
                Text::new(label),
                TextFont {
                    font_size: 24.0,
                    ..default()
                },
                TextColor(TEXT_COLOR),
            )],
        )
    }
}

fn menu_button_node() -> Node {
    Node {
        width: Val::Px(300.0),
        height: Val::Px(65.0),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

fn menu_button_bg() -> BackgroundColor {
    BackgroundColor(Color::srgb(0.15, 0.15, 0.15))
}
