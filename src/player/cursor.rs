use bevy::prelude::*;
use bevy::window::PrimaryWindow;
// Cursor position is a resource that is tracked at all times.
// It may be useful for aiming, ability usage, or simply interacting with the environment.
#[derive(Resource)]
pub struct CursorPosition {
    pub cursor_pos: Option<Vec2>,
    pub direction_from_center_rads: f32,
}

impl Default for CursorPosition {
    fn default() -> Self {
        Self {
            cursor_pos: None,
            direction_from_center_rads: 0.0,
        }
    }
}

pub fn set_cursor_position(
    window_query: Query<&Window, With<PrimaryWindow>>,
    mut res: ResMut<CursorPosition>,
) {
    let window = window_query.single().unwrap();
    res.cursor_pos = window.cursor_position();
    let center = Vec2 {
        x: window.width() / 2.0,
        y: window.height() / 2.0,
    };
    if let Some(pos) = window.cursor_position() {
        let abs_position = pos - center;
        res.direction_from_center_rads = (-abs_position.y).atan2(abs_position.x);
    // 0.10 -> 0.11 make y position negative as cursor pos is now measured from TL instead of BL
    } else {
        res.direction_from_center_rads = 0.0;
    }
}
