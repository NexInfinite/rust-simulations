use bevy::{
    color::palettes::css::{BLACK, WHITE},
    prelude::*,
};

use crate::resources::{global::*, simulation_timing::SimulationTiming};

#[derive(Component)]
pub struct RewindButton;

pub fn create_rewind_button() -> impl Bundle + use<> {
    (
        Button,
        Node {
            // min_width: Val::Px(120.0),
            padding: PADDING_LARGE,
            border: OUTLINE,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::all(Color::from(WHITE)),
        BackgroundColor(Color::from(BLACK)),
        children![(
            Text::new("\u{F2EA}"),
            TextFont {
                font_size: FONT_LARGE,
                ..default()
            },
            TextColor(Color::from(WHITE)),
        )],
        RewindButton,
    )
}

pub fn click(
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<RewindButton>)>,
    mut simulation_timing: ResMut<SimulationTiming>,
) {
    for interaction in &mut interaction_query {
        if matches!(interaction, Interaction::Pressed) {
            simulation_timing.time = 0.0;
        }
    }
}
