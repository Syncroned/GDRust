use crate::level::{DynamicCollisionBinding, DynamicCollisionShape};
use crate::triggers::TriggerScene;
use crate::world::{CircularHazard, CollisionList, HazardObject, SolidBox};

/// Resolve a binding against the current trigger scene.
///
/// Returns the level-space transformed center and dynamic scale. Inactive or missing objects
/// return `None`.
pub fn transformed_binding(
    binding: &DynamicCollisionBinding,
    scene: &TriggerScene,
) -> Option<([f64; 2], [f64; 2])> {
    let object = scene
        .objects
        .iter()
        .find(|object| object.ordinal == binding.ordinal)?;
    if !object.active {
        return None;
    }
    Some((
        object.transformed_position(),
        [
            (object.scale_multiplier[0] * object.area_scale[0]).abs(),
            (object.scale_multiplier[1] * object.area_scale[1]).abs(),
        ],
    ))
}

pub fn dynamic_box(
    binding: &DynamicCollisionBinding,
    scene: &TriggerScene,
) -> Option<SolidBox> {
    let ([x, level_y], [scale_x, scale_y]) = transformed_binding(binding, scene)?;
    Some(SolidBox::from_level_center(
        x,
        level_y,
        binding.width * scale_x,
        binding.height * scale_y,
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
    solids.clear_dynamic();
    hazards.clear_dynamic();
    for binding in bindings {
        let Some(([x, level_y], [scale_x, scale_y])) = transformed_binding(binding, scene) else {
            continue;
        };
        match binding.shape {
            DynamicCollisionShape::Solid { breakable } => solids.push_dynamic(
                SolidBox::from_level_center(
                    x,
                    level_y,
                    binding.width * scale_x,
                    binding.height * scale_y,
                )
                .with_breakable(breakable),
            ),
            DynamicCollisionShape::HazardRect => {
                hazards.push_dynamic(HazardObject::Rect(SolidBox::from_level_center(
                    x,
                    level_y,
                    binding.width * scale_x,
                    binding.height * scale_y,
                )));
            }
            DynamicCollisionShape::HazardCircle { radius } => {
                hazards.push_dynamic(HazardObject::Circle(CircularHazard::from_level_center(
                    x,
                    level_y,
                    radius * scale_x.max(scale_y),
                )));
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
            shape: DynamicCollisionShape::Solid { breakable: false },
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
}
