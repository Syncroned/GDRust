use std::path::PathBuf;

use std::collections::HashMap;

use anyhow::{Context, Result};
use gd_render::assets::{
    SpriteLibrary, load_object_animations, load_object_visuals, synthesize_glow_frame,
};
use gd_render::font::BitmapFont;
use gd_render::sprites::SpriteInstance;
use gd_render::zorder::{PLAYER_DEPTH, object_depths};
use gd_render::{CameraStateLike, HeadlessRenderer};
use gd_level::LevelPackage;
use gd_sim::{
    FollowCamera, GameMode, GameplayKernel, HsvAdjust, InputState, PhysicsKernel, PlayerState,
    StaticLevelCollision, TriggerRuntime, TriggerScene, compute_ui_layout, transform_color,
};

use super::{
    configure_gameplay_kernel, header_value, platformer_mode, start_mode, start_speed,
};


const GAMEPLAY_INVISIBLE_OBJECT_IDS: &[i32] = &[
    144, 145, 146, 147, 204, 205, 206, 459, 673, 674, 740, 741, 742, 1340, 1341, 1342,
    1343, 1344, 1345, 1755, 1813, 1816, 1829, 1859, 2866, 3643,
];

#[derive(Clone, Copy)]
struct RenderChannel {
    rgba: [f32; 4],
    blend: bool,
}

fn level_color_channels(runtime: &TriggerRuntime) -> std::collections::HashMap<i32, RenderChannel> {
    let mut channels = std::collections::HashMap::new();
    for channel in 1..=1012 {
        let state = runtime.color_channel(channel);
        channels.insert(
            channel,
            RenderChannel {
                rgba: [
                    state.rgb[0] as f32,
                    state.rgb[1] as f32,
                    state.rgb[2] as f32,
                    state.opacity as f32,
                ],
                blend: state.blend,
            },
        );
    }
    channels
}

fn object_channel(object: &gd_level::LevelObject, key: &str, fallback: i32) -> i32 {
    let value = object
        .get(key)
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    if value != 0 { value } else { fallback }
}

fn object_hsv(object: &gd_level::LevelObject, enabled_key: &str, value_key: &str) -> Option<HsvAdjust> {
    let enabled = object
        .get(enabled_key)
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    (enabled != 0)
        .then(|| object.get(value_key).and_then(HsvAdjust::parse))
        .flatten()
}

fn part_tint(
    role: &str,
    object: &gd_level::LevelObject,
    visual: &gd_render::assets::ObjectVisuals,
    channels: &std::collections::HashMap<i32, RenderChannel>,
) -> [f32; 4] {
    let base_channel = object_channel(object, "21", visual.default_primary_channel);
    let detail_channel = object_channel(object, "22", visual.default_secondary_channel);
    let is_color_object = visual.color_channel.as_deref() == Some("detail")
        && visual.default_secondary_channel == -1
        && base_channel != 0
        && base_channel != 1004;
    let base_hsv = object_hsv(object, "41", "43");
    let detail_hsv = object_hsv(object, "42", "44");
    let resolve = |channel: i32| {
        channels
            .get(&channel)
            .map(|channel| channel.rgba)
            .unwrap_or([1.0, 1.0, 1.0, 1.0])
    };
    let transform = |mut rgba: [f32; 4], hsv: Option<HsvAdjust>| {
        if let Some(hsv) = hsv {
            let rgb = transform_color(
                [rgba[0] as f64, rgba[1] as f64, rgba[2] as f64],
                hsv,
            );
            rgba[0] = rgb[0] as f32;
            rgba[1] = rgb[1] as f32;
            rgba[2] = rgb[2] as f32;
        }
        rgba
    };
    if role == "black" {
        return [0.0, 0.0, 0.0, resolve(base_channel)[3]];
    }
    if role == "detail" || (is_color_object && matches!(role, "base" | "glow")) {
        let channel = if is_color_object { base_channel } else { detail_channel };
        let opacity = if detail_channel > 0 {
            resolve(detail_channel)[3]
        } else {
            1.0
        };
        let hsv = if is_color_object { base_hsv } else { detail_hsv };
        let mut rgba = if channel == 1012 {
            let base = resolve(base_channel);
            let rgb = transform_color(
                [base[0] as f64, base[1] as f64, base[2] as f64],
                HsvAdjust {
                    h: 0.0,
                    s: 0.65,
                    v: 0.15,
                    s_abs: false,
                    v_abs: true,
                },
            );
            [rgb[0] as f32, rgb[1] as f32, rgb[2] as f32, base[3]]
        } else {
            resolve(channel)
        };
        rgba = transform(rgba, hsv);
        rgba[3] = opacity;
        return rgba;
    }
    let mut rgba = transform(resolve(base_channel), base_hsv);
    rgba[3] = resolve(base_channel)[3];
    rgba
}

fn part_channel(role: &str, primary: i32, secondary: i32) -> i32 {
    if role == "detail" && secondary >= 0 {
        secondary
    } else {
        primary
    }
}

pub(crate) struct RenderLevelRequest {
    pub(crate) path: PathBuf,
    pub(crate) assets: PathBuf,
    pub(crate) objects: PathBuf,
    pub(crate) output: PathBuf,
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) ticks: u64,
    pub(crate) hold: bool,
}

pub(crate) fn render_level_command(request: RenderLevelRequest) -> Result<()> {
    let RenderLevelRequest {
        path,
        assets,
        objects,
        output,
        width,
        height,
        ticks,
        hold,
    } = request;
let package = LevelPackage::open(&path)
    .with_context(|| format!("failed to load {}", path.display()))?;
let visuals = load_object_visuals(&objects)
    .with_context(|| format!("failed to load {}", objects.display()))?;
let animations_path = objects.with_file_name("animations.json");
let animations = load_object_animations(&animations_path).unwrap_or_default();
let mut library = SpriteLibrary::load_hd(&assets)
    .with_context(|| format!("failed to load sprite sheets in {}", assets.display()))?;
let generated_glows: Vec<(String, image::RgbaImage)> = visuals
    .values()
    .flat_map(|visual| &visual.sprites)
    .filter(|part| part.role == "glow")
    .filter(|part| library.frame(&part.texture_name).is_none())
    .filter_map(|part| {
        let base_name = part.texture_name.replacen("_glow_", "_", 1);
        library.frame(&base_name).map(|base| {
            (
                part.texture_name.clone(),
                synthesize_glow_frame(
                    base,
                    (part.w * 2.0).round().max(1.0) as u32,
                    (part.h * 2.0).round().max(1.0) as u32,
                ),
            )
        })
    })
    .collect();
for (name, frame) in generated_glows {
    library.insert_frame(name, frame);
}
let font_id = header_value(&package, "kA18")
    .and_then(|value| value.parse::<u32>().ok())
    .filter(|id| *id <= 59)
    .unwrap_or(0);
let bitmap_font = BitmapFont::load(&assets, font_id).ok();
let mut renderer = HeadlessRenderer::new(width, height)?;
let mut texture_cache = std::collections::HashMap::new();
let mut missing_textures = std::collections::BTreeSet::new();
let collision = StaticLevelCollision::from_level(&package.level);
let mut kernel = GameplayKernel::normal_speed();
kernel.set_speed(start_speed(&package));
kernel.set_platformer(platformer_mode(&package));
configure_gameplay_kernel(&mut kernel, &collision);
let mut player_state = PlayerState {
    y: 105.0,
    ..PlayerState::default()
};
kernel.set_start_mode(&mut player_state, start_mode(&package));
player_state.mini = header_value(&package, "kA3") == Some("1");
player_state.scale = if player_state.mini { 0.6 } else { 1.0 };
player_state.upside_down = header_value(&package, "kA11") == Some("1");
let mut camera = gd_sim::CameraState::default();
let follow_camera = FollowCamera::default();
let mut trigger_runtime = TriggerRuntime::new(TriggerScene::from_level(&package.level));
kernel.sync_dynamic_collision(&trigger_runtime.scene, player_state.x, None);
for tick in 1..=ticks {
    kernel.step(
        &mut player_state,
        InputState {
            jump_held: hold && tick >= 2,
            player2_jump_held: false,
            move_left_held: false,
            move_right_held: false,
        },
        1.0 / 240.0,
    );
    FollowCamera {
        padding: trigger_runtime.camera_mode_padding as f32,
        ..follow_camera
    }
    .update_with_dt(&player_state, &mut camera, 1.0 / 240.0);
    trigger_runtime.advance_with_player_input(
        player_state.x,
        player_state.y,
        1.0 / 240.0,
        hold && tick == 2,
        hold && tick >= 2,
    );
    kernel.sync_dynamic_collision(&trigger_runtime.scene, player_state.x, None);
    if player_state.dead {
        break;
    }
}
let color_channels = level_color_channels(&trigger_runtime);
let camera_zoom = trigger_runtime.camera_transform.zoom.max(0.05) as f32;
trigger_runtime.apply_camera_constraints(&mut camera, f64::from(camera_zoom));
let camera_center_x = camera.x + 569.6 / (2.0 * camera_zoom);
let camera_center_y = camera.y + 320.0 / (2.0 * camera_zoom);
let view_width = 569.6 / camera_zoom;
let view_height = 320.0 / camera_zoom;
let view_left = camera_center_x - view_width * 0.5;
let view_right = camera_center_x + view_width * 0.5;
let view_bottom = camera_center_y - view_height * 0.5;
let scene_objects: HashMap<usize, _> = trigger_runtime
    .scene
    .objects
    .iter()
    .map(|object| (object.ordinal, object))
    .collect();
let ui_layout = compute_ui_layout(&package.level);
let mut render_objects = Vec::new();
let mut text_objects = Vec::new();
for object in &package.level.objects {
    let Some(id) = object.id() else { continue };
    if GAMEPLAY_INVISIBLE_OBJECT_IDS.contains(&id) {
        continue;
    }
    if id == 914 {
        text_objects.push(object);
        continue;
    }
    let Some(visual) = visuals.get(&(id as u32)) else {
        continue;
    };
    if scene_objects
        .get(&object.ordinal)
        .is_some_and(|scene_object| !scene_object.active)
    {
        continue;
    }
    if !ui_layout.ordinals.contains(&object.ordinal)
        && let (Some(x), Some(y)) = (object.x(), object.y())
    {
        let (x, y) = scene_objects.get(&object.ordinal).map_or((x, y), |scene_object| {
            (
                x + scene_object.move_offset[0] as f32 + scene_object.area_move[0] as f32,
                y + scene_object.move_offset[1] as f32 + scene_object.area_move[1] as f32,
            )
        });
        let uniform_scale = object
            .get("32")
            .and_then(|value| value.parse::<f32>().ok())
            .unwrap_or(1.0)
            .abs();
        let cull_margin = 180.0 * uniform_scale.max(1.0) / camera_zoom;
        let half_width = 569.6 * 0.5 / camera_zoom + cull_margin;
        let half_height = 320.0 * 0.5 / camera_zoom + cull_margin;
        if (x - camera_center_x).abs() > half_width
            || (y + 90.0 - camera_center_y).abs() > half_height
        {
            continue;
        }
    }
    let parse_i32 = |key: &str, fallback: i32| {
        object
            .get(key)
            .and_then(|value| value.parse::<i32>().ok())
            .unwrap_or(fallback)
    };
    let z_layer = parse_i32("24", visual.default_z_layer);
    let z_order = parse_i32("25", visual.default_z_order);
    let primary_channel = object_channel(object, "21", visual.default_primary_channel);
    let secondary_channel =
        object_channel(object, "22", visual.default_secondary_channel);
    let has_detail = visual.sprites.iter().any(|part| part.role == "detail");
    let primary_blend = color_channels
        .get(&primary_channel)
        .is_some_and(|channel| channel.blend);
    let detail_blend = color_channels
        .get(&secondary_channel)
        .is_some_and(|channel| channel.blend);
    let (main_depth, detail_depth) = object_depths(
        id as u32,
        z_layer,
        primary_blend,
        has_detail,
        detail_blend,
    );
    render_objects.push((
        object,
        visual,
        z_order,
        main_depth,
        detail_depth,
        primary_channel,
        secondary_channel,
    ));
}
render_objects.sort_by_key(|(object, _, order, depth, _, _, _)| {
    (*depth, *order, object.ordinal)
});
let mut sprite_items = Vec::new();
for object in text_objects {
    let Some(font) = &bitmap_font else { continue };
    let Some(text) = object.text_content() else { continue };
    if text.trim().is_empty() {
        continue;
    }
    let image = font.rasterize(&text);
    let texture = renderer.upload_sprite(&image);
    let uniform_scale = object
        .get("32")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0);
    let scene_object = scene_objects.get(&object.ordinal);
    if scene_object.is_some_and(|scene_object| !scene_object.active) {
        continue;
    }
    let dynamic_scale = scene_object.map_or([1.0, 1.0], |scene_object| {
        [
            scene_object.scale_multiplier[0] as f32 * scene_object.area_scale[0] as f32,
            scene_object.scale_multiplier[1] as f32 * scene_object.area_scale[1] as f32,
        ]
    });
    let scale_x = object
        .get("128")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0)
        * uniform_scale
        * dynamic_scale[0];
    let scale_y = object
        .get("129")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0)
        * uniform_scale
        * dynamic_scale[1];
    let dynamic_position = scene_object.map_or([0.0, 0.0], |scene_object| {
        let [x, y] = scene_object.transformed_position();
        [
            (x - scene_object.x) as f32,
            (y - scene_object.y) as f32,
        ]
    });
    let dynamic_rotation = scene_object
        .map_or(0.0, |scene_object| scene_object.visual_rotation_offset() as f32);
    let dynamic_opacity = scene_object.map_or(1.0, |scene_object| {
        scene_object.groups.iter().fold(1.0, |opacity, group| {
            opacity
                * trigger_runtime
                    .group_opacity
                    .get(group)
                    .copied()
                    .unwrap_or(1.0) as f32
        }) * scene_object.area_opacity as f32
    });
    let ui_position = ui_layout.positions.get(&object.ordinal).copied();
    let [base_x, base_y] = ui_position.unwrap_or([
        object.x().unwrap_or(0.0),
        object.y().unwrap_or(0.0) + 90.0,
    ]);
    let channel = object_channel(object, "21", 1);
    sprite_items.push((
        if ui_position.is_some() {
            10_000
        } else {
            object_depths(914, object_channel(object, "24", 3), false, false, false).0
        },
        object_channel(object, "25", 0),
        object.ordinal,
        false,
        SpriteInstance {
            texture,
            center_x: base_x + dynamic_position[0],
            center_y: base_y + dynamic_position[1],
            width: image.width() as f32 / font.quality() as f32 * scale_x.abs(),
            height: image.height() as f32 / font.quality() as f32 * scale_y.abs(),
            rotation_degrees: object.rotation_degrees() + dynamic_rotation,
            rotation_delta_degrees: object.rotation_delta_degrees(),
            flip_x: object.get("4") == Some("1"),
            flip_y: object.get("5") == Some("1"),
            tint: {
                let mut tint = color_channels
                    .get(&channel)
                    .map(|channel| channel.rgba)
                    .unwrap_or([1.0, 1.0, 1.0, 1.0]);
                tint[3] *= dynamic_opacity;
                tint
            },
            screen_space: ui_position.is_some(),
            additive: false,
        },
    ));
}
for (object, visual, z_order, main_depth, detail_depth, primary_channel, secondary_channel) in render_objects {
    let (Some(x), Some(level_y)) = (object.x(), object.y()) else {
        continue;
    };
    let uniform_scale = object
        .get("32")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0);
    let scene_object = scene_objects.get(&object.ordinal);
    let dynamic_scale = scene_object.map_or([1.0, 1.0], |scene_object| {
        [
            scene_object.scale_multiplier[0] as f32 * scene_object.area_scale[0] as f32,
            scene_object.scale_multiplier[1] as f32 * scene_object.area_scale[1] as f32,
        ]
    });
    let object_scale_x = object
        .get("128")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0)
        * uniform_scale
        * dynamic_scale[0];
    let object_scale_y = object
        .get("129")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0)
        * uniform_scale
        * dynamic_scale[1];
    let dynamic_opacity = scene_object.map_or(1.0, |scene_object| {
        scene_object.groups.iter().fold(1.0, |opacity, group| {
            opacity
                * trigger_runtime
                    .group_opacity
                    .get(group)
                    .copied()
                    .unwrap_or(1.0) as f32
        }) * scene_object.area_opacity as f32
    });
    let object_alpha = object
        .get("35")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0)
        * dynamic_opacity;
    let dynamic_position = scene_object.map_or([0.0, 0.0], |scene_object| {
        let [x, y] = scene_object.transformed_position();
        [
            (x - scene_object.x) as f32,
            (y - scene_object.y) as f32,
        ]
    });
    let ui_position = ui_layout.positions.get(&object.ordinal).copied();
    let [base_x, base_y] = ui_position.unwrap_or([x, level_y + 90.0]);
    let object_rotation = object.rotation_degrees()
        + scene_object
            .map_or(0.0, |scene_object| scene_object.visual_rotation_offset() as f32);
    let object_flip_x = object.get("4") == Some("1");
    let object_flip_y = object.get("5") == Some("1");
    for part in &visual.sprites {
        if part.role == "glow" && object.get("96") == Some("1") {
            continue;
        }
        let animated_texture_name = object
            .id()
            .and_then(|id| animations.get(&id))
            .and_then(|animation| {
                animation.frame_for(&part.texture_name, ticks as f32 / 240.0)
            })
            .unwrap_or(&part.texture_name);
        let Some(frame) = library.frame(animated_texture_name) else {
            missing_textures.insert(animated_texture_name.to_string());
            continue;
        };
        let frame_width = frame.width() as f32 * 0.5;
        let frame_height = frame.height() as f32 * 0.5;
        let texture = *texture_cache
            .entry(animated_texture_name.to_string())
            .or_insert_with(|| renderer.upload_sprite(frame));
        let composed_flip_x = object_flip_x ^ part.flip_x;
        let composed_flip_y = object_flip_y ^ part.flip_y;
        let placement_off_x = if composed_flip_x { -part.off[0] } else { part.off[0] };
        let placement_off_y = if composed_flip_y { -part.off[1] } else { part.off[1] };
        let local_center_x =
            (part.x + placement_off_x + part.w * 0.5) * object_scale_x;
        let local_center_y =
            (part.y + placement_off_y + part.h * 0.5) * object_scale_y;
        let x_axis_angle = -object_rotation.to_radians();
        let y_axis_angle = -(object_rotation + object.rotation_delta_degrees()).to_radians();
        let rotated_center_x = local_center_x * x_axis_angle.cos()
            + local_center_y * -y_axis_angle.sin();
        let rotated_center_y = local_center_x * x_axis_angle.sin()
            + local_center_y * y_axis_angle.cos();
        let detail = part.role == "detail";
        let depth = if ui_position.is_some() {
            10_000
        } else if detail {
            detail_depth.unwrap_or(main_depth)
        } else {
            main_depth
        };
        sprite_items.push((
            depth,
            z_order,
            object.ordinal,
            detail,
            SpriteInstance {
                texture,
                center_x: base_x + dynamic_position[0] + rotated_center_x,
                center_y: base_y + dynamic_position[1] + rotated_center_y,
                width: frame_width * object_scale_x.abs() * part.sx.abs(),
                height: frame_height * object_scale_y.abs() * part.sy.abs(),
                rotation_degrees: object_rotation + part.rot,
                rotation_delta_degrees: object.rotation_delta_degrees(),
                flip_x: composed_flip_x,
                flip_y: composed_flip_y,
                tint: {
                    let mut tint = part_tint(
                        &part.role,
                        object,
                        visual,
                        &color_channels,
                    );
                    tint[3] *= object_alpha;
                    tint
                },
                screen_space: ui_position.is_some(),
                additive: part.role == "glow"
                    || color_channels
                        .get(&part_channel(&part.role, primary_channel, secondary_channel))
                        .is_some_and(|channel| channel.blend),
            },
        ));
    }
}
sprite_items.sort_by_key(|(depth, order, ordinal, detail, _)| {
    (*depth, *order, *ordinal, *detail)
});
let player_insertion = sprite_items
    .iter()
    .position(|(depth, _, _, _, _)| *depth > PLAYER_DEPTH)
    .unwrap_or(sprite_items.len());
let mut instances: Vec<_> = sprite_items
    .into_iter()
    .map(|(_, _, _, _, instance)| instance)
    .collect();
let white_pixel = image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 255, 255, 255]));
let white_texture = renderer.upload_sprite(&white_pixel);
let ground_tint = color_channels
    .get(&1001)
    .map(|channel| channel.rgba)
    .unwrap_or([0.0, 0.4, 1.0, 1.0]);
let background_id = if trigger_runtime.background_id > 0 {
    trigger_runtime.background_id as u32
} else {
    header_value(&package, "kA6")
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|id| (1..=59).contains(id))
        .unwrap_or(1)
};
let background_name = format!("game_bg_{background_id:02}_001");
let background_image = ["-hd", "-uhd", ""]
    .iter()
    .map(|suffix| assets.join(format!("{background_name}{suffix}.png")))
    .find(|path| path.exists())
    .and_then(|path| image::open(path).ok())
    .map(|image| image.to_rgba8());
let mut background_layer_count = 0usize;
if let Some(background_image) = background_image {
    let background_texture = renderer.upload_sprite(&background_image);
    let background_tint = color_channels
        .get(&1000)
        .map(|channel| channel.rgba)
        .unwrap_or([1.0, 1.0, 1.0, 1.0]);
    let tile_size = view_height.max(256.0);
    let parallax_left = view_left + camera_center_x * 0.9;
    let first = (parallax_left / tile_size).floor() as i32 - 1;
    let last = ((parallax_left + view_width) / tile_size).ceil() as i32 + 1;
    for index in first..=last {
        background_layer_count += 1;
        instances.insert(
            0,
            SpriteInstance {
                texture: background_texture,
                center_x: index as f32 * tile_size + tile_size * 0.5
                    - camera_center_x * 0.9,
                center_y: camera_center_y,
                width: tile_size,
                height: tile_size,
                rotation_degrees: 0.0,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: background_tint,
                screen_space: false,
                additive: false,
            },
        );
    }
}
instances.insert(
    background_layer_count,
    SpriteInstance {
        texture: white_texture,
        center_x: camera_center_x,
        center_y: (90.0 + view_bottom) * 0.5,
        width: view_width,
        height: (90.0 - view_bottom).max(0.0),
        rotation_degrees: 0.0,
        rotation_delta_degrees: 0.0,
        flip_x: false,
        flip_y: false,
        tint: [0.0, 0.0, 0.0, 1.0],
        screen_space: false,
        additive: false,
    },
);
let ground_id = if trigger_runtime.ground_id > 0 {
    trigger_runtime.ground_id as u32
} else {
    header_value(&package, "kA7")
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|id| (1..=22).contains(id))
        .unwrap_or(1)
};
let ground_name = format!("groundSquare_{ground_id:02}_001");
let ground_image = ["-hd", "-uhd", ""]
    .iter()
    .map(|suffix| assets.join(format!("{ground_name}{suffix}.png")))
    .find(|path| path.exists())
    .and_then(|path| image::open(path).ok())
    .map(|image| image.to_rgba8());
if let Some(ground_image) = ground_image {
    let ground_texture = renderer.upload_sprite(&ground_image);
    let first = (view_left / 128.0).floor() as i32 - 1;
    let last = (view_right / 128.0).ceil() as i32 + 1;
    for index in first..=last {
        instances.insert(
            background_layer_count + 1,
            SpriteInstance {
                texture: ground_texture,
                center_x: index as f32 * 128.0 + 64.0,
                center_y: 26.0,
                width: 128.0,
                height: 128.0,
                rotation_degrees: 0.0,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: ground_tint,
                screen_space: false,
                additive: false,
            },
        );
    }
} else {
    instances.insert(
        background_layer_count + 1,
        SpriteInstance {
            texture: white_texture,
            center_x: camera_center_x,
            center_y: 26.0,
            width: view_width,
            height: 128.0,
            rotation_degrees: 0.0,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: false,
            tint: ground_tint,
            screen_space: false,
            additive: false,
        },
    );
}
instances.insert(
    background_layer_count + 2,
    SpriteInstance {
        texture: white_texture,
        center_x: camera_center_x,
        center_y: 90.0,
        width: view_width,
        height: 1.0,
        rotation_degrees: 0.0,
        rotation_delta_degrees: 0.0,
        flip_x: false,
        flip_y: false,
        tint: color_channels
            .get(&1002)
            .map(|channel| channel.rgba)
            .unwrap_or([1.0, 1.0, 1.0, 1.0]),
        screen_space: false,
        additive: false,
    },
);
if trigger_runtime.player_visible {
    let mut players = vec![&player_state];
    if let Some(dual) = player_state.dual_player.as_deref() {
        players.push(dual);
    }
    for (player_index, render_state) in players.into_iter().enumerate() {
        let player_frame_name = match render_state.mode {
            GameMode::Ship => "ship_01_001.png",
            GameMode::Ball => "player_ball_01_001.png",
            GameMode::Ufo => "bird_01_001.png",
            GameMode::Wave => "dart_01_001.png",
            GameMode::Swing => "swing_01_001.png",
            GameMode::Cube | GameMode::Robot | GameMode::Spider => "player_01_001.png",
        };
        let Some(player_frame) = library.frame(player_frame_name) else {
            continue;
        };
        let player_texture = renderer.upload_sprite(player_frame);
        let player_layer = (player_insertion + 1 + player_index * 2).min(instances.len());
        let player_scale = if render_state.mini { 0.6 } else { 1.0 };
        instances.insert(player_layer, SpriteInstance {
            texture: player_texture,
            center_x: render_state.x as f32,
            center_y: render_state.y as f32,
            width: player_frame.width() as f32 * 0.5 * player_scale,
            height: player_frame.height() as f32 * 0.5 * player_scale,
            rotation_degrees: render_state.rotation,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: render_state.upside_down,
            // Reconstructed profile colours used by the reference viewer (game colours 13/24).
            tint: [185.0 / 255.0, 0.0, 1.0, 1.0],
            screen_space: false,
            additive: false,
        });
        if render_state.mode == GameMode::Cube
            && let Some(detail_frame) = library.frame("player_01_2_001.png")
        {
            let detail_texture = renderer.upload_sprite(detail_frame);
            instances.insert((player_layer + 1).min(instances.len()), SpriteInstance {
                texture: detail_texture,
                center_x: render_state.x as f32,
                center_y: render_state.y as f32,
                width: 6.5 * player_scale,
                height: 6.5 * player_scale,
                rotation_degrees: render_state.rotation,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: render_state.upside_down,
                tint: [125.0 / 255.0, 0.0, 125.0 / 255.0, 1.0],
                screen_space: false,
                additive: false,
            });
        }
    }
}
let (ui_instances, mut world_instances): (Vec<_>, Vec<_>) = instances
    .into_iter()
    .partition(|instance| instance.screen_space);
world_instances.extend(ui_instances);
let instances = world_instances;
renderer.draw_sprites(
    &instances,
    CameraStateLike {
        x: camera_center_x,
        y: camera_center_y,
        zoom: camera_zoom,
        offset_x: (trigger_runtime.camera_transform.offset[0] + trigger_runtime.camera_shake_offset[0]) as f32,
        offset_y: (trigger_runtime.camera_transform.offset[1] + trigger_runtime.camera_shake_offset[1]) as f32,
        rotation_degrees: trigger_runtime.camera_transform.rotation_degrees as f32,
        mirrored: kernel.mirrored,
    },
    {
        let color = color_channels
            .get(&1000)
            .map(|channel| channel.rgba)
            .unwrap_or([0.02, 0.03, 0.08, 1.0]);
        [
            f64::from(color[0]),
            f64::from(color[1]),
            f64::from(color[2]),
            1.0,
        ]
    },
)?;
renderer.readback()?.save(&output)?;
println!(
    "{}",
    serde_json::to_string_pretty(&serde_json::json!({
        "output": output,
        "objects": package.level.objects.len(),
        "simulated_ticks": ticks.min(player_state.tick),
        "player": {
            "x": player_state.x,
            "y": player_state.y,
            "mode": player_state.mode,
            "rotation": player_state.rotation,
            "dead": player_state.dead
        },
        "camera_bottom_left": camera,
        "camera_trigger_transform": {
            "zoom": trigger_runtime.camera_transform.zoom,
            "offset": trigger_runtime.camera_transform.offset,
            "rotation_degrees": trigger_runtime.camera_transform.rotation_degrees
        },
        "sprite_instances": instances.len(),
        "library_frames": library.len(),
        "missing_textures": missing_textures,
        "warning": "initial sprite compositor: exact generated-glow filtering, color-channel inheritance, child-object hierarchies and camera effects are incomplete"
    }))?
);
    Ok(())
}
