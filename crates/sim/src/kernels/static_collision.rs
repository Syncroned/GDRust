use crate::PlayerState;
use crate::world::{
    CollisionList, HazardObject, boxes_overlap, player_inner_box_scaled, player_outer_box_scaled,
};

/// Shared first-pass rectangular collision model used by the player-object collision probes.
///
/// A top contact is permissive at thin horizontal edges and is decided with the outer player
/// rectangle plus the inner rectangle's bottom edge. Non-top inner-rectangle overlap is fatal
/// in the oracle probes, including side and ceiling contact.
pub fn collide_rectangular_objects(
    state: &mut PlayerState,
    solids: &CollisionList,
    hazards: &CollisionList<HazardObject>,
) -> bool {
    if state.dead || (solids.is_empty() && hazards.is_empty()) {
        return false;
    }

    let outer = player_outer_box_scaled(state.x, state.y, state.scale);
    for hazard in hazards.overlapping(outer) {
        if hazard.intersects_player_outer(outer) {
            state.dead = true;
            return false;
        }
    }

    let inner = player_inner_box_scaled(state.x, state.y, state.scale);
    let mut landed = false;
    for solid in solids.overlapping(outer) {
        if state.upside_down {
            if boxes_overlap(outer, solid) && inner.top <= solid.bottom {
                state.y = solid.bottom - 15.0 * state.scale;
                state.velocity_y = 0.0;
                state.on_ground = true;
                landed = true;
                break;
            }
        } else if boxes_overlap(outer, solid) && inner.bottom >= solid.top {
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

    let inner = player_inner_box_scaled(state.x, state.y, state.scale);
    for solid in solids.overlapping(inner) {
        if boxes_overlap(inner, solid) {
            state.dead = true;
            return false;
        }
    }
    false
}
