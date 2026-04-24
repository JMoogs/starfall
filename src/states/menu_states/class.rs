use crate::{
    constants::{BG_COLOR, NORMAL_BUTTON, TEXT_COLOUR},
    player::ClassChoice,
    states::menu::{MenuButtonAction, OnClassSelection, SelectedOption},
};
use bevy::prelude::*;

pub fn manage_selected_class(
    mut class_res: ResMut<ClassChoice>,
    selected: Query<&ClassChoice, With<SelectedOption>>,
) {
    if let Ok(class) = selected.single() {
        *class_res = *class;
    }
}

pub fn classes_menu_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    class_choice: Res<ClassChoice>,
) {
    let button_node = Node {
        width: Val::Px(200.0),
        height: Val::Px(65.0),
        margin: UiRect::all(Val::Px(20.0)),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        align_self: AlignSelf::Center,
        ..default()
    };

    let font = asset_server.load("fonts/FiraSans-Bold.ttf");

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            OnClassSelection,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    BackgroundColor(BG_COLOR),
                ))
                .with_children(|parent| {
                    for (variant, text) in [
                        (ClassChoice::Rogue, "Rogue"),
                        (ClassChoice::Warrior, "Warrior"),
                        (ClassChoice::Mage, "Mage"),
                        (ClassChoice::Sniper, "Sniper"),
                    ] {
                        let mut entity = parent.spawn((
                            Button,
                            button_node.clone(),
                            BackgroundColor(NORMAL_BUTTON),
                        ));
                        entity.with_children(|parent| {
                            parent.spawn((
                                Text::new(text),
                                TextFont { font: font.clone(), font_size: 40.0, ..default() },
                                TextColor(TEXT_COLOUR),
                            ));
                        });
                        entity.insert(variant);

                        if *class_choice == variant {
                            entity.insert(SelectedOption);
                        }
                    }
                    parent
                        .spawn((
                            Button,
                            button_node,
                            BackgroundColor(NORMAL_BUTTON),
                            MenuButtonAction::BackToMainMenu,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new("Back"),
                                TextFont { font, font_size: 40.0, ..default() },
                                TextColor(TEXT_COLOUR),
                            ));
                        });
                });
        });
}
