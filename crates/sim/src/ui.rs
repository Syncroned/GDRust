use std::collections::{HashMap, HashSet};

use gd_level::{LevelData, LevelObject};

pub const UI_REFERENCE_WIDTH: f32 = 569.6;
pub const UI_REFERENCE_HEIGHT: f32 = 320.0;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct UiLayout {
    /// Screen-space centers in the canonical 569.6x320 cocos coordinate space, origin bottom-left.
    pub positions: HashMap<usize, [f32; 2]>,
    pub ordinals: HashSet<usize>,
}

fn object_groups(object: &LevelObject) -> Vec<i32> {
    let mut out = Vec::new();
    for key in ["57", "64", "67"] {
        if let Some(value) = object.get(key) {
            out.extend(
                value
                    .split('.')
                    .filter_map(|part| part.trim().parse::<i32>().ok()),
            );
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn int_property(object: &LevelObject, key: &str) -> i32 {
    object
        .get(key)
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0)
}

fn position(object: &LevelObject) -> Option<[f32; 2]> {
    Some([object.x()?, object.y()? + 90.0])
}

fn anchored_position(
    object_position: [f32; 2],
    reference_position: [f32; 2],
    x_reference: i32,
    y_reference: i32,
    scale_x: bool,
    scale_y: bool,
) -> [f32; 2] {
    let half_width = UI_REFERENCE_WIDTH * 0.5;
    let half_height = UI_REFERENCE_HEIGHT * 0.5;
    let width_scale = UI_REFERENCE_WIDTH / 480.0;
    let height_scale = UI_REFERENCE_HEIGHT / 320.0;

    let mut x_reference = x_reference;
    if x_reference <= 1 {
        x_reference = if object_position[0] >= reference_position[0] {
            4
        } else {
            3
        };
    }
    let x = match x_reference {
        2 => {
            let mut delta = object_position[0] - reference_position[0];
            if scale_x {
                delta *= width_scale;
            }
            half_width + delta
        }
        3 => {
            let mut x = object_position[0] - (reference_position[0] - 240.0);
            if scale_x {
                x *= width_scale;
            }
            x
        }
        4 => {
            let mut x = object_position[0] - (reference_position[0] + 240.0);
            if scale_x {
                x *= width_scale;
            }
            UI_REFERENCE_WIDTH + x
        }
        _ => object_position[0],
    };

    let mut y_reference = y_reference;
    if y_reference == 5 || y_reference == 0 {
        y_reference = if object_position[1] >= reference_position[1] {
            8
        } else {
            7
        };
    }
    let y = match y_reference {
        6 => {
            let mut delta = object_position[1] - reference_position[1];
            if scale_y {
                delta *= height_scale;
            }
            half_height + delta
        }
        7 => {
            let mut y = object_position[1] - (reference_position[1] - 160.0);
            if scale_y {
                y *= height_scale;
            }
            y
        }
        8 => {
            let mut y = object_position[1] - (reference_position[1] + 160.0);
            if scale_y {
                y *= height_scale;
            }
            UI_REFERENCE_HEIGHT + y
        }
        _ => object_position[1],
    };
    [x, y]
}

/// Reconstruct the 2.2 `UISettingsGameObject` startup layout pass.
///
/// Target group 51 contains the UI objects. Target group 71 supplies the reference/main object.
/// Keys 385/386 select center/edge anchoring; keys 387/388 scale the resulting offset with the
/// screen size. When a group parent exists the original anchors only that parent and applies the
/// resulting delta to the rest of the group.
pub fn compute_ui_layout(level: &LevelData) -> UiLayout {
    let mut out = UiLayout::default();
    for settings in level
        .objects
        .iter()
        .filter(|object| object.id() == Some(3613))
    {
        let target_group = int_property(settings, "51");
        let reference_group = int_property(settings, "71");
        if target_group <= 0 || reference_group <= 0 {
            continue;
        }
        let mut reference_candidates: Vec<&LevelObject> = level
            .objects
            .iter()
            .filter(|object| object_groups(object).contains(&reference_group))
            .collect();
        reference_candidates.sort_by_key(|object| object.ordinal);
        let reference = reference_candidates
            .iter()
            .copied()
            .find(|object| object.get("34") == Some("1"))
            .or_else(|| reference_candidates.first().copied());
        let Some(reference_position) = reference.and_then(position) else {
            continue;
        };

        let x_reference = int_property(settings, "385");
        let y_reference = int_property(settings, "386");
        let scale_x = settings.get("387") == Some("1");
        let scale_y = settings.get("388") == Some("1");
        let mut targets: Vec<&LevelObject> = level
            .objects
            .iter()
            .filter(|object| object_groups(object).contains(&target_group))
            .collect();
        targets.sort_by_key(|object| object.ordinal);
        let parent = targets
            .iter()
            .copied()
            .find(|object| object.get("34") == Some("1"));
        let anchor = |object: &LevelObject| {
            position(object).map(|object_position| {
                anchored_position(
                    object_position,
                    reference_position,
                    x_reference,
                    y_reference,
                    scale_x,
                    scale_y,
                )
            })
        };

        if let Some(parent) = parent {
            let Some(parent_position) = position(parent) else {
                continue;
            };
            let Some(parent_screen) = anchor(parent) else {
                continue;
            };
            let delta = [
                parent_screen[0] - parent_position[0],
                parent_screen[1] - parent_position[1],
            ];
            for object in targets {
                if let Some(object_position) = position(object) {
                    let screen = if object.ordinal == parent.ordinal {
                        parent_screen
                    } else {
                        [object_position[0] + delta[0], object_position[1] + delta[1]]
                    };
                    out.positions.insert(object.ordinal, screen);
                    out.ordinals.insert(object.ordinal);
                }
            }
        } else {
            for object in targets {
                if let Some(screen) = anchor(object) {
                    out.positions.insert(object.ordinal, screen);
                    out.ordinals.insert(object.ordinal);
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use gd_level::parse_level_data;

    use super::*;

    #[test]
    fn ui_settings_anchor_objects_to_reference_screen_edges() {
        let level = parse_level_data(
            "kA6,0;1,1,2,300,3,200,57,7,34,1;1,1,2,260,3,200,57,8;1,1,2,340,3,200,57,8;1,3613,2,0,3,0,51,8,71,7;",
        );
        let layout = compute_ui_layout(&level);
        assert_eq!(layout.positions.len(), 2);
        assert_eq!(layout.positions[&1], [200.0, 160.0]);
        assert!((layout.positions[&2][0] - 369.6).abs() < 0.0001);
        assert_eq!(layout.positions[&2][1], 160.0);
    }

    #[test]
    fn ui_settings_center_reference_and_group_parent_delta() {
        let level = parse_level_data(
            "kA6,0;1,1,2,300,3,200,57,7,34,1;1,1,2,280,3,200,57,8,34,1;1,1,2,300,3,210,57,8;1,3613,2,0,3,0,51,8,71,7,385,2,386,6;",
        );
        let layout = compute_ui_layout(&level);
        assert_eq!(layout.positions[&1], [569.6 / 2.0 - 20.0, 160.0]);
        assert_eq!(layout.positions[&2], [569.6 / 2.0, 170.0]);
    }
}
