use gd_level::{LevelData, LevelObject};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerKind {
    Move,
    Rotate,
    Scale,
    Alpha,
    Toggle,
    Spawn,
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
    pub rotate_degrees: f64,
    pub rotate_center_group: i32,
    pub rotate_lock: bool,
    pub scale: [f64; 2],
    pub scale_center_group: i32,
    pub opacity: f64,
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
        1049 => Some(TriggerKind::Toggle),
        1268 => Some(TriggerKind::Spawn),
        _ => None,
    }
}

impl TriggerScene {
    pub fn from_level(level: &LevelData) -> Self {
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
        Self { objects, triggers }
    }
}
