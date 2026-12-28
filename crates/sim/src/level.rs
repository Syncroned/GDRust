use gd_level::LevelData;
use serde::{Deserialize, Serialize};

use crate::objectdb::object_hitbox;
use crate::world::SolidBox;

/// Static collision geometry extracted from a parsed level.
///
/// This first importer intentionally supports only unrotated `GameObjectType::Solid` rectangles.
/// Unsupported objects are counted rather than silently discarded, so parity reports can show
/// exactly which parts of a level are not yet modeled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StaticLevelCollision {
    pub solids: Vec<SolidBox>,
    pub hazards: Vec<SolidBox>,
    pub stats: StaticCollisionStats,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaticCollisionStats {
    pub object_count: usize,
    pub imported_solids: usize,
    pub imported_hazards: usize,
    pub skipped_rotated_solids: usize,
    pub skipped_no_touch: usize,
    pub unsupported_objects: usize,
    pub unknown_objects: usize,
}

impl StaticLevelCollision {
    pub fn from_level(level: &LevelData) -> Self {
        let mut out = Self::default();
        out.stats.object_count = level.objects.len();
        for object in &level.objects {
            let Some(id) = object.id() else {
                out.stats.unknown_objects += 1;
                continue;
            };
            let Some(hitbox) = object_hitbox(id) else {
                out.stats.unknown_objects += 1;
                continue;
            };
            if object.get("121") == Some("1") {
                out.stats.skipped_no_touch += 1;
                continue;
            }
            let supported_type = hitbox.object_type == 0 || hitbox.object_type == 2;
            if !supported_type {
                out.stats.unsupported_objects += 1;
                continue;
            }
            let rotation = object
                .get("6")
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(0.0);
            if rotation != 0.0 {
                out.stats.skipped_rotated_solids += 1;
                continue;
            }
            let (Some(x), Some(level_y)) = (object.x(), object.y()) else {
                out.stats.unknown_objects += 1;
                continue;
            };
            let scale_x = object
                .get("128")
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(1.0);
            let scale_y = object
                .get("129")
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(1.0);
            let width = hitbox.base_width * hitbox.multiplier_x * scale_x.abs();
            let height = hitbox.base_height * hitbox.multiplier_y * scale_y.abs();
            let collision_box =
                SolidBox::from_level_center(f64::from(x), f64::from(level_y), width, height);
            if hitbox.object_type == 0 {
                out.solids.push(collision_box);
                out.stats.imported_solids += 1;
            } else {
                out.hazards.push(collision_box);
                out.stats.imported_hazards += 1;
            }
        }
        out
    }
}
