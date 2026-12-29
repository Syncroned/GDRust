use crate::level::{DynamicCollisionBinding, DynamicCollisionShape};
use crate::triggers::TriggerScene;
use crate::world::{CircularHazard, CollisionList, HazardObject, SolidBox};

pub type DynamicTransformCache = Vec<Option<([f64; 2], [f64; 2], f64)>>;


/// Resolve a binding against the current trigger scene.
///
/// Returns the level-space transformed center and dynamic scale. Inactive or missing objects
/// return `None`.
pub fn transformed_binding(
    binding: &DynamicCollisionBinding,
    scene: &TriggerScene,
) -> Option<([f64; 2], [f64; 2], f64)> {
    let object = scene
        .objects
        .get(binding.ordinal)
        .filter(|object| object.ordinal == binding.ordinal)
        .or_else(|| {
            scene
                .objects
                .iter()
                .find(|object| object.ordinal == binding.ordinal)
        })?;
    if !object.active {
        return None;
    }
    Some((
        object.transformed_position(),
        [
            object.scale_multiplier[0] * object.area_scale[0],
            object.scale_multiplier[1] * object.area_scale[1],
        ],
        object.visual_rotation_offset(),
    ))
}

pub fn cached_transformed_binding(
    binding: &DynamicCollisionBinding,
    scene: &TriggerScene,
    cache: &mut DynamicTransformCache,
    refresh: bool,
) -> Option<([f64; 2], [f64; 2], f64)> {
    if cache.len() <= binding.ordinal {
        cache.resize(binding.ordinal + 1, None);
    }
    if !refresh && let Some(value) = cache[binding.ordinal] {
        return Some(value);
    }
    let value = transformed_binding(binding, scene);
    cache[binding.ordinal] = value;
    value
}

pub fn dynamic_box(
    binding: &DynamicCollisionBinding,
    scene: &TriggerScene,
) -> Option<SolidBox> {
    let ([x, level_y], [scale_x, scale_y], _rotation) = transformed_binding(binding, scene)?;
    Some(SolidBox::from_level_center(
        x,
        level_y,
        binding.width * scale_x.abs(),
        binding.height * scale_y.abs(),
    ))
}

/// Rebuild the trigger-controlled portion of rectangular/circular object collision.
///
/// Move, scale and toggle state are represented. Rotation triggers affect the center position
/// through orbiting, but rotated collision rectangles themselves remain approximated as the
/// authored axis-aligned rectangles until the rotated-collision oracle work is complete.
pub fn apply_dynamic_collision(
    bindings: &[DynamicCollisionBinding],
    scene: &TriggerScene,
    solids: &mut CollisionList,
    hazards: &mut CollisionList<HazardObject>,
) {
    apply_dynamic_collision_near(bindings, scene, solids, hazards, 0.0, f64::INFINITY);
}

pub fn apply_dynamic_collision_near(
    bindings: &[DynamicCollisionBinding],
    scene: &TriggerScene,
    solids: &mut CollisionList,
    hazards: &mut CollisionList<HazardObject>,
    center_x: f64,
    half_width: f64,
) {
    let mut cache = Vec::new();
    apply_dynamic_collision_near_cached(
        bindings, scene, solids, hazards, center_x, half_width, &mut cache, None,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn apply_dynamic_collision_near_cached(
    bindings: &[DynamicCollisionBinding],
    scene: &TriggerScene,
    solids: &mut CollisionList,
    hazards: &mut CollisionList<HazardObject>,
    center_x: f64,
    half_width: f64,
    cache: &mut DynamicTransformCache,
    candidates: Option<&[usize]>,
) {
    solids.clear_dynamic();
    hazards.clear_dynamic();
    for binding in bindings {
        let refresh = candidates.is_none_or(|set| set.binary_search(&binding.ordinal).is_ok());
        let Some(([x, level_y], [scale_x, scale_y], rotation)) =
            cached_transformed_binding(binding, scene, cache, refresh)
        else {
            continue;
        };
        let mut width = binding.width * scale_x.abs();
        let mut height = binding.height * scale_y.abs();
        let quarter_turns = (rotation / 90.0).round() as i64;
        let quarter_rotation = (rotation - quarter_turns as f64 * 90.0).abs() < 0.000_001;
        if quarter_rotation && quarter_turns.rem_euclid(2) == 1 {
            std::mem::swap(&mut width, &mut height);
        }
        if x + width * 0.5 < center_x - half_width || x - width * 0.5 > center_x + half_width {
            continue;
        }
        match binding.shape {
            DynamicCollisionShape::Solid { breakable, ice } => {
                if scale_x >= 0.0 && scale_y >= 0.0 {
                    solids.push_dynamic(
                        SolidBox::from_level_center(x, level_y, width, height)
                            .with_breakable(breakable)
                            .with_ice(ice),
                    );
                }
            }
            DynamicCollisionShape::HazardRect => {
                hazards.push_dynamic(HazardObject::Rect(SolidBox::from_level_center(
                    x, level_y, width, height,
                )));
            }
            DynamicCollisionShape::HazardCircle { radius } => {
                let dynamic_radius = radius * scale_x.max(scale_y);
                if dynamic_radius > 0.0 {
                    hazards.push_dynamic(HazardObject::Circle(CircularHazard::from_level_center(
                        x,
                        level_y,
                        dynamic_radius,
                    )));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use gd_level::parse_level_data;

    use super::*;
    use crate::TriggerScene;

    #[test]
    fn dynamic_solid_tracks_group_move_scale_and_toggle_state() {
        let level = parse_level_data("kA6,0;1,1,2,100,3,15,57,7;");
        let scene = TriggerScene::from_level(&level);
        let binding = DynamicCollisionBinding {
            ordinal: 0,
            shape: DynamicCollisionShape::Solid { breakable: false, ice: false },
            x: 100.0,
            level_y: 15.0,
            width: 30.0,
            height: 30.0,
        };
        let mut solids = CollisionList::default();
        let mut hazards = CollisionList::default();
        apply_dynamic_collision(&[binding], &scene, &mut solids, &mut hazards);
        let object = solids.overlapping(SolidBox::from_level_center(100.0, 15.0, 1.0, 1.0));
        assert_eq!(object.len(), 1);

        let mut scene = scene;
        scene.objects[0].move_offset = [50.0, 10.0];
        scene.objects[0].scale_multiplier = [2.0, 2.0];
        apply_dynamic_collision(&[binding], &scene, &mut solids, &mut hazards);
        assert!(solids
            .overlapping(SolidBox::from_level_center(100.0, 15.0, 1.0, 1.0))
            .is_empty());
        let moved = solids.overlapping(SolidBox::from_level_center(200.0, 35.0, 1.0, 1.0));
        assert_eq!(moved.len(), 1);

        scene.objects[0].active = false;
        apply_dynamic_collision(&[binding], &scene, &mut solids, &mut hazards);
        assert!(solids
            .overlapping(SolidBox::from_level_center(200.0, 35.0, 1.0, 1.0))
            .is_empty());
    }
    #[test]
    fn dynamic_negative_scale_matches_original_shape_specific_quirks() {
        let level = parse_level_data("kA6,0;1,1,2,100,3,15,57,7;");
        let mut scene = TriggerScene::from_level(&level);
        scene.objects[0].scale_multiplier = [-1.0, 1.0];
        let solid = DynamicCollisionBinding {
            ordinal: 0,
            shape: DynamicCollisionShape::Solid { breakable: false, ice: false },
            x: 100.0,
            level_y: 15.0,
            width: 30.0,
            height: 30.0,
        };
        let hazard = DynamicCollisionBinding {
            shape: DynamicCollisionShape::HazardRect,
            ..solid
        };
        let mut solids = CollisionList::default();
        let mut hazards = CollisionList::default();
        apply_dynamic_collision(&[solid, hazard], &scene, &mut solids, &mut hazards);
        assert!(solids
            .overlapping(SolidBox::from_level_center(100.0, 15.0, 1.0, 1.0))
            .is_empty());
        assert_eq!(
            hazards
                .overlapping(SolidBox::from_level_center(100.0, 15.0, 1.0, 1.0))
                .len(),
            1
        );
    }

    #[test]
    fn dynamic_quarter_rotation_transposes_rectangular_solid_dimensions() {
        let level = parse_level_data("kA6,0;1,1568,2,100,3,15,57,7;");
        let mut scene = TriggerScene::from_level(&level);
        scene.objects[0].rotation_offset = 90.0;
        let binding = DynamicCollisionBinding {
            ordinal: 0,
            shape: DynamicCollisionShape::Solid { breakable: false, ice: false },
            x: 100.0,
            level_y: 15.0,
            width: 62.0,
            height: 32.0,
        };
        let mut solids = CollisionList::default();
        let mut hazards = CollisionList::default();
        apply_dynamic_collision(&[binding], &scene, &mut solids, &mut hazards);
        let object = solids.overlapping(SolidBox::from_level_center(100.0, 15.0, 1.0, 1.0))[0];
        assert!((object.right - object.left - 32.0).abs() < 0.000_001);
        assert!((object.top - object.bottom - 62.0).abs() < 0.000_001);
    }

}
