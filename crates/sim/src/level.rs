use gd_level::LevelData;
use serde::{Deserialize, Serialize};

use crate::objectdb::object_hitbox;
use crate::ui::compute_ui_layout;
use crate::world::{
    CircularHazard, CollisionList, DashRingProperties, GravityPortal, HazardObject, JumpPad, JumpRing, PadKind,
    RingKind, SizePortal, SlopeObject, SolidBox, OrientedCollisionObject, ForceObject,
};
use crate::{GameMode, PlayerSpeed};

/// Static collision geometry extracted from a parsed level.
///
/// This first importer intentionally supports only unrotated `GameObjectType::Solid` rectangles.
/// Unsupported objects are counted rather than silently discarded, so parity reports can show
/// exactly which parts of a level are not yet modeled.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StaticLevelCollision {
    pub solids: CollisionList,
    pub hazards: CollisionList<HazardObject>,
    pub mode_portals: Vec<ModePortal>,
    pub speed_portals: Vec<SpeedPortal>,
    pub pads: Vec<JumpPad>,
    pub rings: Vec<JumpRing>,
    pub gravity_portals: Vec<GravityPortal>,
    pub size_portals: Vec<SizePortal>,
    pub slopes: CollisionList<SlopeObject>,
    pub spider_pads: CollisionList<OrientedCollisionObject>,
    pub spider_orbs: CollisionList<OrientedCollisionObject>,
    pub dash_stops: CollisionList,
    pub teleport_portals: Vec<TeleportPortal>,
    pub toggle_orbs: Vec<ToggleOrb>,
    pub collectibles: Vec<Collectible>,
    /// 2.2 checkpoint objects (id2063): physical respawn-point markers activated by overlap.
    pub checkpoints: Vec<SolidBox>,
    pub dual_portals: Vec<DualPortal>,
    pub mirror_portals: Vec<MirrorPortal>,
    pub force_objects: Vec<ForceObject>,
    pub dynamic_bindings: Vec<DynamicCollisionBinding>,
    pub stats: StaticCollisionStats,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModePortal {
    pub collision: SolidBox,
    pub mode: GameMode,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpeedPortal {
    /// Portal center x. The original runtime changes speed when the player crosses this x
    /// position rather than when the visual portal hitbox overlaps the player.
    pub x: f64,
    pub collision: SolidBox,
    pub speed: PlayerSpeed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DualPortal {
    pub collision: SolidBox,
    pub exit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MirrorPortal {
    pub collision: SolidBox,
    pub mirrored: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DynamicCollisionShape {
    Solid { breakable: bool, ice: bool },
    HazardRect,
    HazardCircle { radius: f64 },
    Slope,
    ModePortal(GameMode),
    SpeedPortal(PlayerSpeed),
    Pad(PadKind),
    Ring {
        kind: RingKind,
        rotation_degrees: f64,
        dash: DashRingProperties,
    },
    GravityPortal { inverse: bool, toggle: bool },
    SizePortal { mini: bool },
    SpiderPad { facing_down: bool },
    SpiderOrb { facing_down: bool },
    DashStop,
    ToggleOrb {
        target_group: i32,
        activate_group: bool,
    },
    TeleportPortal {
        target_x: Option<f64>,
        target_y: Option<f64>,
        target_group: i32,
        preserve_entry_offset: bool,
        keep_x: bool,
        keep_y: bool,
        gravity_mode: u8,
        smooth_camera_ease: bool,
        orb: bool,
    },
    ForceObject {
        radius: f64,
        rotation_degrees: f64,
        force: f64,
        min_force: f64,
        max_force: f64,
        relative: bool,
        use_range: bool,
        force_id: i32,
        flipped_vertical: bool,
    },
    Collectible { item_id: i32 },
    DualPortal { exit: bool },
    MirrorPortal { mirrored: bool },
}

/// Authored collision geometry for an object that belongs to a trigger group and can therefore
/// move, scale or be toggled at runtime. Positions are level-space center coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DynamicCollisionBinding {
    pub ordinal: usize,
    pub shape: DynamicCollisionShape,
    pub x: f64,
    pub level_y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToggleOrb {
    pub collision: SolidBox,
    pub target_group: i32,
    pub activate_group: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Collectible {
    pub collision: SolidBox,
    pub ordinal: usize,
    pub item_id: i32,
}


#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TeleportCommand {
    pub source_x: f64,
    pub source_y: f64,
    pub target_x: Option<f64>,
    pub target_y: Option<f64>,
    pub preserve_entry_offset: bool,
    pub keep_x: bool,
    pub keep_y: bool,
    pub gravity_mode: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TeleportPortal {
    pub collision: SolidBox,
    pub target_x: Option<f64>,
    pub target_y: Option<f64>,
    /// Exact target positions in internal engine coordinates for grouped multi-target portals.
    /// Empty for linked portals and portals without a target group.
    pub target_candidates: Vec<[f64; 2]>,
    pub preserve_entry_offset: bool,
    pub keep_x: bool,
    pub keep_y: bool,
    /// 0 preserves gravity, 1 forces normal, 2 forces inverted, 3 toggles it.
    pub gravity_mode: u8,
    pub smooth_camera_ease: bool,
    pub orb: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StaticCollisionStats {
    pub object_count: usize,
    pub imported_solids: usize,
    pub imported_collision_blocks: usize,
    pub imported_hazards: usize,
    pub imported_mode_portals: usize,
    pub imported_speed_portals: usize,
    pub imported_pads: usize,
    pub imported_rings: usize,
    pub imported_gravity_portals: usize,
    pub imported_size_portals: usize,
    pub imported_slopes: usize,
    pub imported_spider_pads: usize,
    pub imported_spider_orbs: usize,
    pub imported_dash_stops: usize,
    pub imported_teleport_portals: usize,
    pub imported_toggle_orbs: usize,
    pub imported_collectibles: usize,
    pub imported_checkpoints: usize,
    pub imported_dual_portals: usize,
    pub imported_mirror_portals: usize,
    pub arbitrary_angle_objects: usize,
    pub ui_objects: usize,
    pub skipped_no_touch: usize,
    pub unsupported_objects: usize,
    pub unknown_objects: usize,
}

fn object_has_groups(object: &gd_level::LevelObject) -> bool {
    ["57", "64", "67"]
        .iter()
        .filter_map(|key| object.get(key))
        .flat_map(|value| value.split('.'))
        .any(|part| part.trim().parse::<i32>().is_ok_and(|group| group != 0))
}

fn object_group_list_contains(value: Option<&str>, wanted: i32) -> bool {
    value.is_some_and(|text| {
        text.split('.')
            .any(|part| part.trim().parse::<i32>() == Ok(wanted))
    })
}

#[derive(Debug, Clone, PartialEq)]
struct ResolvedTeleportTarget {
    target_x: Option<f64>,
    target_y: Option<f64>,
    target_group: i32,
    target_candidates: Vec<[f64; 2]>,
    preserve_entry_offset: bool,
    keep_x: bool,
    keep_y: bool,
    gravity_mode: u8,
    smooth_camera_ease: bool,
}

fn teleport_target_properties(
    level: &LevelData,
    object: &gd_level::LevelObject,
    id: i32,
    level_y: f64,
) -> Option<ResolvedTeleportTarget> {
    let bool_property = |key: &str| object.get(key) == Some("1");
    let number_property = |key: &str| {
        object
            .get(key)
            .and_then(|value| value.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    let group_id = number_property("51") as i32;
    let has_group = |candidate: &gd_level::LevelObject, wanted: i32| {
        ["57", "64", "67"]
            .iter()
            .any(|key| object_group_list_contains(candidate.get(key), wanted))
    };
    let target_candidates = if group_id == 0 || id == 747 {
        Vec::new()
    } else {
        level
            .objects
            .iter()
            .filter(|candidate| candidate.ordinal != object.ordinal && has_group(candidate, group_id))
            .filter_map(|candidate| {
                Some([
                    f64::from(candidate.x()?),
                    f64::from(candidate.y()?) + 90.0,
                ])
            })
            .collect()
    };
    let own_y = level_y + 90.0;
    let (target_x, target_y) = if id == 747 || group_id == 0 {
        // Linked teleport portals synthesize their paired exit object when the original
        // level loader instantiates them. Its height derives only from property 54.
        (None, Some(own_y + number_property("54")))
    } else {
        (None, None)
    };
    (target_x.is_some() || target_y.is_some() || !target_candidates.is_empty()).then(|| {
        ResolvedTeleportTarget {
            target_x,
            target_y,
            target_group: group_id,
            target_candidates,
            preserve_entry_offset: bool_property("351"),
            keep_x: bool_property("352"),
            keep_y: bool_property("353"),
            gravity_mode: number_property("354") as u8,
            smooth_camera_ease: bool_property("55"),
        }
    })
}

impl StaticLevelCollision {
    pub fn from_level(level: &LevelData) -> Self {
        let mut out = Self::default();
        out.stats.object_count = level.objects.len();
        let ui_layout = compute_ui_layout(level);
        for object in &level.objects {
            if ui_layout.ordinals.contains(&object.ordinal) {
                out.stats.ui_objects += 1;
                continue;
            }
            if object.get("121") == Some("1") {
                out.stats.skipped_no_touch += 1;
                continue;
            }
            let Some(id) = object.id() else {
                out.stats.unknown_objects += 1;
                continue;
            };
            if id == 2063 {
                if let (Some(x), Some(level_y)) = (object.x(), object.y()) {
                    out.checkpoints.push(SolidBox::from_level_center(
                        f64::from(x),
                        f64::from(level_y),
                        30.0,
                        30.0,
                    ));
                    out.stats.imported_checkpoints += 1;
                }
                continue;
            }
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
                || hitbox.object_type == 21
                || hitbox.object_type == 39
                || hitbox.object_type == 2
                || portal_mode.is_some()
                || portal_speed.is_some()
                || pad_kind.is_some()
                || ring_kind.is_some()
                || gravity_inverse.is_some()
                || hitbox.object_type == 42
                || size_mini.is_some()
                || hitbox.object_type == 25
                || hitbox.object_type == 43
                || hitbox.object_type == 44
                || hitbox.object_type == 28
                || hitbox.object_type == 36
                || hitbox.object_type == 30
                || hitbox.object_type == 31
                || hitbox.object_type == 46
                || hitbox.object_type == 23
                || hitbox.object_type == 24
                || hitbox.object_type == 14
                || hitbox.object_type == 40
                || hitbox.object_type == 15
                || id == 1829
                || id == 2064;
            if !supported_type {
                out.stats.unsupported_objects += 1;
                continue;
            }
            let rotation = f64::from(object.rotation_degrees());
            let quarter_turns = (rotation / 90.0).round() as i64;
            let quarter_rotation = (rotation - quarter_turns as f64 * 90.0).abs() < 0.000_001;
            let rotation_normalized = rotation.rem_euclid(360.0);
            let facing_down = (90.0..270.0).contains(&rotation_normalized)
                != (object.get("5") == Some("1"));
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
            let (base_width, base_height) = (hitbox.base_width, hitbox.base_height);
            let mut width = base_width * hitbox.multiplier_x * scale_x.abs();
            let mut height = base_height * hitbox.multiplier_y * scale_y.abs();
            if quarter_rotation && quarter_turns.rem_euclid(2) == 1 {
                std::mem::swap(&mut width, &mut height);
            }
            let ice = object.get("137") == Some("1");
            let collision_box =
                SolidBox::from_level_center(f64::from(x), f64::from(level_y), width, height)
                    .with_breakable(hitbox.object_type == 21)
                    .with_ice(ice);
            let force_numeric = |key: &str| {
                object
                    .get(key)
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(0.0)
            };
            let dash_properties = DashRingProperties {
                speed: object
                    .get("586")
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(1.0),
                end_boost: object
                    .get("588")
                    .and_then(|value| value.parse::<f64>().ok())
                    .unwrap_or(1.0),
                max_duration: force_numeric("590"),
                allow_collide: object.get("587") == Some("1"),
                stop_slide: object.get("589") == Some("1"),
            };
            if hitbox.object_type == 40 && !object_has_groups(object) {
                out.force_objects.push(ForceObject {
                    collision: collision_box,
                    radius: if hitbox.radius != 0.0 {
                        hitbox.radius * scale_x.max(scale_y)
                    } else {
                        0.0
                    },
                    rotation_degrees: rotation,
                    force: force_numeric("149"),
                    min_force: force_numeric("526"),
                    max_force: force_numeric("527"),
                    relative: object.get("528") == Some("1"),
                    use_range: object.get("529") == Some("1"),
                    force_id: force_numeric("530") as i32,
                    flipped_vertical: object.get("5") == Some("1"),
                });
            }
            let dynamic_collision_shape = if hitbox.object_type == 40 {
                Some(DynamicCollisionShape::ForceObject {
                    radius: if hitbox.radius != 0.0 {
                        hitbox.radius
                    } else {
                        0.0
                    },
                    rotation_degrees: rotation,
                    force: force_numeric("149"),
                    min_force: force_numeric("526"),
                    max_force: force_numeric("527"),
                    relative: object.get("528") == Some("1"),
                    use_range: object.get("529") == Some("1"),
                    force_id: force_numeric("530") as i32,
                    flipped_vertical: object.get("5") == Some("1"),
                })
            } else if hitbox.object_type == 0
                || hitbox.object_type == 21
            {
                Some(DynamicCollisionShape::Solid {
                    breakable: hitbox.object_type == 21,
                    ice,
                })
            } else if hitbox.object_type == 2 {
                let maximum_scale = scale_x.max(scale_y);
                let radius = if hitbox.radius != 0.0 {
                    hitbox.radius * maximum_scale
                } else {
                    hitbox.radius_share * base_width * hitbox.multiplier_x * scale_x.abs()
                };
                if hitbox.radius != 0.0 && radius <= 0.0 {
                    None
                } else {
                    Some(if radius > 0.0 {
                        DynamicCollisionShape::HazardCircle { radius }
                    } else {
                        DynamicCollisionShape::HazardRect
                    })
                }
            } else if hitbox.object_type == 25 {
                Some(DynamicCollisionShape::Slope)
            } else if let Some(mode) = portal_mode {
                Some(DynamicCollisionShape::ModePortal(mode))
            } else if let Some(speed) = portal_speed {
                Some(DynamicCollisionShape::SpeedPortal(speed))
            } else if let Some(kind) = pad_kind {
                Some(DynamicCollisionShape::Pad(kind))
            } else if let Some(kind) = ring_kind {
                Some(DynamicCollisionShape::Ring {
                    kind,
                    rotation_degrees: rotation,
                    dash: dash_properties,
                })
            } else if hitbox.object_type == 42 {
                Some(DynamicCollisionShape::GravityPortal {
                    inverse: false,
                    toggle: true,
                })
            } else if let Some(inverse) = gravity_inverse {
                Some(DynamicCollisionShape::GravityPortal {
                    inverse,
                    toggle: false,
                })
            } else if let Some(mini) = size_mini {
                Some(DynamicCollisionShape::SizePortal { mini })
            } else if hitbox.object_type == 43 {
                Some(DynamicCollisionShape::SpiderOrb { facing_down })
            } else if hitbox.object_type == 44 {
                Some(DynamicCollisionShape::SpiderPad { facing_down })
            } else if hitbox.object_type == 14 || hitbox.object_type == 15 {
                Some(DynamicCollisionShape::MirrorPortal {
                    mirrored: hitbox.object_type == 14,
                })
            } else if hitbox.object_type == 23 || hitbox.object_type == 24 {
                Some(DynamicCollisionShape::DualPortal {
                    exit: hitbox.object_type == 24,
                })
            } else if hitbox.object_type == 30 || hitbox.object_type == 31 {
                Some(DynamicCollisionShape::Collectible {
                    item_id: if hitbox.object_type == 31 {
                        -1
                    } else {
                        object
                            .get("80")
                            .and_then(|value| value.parse::<i32>().ok())
                            .unwrap_or(0)
                    },
                })
            } else if hitbox.object_type == 28 || hitbox.object_type == 46 {
                teleport_target_properties(level, object, id, f64::from(level_y)).map(
                    |target| DynamicCollisionShape::TeleportPortal {
                        target_x: target.target_x,
                        target_y: target.target_y,
                        target_group: target.target_group,
                        preserve_entry_offset: target.preserve_entry_offset,
                        keep_x: target.keep_x,
                        keep_y: target.keep_y,
                        gravity_mode: target.gravity_mode,
                        smooth_camera_ease: target.smooth_camera_ease,
                        orb: hitbox.object_type == 46,
                    },
                )
            } else if hitbox.object_type == 36 {
                Some(DynamicCollisionShape::ToggleOrb {
                    target_group: object
                        .get("51")
                        .and_then(|value| value.parse::<i32>().ok())
                        .unwrap_or(0),
                    activate_group: object.get("56") == Some("1"),
                })
            } else if id == 1829 {
                Some(DynamicCollisionShape::DashStop)
            } else {
                None
            };
            let dynamic_collision = dynamic_collision_shape.is_some() && object_has_groups(object);
            if dynamic_collision {
                out.dynamic_bindings.push(DynamicCollisionBinding {
                    ordinal: object.ordinal,
                    shape: dynamic_collision_shape.unwrap(),
                    x: f64::from(x),
                    level_y: f64::from(level_y),
                    width,
                    height,
                });
            }
            if hitbox.object_type == 30 || hitbox.object_type == 31 {
                if !dynamic_collision {
                    out.collectibles.push(Collectible {
                        collision: collision_box,
                        ordinal: object.ordinal,
                        item_id: if hitbox.object_type == 31 {
                            -1
                        } else {
                            object
                                .get("80")
                                .and_then(|value| value.parse::<i32>().ok())
                                .unwrap_or(0)
                        },
                    });
                }
                out.stats.imported_collectibles += 1;
            } else if hitbox.object_type == 39 {
                out.stats.imported_collision_blocks += 1;
            } else if hitbox.object_type == 0 || hitbox.object_type == 21 {
                // Machine-oracle probes show the original rectangular solid collision grid
                // never intersects objects with either negative axis scale. Hazards still
                // use absolute dimensions; this sign-sensitive pass-through is a solid quirk.
                let negative_scale_passes_through = scale_x < 0.0 || scale_y < 0.0;
                if !dynamic_collision && !negative_scale_passes_through {
                    out.solids.push(collision_box);
                }
                out.stats.imported_solids += 1;
            } else if hitbox.object_type == 25 {
                let direction = crate::world::slope_direction(
                    rotation,
                    object.get("4") == Some("1"),
                    object.get("5") == Some("1"),
                );
                match direction {
                    // Vertical-response floor/ceiling orientations are active collision.
                    Some(0..=3) => {
                        if !dynamic_collision {
                            out.slopes.push(SlopeObject {
                                bounds: collision_box,
                                direction: direction.unwrap_or(0),
                            });
                        }
                        out.stats.imported_slopes += 1;
                    }
                    // Axis-swapped wall orientations (4-7) import as solid bounding boxes
                    // pending strip-port evidence: the triangle's bbox is strictly closer
                    // to the original wall response than no collision at all — hexagon-force
                    // builds climbable/descendable staircases from rot-90 pieces whose step
                    // union approximates the bbox union.
                    Some(4..=7) => {
                        if !dynamic_collision {
                            out.solids.push(collision_box);
                        }
                        out.stats.imported_solids += 1;
                    }
                    _ => {
                        out.stats.unsupported_objects += 1;
                    }
                }
            } else if hitbox.object_type == 2 {
                let maximum_scale = scale_x.max(scale_y);
                let radius = if hitbox.radius != 0.0 {
                    hitbox.radius * maximum_scale
                } else {
                    hitbox.radius_share * base_width * hitbox.multiplier_x * scale_x.abs()
                };
                if !dynamic_collision {
                    if radius > 0.0 {
                        out.hazards
                            .push(HazardObject::Circle(CircularHazard::from_level_center(
                                f64::from(x),
                                f64::from(level_y),
                                radius,
                            )));
                    } else if hitbox.radius == 0.0 {
                        out.hazards.push(HazardObject::Rect(collision_box));
                    }
                }
                out.stats.imported_hazards += 1;
            } else if let Some(mode) = portal_mode {
                if !dynamic_collision {
                    out.mode_portals.push(ModePortal {
                        collision: collision_box,
                        mode,
                    });
                }
                out.stats.imported_mode_portals += 1;
            } else if let Some(speed) = portal_speed {
                if !dynamic_collision {
                    out.speed_portals.push(SpeedPortal {
                        x: f64::from(x),
                        collision: collision_box,
                        speed,
                    });
                }
                out.stats.imported_speed_portals += 1;
            } else if let Some(kind) = pad_kind {
                if !dynamic_collision {
                    // The original activates pads on proximity, not hitbox overlap: the machine
                    // oracle fires a ground-resting pad for player bottoms up to ~32 units above
                    // the pad center (dead zone between 32 and 34). Inflate the activation rect
                    // upward for upright pads, downward for flipped ones.
                    let mut activation = collision_box;
                    if (rotation - 180.0).abs() < 45.0 {
                        activation.bottom -= 30.0;
                    } else {
                        activation.top += 30.0;
                    }
                    out.pads.push(JumpPad {
                        kind,
                        collision: activation,
                    });
                }
                out.stats.imported_pads += 1;
            } else if let Some(kind) = ring_kind {
                if !dynamic_collision {
                    out.rings.push(JumpRing {
                        kind,
                        collision: collision_box,
                        rotation_degrees: rotation,
                        dash: dash_properties,
                    });
                }
                out.stats.imported_rings += 1;
            } else if hitbox.object_type == 42 {
                if !dynamic_collision {
                    out.gravity_portals.push(GravityPortal {
                        inverse: false,
                        toggle: true,
                        collision: collision_box,
                    });
                }
                out.stats.imported_gravity_portals += 1;
            } else if let Some(inverse) = gravity_inverse {
                if !dynamic_collision {
                    out.gravity_portals.push(GravityPortal {
                        inverse,
                        toggle: false,
                        collision: collision_box,
                    });
                }
                out.stats.imported_gravity_portals += 1;
            } else if let Some(mini) = size_mini {
                if !dynamic_collision {
                    out.size_portals.push(SizePortal {
                        mini,
                        collision: collision_box,
                    });
                }
                out.stats.imported_size_portals += 1;
            } else if hitbox.object_type == 43 {
                if !dynamic_collision {
                    out.spider_orbs.push(OrientedCollisionObject {
                        collision: collision_box,
                        facing_down,
                    });
                }
                out.stats.imported_spider_orbs += 1;
            } else if hitbox.object_type == 44 {
                let center_x = (collision_box.left + collision_box.right) * 0.5;
                let center_y = (collision_box.bottom + collision_box.top) * 0.5;
                if !dynamic_collision {
                    out.spider_pads.push(OrientedCollisionObject {
                        collision: SolidBox::from_internal_center(center_x, center_y, width, height),
                        facing_down,
                    });
                }
                out.stats.imported_spider_pads += 1;
            } else if hitbox.object_type == 14 || hitbox.object_type == 15 {
                if !dynamic_collision {
                    out.mirror_portals.push(MirrorPortal {
                        collision: collision_box,
                        mirrored: hitbox.object_type == 14,
                    });
                }
                out.stats.imported_mirror_portals += 1;
            } else if hitbox.object_type == 23 || hitbox.object_type == 24 {
                if !dynamic_collision {
                    out.dual_portals.push(DualPortal {
                        collision: collision_box,
                        exit: hitbox.object_type == 24,
                    });
                }
                out.stats.imported_dual_portals += 1;
            } else if hitbox.object_type == 36 {
                if !dynamic_collision {
                    out.toggle_orbs.push(ToggleOrb {
                        collision: collision_box,
                        target_group: object
                            .get("51")
                            .and_then(|value| value.parse::<i32>().ok())
                            .unwrap_or(0),
                        activate_group: object.get("56") == Some("1"),
                    });
                }
                out.stats.imported_toggle_orbs += 1;
            } else if hitbox.object_type == 28 || hitbox.object_type == 46 {
                let Some(target) =
                    teleport_target_properties(level, object, id, f64::from(level_y))
                else {
                    out.stats.unsupported_objects += 1;
                    continue;
                };
                if !dynamic_collision {
                    out.teleport_portals.push(TeleportPortal {
                        collision: collision_box,
                        target_x: target.target_x,
                        target_y: target.target_y,
                        target_candidates: target.target_candidates.clone(),
                        preserve_entry_offset: target.preserve_entry_offset,
                        keep_x: target.keep_x,
                        keep_y: target.keep_y,
                        gravity_mode: target.gravity_mode,
                        smooth_camera_ease: target.smooth_camera_ease,
                        orb: hitbox.object_type == 46,
                    });
                }
                out.stats.imported_teleport_portals += 1;
            } else if id == 1829 {
                if !dynamic_collision {
                    out.dash_stops.push(collision_box);
                }
                out.stats.imported_dash_stops += 1;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::HazardObject;
    use gd_level::parse_level_data;

    #[test]
    fn imports_toggle_orb_target_properties() {
        let level = parse_level_data("kA6,0;1,1594,2,50,3,15,51,7,56,1;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_toggle_orbs, 1);
        assert_eq!(collision.toggle_orbs[0].target_group, 7);
        assert!(collision.toggle_orbs[0].activate_group);
    }

    #[test]
    fn imports_teleport_target_properties() {
        let level = parse_level_data("kS38,1;1,747,2,100,3,15,54,100,351,1,353,1,354,3;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_teleport_portals, 1);
        let portal = &collision.teleport_portals[0];
        assert_eq!(portal.target_x, None);
        assert_eq!(portal.target_y, Some(205.0));
        assert!(portal.preserve_entry_offset);
        assert!(portal.keep_y);
        assert_eq!(portal.gravity_mode, 3);
        assert!(!portal.orb);
    }

    #[test]
    fn resolves_grouped_teleport_targets() {
        let level = parse_level_data("kS38,1;1,2902,2,100,3,15,51,7;1,914,2,300,3,200,57,7;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_teleport_portals, 1);
        assert_eq!(collision.teleport_portals[0].target_candidates, vec![[300.0, 290.0]]);
    }

    #[test]
    fn imports_oracle_radius_hazards_as_circles() {
        // Saw object 98 imports the oracle-extracted collision radius 9.0 (object memory
        // +0x38c), not the obsolete radius-share fallback 12.0; the oracle death boundary
        // scan confirms 9.0 is the executable collision radius.
        let level = parse_level_data("kS38,1;1,98,2,200,3,15;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_hazards, 1);
        match collision.hazards[0] {
            HazardObject::Circle(circle) => {
                assert_eq!(circle.center_x, 200.0);
                assert_eq!(circle.center_y, 105.0);
                assert_eq!(circle.radius, 9.0);
            }
            HazardObject::Rect(_) => panic!("sawblade must import as a circular hazard"),
        }
    }

    #[test]
    fn imports_green_gravity_modulator_as_toggle_portal() {
        let level = parse_level_data("kS38,1;1,2926,2,45,3,15;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_gravity_portals, 1);
        assert!(collision.gravity_portals[0].toggle);
    }

    #[test]
    fn imports_spider_orbs() {
        let level = parse_level_data("kS38,1;1,3004,2,70,3,60;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_spider_orbs, 1);
        assert_eq!(
            collision.spider_orbs[0].collision.right - collision.spider_orbs[0].collision.left,
            36.0
        );
    }

    #[test]
    fn imports_spider_pads() {
        let level = parse_level_data("kS38,1;1,3005,2,100,3,15;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_spider_pads, 1);
        assert_eq!(
            collision.spider_pads[0].collision.right - collision.spider_pads[0].collision.left,
            30.0
        );
    }

    #[test]
    fn imports_breakable_bricks_as_solids() {
        let level = parse_level_data("kS38,1;1,143,2,178,3,30;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.solids.len(), 1);
        assert_eq!(collision.stats.unsupported_objects, 0);
    }


    #[test]
    fn collision_blocks_are_not_physical_solids() {
        let level = parse_level_data("kS38,1;1,1816,2,178,3,30;");
        let collision = StaticLevelCollision::from_level(&level);
        assert!(collision.solids.is_empty());
        assert_eq!(collision.stats.imported_collision_blocks, 1);
        assert_eq!(collision.stats.unsupported_objects, 0);
    }

    #[test]
    fn imports_dual_portals() {
        let level = parse_level_data("kS38,1;1,286,2,60,3,15;1,287,2,120,3,15;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_dual_portals, 2);
        assert!(!collision.dual_portals[0].exit);
        assert!(collision.dual_portals[1].exit);
        assert_eq!(collision.stats.unsupported_objects, 0);
    }


    #[test]
    fn imports_mirror_portals() {
        let level = parse_level_data("kS38,1;1,45,2,60,3,15;1,46,2,120,3,15;");
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.stats.imported_mirror_portals, 2);
        assert!(collision.mirror_portals[0].mirrored);
        assert!(!collision.mirror_portals[1].mirrored);
        assert_eq!(collision.stats.unsupported_objects, 0);
    }

    #[test]
    fn imports_spider_trigger_orientation() {
        let level = parse_level_data("kS38,1;1,3005,2,100,3,15,6,180;");
        let collision = StaticLevelCollision::from_level(&level);
        assert!(collision.spider_pads[0].facing_down);
    }

    #[test]
    fn quarter_rotated_nonuniform_ring_swaps_collision_axes() {
        let level = parse_level_data(
            "kS38,1;1,36,2,100,3,15,6,90,128,0.5,129,2;",
        );
        let collision = StaticLevelCollision::from_level(&level);
        let ring = collision.rings[0].collision;
        assert_eq!((ring.left, ring.right), (64.0, 136.0));
        assert_eq!((ring.bottom, ring.top), (96.0, 114.0));
    }

    #[test]
    fn imports_dash_ring_custom_properties() {
        let level = parse_level_data(
            "kS38,1;1,1704,2,100,3,15,6,45,586,1.5,588,0.8,590,2,587,1,589,1;",
        );
        let collision = StaticLevelCollision::from_level(&level);
        let ring = collision.rings[0];
        assert_eq!(ring.rotation_degrees, 45.0);
        assert_eq!(ring.dash.speed, 1.5);
        assert_eq!(ring.dash.end_boost, 0.8);
        assert_eq!(ring.dash.max_duration, 2.0);
        assert!(ring.dash.allow_collide);
        assert!(ring.dash.stop_slide);
    }

    #[test]
    fn imports_vertical_response_slopes_with_direction() {
        let level = parse_level_data(
            "kS38,1;1,289,2,100,3,15;1,289,2,200,3,15,6,90;1,289,2,300,3,15,6,180;1,289,2,400,3,15,4,1;",
        );
        let collision = StaticLevelCollision::from_level(&level);
        // Unrotated, 180-degree and flipped slopes import with their decompiled direction;
        // the 90-degree wall orientation imports as a solid bounding box pending strip-port
        // evidence (bbox is strictly closer than no collision).
        assert_eq!(collision.stats.imported_slopes, 3);
        assert_eq!(collision.slopes[0].bounds.left, 85.0);
        assert_eq!(collision.slopes[0].bounds.right, 115.0);
        assert_eq!(collision.slopes[0].direction, 0);
        assert_eq!(collision.slopes[1].direction, 3);
        assert_eq!(collision.slopes[2].direction, 2);
        assert_eq!(collision.stats.unsupported_objects, 0);
        assert_eq!(collision.solids.len(), 1);
    }

    #[test]
    fn imports_explicit_radius_hazards_as_circles() {
        let level = parse_level_data("kS38,1;1,88,2,200,3,15;");
        let collision = StaticLevelCollision::from_level(&level);
        assert!(matches!(collision.hazards[0], HazardObject::Circle(_)));
    }
    #[test]
    fn negative_scaled_rectangular_solids_pass_through() {
        let positive = StaticLevelCollision::from_level(&parse_level_data(
            "kS38,1;1,1568,2,60,3,15;",
        ));
        let negative_x = StaticLevelCollision::from_level(&parse_level_data(
            "kS38,1;1,1568,2,60,3,15,128,-1;",
        ));
        let negative_y = StaticLevelCollision::from_level(&parse_level_data(
            "kS38,1;1,1568,2,60,3,15,129,-1;",
        ));
        assert_eq!(positive.solids.len(), 1);
        assert!(negative_x.solids.is_empty());
        assert!(negative_y.solids.is_empty());
    }

    #[test]
    fn circular_hazard_radius_uses_signed_maximum_object_scale() {
        let negative_x = StaticLevelCollision::from_level(&parse_level_data(
            "kS38,1;1,88,2,60,3,45,128,-2;",
        ));
        let both_negative = StaticLevelCollision::from_level(&parse_level_data(
            "kS38,1;1,88,2,60,3,45,128,-1,129,-1;",
        ));
        let positive_two = StaticLevelCollision::from_level(&parse_level_data(
            "kS38,1;1,88,2,60,3,45,128,2;",
        ));
        let HazardObject::Circle(circle) = negative_x.hazards[0] else {
            panic!("expected circular hazard")
        };
        assert_eq!(circle.radius, 32.3);
        assert!(both_negative.hazards.is_empty());
        let HazardObject::Circle(scaled) = positive_two.hazards[0] else {
            panic!("expected circular hazard")
        };
        assert!((scaled.radius - 64.6).abs() < 0.000001);
    }

    #[test]
    fn ui_group_objects_are_removed_from_collision() {
        let level = parse_level_data(
            "kA6,0;1,1,2,300,3,200,57,7,34,1;1,1,2,260,3,200,57,8;1,3613,2,0,3,0,51,8,71,7;",
        );
        let collision = StaticLevelCollision::from_level(&level);
        assert!(collision.solids.is_empty());
        assert_eq!(collision.stats.ui_objects, 1);
    }

    #[test]
    fn imports_force_block_properties() {
        let level = parse_level_data(
            "kA6,0;1,2069,2,10,3,20,5,1,149,12.5,526,1,527,20,528,1,529,1,530,7;",
        );
        let collision = StaticLevelCollision::from_level(&level);
        assert_eq!(collision.force_objects.len(), 1);
        let force = collision.force_objects[0];
        assert_eq!(force.force, 12.5);
        assert_eq!(force.min_force, 1.0);
        assert_eq!(force.max_force, 20.0);
        assert!(force.relative);
        assert!(force.use_range);
        assert_eq!(force.force_id, 7);
        assert!(force.flipped_vertical);
        assert_eq!(force.radius, 0.0);
    }

}
