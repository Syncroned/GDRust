use serde::{Deserialize, Serialize};

use crate::GameMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InputKind {
    Press,
    Release,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputEvent {
    pub tick: u64,
    pub player2: bool,
    pub kind: InputKind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StateSample {
    pub tick: u64,
    pub x: f64,
    pub y: f64,
    pub velocity_x: f64,
    pub velocity_y: f64,
    pub rotation: f32,
    pub gravity_sign: i8,
    pub mode: GameMode,
    pub on_ground: bool,
    pub dead: bool,
    pub camera_x: f32,
    pub camera_y: f32,
    pub camera_zoom: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Trace {
    pub inputs: Vec<InputEvent>,
    pub samples: Vec<StateSample>,
}
