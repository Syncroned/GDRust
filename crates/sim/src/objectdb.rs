use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Reverse-engineered object collision setup, distilled to factual behavioral metadata.
///
/// Array schema in `object_hitboxes.json`:
/// `[object_type, multiplier_x, multiplier_y, base_width, base_height, radius, radius_share]`.
/// The type values are Geometry Dash's `GameObjectType` discriminants.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct ObjectHitbox {
    pub object_type: i32,
    pub multiplier_x: f64,
    pub multiplier_y: f64,
    pub base_width: f64,
    pub base_height: f64,
    pub radius: f64,
    pub radius_share: f64,
}

impl ObjectHitbox {
    fn from_array(value: &[f64; 7]) -> Self {
        Self {
            object_type: value[0] as i32,
            multiplier_x: value[1],
            multiplier_y: value[2],
            base_width: value[3],
            base_height: value[4],
            radius: value[5],
            radius_share: value[6],
        }
    }
}

fn table() -> &'static HashMap<i32, ObjectHitbox> {
    static TABLE: OnceLock<HashMap<i32, ObjectHitbox>> = OnceLock::new();
    TABLE.get_or_init(|| {
        let raw: HashMap<String, [f64; 7]> =
            serde_json::from_str(include_str!("../data/object_hitboxes.json"))
                .expect("embedded object hitbox table must be valid");
        raw.into_iter()
            .filter_map(|(id, value)| {
                id.parse::<i32>()
                    .ok()
                    .map(|id| (id, ObjectHitbox::from_array(&value)))
            })
            .collect()
    })
}

pub fn object_hitbox(id: i32) -> Option<ObjectHitbox> {
    table().get(&id).copied()
}

pub fn object_type(id: i32) -> Option<i32> {
    object_hitbox(id).map(|hitbox| hitbox.object_type)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_object_database_contains_core_objects() {
        assert_eq!(object_type(1), Some(0));
        assert_eq!(object_type(8), Some(2));
        assert_eq!(object_type(289), Some(25));
        assert_eq!(object_hitbox(1).unwrap().base_width, 30.0);
    }
}
