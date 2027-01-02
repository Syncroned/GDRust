use image::{DynamicImage, RgbaImage};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::{RenderError, Result};

#[derive(Debug, Clone, Deserialize)]
pub struct ObjectVisuals {
    pub texture_name: String,
    #[serde(default)]
    pub color_channel: Option<String>,
    #[serde(default)]
    pub sprites: Vec<ObjectSprite>,
    #[serde(default)]
    pub default_z_layer: i32,
    #[serde(default)]
    pub default_z_order: i32,
    #[serde(default)]
    pub default_primary_channel: i32,
    #[serde(default = "negative_one")]
    pub default_secondary_channel: i32,
    /// Validated intrinsic tint for objects the original renders with a baked
    /// color rather than a level color channel (e.g. legacy face decorations).
    #[serde(default)]
    pub fixed_rgb: Option<[f32; 3]>,
    /// Composite child sprites (e.g. the mirrored second half of a saw blade).
    /// These are authored in a different coordinate convention than `sprites`
    /// and are expanded into regular sprite parts by `expand_child_sprites`.
    #[serde(default)]
    pub children: Option<Vec<ObjectChild>>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ObjectChild {
    pub texture_name: String,
    #[serde(default)]
    pub x: f32,
    #[serde(default)]
    pub y: f32,
    #[serde(default)]
    pub content_x: f32,
    #[serde(default)]
    pub content_y: f32,
    #[serde(default)]
    pub rot: f32,
    #[serde(default = "one")]
    pub scale_x: f32,
    #[serde(default = "one")]
    pub scale_y: f32,
    #[serde(default)]
    pub flip_x: bool,
    #[serde(default)]
    pub flip_y: bool,
    #[serde(default)]
    pub z: i32,
    #[serde(default)]
    pub color_channel: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ObjectSprite {
    pub texture_name: String,
    pub role: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    #[serde(default)]
    pub rot: f32,
    #[serde(default = "one")]
    pub sx: f32,
    #[serde(default = "one")]
    pub sy: f32,
    #[serde(default)]
    pub flip_x: bool,
    #[serde(default)]
    pub flip_y: bool,
    #[serde(default)]
    pub off: [f32; 2],
    /// The sprite orbits its object but keeps its texel orientation upright
    /// (e.g. pin face-caps stay upright while the rod rotates).
    #[serde(default)]
    pub keep_upright: bool,
    /// Per-sprite fixed color override (0-255 RGB): bypasses channel tinting
    /// for sprites with an intrinsic color, e.g. the yellow chain-ball.
    #[serde(default)]
    pub rgb: Option<[u8; 3]>,
}

fn one() -> f32 {
    1.0
}

fn negative_one() -> i32 {
    -1
}

pub fn load_object_visuals(path: impl AsRef<Path>) -> Result<HashMap<u32, ObjectVisuals>> {
    let text =
        std::fs::read_to_string(path).map_err(|error| RenderError::Asset(error.to_string()))?;
    let mut visuals =
        parse_object_visuals(&text).map_err(|error| RenderError::Asset(error.to_string()))?;
    apply_2_2_supplemental_visuals(&mut visuals);
    Ok(visuals)
}

/// Hand-authored visual metadata for Geometry Dash 2.2 objects absent from the GDPlayer
/// reference database. Dimensions follow the same GD-unit convention as the reference entries
/// (HD texture pixels halved). Entries are inserted only when the reference table lacks them.
fn apply_2_2_supplemental_visuals(visuals: &mut HashMap<u32, ObjectVisuals>) {
    let sprite = |texture_name: &str, role: &str, w: f32, h: f32| ObjectSprite {
        texture_name: texture_name.to_string(),
        role: role.to_string(),
        x: -w * 0.5,
        y: -h * 0.5,
        w,
        h,
        rot: 0.0,
        sx: 1.0,
        sy: 1.0,
        flip_x: false,
        flip_y: false,
        off: [0.0, 0.0],
        keep_upright: false,
        rgb: None,
    };
    visuals.entry(2063).or_insert_with(|| ObjectVisuals {
        texture_name: "checkpoint_01_001.png".to_string(),
        color_channel: Some("base".to_string()),
        sprites: vec![
            sprite("checkpoint_01_glow_001.png", "glow", 24.5, 39.0),
            sprite("checkpoint_01_001.png", "base", 17.0, 31.5),
            sprite("checkpoint_01_color_001.png", "detail", 19.0, 33.5),
        ],
        default_z_layer: 5,
        default_z_order: 9,
        default_primary_channel: 0,
        default_secondary_channel: -1,
        fixed_rgb: None,
        children: None,
    });
    // Frozen-capture validated (2.2091 Stereo Madness x6500/x8800): object 17 is the
    // hanging chain-ball decoration — segmented chain rod plus a large solid ball
    // hanging below the object origin. The ball is plain (no face cutouts) and
    // yellow: saturated (255,255,95) in the magenta corridor, pale yellow-white in
    // the violet zone — zone-dependent channel tinting not yet decoded, so a
    // compromise fixed yellow is used. Ball diameter ~17.5u, center 16.5u below
    // the object origin; the rod (cap at tip) spans the object center. All SM
    // instances are flipY; the renderer mirrors child positions on object flips.
    let mut rod = sprite("rod_03_001.png", "black", 5.5, 12.5);
    let mut ball = sprite("rod_ball_01_001.png", "base", 17.5, 17.5);
    ball.sx = 17.5 / 30.0;
    ball.sy = 17.5 / 30.0;
    ball.rgb = Some([255, 255, 128]);
    ball.keep_upright = true;
    // Ball center 16.5u below the object origin in the final (flipped) hang-down
    // orientation; since every instance carries flipY the authored position is
    // mirrored upward.
    ball.y = 16.5 - 17.5 * 0.5;
    ball.x = -17.5 * 0.5;
    rod.x = -5.5 * 0.5;
    rod.y = -12.5 * 0.5;
    visuals.insert(17, ObjectVisuals {
        texture_name: "rod_ball_01_001.png".to_string(),
        color_channel: Some("base".to_string()),
        sprites: vec![ball, rod],
        default_z_layer: 1,
        default_z_order: -6,
        default_primary_channel: 1004,
        default_secondary_channel: -1,
        fixed_rgb: None,
        children: None,
    });
    // Objects 15 and 16 are the same hanging chain-ball composite as object 17
    // with longer rods (rod_01: 42u, rod_02: 26.5u): segmented chain plus the
    // solid yellow ball hanging below. Ball geometry matches id17: diameter
    // 17.5u, center a few units below the rod end, fixed compromise yellow.
    // The face-cap/green-pin theory was disproven by frozen captures for id17.
    for (id, rod_tex, rod_w, rod_h) in [
        (15u32, "rod_01_001.png", 6.5f32, 42.0f32),
        (16u32, "rod_02_001.png", 6.0f32, 26.5f32),
    ] {
        let mut rod = sprite(rod_tex, "black", rod_w, rod_h);
        // Frozen-capture validated (2.2091 SM x1600, instances x1515/1635/1755):
        // the id15/16 ball is a SMALL pale mint-green dot — 22px ≈ 4.1u diameter,
        // color ~(193-199,255,181-212) — not the large yellow id17 ball.
        let mut ball = sprite("rod_ball_01_001.png", "base", 4.1, 4.1);
        ball.sx = 4.1 / 30.0;
        ball.sy = 4.1 / 30.0;
        ball.rgb = Some([196, 255, 196]);
        ball.keep_upright = true;
        ball.y = rod_h + 4.0 - 4.1 * 0.5;
        ball.x = -4.1 * 0.5;
        rod.x = -rod_w * 0.5;
        rod.y = -rod_h * 0.5;
        visuals.insert(id, ObjectVisuals {
            texture_name: "rod_ball_01_001.png".to_string(),
            color_channel: Some("base".to_string()),
            sprites: vec![ball, rod],
            default_z_layer: 1,
            default_z_order: -6,
            default_primary_channel: 1004,
            default_secondary_channel: -1,
            fixed_rgb: None,
            children: None,
        });
    }
}

fn parse_object_visuals(text: &str) -> std::result::Result<HashMap<u32, ObjectVisuals>, String> {
    let raw: HashMap<u32, serde_json::Value> =
        serde_json::from_str(text).map_err(|error| error.to_string())?;
    let mut out = HashMap::new();
    for (id, value) in raw {
        if value.get("texture_name").is_some() {
            let visual: ObjectVisuals =
                serde_json::from_value(value).map_err(|error| error.to_string())?;
            out.insert(id, visual);
            continue;
        }
        let Some(sprites) = value.get("sprites").and_then(serde_json::Value::as_array) else {
            continue;
        };
        let sprites: Vec<ObjectSprite> = sprites
            .iter()
            .filter_map(|sprite| {
                Some(ObjectSprite {
                    texture_name: sprite.get("texture")?.as_str()?.to_string(),
                    role: sprite
                        .get("colorType")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or("base")
                        .to_string(),
                    x: sprite.get("x").and_then(serde_json::Value::as_f64)? as f32,
                    y: sprite.get("y").and_then(serde_json::Value::as_f64)? as f32,
                    w: sprite
                        .get("contentWidth")
                        .and_then(serde_json::Value::as_f64)? as f32,
                    h: sprite
                        .get("contentHeight")
                        .and_then(serde_json::Value::as_f64)? as f32,
                    rot: sprite
                        .get("rotation")
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(0.0) as f32,
                    sx: sprite
                        .get("scaleX")
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(1.0) as f32,
                    sy: sprite
                        .get("scaleY")
                        .and_then(serde_json::Value::as_f64)
                        .unwrap_or(1.0) as f32,
                    flip_x: sprite
                        .get("flipX")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                    flip_y: sprite
                        .get("flipY")
                        .and_then(serde_json::Value::as_bool)
                        .unwrap_or(false),
                    off: [0.0, 0.0],
                    keep_upright: false,
                    rgb: sprite.get("rgb").and_then(|v| {
                        let arr = v.as_array()?;
                        if arr.len() == 3 {
                            Some([
                                arr[0].as_u64()? as u8,
                                arr[1].as_u64()? as u8,
                                arr[2].as_u64()? as u8,
                            ])
                        } else {
                            None
                        }
                    }),
                })
            })
            .collect();
        if sprites.is_empty() {
            continue;
        }
        out.insert(
            id,
            ObjectVisuals {
                texture_name: sprites[0].texture_name.clone(),
                color_channel: value
                    .get("color_channel")
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_string),
                sprites,
                default_z_layer: value
                    .get("defaultZLayer")
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(0) as i32,
                default_z_order: value
                    .get("defaultZOrder")
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(0) as i32,
                default_primary_channel: value
                    .get("defaultBaseColorChannel")
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(0) as i32,
                default_secondary_channel: value
                    .get("defaultDetailColorChannel")
                    .and_then(serde_json::Value::as_i64)
                    .unwrap_or(-1) as i32,
                fixed_rgb: None,
                children: None,
            },
        );
    }
    Ok(out)
}


/// Community-authored Geometry Dash 2.2 object-id to texture-name mapping
/// (frqubit/objectids.yml reference data), vendored in `data/object_textures_2_2.yml`.
/// Maps every placeable object id to its primary texture frame.
pub fn object_texture_names_2_2() -> HashMap<u32, &'static str> {
    let mut out = HashMap::new();
    for line in include_str!("../data/object_textures_2_2.yml").lines() {
        let line = line.trim();
        let Some((texture, id)) = line.rsplit_once(": ") else {
            continue;
        };
        if let Ok(id) = id.parse::<u32>()
            && texture.ends_with(".png")
        {
            out.insert(id, texture);
        }
    }
    out
}

/// Fill in single-sprite visual entries for 2.2 objects missing from the reference database,
/// using the actual atlas frame dimensions (HD pixels halved into GD units). Objects absent
/// from the atlas still get an entry so callers can report the missing texture explicitly.
pub fn supplement_missing_visuals(
    visuals: &mut HashMap<u32, ObjectVisuals>,
    frame_size: impl Fn(&str) -> Option<(u32, u32)>,
) -> usize {
    let mut added = 0;
    for (id, texture) in object_texture_names_2_2() {
        if visuals.contains_key(&id) {
            continue;
        }
        let Some((width, height)) = frame_size(texture) else {
            continue;
        };
        let w = width as f32 * 0.5;
        let h = height as f32 * 0.5;
        visuals.insert(id, ObjectVisuals {
            texture_name: texture.to_string(),
            color_channel: None,
            sprites: vec![ObjectSprite {
                texture_name: texture.to_string(),
                role: "base".to_string(),
                x: -w * 0.5,
                y: -h * 0.5,
                w,
                h,
                rot: 0.0,
                sx: 1.0,
                sy: 1.0,
                flip_x: false,
                flip_y: false,
                off: [0.0, 0.0],
                keep_upright: false,
                rgb: None,
            }],
            default_z_layer: 5,
            default_z_order: 0,
            default_primary_channel: 0,
            default_secondary_channel: -1,
            fixed_rgb: None,
            children: None,
        });
        added += 1;
    }
    added
}

/// Expand composite child sprites into regular sprite parts. Children are authored
/// with their center positioned in a content-relative coordinate space (origin at the
/// object's content top-left, positive y downward); negative-z children render behind
/// the object's own parts, positive-z in front. Conversion validated visually against
/// the saw blade two-half composite.
pub fn expand_child_sprites(
    visuals: &mut HashMap<u32, ObjectVisuals>,
    frame_size: impl Fn(&str) -> Option<(u32, u32)>,
) -> usize {
    let mut expanded = 0;
    for visual in visuals.values_mut() {
        let Some(children) = visual.children.clone() else {
            continue;
        };
        if children.is_empty() {
            continue;
        }
        let mut behind = Vec::new();
        let mut front = Vec::new();
        for child in &children {
            let Some((fw, fh)) = frame_size(&child.texture_name) else {
                continue;
            };
            let w = fw as f32 * 0.5 * child.scale_x;
            let h = fh as f32 * 0.5 * child.scale_y;
            let cx = child.x - child.content_x * 0.5;
            let cy = child.y - child.content_y * 0.5;
            let part = ObjectSprite {
                texture_name: child.texture_name.clone(),
                role: child
                    .color_channel
                    .clone()
                    .unwrap_or_else(|| "base".to_string()),
                x: cx - w * 0.5,
                y: cy - h * 0.5,
                w,
                h,
                rot: child.rot,
                sx: child.scale_x,
                sy: child.scale_y,
                flip_x: child.flip_x,
                flip_y: child.flip_y,
                off: [0.0, 0.0],
                keep_upright: false,
                rgb: None,
            };
            if child.z < 0 {
                behind.push(part);
            } else {
                front.push(part);
            }
            expanded += 1;
        }
        if !behind.is_empty() || !front.is_empty() {
            let mut sprites = behind;
            sprites.append(&mut visual.sprites);
            sprites.extend(front);
            visual.sprites = sprites;
        }
        visual.children = None;
    }
    expanded
}

#[derive(Debug, Clone, Deserialize)]
pub struct ObjectAnimation {
    #[serde(default)]
    pub delay: f32,
    #[serde(default)]
    pub frames: Vec<String>,
    #[serde(default)]
    pub detail_frames: Vec<String>,
    #[serde(rename = "loop", default)]
    pub looped: bool,
}

impl ObjectAnimation {
    pub fn frame_for(&self, texture_name: &str, time_seconds: f32) -> Option<&str> {
        let frames = if self.frames.iter().any(|frame| frame == texture_name) {
            &self.frames
        } else if self.detail_frames.iter().any(|frame| frame == texture_name) {
            &self.detail_frames
        } else {
            return None;
        };
        if frames.len() <= 1 {
            return frames.first().map(String::as_str);
        }
        let step = (time_seconds / self.delay.max(0.0001)).max(0.0) as usize;
        let frame_index = if self.looped {
            step % frames.len()
        } else {
            step.min(frames.len() - 1)
        };
        Some(frames[frame_index].as_str())
    }
}

pub fn load_object_animations(
    path: impl AsRef<Path>,
) -> Result<HashMap<i32, ObjectAnimation>> {
    let text =
        std::fs::read_to_string(path).map_err(|error| RenderError::Asset(error.to_string()))?;
    // Tolerate non-numeric metadata keys (e.g. `_comment`): one bad key must not
    // silently disable every animation in the table.
    let raw: HashMap<String, serde_json::Value> =
        serde_json::from_str(&text).map_err(|error| RenderError::Asset(error.to_string()))?;
    Ok(raw
        .into_iter()
        .filter_map(|(key, value)| {
            key.parse::<i32>()
                .ok()
                .and_then(|id| serde_json::from_value(value).ok().map(|v| (id, v)))
        })
        .collect())
}

#[derive(Debug)]
pub struct SpriteLibrary {
    frames: HashMap<String, RgbaImage>,
}

impl SpriteLibrary {
    pub fn frame(&self, name: &str) -> Option<&RgbaImage> {
        self.frames.get(name)
    }

    pub fn insert_frame(&mut self, name: String, frame: RgbaImage) {
        self.frames.insert(name, frame);
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn load_hd(directory: impl AsRef<Path>) -> Result<Self> {
        let directory = directory.as_ref();
        let mut frames = HashMap::new();
        for stem in [
            "GJ_GameSheet-hd",
            "GJ_GameSheet02-hd",
            "GJ_GameSheet03-hd",
            "GJ_GameSheet04-hd",
            "GJ_GameSheetEditor-hd",
            "GJ_GameSheetGlow-hd",
            "PixelSheet_01-hd",
            "FireSheet_01-hd",
            "GJ_GameSheetIcons-hd",
            "player_01-hd",
            "ship_01-hd",
            "player_ball_01-hd",
            "bird_01-hd",
            "dart_01-hd",
            "swing_01-hd",
        ] {
            let plist_path = directory.join(format!("{stem}.plist"));
            let png_path = directory.join(format!("{stem}.png"));
            if plist_path.exists() && png_path.exists() {
                load_sheet(&plist_path, &png_path, &mut frames)?;
            }
        }
        if frames.is_empty() {
            return Err(RenderError::Asset(format!(
                "no usable hd game sheets found in {}",
                directory.display()
            )));
        }
        Ok(Self { frames })
    }
}

fn load_sheet(
    plist_path: &Path,
    png_path: &Path,
    frames: &mut HashMap<String, RgbaImage>,
) -> Result<()> {
    let value = plist::Value::from_file(plist_path)
        .map_err(|error| RenderError::Asset(format!("{}: {error}", plist_path.display())))?;
    let sheet = image::open(png_path)
        .map_err(|error| RenderError::Asset(format!("{}: {error}", png_path.display())))?
        .to_rgba8();
    let root = value
        .as_dictionary()
        .ok_or_else(|| RenderError::Asset("sprite sheet plist root is not a dictionary".into()))?;
    let frame_dict = root
        .get("frames")
        .and_then(plist::Value::as_dictionary)
        .ok_or_else(|| RenderError::Asset("sprite sheet plist has no frames dictionary".into()))?;
    for (name, frame_value) in frame_dict {
        let Some(frame) = frame_value.as_dictionary() else {
            continue;
        };
        let Some(rect_text) = frame.get("textureRect").and_then(plist::Value::as_string) else {
            continue;
        };
        let Some((x, y, w, h)) = parse_rect(rect_text) else {
            continue;
        };
        if x < 0 || y < 0 || w <= 0 || h <= 0 {
            continue;
        }
        let rotated = frame
            .get("textureRotated")
            .and_then(plist::Value::as_boolean)
            .unwrap_or(false);
        let (x, y, w, h) = (x as u32, y as u32, w as u32, h as u32);
        // Cocos stores the sheet allocation dimensions for rotated frames with width and
        // height exchanged, while `textureRect` keeps the upright sprite dimensions. The
        // packed texels are the upright sprite rotated clockwise, so restoring them uses
        // a counter-clockwise quarter turn.
        let (crop_w, crop_h) = if rotated { (h, w) } else { (w, h) };
        if x + crop_w > sheet.width() || y + crop_h > sheet.height() {
            continue;
        }
        let cropped = image::imageops::crop_imm(&sheet, x, y, crop_w, crop_h).to_image();
        let upright = if rotated {
            image::imageops::rotate270(&cropped)
        } else {
            cropped
        };
        let source_size = frame
            .get("spriteSourceSize")
            .and_then(plist::Value::as_string)
            .and_then(parse_pair);
        let sprite_offset = frame
            .get("spriteOffset")
            .and_then(plist::Value::as_string)
            .and_then(parse_pair)
            .unwrap_or((0.0, 0.0));
        let untrimmed = if let Some((source_w, source_h)) = source_size {
            let source_w = source_w.round().max(1.0) as u32;
            let source_h = source_h.round().max(1.0) as u32;
            if source_w == upright.width() && source_h == upright.height() {
                upright
            } else {
                let mut canvas = RgbaImage::new(source_w, source_h);
                // Positive cocos sprite offsets move the trimmed image center right/up in
                // the untrimmed canvas; image rows count downward, hence the y negation.
                let paste_x = (source_w as f32 - upright.width() as f32) * 0.5
                    + sprite_offset.0;
                let paste_y = (source_h as f32 - upright.height() as f32) * 0.5
                    - sprite_offset.1;
                image::imageops::overlay(
                    &mut canvas,
                    &upright,
                    paste_x.round() as i64,
                    paste_y.round() as i64,
                );
                canvas
            }
        } else {
            upright
        };
        frames.entry(name.clone()).or_insert(untrimmed);
    }
    Ok(())
}


fn parse_pair(text: &str) -> Option<(f32, f32)> {
    let numbers: Vec<f32> = text
        .split(|character: char| {
            !character.is_ascii_digit() && character != '-' && character != '.'
        })
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
        .collect();
    match numbers.as_slice() {
        [x, y] => Some((*x, *y)),
        _ => None,
    }
}

fn parse_rect(text: &str) -> Option<(i32, i32, i32, i32)> {
    let numbers: Vec<i32> = text
        .split(|character: char| !character.is_ascii_digit() && character != '-')
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse().ok())
        .collect();
    match numbers.as_slice() {
        [x, y, w, h] => Some((*x, *y, *w, *h)),
        _ => None,
    }
}

pub fn sheet_path_exists(directory: impl AsRef<Path>) -> bool {
    PathBuf::from(directory.as_ref()).exists()
}

#[allow(dead_code)]
fn _assert_image_type(_: &DynamicImage) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animation_selects_looped_and_clamped_frames() {
        let animation = ObjectAnimation {
            delay: 0.1,
            frames: vec!["a".into(), "b".into(), "c".into()],
            detail_frames: Vec::new(),
            looped: true,
        };
        assert_eq!(animation.frame_for("a", 0.0), Some("a"));
        assert_eq!(animation.frame_for("a", 0.1), Some("b"));
        assert_eq!(animation.frame_for("a", 0.3), Some("a"));
        let clamped = ObjectAnimation {
            looped: false,
            ..animation
        };
        assert_eq!(clamped.frame_for("a", 10.0), Some("c"));
    }
}

/// Generate the silhouette texture Geometry Dash uses for additive object glow when the
/// glow frame is produced at runtime rather than stored in the sprite sheets.
///
/// The exact original dilation filter is still being reverse engineered; this expansion uses
/// a small circular maximum-alpha kernel and white RGB so normal color-channel tinting applies.
pub fn synthesize_glow_frame(base: &RgbaImage, width: u32, height: u32) -> RgbaImage {
    let mut out = RgbaImage::new(width.max(1), height.max(1));
    let offset_x = out.width() as i64 - base.width() as i64;
    let offset_y = out.height() as i64 - base.height() as i64;
    let center_x = offset_x / 2;
    let center_y = offset_y / 2;
    const RADIUS: i64 = 4;
    for y in 0..out.height() as i64 {
        for x in 0..out.width() as i64 {
            let base_x = x - center_x;
            let base_y = y - center_y;
            let mut alpha = 0u8;
            for dy in -RADIUS..=RADIUS {
                for dx in -RADIUS..=RADIUS {
                    if dx * dx + dy * dy > RADIUS * RADIUS {
                        continue;
                    }
                    let sx = base_x + dx;
                    let sy = base_y + dy;
                    if sx >= 0
                        && sy >= 0
                        && sx < base.width() as i64
                        && sy < base.height() as i64
                    {
                        alpha = alpha.max(base.get_pixel(sx as u32, sy as u32)[3]);
                    }
                }
            }
            if alpha != 0 {
                out.put_pixel(x as u32, y as u32, image::Rgba([255, 255, 255, alpha]));
            }
        }
    }
    out
}


#[cfg(test)]
mod object_visual_tests {
    use super::parse_object_visuals;

    #[test]
    fn parses_gdrweb_object_metadata_schema() {
        let visuals = parse_object_visuals(
            r#"{"36":{"defaultZOrder":12,"defaultZLayer":3,"spriteSheet":"game1","sprites":[{"texture":"ring_01_001.png","colorType":"base","x":-15,"y":-15,"scaleX":1,"scaleY":1,"contentWidth":30,"contentHeight":30,"flipX":false,"flipY":false,"rotation":0}]}}"#,
        )
        .unwrap();
        let ring = visuals.get(&36).unwrap();
        assert_eq!(ring.texture_name, "ring_01_001.png");
        assert_eq!(ring.default_z_order, 12);
        assert_eq!(ring.sprites[0].role, "base");
        assert_eq!(ring.sprites[0].w, 30.0);
    }

    #[test]
    fn keeps_existing_object_visual_schema() {
        let visuals = parse_object_visuals(
            r#"{"1":{"texture_name":"square_01_001.png","sprites":[],"default_z_layer":5,"default_z_order":2,"default_primary_channel":1004}}"#,
        )
        .unwrap();
        assert_eq!(visuals.get(&1).unwrap().default_primary_channel, 1004);
    }
}

#[cfg(test)]
mod glow_tests {
    use image::Rgba;

    use super::synthesize_glow_frame;

    #[test]
    fn synthesized_glow_expands_opaque_source_silhouette() {
        let mut base = image::RgbaImage::new(4, 4);
        base.put_pixel(1, 1, Rgba([20, 30, 40, 255]));
        let glow = synthesize_glow_frame(&base, 12, 12);
        assert_eq!((glow.width(), glow.height()), (12, 12));
        assert_eq!(glow.get_pixel(5, 5)[3], 255);
        assert_eq!(glow.get_pixel(5, 2)[3], 255);
        assert_eq!(glow.get_pixel(5, 0)[3], 0);
    }
}
