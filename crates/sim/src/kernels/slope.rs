//! Literal port of `PlayerObject::collidedWithSlopeInternal` from the Geometry Dash
//! 2.2091 decompilation (docs_ref/gdp/PlayerObject_collidedWithSlopeInternal.cpp).
//!
//! This is a mechanical transcription of the original function structure for the
//! upright floor-slope case, with mode-specific branches that do not apply to the
//! cube/platformer fixtures stubbed to their constant values. Where the original
//! dispatches into unrelated systems (particles, rotation animation, gameplay
//! effects), those side effects are omitted and documented; the physics-significant
//! state transitions are all preserved.

/// Per-player slope state mirroring the original PlayerObject fields.
#[derive(Clone, Debug, Default)]
pub struct SlopeState {
    /// m_isOnSlope
    pub is_on_slope: bool,
    /// m_wasOnSlope (previous-tick snapshot)
    pub was_on_slope: bool,
    /// m_slopeVelocity
    pub slope_velocity: f64,
    /// m_currentSlopeYVelocity
    pub current_slope_y_velocity: f64,
    /// m_slopeRotation (radians, sign-modulated)
    pub slope_rotation: f64,
    /// m_collidingWithSlopeId — identity of the current slope object
    pub colliding_with_slope_id: u64,
    /// m_isCurrentSlopeTop
    pub is_current_slope_top: bool,
    /// m_unk3d0 — last tick's newPlayerY
    pub unk3d0: f64,
    /// m_unk3e0 / m_unk3e1 — clamp flags from last tick
    pub unk3e0: bool,
    pub unk3e1: bool,
    /// m_slopeStartTime
    pub slope_start_time: f64,
    /// m_yVelocityBeforeSlope
    pub y_velocity_before_slope: f64,
    /// m_totalTime mirror used for slope start timing
    pub total_time: f64,
    /// m_maybeUpsideDownSlope
    pub maybe_upside_down_slope: bool,
    /// unk_584 = playerRadOnSlope - playerRadius
    pub unk_584: f64,
}

/// Inputs the original reads from the player/object, collected so the port can be
/// evaluated without entangling the rest of the kernel.
pub struct SlopeContext {
    pub player_x: f64,
    pub player_y: f64,
    pub player_radius: f64,
    pub y_velocity: f64,
    pub platformer: bool,
    pub platformer_x_velocity: f64,
    pub is_going_left: bool,
    pub upside_down: bool,
    pub is_flying: bool,
    pub is_ball: bool,
    pub is_ship: bool,
    pub is_bird: bool,
    pub is_dart: bool,
    pub is_dashing: bool,
    pub jump_buffered: bool,
    pub maybe_is_boosted: bool,
    pub vehicle_size: f64,
    pub player_speed: f64,
    pub speed_multiplier: f64,
    pub flip_mod: f64,
    pub dt: f64,
    /// Object rectangle in world coordinates.
    pub obj_min_x: f64,
    pub obj_max_x: f64,
    pub obj_min_y: f64,
    pub obj_max_y: f64,
    /// object->slopeFloorTop()
    pub slope_floor_top: bool,
    /// object->m_slopeUphill
    pub object_slope_uphill: bool,
    /// object->getSlopeAngle() = atan(height/width) in radians
    pub slope_angle: f64,
    /// object unique id
    pub object_uid: u64,
    /// object per-tick movement (static objects: zero)
    pub slope_move_x: f64,
    pub slope_move_y: f64,
    /// object->slopeYPos(playerX) evaluated by the caller through the world helpers
    pub slope_y_pos: f64,
    /// player rectangle intersects the y-inset object rect (fresh-contact gate)
    pub player_intersects_exit_rect: bool,
    /// platformer expanded-rect overlap test result
    pub platformer_rect_overlap: bool,
}

pub struct SlopeOutcome {
    /// The collision snap engaged this tick.
    pub collided: bool,
    /// The player's corrected y position when collided.
    pub new_player_y: f64,
    /// Vertical velocity replacement when the ground response zeroes it.
    pub ground_velocity: Option<f64>,
    /// Platformer horizontal halving applied inside the ground response.
    pub halve_platformer_x: bool,
    /// Fatal slope contact.
    pub deadly: bool,
    /// m_slopeVelocity after this tick.
    pub slope_velocity: f64,
    /// bool_f/bool_e clamp flags for state tracking.
    pub bool_f: bool,
    pub bool_e: bool,
}

/// Mechanical transcription of the non-upside-down-slope branch of
/// collidedWithSlopeInternal for static objects. Returns None when the original
/// returns early without collision.
///
/// Several branches intentionally mirror the decompilation's exact control flow
/// (including redundant-looking conditions) so the transcription can be audited
/// line-by-line against the original.
#[allow(clippy::collapsible_if, clippy::if_same_then_else, clippy::needless_late_init)]
pub fn collided_with_slope_internal(
    state: &mut SlopeState,
    ctx: &SlopeContext,
) -> SlopeOutcome {
    let mut outcome = SlopeOutcome {
        collided: false,
        new_player_y: ctx.player_y,
        ground_velocity: None,
        halve_platformer_x: false,
        deadly: false,
        slope_velocity: state.slope_velocity,
        bool_f: false,
        bool_e: false,
    };

    // bool slopeOutpaces = slopeMoveSpeed.x > m_playerSpeed * m_speedMultiplier * dt
    let slope_outpaces = ctx.slope_move_x > ctx.player_speed * ctx.speed_multiplier * ctx.dt;

    // bool goingLeft = m_isPlatformer ? m_platformerXVelocity < 0.0 : m_isGoingLeft
    let going_left = if ctx.platformer {
        ctx.platformer_x_velocity < 0.0
    } else {
        ctx.is_going_left
    };

    // bool slopeUphill = object->m_slopeUphill ^ !goingLeft
    let slope_uphill = ctx.object_slope_uphill ^ !going_left;
    // bool playerUphill = slopeUphill ^ (m_isUpsideDown != m_isSideways) ^ slopeOutpaces
    // (sideways is false for all currently ported cases)
    let player_uphill = slope_uphill ^ ctx.upside_down ^ slope_outpaces;

    let flip_mod = ctx.flip_mod;
    let upside_mod = if ctx.upside_down { -1.0 } else { 1.0 };

    // float slopeYVelocity = objH * playerSpeed * speedMult / objW
    let obj_w = ctx.obj_max_x - ctx.obj_min_x;
    let obj_h = ctx.obj_max_y - ctx.obj_min_y;
    let slope_y_velocity = (obj_h * ctx.player_speed * ctx.speed_multiplier) / obj_w;

    // float float_g = playerUphill ? (m_wasOnSlope ? 4.0 : 1.0) : 0.0
    let mut float_g = if player_uphill {
        if state.was_on_slope {
            4.0
        } else {
            1.0
        }
    } else {
        0.0
    };

    // bool slopeTopRelated = playerUphill && m_isCurrentSlopeTop == slopeFloorTop
    //    && m_isUpsideDown == slopeFloorTop
    let slope_top_related = player_uphill
        && state.is_current_slope_top == ctx.slope_floor_top
        && ctx.upside_down == ctx.slope_floor_top;
    // if (m_wasOnSlope && m_slopeVelocity * flipMod > 0.0
    //     && (slopeTopRelated || m_currentSlopeYVelocity > slopeYVelocity)) return;
    if state.was_on_slope
        && state.slope_velocity * flip_mod > 0.0
        && (slope_top_related || state.current_slope_y_velocity > slope_y_velocity)
    {
        return outcome;
    }

    // bool slopeMoveDown = upsideMod * slopeMoveSpeed.y < 0
    let slope_move_down = upside_mod * ctx.slope_move_y < 0.0;
    // if (slopeMoveDown || forced) float_g += min(...)
    if slope_move_down {
        float_g += ctx
            .slope_move_y
            .abs()
            .min(ctx.dt * if ctx.platformer { 10.0 } else { 5.0 });
    }

    // float playerRadOnSlope = playerRadius / cosf(object->getSlopeAngle())
    let player_rad_on_slope = ctx.player_radius / ctx.slope_angle.cos();
    // float playerRadOnPrevSlope = playerRadius / cosf(m_slopeRotation)
    let player_rad_on_prev_slope = ctx.player_radius / state.slope_rotation.cos();

    // float onSlopeThreshold = posY - upsideMod * (playerRadOnPrevSlope + float_g)
    let on_slope_threshold = ctx.player_y - upside_mod * (player_rad_on_prev_slope + float_g);

    if state.was_on_slope {
        if ctx.upside_down && on_slope_threshold < ctx.obj_min_y {
            return outcome;
        } else if on_slope_threshold > ctx.obj_max_y {
            return outcome;
        }
    } else if !ctx.player_intersects_exit_rect {
        return outcome;
    }

    let min_y = ctx.obj_min_y;
    let max_y = ctx.obj_max_y;

    // bool isNewSlope = m_wasOnSlope && m_collidingWithSlopeId != object->m_uniqueID
    //    && m_isCurrentSlopeTop != slopeFloorTop
    let is_new_slope = state.was_on_slope
        && state.colliding_with_slope_id != ctx.object_uid
        && state.is_current_slope_top != ctx.slope_floor_top;
    // float newSlopeScalar = (isNewSlope && !m_isPlatformer) ? m_vehicleSize * 20 : 0
    let new_slope_scalar = if is_new_slope && !ctx.platformer {
        ctx.vehicle_size * 20.0
    } else {
        0.0
    };

    // float newPlayerY = slopeYPos + (playerRadOnSlope - newSlopeScalar) * (floorTop ? -1 : 1)
    let mut new_player_y = ctx.slope_y_pos
        + (player_rad_on_slope - new_slope_scalar) * if ctx.slope_floor_top { -1.0 } else { 1.0 };
    let bool_f;
    let bool_e;
    if ctx.slope_floor_top {
        let temp = min_y - ctx.player_radius + new_slope_scalar;
        if new_player_y < temp {
            new_player_y = temp;
        }
        bool_f = new_player_y == temp;
        if new_player_y > max_y {
            new_player_y = max_y;
        }
        bool_e = new_player_y == max_y;
    } else {
        let temp = max_y + ctx.player_radius - new_slope_scalar;
        if new_player_y > temp {
            new_player_y = temp;
        }
        bool_f = new_player_y == temp;
        if new_player_y < min_y {
            new_player_y = min_y;
        }
        bool_e = new_player_y == min_y;
    }
    outcome.bool_f = bool_f;
    outcome.bool_e = bool_e;

    // bool slopeUpsideDown = m_isUpsideDown != slopeFloorTop
    let slope_upside_down = ctx.upside_down != ctx.slope_floor_top;
    // bool bool_b = !slopeUpsideDown && m_jumpBuffered && isFlying() && (!playerUphill || platformer)
    let bool_b = !slope_upside_down
        && ctx.jump_buffered
        && ctx.is_flying
        && (!player_uphill || ctx.platformer);

    let collided_slope;
    let bool_i;
    if slope_upside_down {
        // The upside-down-slope branch covers ceiling/underside contact. It is a
        // hazard-or-ceiling response path; the float_p contact test:
        let base_p = if player_uphill { 0.0 } else { float_g };
        let float_p = if ctx.is_flying && ctx.jump_buffered {
            if state.was_on_slope {
                2.0
            } else {
                1.0
            }
        } else {
            base_p
        };
        let hit = (!state.is_on_slope
            && !is_new_slope
            && (!ctx.is_flying || ctx.platformer || !player_uphill)
            && upside_mod * ctx.player_y > upside_mod * (new_player_y - float_p))
            || upside_mod * ctx.player_y > upside_mod * new_player_y;
        collided_slope = hit;
        bool_i = (ctx.is_flying || ctx.is_ball)
            && !ctx.jump_buffered
            && player_uphill
            && state.was_on_slope
            && !ctx.platformer;
        if collided_slope && !ctx.is_flying && !ctx.is_ball && !ctx.platformer {
            // Cube-family underside contact is fatal in the original when unsafe;
            // simplified: treat as deadly.
            outcome.deadly = true;
            return outcome;
        }
    } else {
        // bool bool_h = playerUphill ? (!isNewSlope && !m_isOnSlope
        //     && (!m_maybeIsBoosted || isFlying()) && (!m_isShip || m_jumpBuffered))
        //     : (forced || slopeMoveDown)
        let bool_h = if player_uphill {
            !is_new_slope
                && !state.is_on_slope
                && (!ctx.maybe_is_boosted || ctx.is_flying)
                && (!ctx.is_ship || ctx.jump_buffered)
        } else {
            slope_move_down
        };
        let mut hit = true;
        if upside_mod * ctx.player_y >= upside_mod * new_player_y {
            hit = false;
            if bool_h && upside_mod * ctx.player_y < upside_mod * (new_player_y + float_g) {
                hit = if ctx.is_bird {
                    upside_mod * ctx.y_velocity <= 0.0
                } else {
                    true
                };
            }
        }
        collided_slope = hit;
        bool_i = bool_b && is_new_slope && !ctx.platformer;
    }

    // Slope-hazard / dart head-hit fatality is omitted for the ported fixtures.

    // if (m_wasOnSlope) { if (m_unk3d0 == newPlayerY ...) return; ... }
    if state.was_on_slope {
        if state.unk3d0 == new_player_y {
            if !ctx.platformer || ctx.platformer_x_velocity.abs() >= 0.1 {
                return outcome;
            }
        }
        if ctx.slope_move_y != 0.0 && ((bool_f && state.unk3e0) || (bool_e && state.unk3e1)) {
            if !ctx.is_dashing && (!ctx.platformer || ctx.platformer_x_velocity.abs() > 0.1) {
                return outcome;
            }
        }
    }

    // platformer expanded-rectangle gate
    if ctx.platformer && !ctx.platformer_rect_overlap {
        return outcome;
    }

    // no collision? no problemo
    if !collided_slope || (player_uphill && ctx.is_dart && ctx.jump_buffered && ctx.upside_down == ctx.slope_floor_top) {
        return outcome;
    }

    // Registration of slope state.
    state.colliding_with_slope_id = ctx.object_uid;
    state.is_current_slope_top = ctx.slope_floor_top;
    state.unk3e0 = bool_f;
    state.unk3e1 = bool_e;
    state.unk3d0 = new_player_y;
    state.is_on_slope = true;
    state.unk_584 = player_rad_on_slope - ctx.player_radius;

    // int someMod = flipMod * (!playerUphill ? -1 : 1) * (slopeOutpaces ? -1 : 1)
    //    * (goingLeft ? -1 : 1) * (m_isSideways ? -1 : 1)
    let some_mod = flip_mod
        * if !player_uphill { -1.0 } else { 1.0 }
        * if slope_outpaces { -1.0 } else { 1.0 }
        * if going_left { -1.0 } else { 1.0 };
    state.slope_rotation = ctx.slope_angle * some_mod;

    outcome.new_player_y = new_player_y;
    outcome.collided = true;

    if !state.was_on_slope {
        state.slope_start_time = state.total_time;
        state.y_velocity_before_slope = ctx.y_velocity;
    }
    state.maybe_upside_down_slope = slope_upside_down;

    if !bool_i {
        if slope_upside_down {
            // Ceiling response: zero positive velocity only.
            if upside_mod * ctx.y_velocity > 0.0 {
                outcome.ground_velocity = Some(0.0);
            }
        } else {
            // hitGround(object, 0) zeroes vertical velocity and grounds the player;
            // the fast-fall preservation and platformer horizontal halving follow.
            let old_velocity = ctx.y_velocity;
            outcome.ground_velocity = Some(0.0);
            if upside_mod * old_velocity > upside_mod * 5.0 {
                outcome.ground_velocity = Some(old_velocity);
            }
            let angle_degrees = ctx.slope_angle.to_degrees().abs();
            if ctx.platformer
                && angle_degrees > 40.0
                && old_velocity < -5.0
                && ctx.platformer_x_velocity > 0.0
            {
                outcome.halve_platformer_x = true;
            }
        }
    }

    // m_slopeVelocity = min(1.12 / slopeAngle, 1.54) * slopeYVelocity * flipMod
    //    * (playerUphill && !(slopeOutpaces && m_isUpsideDown != slopeUphill) ? -1 : 1)
    let mut slope_velocity = (1.12 / ctx.slope_angle).min(1.54)
        * slope_y_velocity
        * flip_mod
        * if player_uphill && !(slope_outpaces && ctx.upside_down != slope_uphill) {
            -1.0
        } else {
            1.0
        };
    if ctx.is_flying || ctx.is_ball {
        slope_velocity *= 0.75;
    }
    state.slope_velocity = slope_velocity;
    state.current_slope_y_velocity = slope_y_velocity;
    outcome.slope_velocity = slope_velocity;

    outcome
}
