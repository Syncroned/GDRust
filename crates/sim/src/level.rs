use gd_level::LevelData;
use serde::{Deserialize, Serialize};

use crate::objectdb::object_hitbox;
use crate::world::{GravityPortal, JumpPad, JumpRing, PadKind, RingKind, SizePortal, SolidBox};
use crate::{GameMode, PlayerSpeed};

/// Static collision geometry extracted from a parsed level.
///
/// This first importer intentionally supports only unrotated `GameObjectType::Solid` rectangles.
/// Unsupported objects are counted rather than silently discarded, so parity reports can show
/// exactly which parts of a level are not yet modeled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StaticLevelCollision {
    pub solids: Vec<SolidBox>,
    pub hazards: Vec<SolidBox>,
    pub mode_portals: Vec<ModePortal>,
    pub speed_portals: Vec<SpeedPortal>,
    pub pads: Vec<JumpPad>,
    pub rings: Vec<JumpRing>,
    pub gravity_portals: Vec<GravityPortal>,
    pub size_portals: Vec<SizePortal>,
    pub dash_stops: Vec<SolidBox>,
    pub stats: StaticCollisionStats,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModePortal {
    pub collision: SolidBox,
    pub mode: GameMode,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedPortal {
    pub collision: SolidBox,
    pub speed: PlayerSpeed,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaticCollisionStats {
    pub object_count: usize,
    pub imported_solids: usize,
    pub imported_hazards: usize,
    pub imported_mode_portals: usize,
    pub imported_speed_portals: usize,
    pub imported_pads: usize,
    pub imported_rings: usize,
    pub imported_gravity_portals: usize,
    pub imported_size_portals: usize,
    pub imported_dash_stops: usize,
    pub arbitrary_angle_objects: usize,
    pub skipped_no_touch: usize,
    pub unsupported_objects: usize,
    pub unknown_objects: usize,
}

impl StaticLevelCollision {
    pub fn from_level(level: &LevelData) -> Self {
        let mut out = Self::default();
        out.stats.object_count = level.objects.len();
        for object in &level.objects {
            if object.get("121") == Some("1") {
                out.stats.skipped_no_touch += 1;
                continue;
            }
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
            let portal_mode = match hitbox.object_type {
                5 => Some(GameMode::Ship),
                6 => Some(GameMode::Cube),
                16 => Some(GameMode::Ball),
                19 => Some(GameMode::Ufo),
                26 => Some(GameMode::Wave),
                27 => Some(GameMode::Robot),
                33 => Some(GameMode::Spider),
                41 => Some(GameMode::Swing),
                _ => None,
            };
            let portal_speed = match id {
                200 => Some(PlayerSpeed::Slow),
                201 => Some(PlayerSpeed::Normal),
                202 => Some(PlayerSpeed::Fast),
                203 => Some(PlayerSpeed::Faster),
                1334 => Some(PlayerSpeed::Fastest),
                _ => None,
            };
            let pad_kind = match hitbox.object_type {
                8 => Some(PadKind::Yellow),
                9 => Some(PadKind::Pink),
                10 => Some(PadKind::Gravity),
                34 => Some(PadKind::Red),
                _ => None,
            };
            let ring_kind = match hitbox.object_type {
                11 => Some(RingKind::Yellow),
                12 => Some(RingKind::Pink),
                13 => Some(RingKind::Gravity),
                29 => Some(RingKind::Green),
                32 => Some(RingKind::Black),
                35 => Some(RingKind::Red),
                37 => Some(RingKind::Dash),
                38 => Some(RingKind::GravityDash),
                _ => None,
            };
            let gravity_inverse = match hitbox.object_type {
                3 => Some(true),
                4 => Some(false),
                _ => None,
            };
            let size_mini = match hitbox.object_type {
                17 => Some(false),
                18 => Some(true),
                _ => None,
            };
            let supported_type = hitbox.object_type == 0
                || hitbox.object_type == 2
                || portal_mode.is_some()
                || portal_speed.is_some()
                || pad_kind.is_some()
                || ring_kind.is_some()
                || gravity_inverse.is_some()
                || size_mini.is_some()
                || id == 1829;
            if !supported_type {
                out.stats.unsupported_objects += 1;
                continue;
            }
            let rotation = object
                .get("6")
                .and_then(|value| value.parse::<f64>().ok())
                .unwrap_or(0.0);
            let quarter_turns = (rotation / 90.0).round() as i64;
            let quarter_rotation = (rotation - quarter_turns as f64 * 90.0).abs() < 0.000_001;
            if !quarter_rotation {
                out.stats.arbitrary_angle_objects += 1;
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
            let (base_width, base_height) = if portal_mode.is_some() {
                (34.0, 86.0)
            } else {
                (hitbox.base_width, hitbox.base_height)
            };
            let mut width = base_width * hitbox.multiplier_x * scale_x.abs();
            let mut height = base_height * hitbox.multiplier_y * scale_y.abs();
            if quarter_turns.rem_euclid(2) == 1 {
                std::mem::swap(&mut width, &mut height);
            }
            let collision_box =
                SolidBox::from_level_center(f64::from(x), f64::from(level_y), width, height);
            if hitbox.object_type == 0 {
                out.solids.push(collision_box);
                out.stats.imported_solids += 1;
            } else if hitbox.object_type == 2 {
                out.hazards.push(collision_box);
                out.stats.imported_hazards += 1;
            } else if let Some(mode) = portal_mode {
                out.mode_portals.push(ModePortal {
                    collision: collision_box,
                    mode,
                });
                out.stats.imported_mode_portals += 1;
            } else if let Some(speed) = portal_speed {
                out.speed_portals.push(SpeedPortal {
                    collision: collision_box,
                    speed,
                });
                out.stats.imported_speed_portals += 1;
            } else if let Some(kind) = pad_kind {
                out.pads.push(JumpPad {
                    kind,
                    collision: collision_box,
                });
                out.stats.imported_pads += 1;
            } else if let Some(kind) = ring_kind {
                out.rings.push(JumpRing {
                    kind,
                    collision: collision_box,
                });
                out.stats.imported_rings += 1;
            } else if let Some(inverse) = gravity_inverse {
                out.gravity_portals.push(GravityPortal {
                    inverse,
                    collision: collision_box,
                });
                out.stats.imported_gravity_portals += 1;
            } else if let Some(mini) = size_mini {
                out.size_portals.push(SizePortal {
                    mini,
                    collision: collision_box,
                });
                out.stats.imported_size_portals += 1;
            } else if id == 1829 {
                out.dash_stops.push(collision_box);
                out.stats.imported_dash_stops += 1;
            }
        }
        out
    }
}
