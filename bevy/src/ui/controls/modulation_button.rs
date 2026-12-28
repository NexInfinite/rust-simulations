use bevy::{
    color::palettes::css::{BLACK, WHITE},
    prelude::*,
};

use crate::resources::{global::*, simulation_timing::SimulationTiming};

#[derive(Component)]
pub struct ModulationButton;

pub fn create() -> impl Bundle + use<> {
    (
        Button,
        Node {
            padding: PADDING_LARGE,
            border: OUTLINE,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(Color::from(WHITE)),
        BackgroundColor(Color::from(BLACK)),
        children![(
            Text::new("1x"),
            TextFont {
                font_size: FONT_LARGE,
                ..default()
            },
            TextColor(Color::from(WHITE)),
        )],
        ModulationButton,
    )
}

pub fn click(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<ModulationButton>)>,
    mut simulation_timing: ResMut<SimulationTiming>,
) {
    for interaction in &mut interaction_query {
        if matches!(interaction, Interaction::Pressed) {
            // Todo: open popup
            simulation_timing.modulation = 0.1;
        }
    }
}
