use bevy::prelude::*;

struct PhaseData {
    Phase: impl Component,
    MaxTime: Option<f32>,
    // It's called Max health percentage but it's a decimal
    // What else was I supposed to even name it idk
    MaxHealthPc: Option<f32>,
}
