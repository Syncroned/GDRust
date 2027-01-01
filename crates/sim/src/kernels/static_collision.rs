use crate::PlayerState;
use crate::world::{
    CollisionList, HazardObject, boxes_overlap, player_mode_inner_box_scaled,
    player_mode_outer_box_scaled,
};

// Shared first-pass rectangular collision model used by the player-object collision probes.
// A top contact is permissive at thin horizontal edges and is decided with the outer player
// rectangle plus the inner rectangle's bottom edge. Non-top inner-rectangle overlap is fatal
// in the oracle probes, including side and ceiling contact.

/// Remove breakable bricks contacted anywhere other than their support face.
///
/// Geometry Dash destroys the brick instead of killing the player on side or underside contact.
/// The visual destruction effect is renderer work; this mutates the physical collision world.
pub fn destroy_breakable_side_contacts(
    state: &PlayerState,
    solids: &mut CollisionList,
    mode: crate::GameMode,
) {
    if state.dead || solids.is_empty() {
        return;
    }
    let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, mode);
    let inner = player_mode_inner_box_scaled(state.x, state.y, state.scale, mode);
    let overlapping = solids.overlapping(inner);
    for solid in overlapping {
        if !solid.breakable || !boxes_overlap(inner, solid) {
            continue;
        }
        let support_contact = if state.upside_down {
            boxes_overlap(outer, solid) && inner.top <= solid.bottom
        } else {
            boxes_overlap(outer, solid) && inner.bottom >= solid.top
        };
        if !support_contact {
            solids.remove_object(solid);
        }
    }
}

pub fn collide_rectangular_objects(
    state: &mut PlayerState,
    solids: &CollisionList,
    hazards: &CollisionList<HazardObject>,
) -> bool {
    collide_rectangular_objects_for_mode(state, solids, hazards, crate::GameMode::Cube)
}

pub fn collide_rectangular_objects_for_mode(
    state: &mut PlayerState,
    solids: &CollisionList,
    hazards: &CollisionList<HazardObject>,
    mode: crate::GameMode,
) -> bool {
    collide_rectangular_objects_for_mode_impl(state, solids, hazards, mode, false)
}

pub fn collide_rectangular_objects_platformer(
    state: &mut PlayerState,
    solids: &CollisionList,
    hazards: &CollisionList<HazardObject>,
) -> bool {
    collide_rectangular_objects_for_mode_impl(state, solids, hazards, crate::GameMode::Cube, true)
}

fn collide_rectangular_objects_for_mode_impl(
    state: &mut PlayerState,
    solids: &CollisionList,
    hazards: &CollisionList<HazardObject>,
    mode: crate::GameMode,
    platformer_cube_support: bool,
) -> bool {
    if state.dead || (solids.is_empty() && hazards.is_empty()) {
        return false;
    }

    let outer = player_mode_outer_box_scaled(state.x, state.y, state.scale, mode);
    for hazard in hazards.overlapping(outer) {
        if hazard.intersects_player_outer(outer) {
            if std::env::var("GDRT_DEBUG_DEATH").is_ok() {
                eprintln!("DEATH by hazard {:?} at x{} y{} outer{:?}", hazard, state.x, state.y, outer);
            }
            state.dead = true;
            return false;
        }
    }

    let inner = player_mode_inner_box_scaled(state.x, state.y, state.scale, mode);
    // Platformer cube support uses a 25-unit-wide rectangle, narrower than the 30-unit
    // interaction box. This is observable when walking off platform edges in 2.2.
    let support_width = if platformer_cube_support && mode == crate::GameMode::Cube {
        25.0 * state.scale
    } else {
        (match mode {
            crate::GameMode::Wave => 10.0,
            crate::GameMode::Spider => 27.0,
            _ => 30.0,
        }) * state.scale
    };
    let support = crate::world::SolidBox::from_internal_center(
        state.x,
        state.y,
        support_width,
        30.0 * state.scale,
    );
    let mut landed = false;
    for solid in solids.overlapping(support) {
        if state.upside_down {
            // A rider already moving away from the surface (e.g. launched by a pad
            // this same tick) must not be re-snapped: the original only treats this
            // as ground contact while the player is moving toward the surface.
            if boxes_overlap(support, solid) && inner.top <= solid.bottom && state.velocity_y <= 0.0 {
                state.y = solid.bottom - 15.0 * state.scale;
                state.velocity_y = 0.0;
                state.on_ground = true;
                landed = true;
                break;
            }
        } else if boxes_overlap(support, solid) && inner.bottom >= solid.top && state.velocity_y <= 0.0 {
            state.y = solid.top + 15.0 * state.scale;
            state.velocity_y = 0.0;
            state.on_ground = true;
            landed = true;
            break;
        }
    }
    if landed {
        return true;
    }

    let inner = player_mode_inner_box_scaled(state.x, state.y, state.scale, mode);
    for solid in solids.overlapping(inner) {
        if boxes_overlap(inner, solid) && !solid.breakable {
            if std::env::var("GDRT_DEBUG_DEATH").is_ok() {
                eprintln!("DEATH by solid {:?} at x{} y{} inner{:?}", solid, state.x, state.y, inner);
            }
            state.dead = true;
            return false;
        }
    }
    false
}
