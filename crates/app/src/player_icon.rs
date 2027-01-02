use gd_render::assets::SpriteLibrary;
use gd_render::sprites::SpriteInstance;
use gd_sim::{GameMode, PlayerState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum IconTint {
    Primary,
    Secondary,
    White,
}

const CUBE_PARTS: &[(&str, IconTint)] = &[
    ("player_01_001.png", IconTint::Primary),
    ("player_01_2_001.png", IconTint::Secondary),
    ("player_01_extra_001.png", IconTint::White),
];
const SHIP_PARTS: &[(&str, IconTint)] = &[
    ("ship_01_001.png", IconTint::Primary),
    ("ship_01_2_001.png", IconTint::Secondary),
];
const UFO_PARTS: &[(&str, IconTint)] = &[
    ("bird_01_001.png", IconTint::Primary),
    ("bird_01_2_001.png", IconTint::Secondary),
    ("bird_01_3_001.png", IconTint::White),
];
const BALL_PARTS: &[(&str, IconTint)] = &[
    ("player_ball_01_001.png", IconTint::Primary),
    ("player_ball_01_2_001.png", IconTint::Secondary),
];
const WAVE_PARTS: &[(&str, IconTint)] = &[
    ("dart_01_001.png", IconTint::Primary),
    ("dart_01_2_001.png", IconTint::Secondary),
];
const SWING_PARTS: &[(&str, IconTint)] = &[
    ("swing_01_001.png", IconTint::Primary),
    ("swing_01_2_001.png", IconTint::Secondary),
    ("swing_01_extra_001.png", IconTint::White),
];

fn vehicle_parts(mode: GameMode) -> &'static [(&'static str, IconTint)] {
    match mode {
        GameMode::Ship => SHIP_PARTS,
        GameMode::Ball => BALL_PARTS,
        GameMode::Ufo => UFO_PARTS,
        GameMode::Wave => WAVE_PARTS,
        GameMode::Swing => SWING_PARTS,
        GameMode::Cube | GameMode::Robot | GameMode::Spider => CUBE_PARTS,
    }
}

fn rider_spec(mode: GameMode) -> Option<(f32, f32)> {
    match mode {
        GameMode::Ship => Some((0.55, 9.0)),
        GameMode::Ufo => Some((0.5, 8.0)),
        _ => None,
    }
}

/// Insert the layered Geometry Dash icon for one player.
///
/// The frame order, vehicle/rider scale and rider vertical offsets mirror the reference viewer's
/// reconstructed 2.2 icon composition. Robot and spider currently use the cube fallback because
/// their original animated composite sprites are not yet modeled.
pub fn insert_player_icon(
    instances: &mut Vec<SpriteInstance>,
    upload: &mut impl FnMut(&str, &image::RgbaImage) -> gd_render::sprites::SpriteTextureId,
    library: &SpriteLibrary,
    state: &PlayerState,
    insertion: usize,
    primary: [f32; 4],
    secondary: [f32; 4],
) -> usize {
    let player_scale = if state.mini { 0.6 } else { 1.0 };
    let mut inserted = 0;
    let mut insert_frame = |frame_name: &str,
                            tint_kind: IconTint,
                            part_scale: f32,
                            y_offset: f32| {
        let Some(frame) = library.frame(frame_name) else {
            return;
        };
        let texture = upload(frame_name, frame);
        let tint = match tint_kind {
            IconTint::Primary => primary,
            IconTint::Secondary => secondary,
            IconTint::White => [1.0, 1.0, 1.0, 1.0],
        };
        instances.insert((insertion + inserted).min(instances.len()), SpriteInstance {
            texture,
            center_x: state.x as f32,
            // Render space is level space +90 on y (same conversion as objects).
            center_y: state.y as f32 + 90.0 + if state.upside_down { -y_offset } else { y_offset },
            width: frame.width() as f32 * 0.5 * part_scale,
            height: frame.height() as f32 * 0.5 * part_scale,
            rotation_degrees: state.rotation,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: state.upside_down,
            tint,
            screen_space: false,
            additive: false,
        });
        inserted += 1;
    };

    if let Some((rider_scale, rider_y)) = rider_spec(state.mode) {
        for &(frame_name, tint) in CUBE_PARTS {
            insert_frame(
                frame_name,
                tint,
                player_scale * rider_scale,
                rider_y * player_scale,
            );
        }
    }
    for &(frame_name, tint) in vehicle_parts(state.mode) {
        insert_frame(frame_name, tint, player_scale, 0.0);
    }
    inserted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vehicle_icon_part_order_matches_reference_viewer() {
        assert_eq!(vehicle_parts(GameMode::Ship)[0].0, "ship_01_001.png");
        assert_eq!(vehicle_parts(GameMode::Ufo)[2].0, "bird_01_3_001.png");
        assert_eq!(vehicle_parts(GameMode::Swing)[2].0, "swing_01_extra_001.png");
        assert_eq!(rider_spec(GameMode::Ship), Some((0.55, 9.0)));
        assert_eq!(rider_spec(GameMode::Ufo), Some((0.5, 8.0)));
    }
}

pub(crate) fn all_icon_frame_names() -> Vec<&'static str> {
    let mut names = Vec::new();
    for parts in [CUBE_PARTS, SHIP_PARTS, UFO_PARTS, BALL_PARTS, WAVE_PARTS, SWING_PARTS] {
        for (name, _) in parts {
            if !names.contains(name) {
                names.push(*name);
            }
        }
    }
    names
}
