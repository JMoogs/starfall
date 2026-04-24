use crate::{
    constants::{BG_COLOR, NORMAL_BUTTON, TEXT_COLOUR},
    player::abilities::AbilityChoice,
    states::menu::{MenuButtonAction, OnSkillsSelection, SelectedOption},
};
use bevy::prelude::*;

pub fn manage_selected_ability(
    mut ability_res: ResMut<AbilityChoice>,
    selected: Query<&AbilityChoice, With<SelectedOption>>,
) {
    if let Ok(abil) = selected.single() {
        *ability_res = *abil;
    }
}

pub fn ability_menu_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    ability_choice: Res<AbilityChoice>,
) {
    let button_node = Node {
        width: Val::Px(300.0),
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
            OnSkillsSelection,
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
                        (AbilityChoice::Heal, "Heal"),
                        (AbilityChoice::Iframe, "Invulnerability"),
                        (AbilityChoice::Speedy, "Speed"),
                        (AbilityChoice::Damaging, "Damaging"),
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

                        if *ability_choice == variant {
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
