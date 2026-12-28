use super::color::HsvAdjust;

use std::collections::HashMap;

use gd_level::{LevelData, LevelObject};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerKind {
    Move,
    Rotate,
    Scale,
    Alpha,
    Color,
    Pulse,
    Toggle,
    Spawn,
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ColorChannelState {
    pub rgb: [f64; 3],
    pub opacity: f64,
    pub blend: bool,
    pub copy_id: i32,
    pub copy_opacity: bool,
    pub copy_hsv: Option<HsvAdjust>,
    pub hsv: Option<HsvAdjust>,
}

impl Default for ColorChannelState {
    fn default() -> Self {
        Self {
            rgb: [1.0, 1.0, 1.0],
            opacity: 1.0,
            blend: false,
            copy_id: 0,
            copy_opacity: false,
            copy_hsv: None,
            hsv: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TriggerObject {
    pub ordinal: usize,
    pub kind: TriggerKind,
    pub x: f64,
    pub y: f64,
    pub target_group: i32,
    pub duration: f64,
    pub easing: i32,
    pub easing_rate: f64,
    pub spawn_only: bool,
    pub touch: bool,
    pub multi: bool,
    pub groups: Vec<i32>,
    pub move_delta: [f64; 2],
    pub lock_mask: u8,
    pub lock_mods: [f64; 2],
    pub rotate_degrees: f64,
    pub rotate_center_group: i32,
    pub rotate_lock: bool,
    pub scale: [f64; 2],
    pub scale_center_group: i32,
    pub opacity: f64,
    pub color_channel: i32,
    pub color_rgb: [f64; 3],
    pub color_opacity: f64,
    pub color_blend: bool,
    pub color_copy_id: i32,
    pub color_copy_opacity: bool,
    pub color_hsv: Option<HsvAdjust>,
    pub player_color: i32,
    pub pulse_is_group: bool,
    pub pulse_fade_in: f64,
    pub pulse_hold: f64,
    pub pulse_fade_out: f64,
    pub pulse_exclusive: bool,
    pub pulse_hsv: Option<HsvAdjust>,
    pub pulse_hsv_scaled: bool,
    pub pulse_main_only: bool,
    pub pulse_detail_only: bool,
    pub activate_group: bool,
    pub spawn_delay: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SceneObject {
    pub ordinal: usize,
    pub id: i32,
    pub x: f64,
    pub y: f64,
    pub groups: Vec<i32>,
    pub group_parent: bool,
    pub move_offset: [f64; 2],
    pub rotation_offset: f64,
    pub rotation_center: [f64; 2],
    pub rotation_locked: bool,
    pub scale_multiplier: [f64; 2],
    pub scale_center: [f64; 2],
    pub opacity: f64,
    pub active: bool,
}

impl SceneObject {
    pub fn transformed_position(&self) -> [f64; 2] {
        [self.x + self.move_offset[0], self.y + self.move_offset[1]]
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TriggerScene {
    pub objects: Vec<SceneObject>,
    pub triggers: Vec<TriggerObject>,
    pub color_channels: HashMap<i32, ColorChannelState>,
}

pub fn numeric_property(object: &LevelObject, key: &str) -> Option<f64> {
    object.get(key).and_then(|value| value.parse().ok())
}

pub fn bool_property(object: &LevelObject, key: &str) -> bool {
    object.get(key) == Some("1")
}

pub fn groups(object: &LevelObject) -> Vec<i32> {
    let mut out = Vec::new();
    for key in ["57", "64", "67"] {
        if let Some(value) = object.get(key) {
            out.extend(value.split('.').filter_map(|part| part.trim().parse::<i32>().ok()));
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn trigger_kind(id: i32) -> Option<TriggerKind> {
    match id {
        901 => Some(TriggerKind::Move),
        1346 => Some(TriggerKind::Rotate),
        2067 => Some(TriggerKind::Scale),
        1007 => Some(TriggerKind::Alpha),
        899 => Some(TriggerKind::Color),
        1006 => Some(TriggerKind::Pulse),
        1049 => Some(TriggerKind::Toggle),
        1268 => Some(TriggerKind::Spawn),
        _ => None,
    }
}

impl TriggerScene {
    pub fn from_level(level: &LevelData) -> Self {
        let mut color_channels = HashMap::new();
        if let Some(encoded) = level
            .header
            .fields
            .iter()
            .find(|field| field.key == "kS38")
            .map(|field| field.value.as_str())
        {
            for entry in encoded.split('|').filter(|entry| !entry.is_empty()) {
                let mut state = ColorChannelState::default();
                let mut channel = None;
                let parts: Vec<&str> = entry.split('_').collect();
                for [key, value] in parts.as_chunks::<2>().0 {
                    match *key {
                        "1" => state.rgb[0] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "2" => state.rgb[1] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "3" => state.rgb[2] = value.parse::<f64>().unwrap_or(255.0) / 255.0,
                        "5" => state.blend = *value == "1",
                        "6" => channel = value.parse::<i32>().ok(),
                        "7" => state.opacity = value.parse().unwrap_or(1.0),
                        "9" => state.copy_id = value.parse().unwrap_or(0),
                        "10" => state.copy_hsv = HsvAdjust::parse(value),
                        "17" => state.copy_opacity = *value == "1",
                        _ => {}
                    }
                }
                if let Some(channel) = channel {
                    color_channels.insert(channel, state);
                }
            }
        }
        let mut objects = Vec::with_capacity(level.objects.len());
        let mut triggers = Vec::new();
        for object in &level.objects {
            let id = object.id().unwrap_or(-1);
            let x = numeric_property(object, "2").unwrap_or(0.0);
            let y = numeric_property(object, "3").unwrap_or(0.0);
            let object_groups = groups(object);
            objects.push(SceneObject {
                ordinal: object.ordinal,
                id,
                x,
                y,
                groups: object_groups.clone(),
                group_parent: bool_property(object, "34"),
                move_offset: [0.0, 0.0],
                rotation_offset: 0.0,
                rotation_center: [x, y],
                rotation_locked: false,
                scale_multiplier: [1.0, 1.0],
                scale_center: [x, y],
                opacity: 1.0,
                active: true,
            });
            if let Some(kind) = trigger_kind(id) {
                triggers.push(TriggerObject {
                    ordinal: object.ordinal,
                    kind,
                    x,
                    y,
                    target_group: numeric_property(object, "51").unwrap_or(0.0) as i32,
                    duration: numeric_property(object, "10").unwrap_or(0.0),
                    easing: numeric_property(object, "30").unwrap_or(0.0) as i32,
                    easing_rate: numeric_property(object, "85").unwrap_or(0.0),
                    spawn_only: bool_property(object, "62"),
                    touch: bool_property(object, "11"),
                    multi: bool_property(object, "87") || bool_property(object, "104"),
                    groups: object_groups,
                    move_delta: [
                        numeric_property(object, "28").unwrap_or(0.0),
                        numeric_property(object, "29").unwrap_or(0.0),
                    ],
                    lock_mask: (u8::from(bool_property(object, "58")))
                        | (u8::from(bool_property(object, "59")) << 1)
                        | (u8::from(bool_property(object, "141")) << 2)
                        | (u8::from(bool_property(object, "142")) << 3),
                    lock_mods: [
                        match numeric_property(object, "143").unwrap_or(0.0) {
                            0.0 => 1.0,
                            value => value,
                        },
                        match numeric_property(object, "144").unwrap_or(0.0) {
                            0.0 => 1.0,
                            value => value,
                        },
                    ],
                    rotate_degrees: numeric_property(object, "68").unwrap_or(0.0)
                        + numeric_property(object, "69").unwrap_or(0.0) * 360.0,
                    rotate_center_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
                    rotate_lock: bool_property(object, "70"),
                    scale: [
                        numeric_property(object, "150").unwrap_or(1.0),
                        numeric_property(object, "151").unwrap_or(1.0),
                    ],
                    scale_center_group: numeric_property(object, "71").unwrap_or(0.0) as i32,
                    opacity: numeric_property(object, "35").unwrap_or(1.0),
                    color_channel: numeric_property(object, "23")
                        .unwrap_or(1.0)
                        .max(1.0) as i32,
                    color_rgb: [
                        numeric_property(object, "7").unwrap_or(255.0) / 255.0,
                        numeric_property(object, "8").unwrap_or(255.0) / 255.0,
                        numeric_property(object, "9").unwrap_or(255.0) / 255.0,
                    ],
                    color_opacity: if numeric_property(object, "36").unwrap_or(0.0) > 0.0 {
                        numeric_property(object, "35").unwrap_or(0.0)
                    } else {
                        1.0
                    },
                    color_blend: bool_property(object, "17"),
                    color_copy_id: numeric_property(object, "50").unwrap_or(0.0) as i32,
                    color_copy_opacity: bool_property(object, "60"),
                    color_hsv: object.get("49").and_then(HsvAdjust::parse),
                    player_color: if bool_property(object, "15") {
                        1
                    } else if bool_property(object, "16") {
                        2
                    } else {
                        0
                    },
                    pulse_is_group: bool_property(object, "52"),
                    pulse_fade_in: numeric_property(object, "45").unwrap_or(0.0),
                    pulse_hold: numeric_property(object, "46").unwrap_or(0.0),
                    pulse_fade_out: numeric_property(object, "47").unwrap_or(0.0),
                    pulse_exclusive: bool_property(object, "86"),
                    pulse_hsv: if bool_property(object, "48") {
                        object.get("49").and_then(HsvAdjust::parse)
                    } else {
                        None
                    },
                    pulse_hsv_scaled: numeric_property(object, "210")
                        .map(|value| value != 0.0)
                        .unwrap_or(true),
                    pulse_main_only: bool_property(object, "65"),
                    pulse_detail_only: bool_property(object, "66"),
                    activate_group: bool_property(object, "56"),
                    spawn_delay: numeric_property(object, "63").unwrap_or(0.0),
                    radius: 15.0
                        * numeric_property(object, "32").unwrap_or(1.0).abs()
                            .max(numeric_property(object, "128").unwrap_or(1.0).abs())
                            .max(numeric_property(object, "129").unwrap_or(1.0).abs())
                            .max(0.01),
                });
            }
        }
        triggers.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.ordinal.cmp(&b.ordinal)));
        Self {
            objects,
            triggers,
            color_channels,
        }
    }
}
