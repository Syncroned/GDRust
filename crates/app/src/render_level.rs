use std::path::PathBuf;

use std::collections::HashMap;

use anyhow::{Context, Result};
use gd_render::assets::{
    SpriteLibrary, load_object_animations, load_object_visuals, synthesize_glow_frame,
};
use gd_render::font::BitmapFont;
use gd_render::particles::{ParticleEmitter, load_particle_spec, strong_color};
use gd_render::sprites::SpriteInstance;
use gd_render::zorder::{PLAYER_DEPTH, object_depths};
use gd_render::{CameraStateLike, HeadlessRenderer};
use gd_level::LevelPackage;
use gd_sim::{
    AreaTintState, AreaTintValue, FollowCamera, GameMode, GameplayKernel, HsvAdjust, InputState,
    PhysicsKernel, PlayerState, PulseEffect, StaticLevelCollision, TriggerRuntime, TriggerScene,
    compute_ui_layout, transform_color,
};

use super::{
    configure_gameplay_kernel, header_value, platformer_mode, start_mode, start_speed,
};


pub(crate) const GAMEPLAY_INVISIBLE_OBJECT_IDS: &[i32] = &[
    144, 145, 146, 147, 204, 205, 206, 459, 673, 674, 740, 741, 742, 1340, 1341, 1342,
    1343, 1344, 1345, 1755, 1813, 1816, 1829, 1859, 2866, 3643,
];

#[derive(Clone, Copy)]
pub(crate) struct RenderChannel {
    pub rgba: [f32; 4],
    pub blend: bool,
}

fn scaled_hsv(adjust: HsvAdjust, progress: f64) -> HsvAdjust {
    HsvAdjust {
        h: adjust.h * progress,
        s: if adjust.s_abs {
            adjust.s * progress
        } else {
            1.0 + (adjust.s - 1.0) * progress
        },
        v: if adjust.v_abs {
            adjust.v * progress
        } else {
            1.0 + (adjust.v - 1.0) * progress
        },
        s_abs: adjust.s_abs,
        v_abs: adjust.v_abs,
    }
}

pub(crate) fn pulse_rgb(rgb: [f32; 3], pulse: &PulseEffect) -> [f32; 3] {
    let progress = pulse.progress();
    if let Some(adjust) = pulse.hsv {
        let adjust = if pulse.hsv_scaled {
            scaled_hsv(adjust, progress)
        } else {
            adjust
        };
        let transformed = transform_color(
            [f64::from(rgb[0]), f64::from(rgb[1]), f64::from(rgb[2])],
            adjust,
        );
        [
            rgb[0] + (transformed[0] as f32 - rgb[0]) * progress as f32,
            rgb[1] + (transformed[1] as f32 - rgb[1]) * progress as f32,
            rgb[2] + (transformed[2] as f32 - rgb[2]) * progress as f32,
        ]
    } else {
        [
            rgb[0] + (pulse.rgb[0] as f32 - rgb[0]) * progress as f32,
            rgb[1] + (pulse.rgb[1] as f32 - rgb[1]) * progress as f32,
            rgb[2] + (pulse.rgb[2] as f32 - rgb[2]) * progress as f32,
        ]
    }
}

pub(crate) fn apply_group_pulses(mut rgba: [f32; 4], detail: bool, pulses: &[&PulseEffect]) -> [f32; 4] {
    for pulse in pulses {
        if (pulse.main_only && detail) || (pulse.detail_only && !detail) {
            continue;
        }
        let rgb = pulse_rgb([rgba[0], rgba[1], rgba[2]], pulse);
        rgba[0] = rgb[0];
        rgba[1] = rgb[1];
        rgba[2] = rgb[2];
    }
    rgba
}

pub(crate) fn apply_area_tints(
    mut rgba: [f32; 4],
    detail: bool,
    tints: &[AreaTintState],
    channels: &std::collections::HashMap<i32, RenderChannel>,
) -> [f32; 4] {
    for tint in tints {
        if (tint.main_only && detail) || (tint.detail_only && !detail) {
            continue;
        }
        match tint.value {
            AreaTintValue::Rgb { channel, strength } => {
                let target = channels
                    .get(&channel)
                    .map(|channel| channel.rgba)
                    .unwrap_or([1.0, 1.0, 1.0, 1.0]);
                rgba[0] += (target[0] - rgba[0]) * strength as f32;
                rgba[1] += (target[1] - rgba[1]) * strength as f32;
                rgba[2] += (target[2] - rgba[2]) * strength as f32;
            }
            AreaTintValue::Hsv(adjust) => {
                let rgb = transform_color(
                    [f64::from(rgba[0]), f64::from(rgba[1]), f64::from(rgba[2])],
                    adjust,
                );
                rgba[0] = rgb[0] as f32;
                rgba[1] = rgb[1] as f32;
                rgba[2] = rgb[2] as f32;
            }
        }
    }
    rgba
}

pub(crate) fn level_color_channels(runtime: &TriggerRuntime) -> std::collections::HashMap<i32, RenderChannel> {
    let mut channels = std::collections::HashMap::new();
    for channel in 1..=1012 {
        let state = runtime.color_channel(channel);
        let mut rgb = state.rgb;
        if !runtime.scene.color_channels.contains_key(&channel) {
            if channel == 1005 {
                rgb = [175.0 / 255.0, 1.0, 0.0];
            } else if channel == 1006 {
                rgb = [0.0, 1.0, 1.0];
            }
        }
        channels.insert(
            channel,
            RenderChannel {
                rgba: [
                    rgb[0] as f32,
                    rgb[1] as f32,
                    rgb[2] as f32,
                    state.opacity as f32,
                ],
                blend: state.blend,
            },
        );
    }
    for pulse in &runtime.pulses {
        if pulse.is_group || pulse.progress() <= 0.0 {
            continue;
        }
        if let Some(channel) = channels.get_mut(&pulse.target) {
            let rgb = pulse_rgb([channel.rgba[0], channel.rgba[1], channel.rgba[2]], pulse);
            channel.rgba[0] = rgb[0];
            channel.rgba[1] = rgb[1];
            channel.rgba[2] = rgb[2];
        }
    }
    channels
}

pub(crate) fn object_channel(object: &gd_level::LevelObject, key: &str, fallback: i32) -> i32 {
    let value = object
        .get(key)
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    if value != 0 { value } else { fallback }
}

pub(crate) fn object_hsv(object: &gd_level::LevelObject, enabled_key: &str, value_key: &str) -> Option<HsvAdjust> {
    let enabled = object
        .get(enabled_key)
        .and_then(|value| value.parse::<i32>().ok())
        .unwrap_or(0);
    (enabled != 0)
        .then(|| object.get(value_key).and_then(HsvAdjust::parse))
        .flatten()
}

pub(crate) fn part_tint(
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
    if role == "base"
        && let Some(fixed) = visual.fixed_rgb
    {
        // Objects with a validated intrinsic tint (e.g. the legacy face
        // decorations) ignore level color channels entirely.
        return [
            fixed[0],
            fixed[1],
            fixed[2],
            resolve(base_channel)[3],
        ];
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

pub(crate) fn invisible_object_opacity(center_x: f32, player_x: f32) -> f32 {
    let proximity = (1.0 - (center_x - player_x).abs() / 120.0).clamp(0.0, 1.0);
    0.05 + 0.9 * proximity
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
    pub(crate) presses: Option<String>,
    /// Optional free-camera center x for static composition captures; when set the
    /// player death freeze is disabled and the follow camera is overridden.
    pub(crate) camera_x: Option<f64>,
    /// Optional free-camera center y for static composition captures; defaults to
    /// the standard ground-level view when unset.
    pub(crate) camera_y: Option<f64>,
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
        presses,
        camera_x,
        camera_y,
    } = request;
let package = LevelPackage::open(&path)
    .with_context(|| format!("failed to load {}", path.display()))?;
let mut visuals = load_object_visuals(&objects)
    .with_context(|| format!("failed to load {}", objects.display()))?;
let animations_path = objects.with_file_name("animations.json");
let animations = load_object_animations(&animations_path).unwrap_or_default();
let mut library = SpriteLibrary::load_hd(&assets)
    .with_context(|| format!("failed to load sprite sheets in {}", assets.display()))?;
// Auto-glow parity with the original's GameObject::addGlow: glow-eligible object
// ids whose visual definition lacks an explicit glow sprite still render a
// generated additive glow (a `<root>_glow_001.png` frame centered on the object).
// Id ranges mirror the decompiled decision tree documented in gdplayer-source.
const AUTOGLOW_IDS: &[(u32, u32)] = &[
    (1, 4), (6, 8), (35, 36), (39, 40), (44, 44), (62, 62), (65, 72), (74, 78),
    (81, 84), (90, 92), (95, 96), (103, 103), (116, 119), (121, 122), (140, 141),
    (143, 147), (160, 163), (165, 179), (183, 188), (192, 192), (194, 197),
    (200, 210), (212, 213), (215, 220), (247, 250), (252, 258), (260, 261),
    (263, 265), (267, 272), (274, 275), (289, 289), (291, 291), (294, 297),
    (299, 299), (301, 301), (305, 305), (307, 307), (309, 309), (311, 311),
    (315, 315), (317, 317), (321, 321), (323, 323), (326, 329), (331, 331),
    (333, 333), (337, 337), (339, 339), (343, 343), (345, 345), (349, 349),
    (351, 351), (353, 353), (355, 355), (369, 370), (373, 374), (392, 392),
    (397, 399), (458, 459), (467, 475), (483, 484), (492, 493), (651, 652),
    (661, 666), (673, 680), (709, 712), (726, 729), (740, 742), (1022, 1022),
    (1154, 1158), (1202, 1210), (1220, 1226), (1260, 1265), (1332, 1334),
    (1338, 1345), (1594, 1594), (1619, 1620), (1701, 1704), (1708, 1710),
    (1734, 1736), (1751, 1751), (1903, 1905), (1908, 1911), (3004, 3005),
    (3027, 3027),
];
let mut autoglow_count = 0u32;
for (id, visual) in visuals.iter_mut() {
    if !AUTOGLOW_IDS.iter().any(|&(lo, hi)| *id >= lo && *id <= hi) {
        continue;
    }
    if visual.sprites.iter().any(|part| part.role == "glow") {
        continue;
    }
    let root = visual.texture_name.clone();
    let glow_name = if let Some(stripped) = root.strip_suffix("_001.png") {
        format!("{stripped}_glow_001.png")
    } else {
        root.replace("_001.png", "_glow_001.png")
    };
    let dims = library
        .frame(&glow_name)
        .or_else(|| library.frame(&root))
        .map(|frame| (frame.width() as f32 / 2.0, frame.height() as f32 / 2.0));
    let Some((w, h)) = dims else { continue };
    visual.sprites.insert(0, gd_render::assets::ObjectSprite {
        texture_name: glow_name,
        role: "glow".to_string(),
        x: -w / 2.0,
        y: -h / 2.0,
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
    });
    autoglow_count += 1;
}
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
let supplemental_visual_count = {
    let library_ref = &library;
    gd_render::assets::supplement_missing_visuals(&mut visuals, |name| {
        library_ref.frame(name).map(|frame| (frame.width(), frame.height()))
    })
};
let expanded_child_count = {
    let library_ref = &library;
    gd_render::assets::expand_child_sprites(&mut visuals, |name| {
        library_ref.frame(name).map(|frame| (frame.width(), frame.height()))
    })
};
let font_id = header_value(&package, "kA18")
    .and_then(|value| value.parse::<u32>().ok())
    .filter(|id| *id <= 59)
    .unwrap_or(0);
let bitmap_font = BitmapFont::load(&assets, font_id).ok();
let mut renderer = HeadlessRenderer::new(width, height)?;
let mut drag_particles = load_particle_spec(assets.join("dragEffect.plist"))
    .ok()
    .map(|spec| ParticleEmitter::new(spec, 0x4744_5253_5452_u64));
let mut land_particles = load_particle_spec(assets.join("landEffect.plist"))
    .ok()
    .map(|spec| {
        [
            ParticleEmitter::new(spec, 0x4744_4c41_4e44_u64),
            ParticleEmitter::new(spec, 0x4744_4c41_4e45_u64),
        ]
    });
let mut ship_particles = load_particle_spec(assets.join("shipDragEffect.plist"))
    .ok()
    .map(|spec| ParticleEmitter::new(spec, 0x4744_5348_4950_u64));
let mut land_particle_index = 0usize;
let mut previous_on_ground = None;
let square_texture = image::open(assets.join("square.png"))
    .ok()
    .map(|image| image.to_rgba8())
    .map(|image| renderer.upload_sprite(&image));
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
// Real 2.2091 PC rendering uses a fixed pixel-per-unit scale rather than a
    // fixed visible height: the window shows however much of the world fits.
    // Live-capture calibration against real 2.2091 fullscreen gameplay
    // (2560x1920): the unrotated cube sprite measures ~158-166px of 1920px
    // vertical, consistent with the original fixed visible height of 360
    // world units at any resolution. An earlier fixed-pixels-per-unit
    // hypothesis was an artifact of a mislabeled capture crop.
    let logical_view_height = 360.0_f32;
let logical_view_width = logical_view_height * width as f32 / height as f32;
let follow_camera = FollowCamera {
    viewport_width: logical_view_width,
    ..FollowCamera::default()
};
let mut trigger_runtime = TriggerRuntime::new(TriggerScene::from_level(&package.level));
trigger_runtime.set_viewport(f64::from(logical_view_width), f64::from(logical_view_height));
kernel.sync_dynamic_collision(&trigger_runtime.scene, player_state.x, None);
let mut explosion: Option<gd_render::explosion::DeathExplosion> = None;
let mut explosion_spawned = false;
// Motion streak ribbon: recent player positions sampled per tick, rendered as
// rotated additive segments. Width/fade visually fitted against live captures.
let mut trail_history: Vec<(f32, f32, u64)> = Vec::new();
let press_schedule: Vec<(u64, u64)> = presses
    .as_deref()
    .map(|value| {
        value
            .split(',')
            .filter_map(|entry| {
                let entry = entry.trim();
                if let Some((t, d)) = entry.split_once(':') {
                    Some((t.parse::<u64>().ok()?, d.parse::<u64>().ok()?))
                } else {
                    Some((entry.parse::<u64>().ok()?, 8))
                }
            })
            .collect()
    })
    .unwrap_or_default();
for tick in 1..=ticks {
    let scripted = press_schedule
        .iter()
        .any(|&(start, dur)| tick >= start && tick < start + dur);
    let input_held = (hold && tick >= 2) || scripted;
    kernel.step(
        &mut player_state,
        InputState {
            jump_held: input_held,
            player2_jump_held: false,
            move_left_held: false,
            move_right_held: false,
        },
        1.0 / 240.0,
    );
    FollowCamera {
        padding: trigger_runtime.camera_mode_padding as f32,
        free_mode: trigger_runtime.camera_free_mode,
        mode_easing: trigger_runtime.camera_mode_easing as f32,
        ..follow_camera
    }
    .update_with_dt(&player_state, &mut camera, 1.0 / 240.0);
    // Composition captures advance trigger activation along the ideal player
    // timeline (spawn x plus the live forward speed times elapsed ticks), so
    // position-triggered color/BG tweens fire at the same tick they would in
    // gameplay and in-progress tweens show their true intermediate state, even
    // though the physics player dies early without input.
    let forward_speed = if player_state.velocity_x > 1.0 {
        player_state.velocity_x
    } else {
        311.5801048278809
    };
    let timeline_x = 15.0 + forward_speed * tick as f64 / 240.0;
    let trigger_x = player_state.x.max(timeline_x);
    trigger_runtime.advance_with_player_input(
        trigger_x,
        player_state.y,
        1.0 / 240.0,
        hold && tick == 2,
        hold && tick >= 2,
    );
    kernel.sync_dynamic_collision(&trigger_runtime.scene, player_state.x, None);
    if let (Some(emitter), Some(_)) = (&mut drag_particles, square_texture) {
        let flying = matches!(
            player_state.mode,
            GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
        );
        emitter.active = player_state.on_ground && !player_state.dead && !flying;
        // Ground-drag particles measure near-white in live captures
        // ((255,255,228) brightest), not the secondary icon color.
        let primary = strong_color([1.0, 1.0, 0.9]);
        emitter.spec.start_color = [primary[0], primary[1], primary[2], 1.0];
        let scale = player_state.scale as f32;
        let vertical_offset = (if player_state.upside_down { 13.0 } else { -13.0 }) * scale;
        emitter.set_position(
            player_state.x as f32 - 10.0 * scale,
            player_state.y as f32 + vertical_offset,
        );
        emitter.update(1.0 / 240.0);
    }
    if let (Some(emitter), Some(_)) = (&mut ship_particles, square_texture) {
        // Ship thruster particles: emitted continuously while the ship is alive
        // (frozen-capture yellow dots trailing behind the hull).
        emitter.active = player_state.mode == GameMode::Ship && !player_state.dead;
        let scale = player_state.scale as f32;
        emitter.set_position(
            player_state.x as f32 - 17.0 * scale,
            player_state.y as f32,
        );
        emitter.update(1.0 / 240.0);
    }
    if let (Some(emitters), Some(_)) = (&mut land_particles, square_texture) {
        let primary = strong_color([0.0, 0.85, 1.0]);
        let flip = if player_state.upside_down { -1.0 } else { 1.0 };
        let scale = player_state.scale as f32;
        for emitter in emitters.iter_mut() {
            emitter.spec.start_color = [primary[0], primary[1], primary[2], 1.0];
            emitter.spec.angle_degrees = 90.0 * flip;
            emitter.spec.gravity[1] = -500.0 * flip;
            emitter.set_position(
                player_state.x as f32,
                player_state.y as f32 - 15.0 * flip * scale,
            );
        }
        if player_state.on_ground
            && previous_on_ground == Some(false)
            && !player_state.dead
        {
            emitters[land_particle_index].reset_system();
            land_particle_index ^= 1;
        }
        for emitter in emitters.iter_mut() {
            emitter.update(1.0 / 240.0);
        }
    }
    if player_state.dead && !explosion_spawned {
        let mut spawned = gd_render::explosion::DeathExplosion::spawn(
            player_state.x as f32,
            player_state.y as f32,
            9,
            player_state.tick.max(1),
        );
        for fragment in &mut spawned.fragments {
            let piece_in_layer = fragment.piece % 9;
            let (offset_x, offset_y) = gd_render::explosion::piece_offset(
                piece_in_layer,
                3,
                30.0 * player_state.scale as f32,
                30.0 * player_state.scale as f32,
            );
            fragment.x += offset_x;
            fragment.y += offset_y;
        }
        explosion = Some(spawned);
        explosion_spawned = true;
    }
    if let Some(active) = explosion.as_mut() {
        active.update(1.0 / 240.0);
        if !active.alive() {
            explosion = None;
        }
    }
    if !player_state.dead {
        trail_history.push((player_state.x as f32, player_state.y as f32, tick));
    }
    let trail_cutoff = tick.saturating_sub(84);
    trail_history.retain(|(_, _, t)| *t >= trail_cutoff);
    previous_on_ground = Some(player_state.on_ground);
    if player_state.dead && camera_x.is_none() && explosion.is_none() && explosion_spawned {
        break;
    }
}
let color_channels = level_color_channels(&trigger_runtime);
let camera_zoom = trigger_runtime.camera_transform.zoom.max(0.05) as f32;
trigger_runtime.apply_camera_constraints(&mut camera, f64::from(camera_zoom));
if let Some(center_x) = camera_x {
    camera.x = (center_x - f64::from(logical_view_width) / (2.0 * f64::from(camera_zoom))) as f32;
    // Composition captures pin the vertical frame to the standard ground-level
    // view: the physics player dies early without input and its fall would
    // otherwise drag the camera into the subterranean void.
    camera.y = camera_y
        .map(|center_y| {
            (center_y - f64::from(logical_view_height) / (2.0 * f64::from(camera_zoom))) as f32
        })
        .unwrap_or(0.0);
}
let camera_center_x = camera.x + logical_view_width / (2.0 * camera_zoom);
let camera_center_y = camera.y + logical_view_height / (2.0 * camera_zoom);
let view_width = logical_view_width / camera_zoom;
let view_height = logical_view_height / camera_zoom;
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
let trigger_object_ordinals: std::collections::HashSet<usize> = trigger_runtime
    .scene
    .triggers
    .iter()
    .map(|trigger| trigger.ordinal)
    .collect();
let mut render_objects = Vec::new();
let mut text_objects = Vec::new();
for object in &package.level.objects {
    let Some(id) = object.id() else { continue };
    if trigger_object_ordinals.contains(&object.ordinal) {
        continue;
    }
    if id == 914 {
        text_objects.push(object);
        continue;
    }
    let Some(visual) = visuals.get(&(id as u32)) else {
        continue;
    };
    // Editor-only button icon textures (edit_*Btn) mark trigger/gameplay-invisible objects.
    // In gameplay these objects render nothing; unimplemented trigger families otherwise
    // leak their editor icons into the scene.
    if visual.texture_name.starts_with("edit_") {
        continue;
    }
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
        let half_width = logical_view_width * 0.5 / camera_zoom + cull_margin;
        let half_height = logical_view_height * 0.5 / camera_zoom + cull_margin;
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
    // Jump orbs throb continuously in the original. UNVERIFIED amplitude/period —
    // pending measurement; any gentle pulse is closer than a static ring.
    let orb_pulse = if matches!(object.id(), Some(36 | 84 | 141 | 1022 | 1330 | 1333 | 1594 | 1704 | 3004 | 3643)) {
        1.0 + 0.15 * (ticks as f32 / 240.0 * std::f32::consts::TAU / 0.8).sin()
    } else {
        1.0
    };
    let object_scale_x = object
        .get("128")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0)
        * uniform_scale
        * dynamic_scale[0]
        * orb_pulse;
    let object_scale_y = object
        .get("129")
        .and_then(|value| value.parse::<f32>().ok())
        .unwrap_or(1.0)
        * uniform_scale
        * dynamic_scale[1]
        * orb_pulse;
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
    // Continuous saw/blade spin: visual-only, constant-rate in the original.
    // UNVERIFIED rate — pending measurement from real-game captures.
    let saw_spin = if visual
        .sprites
        .iter()
        .any(|part| part.texture_name.contains("blade") || part.texture_name.contains("saw"))
    {
        ticks as f32 * 360.0 / 240.0
    } else {
        0.0
    };
    let object_rotation = object.rotation_degrees()
        + saw_spin
        + scene_object
            .map_or(0.0, |scene_object| scene_object.visual_rotation_offset() as f32);
    let object_flip_x = object.get("4") == Some("1");
    let object_flip_y = object.get("5") == Some("1");
    let glow_scale = std::env::var("GDRT_GLOW_SCALE")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(1.0);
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
        let placement_off_x = 0.0_f32;
        let placement_off_y = 0.0_f32;
        let mut local_center_x =
            (part.x + placement_off_x + part.w * 0.5) * object_scale_x;
        let mut local_center_y =
            (part.y + placement_off_y + part.h * 0.5) * object_scale_y;
        // Object flips mirror the whole composite, child positions included
        // (validated: flipY chain-ball decorations hang downward — the authored
        // assembly is upside-down). Centered single sprites are unaffected.
        if object_flip_x {
            local_center_x = -local_center_x;
        }
        if object_flip_y {
            local_center_y = -local_center_y;
        }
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
                width: frame_width
                    * object_scale_x.abs()
                    * part.sx.abs()
                    * if part.role == "glow" { glow_scale } else { 1.0 },
                height: frame_height
                    * object_scale_y.abs()
                    * part.sy.abs()
                    * if part.role == "glow" { glow_scale } else { 1.0 },
                rotation_degrees: if part.keep_upright {
                    part.rot
                } else {
                    object_rotation + part.rot
                },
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
                    if let Some(rgb) = part.rgb {
                        // Per-sprite intrinsic color (e.g. the yellow chain-ball):
                        // channel-independent, alpha preserved from the base tint.
                        tint = [
                            rgb[0] as f32 / 255.0,
                            rgb[1] as f32 / 255.0,
                            rgb[2] as f32 / 255.0,
                            tint[3],
                        ];
                    }
                    let group_pulses: Vec<&PulseEffect> = scene_object
                        .map(|scene_object| {
                            scene_object
                                .groups
                                .iter()
                                .flat_map(|group| {
                                    trigger_runtime.pulses.iter().filter(move |pulse| {
                                        pulse.is_group
                                            && pulse.target == *group
                                            && pulse.progress() > 0.0
                                    })
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    tint = apply_group_pulses(tint, detail, &group_pulses);
                    if let Some(scene_object) = scene_object {
                        tint = apply_area_tints(
                            tint,
                            detail,
                            &scene_object.area_tints,
                            &color_channels,
                        );
                    }
                    if part.role == "base" && part.texture_name.starts_with("spike_") {
                        // VALIDATED two-layer model (frozen-722 quantitative scan, wy110
                        // mid-spike): real interior brightness/bg = 0.53 even where the
                        // texture is opaque — a uniform ~0.5 object alpha on top of the
                        // texture's own vertical alpha gradient. Cross-check: the white
                        // edge outline peaks at rgb-sum 533 in real, exactly matching
                        // 0.5-alpha white over the violet bg (no additive contribution at
                        // the edge core). Do NOT remove this again — texture-only renders
                        // interiors pure black where real shows translucent violet.
                        tint[3] *= std::env::var("GDRT_BASE_ALPHA")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(0.5);
                    }
                    if part.role == "glow" {
                        // gdplayer-reference semantics: the additive glow sprite renders
                        // with the unmodified channel rgba — the softness lives in the
                        // glow texture itself, not in a global intensity factor.
                        // Empirically fitted against frozen real-2.2091 scans: 0.3
                        // reproduces both the hollow-interior contribution (real ~26
                        // vs base ~154) and the outer-halo rise profile at spike edges.
                        // 1.0 over-floods interiors ~5x; exact mechanism unknown
                        // (possibly object-opacity propagation to glow in the original).
                        let la = std::env::var("GDRT_GLOW_ALPHA")
                            .ok()
                            .and_then(|v| v.parse::<f32>().ok())
                            .unwrap_or(0.3);
                        tint[3] *= la;
                        tint[0] *= la;
                        tint[1] *= la;
                        tint[2] *= la;
                    }
                    tint[3] *= object_alpha;
                    if GAMEPLAY_INVISIBLE_OBJECT_IDS.contains(&object.id().unwrap_or(-1)) {
                        tint[3] *= invisible_object_opacity(
                            base_x + dynamic_position[0] + rotated_center_x,
                            player_state.x as f32,
                        );
                    }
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
let object_instance_count = instances.len();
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
let background_image = ["-uhd", "-hd", ""]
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
    // 2.2 tiles the background texture with horizontal REPEAT. Measured against
    // a SIGSTOP-frozen, memory-position-calibrated real 2.2091 fullscreen frame
    // (2560x1920, 5.333px/u): the uhd texture repeat spans 3072 screen px, i.e.
    // exactly 576.0 world units (fit correlation 0.84 across the full strip),
    // and the zero-constant parallax-0.9 phase then matches within 0.8 units.
    let tile_size = 576.0_f32;
    // Texture-row anchoring against the real fullscreen capture: the bg
    // texture's bright plateau (image rows 1536-1792) sits just above the
    // ground line in real gameplay, pinning world y=90 to texture row ~1574
    // (tile fraction 0.231 from the tile bottom). Verified self-consistent
    // across three independent row luminance ratios.
    let tile_y_offset = std::env::var("GDRT_BG_YOFF")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(0.0);
    let parallax_left = view_left + camera_center_x * 0.9;
    let first = (parallax_left / tile_size).floor() as i32 - 1;
    let last = ((parallax_left + view_width) / tile_size).ceil() as i32 + 1;
    // Vertical anchoring measured against frozen 2.2091 captures: the mosaic
    // scrolls vertically at parallax 0.9 (same as horizontal), not fully
    // screen-fixed. Proof: at camera-y 293 (x4500 pair) the sim's full-scroll
    // anchor overshoots by 11.4u = exactly 0.1x the 113u camera delta; at
    // camera-y 320 same analysis. At the default height no correction appears.
    let view_bottom = camera_center_y - view_height * 0.5;
    let row_first = (view_bottom / tile_size).floor() as i32 - 1;
    let row_last = ((view_bottom + view_height) / tile_size).ceil() as i32 + 1;
    let vertical_anchor = (camera_center_y - 180.0) * 0.9;
    for row in row_first..=row_last {
        for index in first..=last {
            background_layer_count += 1;
            instances.insert(
                0,
                SpriteInstance {
                    texture: background_texture,
                    center_x: index as f32 * tile_size + tile_size * 0.5
                        - camera_center_x * 0.9
                        + 63.05,  // bg phase: recalibrated against natural-play frozen capture at camera-x 2076 (was 9.75 from a misaligned earlier pair)
                    center_y: row as f32 * tile_size + tile_size * 0.5 + tile_y_offset + vertical_anchor,
                    width: tile_size,
                    height: tile_size,
                    rotation_degrees: 0.0,
                    rotation_delta_degrees: 0.0,
                    // createBackground sets wrapS/wrapT to GL_MIRRORED_REPEAT for
                    // most background ids: alternate tiles mirror on each axis.
                    flip_x: index % 2 != 0,
                    flip_y: row % 2 != 0,
                    tint: background_tint,
                    screen_space: false,
                    additive: false,
                },
            );
        }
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
    // The ground strip tiles downward without bound in the original: the
    // underground texture repeats in full rows below the surface row, which a
    // single-row strip cannot cover when the camera looks deep.
    let row_first = ((view_bottom - 90.0) / 128.0).floor() as i32 - 1;
    let ground_y_off = std::env::var("GDRT_GROUND_YOFF")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(0.0);
    for index in first..=last {
        for row in row_first..=0 {
            instances.insert(
                background_layer_count + 1,
                SpriteInstance {
                    texture: ground_texture,
                    center_x: index as f32 * 128.0 + 64.0,
                    center_y: 26.0 + ground_y_off + row as f32 * 128.0,
                    width: 128.0,
                    height: 128.0 * std::env::var("GDRT_GROUND_VSCALE")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(1.0),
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
let line_state = color_channels.get(&1002);
let line_tint = line_state
    .map(|channel| channel.rgba)
    .unwrap_or([1.0, 1.0, 1.0, 1.0]);
// Frozen-real measurement: the real ground line is composited ADDITIVELY
// (channel 1002 blend=true). Its two-tier brightness (bright core over the
// violet bg, dimmer band over the dark underground) emerges naturally from
// additive compositing over the differing backgrounds — the floorLine texture
// itself is uniform rgb(186) alpha 0.8.
let line_additive = line_state
    .map(|channel| channel.blend)
    .unwrap_or(true);
if let Some(line_frame) = library.frame("floorLine_001.png") {
    let line_texture = renderer.upload_sprite(line_frame);
    // The stock floor-line texture is a single horizontally stretched screen-width strip;
    // its opaque center and fading endpoints are not a repeating world-space tile.
    instances.insert(
        background_layer_count + 2,
        SpriteInstance {
            texture: line_texture,
            center_x: camera_center_x,
            center_y: 90.75,
            width: view_width,
            height: line_frame.height() as f32 * if line_frame.height() > 3 { 0.25 } else { 0.5 },
            rotation_degrees: 0.0,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: false,
            tint: line_tint,
            screen_space: false,
            additive: line_additive,
        },
    );
} else {
    instances.insert(
        background_layer_count + 2,
        SpriteInstance {
            texture: white_texture,
            center_x: camera_center_x,
            center_y: 90.0,
            width: view_width,
            height: 1.5,
            rotation_degrees: 0.0,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: false,
            tint: line_tint,
            screen_space: false,
            additive: false,
        },
    );
}
if let Some(texture) = square_texture {
    let particle_visuals = drag_particles
        .iter()
        .flat_map(|emitter| emitter.visuals())
        .chain(
            land_particles
                .iter()
                .flat_map(|emitters| emitters.iter())
                .flat_map(|emitter| emitter.visuals()),
        )
        .chain(ship_particles.iter().flat_map(|emitter| emitter.visuals()));
    for particle in particle_visuals {
        instances.insert(
            (background_layer_count + 3).min(instances.len()),
            SpriteInstance {
                texture,
                center_x: particle.x,
                center_y: particle.y,
                width: particle.size,
                height: particle.size,
                rotation_degrees: 0.0,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: particle.rgba,
                screen_space: false,
                additive: particle.additive,
            },
        );
    }
}
// The ribbon streak belongs to the flying modes: frozen 2.2091 captures show
// no ribbon behind the cube either grounded or mid-jump — cube trailing is
// drag particles only.
let mut streak_sprites: Vec<SpriteInstance> = Vec::new();
let ribbon_mode = matches!(
    player_state.mode,
    GameMode::Ship | GameMode::Ufo | GameMode::Wave | GameMode::Swing
);
if ribbon_mode && trail_history.len() > 2 {
    if let Ok(streak_image) = image::open(assets.join("streak_01_001.png")) {
        let streak_rgba = streak_image.to_rgba8();
        let streak_tex = renderer.upload_sprite(&streak_rgba);
        let last_tick = ticks;
        for window in trail_history.windows(2) {
            let (x0, y0, t0) = window[0];
            let (x1, y1, _t1) = window[1];
            let dx = x1 - x0;
            let dy = y1 - y0;
            let length = (dx * dx + dy * dy).sqrt();
            if length < 0.05 {
                continue;
            }
            let age_fraction = (last_tick - t0) as f32 / 84.0;
            let alpha = (1.0 - age_fraction) * 0.18;
            if alpha <= 0.01 {
                continue;
            }
            let angle = dy.atan2(dx).to_degrees();
            streak_sprites.push(SpriteInstance {
                texture: streak_tex,
                center_x: (x0 + x1) * 0.5,
                center_y: (y0 + y1) * 0.5,
                width: length * 2.0,
                height: 7.0,
                rotation_degrees: angle,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: [1.0, 1.0, 1.0, alpha],
                screen_space: false,
                additive: true,
            });
        }
    }
}
if let Some(active) = &explosion {
    let bubble_opacity = gd_render::explosion::bubble_opacity(active.age_seconds);
    if bubble_opacity > 0.0 {
        let radius = gd_render::explosion::bubble_radius(active.age_seconds);
        let texture = renderer.upload_sprite(&gd_render::explosion::bubble_texture(128));
        instances.push(SpriteInstance {
            texture,
            center_x: active.origin_x,
            center_y: active.origin_y,
            width: radius * 2.0,
            height: radius * 2.0,
            rotation_degrees: 0.0,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: false,
            tint: [1.0, 1.0, 1.0, bubble_opacity],
            screen_space: false,
            additive: true,
        });
    }
    let opacity = active.opacity();
    let scale = player_state.scale as f32;
    let primary_frame = library.frame("player_01_001.png");
    let secondary_frame = library.frame("player_01_2_001.png");
    for fragment in &active.fragments {
        let piece_in_layer = fragment.piece % 9;
        let source = if fragment.layer == 0 {
            primary_frame
        } else {
            secondary_frame
        };
        let Some(source) = source else { continue };
        let grid = 3u32;
        let piece_w = source.width() / grid;
        let piece_h = source.height() / grid;
        let row = (piece_in_layer as u32) / grid;
        let column = (piece_in_layer as u32) % grid;
        let x0 = column * piece_w;
        let y0 = row * piece_h;
        let mut piece = image::RgbaImage::new(piece_w, piece_h);
        for y in 0..piece_h {
            for x in 0..piece_w {
                piece.put_pixel(x, y, *source.get_pixel(x0 + x, y0 + y));
            }
        }
        let texture = renderer.upload_sprite(&piece);
        let mut tint = if fragment.layer == 0 {
            [175.0 / 255.0, 1.0, 0.0, 1.0]
        } else {
            [0.0, 1.0, 1.0, 1.0]
        };
        tint[3] *= opacity;
        instances.push(SpriteInstance {
            texture,
            center_x: fragment.x,
            center_y: fragment.y,
            width: piece_w as f32 * 0.5 * scale,
            height: piece_h as f32 * 0.5 * scale,
            rotation_degrees: fragment.rotation,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: false,
            tint,
            screen_space: false,
            additive: false,
        });
    }
}
if let Some(texture) = square_texture {
    // Ambient sparkle particles: frozen 2.2091 captures show small bright
    // square motes scattered across the playfield in ship corridors and
    // elsewhere. They are camera-anchored with a slow per-mote drift and
    // twinkle; positions are inherently stochastic in the original, so this
    // reproduces the look rather than exact positions.
    let mut seed = 0x9e3779b9u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    for _ in 0..24 {
        let hx = next() as f32 / u32::MAX as f32;
        let hy = next() as f32 / u32::MAX as f32;
        let hs = next() as f32 / u32::MAX as f32;
        let hp = next() as f32 / u32::MAX as f32;
        let drift_x = (ticks as f32 * 0.02 * (0.5 + hs)) % view_width;
        let px = camera_center_x - view_width * 0.5 + ((hx * view_width + drift_x) % view_width);
        let py = camera_center_y - view_height * 0.5 + hy * view_height
            + (ticks as f32 * 0.008 * hp).sin() * 8.0;
        let twinkle = 0.75 + 0.25 * (ticks as f32 * 0.06 + hp * 20.0).sin();
        // Frozen-capture comparison (x8800): real motes are bright saturated
        // yellow squares ~3-5u, clearly visible — dim pinkish dots read wrong.
        let size = 2.6 + hs * 2.4;
        instances.push(SpriteInstance {
            texture,
            center_x: px,
            center_y: py,
            width: size,
            height: size,
            rotation_degrees: 0.0,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: false,
            tint: [1.0, 1.0, 0.35, 0.95 * twinkle],
            screen_space: false,
            additive: true,
        });
    }
}
if trigger_runtime.player_visible && !player_state.dead && player_state.mode == GameMode::Ship {
    // Ship thruster fire: animated flame sprite trailing behind the hull,
    // tinted by the secondary icon color. The original cycles a small
    // shipfire frame set at a few ticks per frame.
    let fire_frame_index = (ticks as usize / 3) % 9 + 1;
    let fire_name = format!("shipfire02_{:03}.png", fire_frame_index);
    if let Ok(fire_image) = image::open(assets.join(&fire_name)) {
        let fire_rgba = fire_image.to_rgba8();
        // Fire frames are tall (46x92) with the flame pointing up; the original
        // rotates them horizontal so the flame trails behind the hull. The
        // compositor rotates about the sprite center, so scale the long axis
        // to roughly hull length.
        let fire_scale = 25.0 / fire_rgba.height() as f32;
        let fire_w = fire_rgba.width() as f32 * fire_scale;
        let fire_h = fire_rgba.height() as f32 * fire_scale;
        let fire_tex = renderer.upload_sprite(&fire_rgba);
        let scale = player_state.scale as f32;
        instances.push(SpriteInstance {
            texture: fire_tex,
            center_x: player_state.x as f32 - 20.0 * scale,
            center_y: player_state.y as f32,
            width: fire_w * scale,
            height: fire_h * scale,
            rotation_degrees: if player_state.upside_down { 270.0 } else { 90.0 },
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: false,
            tint: [0.0, 1.0, 1.0, 1.0], // secondary icon color
            screen_space: false,
            additive: false,
        });
    }
}
if trigger_runtime.player_visible && !player_state.dead {
    // Ship visual tilt follows vertical velocity (zero while riding a
    // surface); the physics `rotation` field only tracks cube-style spins.
    let mut visual_state;
    let player_ref = if player_state.mode == GameMode::Ship {
        visual_state = player_state.clone();
        let tilt = (-player_state.velocity_y as f32 * 0.1).clamp(-70.0, 70.0);
        visual_state.rotation = if player_state.upside_down { -tilt } else { tilt };
        &visual_state
    } else {
        &player_state
    };
    let mut players = vec![player_ref];
    if let Some(dual) = player_state.dual_player.as_deref() {
        players.push(dual);
    }
    for (player_index, render_state) in players.into_iter().enumerate() {
        let environment_instance_count = instances.len() - object_instance_count;
        let player_layer = (environment_instance_count + player_insertion + player_index * 8)
            .min(instances.len());
        // The motion streak belongs behind the player icon: inserting it at the same
        // layer before the icon keeps the additive ribbon out of the cube interior.
        if player_index == 0 && !streak_sprites.is_empty() {
            let streak_layer = player_layer.min(instances.len());
            for (offset, sprite) in streak_sprites.drain(..).enumerate() {
                instances.insert((streak_layer + offset).min(instances.len()), sprite);
            }
        }
        crate::player_icon::insert_player_icon(
            &mut instances,
            &mut |_name, frame| renderer.upload_sprite(frame),
            &library,
            render_state,
            player_layer,
            // Player icon colors are save-data preferences, not level color channels
            // 1005/1006; those channels only let level objects reference the current
            // player colors. Until save-file parsing exists use a fresh installation's
            // default green/cyan icon colors.
            [175.0 / 255.0, 1.0, 0.0, 1.0],
            [0.0, 1.0, 1.0, 1.0],
        );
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
        "supplemental_visuals": supplemental_visual_count,
        "library_frames": library.len(),
        "missing_textures": missing_textures,
        "color_channels": trigger_runtime
            .scene
            .color_channels
            .iter()
            .map(|(id, state)| (*id, [state.rgb[0], state.rgb[1], state.rgb[2], state.opacity, if state.blend { 1.0 } else { 0.0 }]))
            .collect::<std::collections::BTreeMap<_, _>>(),
        "warning": "initial sprite compositor: exact generated-glow filtering, color-channel inheritance, child-object hierarchies and camera effects are incomplete"
    }))?
);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        apply_area_tints, apply_group_pulses, invisible_object_opacity, level_color_channels,
        pulse_rgb, scaled_hsv,
    };
    use gd_sim::{HsvAdjust, PulseEffect};

    fn pulse(progress_time: f64) -> PulseEffect {
        PulseEffect {
            target: 1,
            is_group: false,
            rgb: [1.0, 0.0, 0.0],
            hsv: None,
            hsv_scaled: true,
            main_only: false,
            detail_only: false,
            elapsed: progress_time,
            fade_in: 1.0,
            hold: 0.0,
            fade_out: 0.0,
        }
    }

    #[test]
    fn rgb_pulse_lerps_by_envelope_progress() {
        let rgb = pulse_rgb([1.0, 1.0, 1.0], &pulse(0.5));
        assert!((rgb[0] - 1.0).abs() < 0.000_001);
        assert!((rgb[1] - 0.5).abs() < 0.000_001);
        assert!((rgb[2] - 0.5).abs() < 0.000_001);
    }




    #[test]
    fn invisible_objects_flash_by_horizontal_player_proximity() {
        assert_eq!(invisible_object_opacity(100.0, -20.0), 0.05);
        assert!((invisible_object_opacity(100.0, 100.0) - 0.95).abs() < 0.000_001);
        assert!((invisible_object_opacity(100.0, 160.0) - 0.5).abs() < 0.000_001);
    }

    #[test]
    fn area_rgb_tint_lerps_toward_channel_color() {
        let mut channels = std::collections::HashMap::new();
        channels.insert(
            1,
            super::RenderChannel {
                rgba: [1.0, 0.0, 0.0, 1.0],
                blend: false,
            },
        );
        let tint = gd_sim::AreaTintState {
            value: gd_sim::AreaTintValue::Rgb {
                channel: 1,
                strength: 0.5,
            },
            main_only: false,
            detail_only: false,
        };
        let rgba = apply_area_tints([1.0, 1.0, 1.0, 1.0], false, &[tint], &channels);
        assert_eq!(rgba[0], 1.0);
        assert_eq!(rgba[1], 0.5);
        assert_eq!(rgba[2], 0.5);
    }

    #[test]
    fn channel_pulse_modifies_rendered_channel_color() {
        let level = gd_level::parse_level_data(
            "kA6,0;1,1006,2,10,3,15,7,255,8,0,9,0,45,0,46,10,47,0,51,1;",
        );
        let mut runtime = gd_sim::TriggerRuntime::new(gd_sim::TriggerScene::from_level(&level));
        runtime.advance_with_player_input(20.0, 105.0, 1.0 / 240.0, false, false);
        let channels = level_color_channels(&runtime);
        let rgba = channels.get(&1).unwrap().rgba;
        assert_eq!(rgba[0], 1.0);
        assert_eq!(rgba[1], 0.0);
        assert_eq!(rgba[2], 0.0);
    }


    #[test]
    fn undefined_player_channels_use_geometry_dash_default_colors() {
        let level = gd_level::parse_level_data("kA6,0;");
        let runtime = gd_sim::TriggerRuntime::new(gd_sim::TriggerScene::from_level(&level));
        let channels = level_color_channels(&runtime);
        let primary = channels.get(&1005).unwrap().rgba;
        let secondary = channels.get(&1006).unwrap().rgba;
        assert!((primary[0] - 175.0 / 255.0).abs() < 0.000_001);
        assert_eq!(primary[1], 1.0);
        assert_eq!(primary[2], 0.0);
        assert_eq!(secondary, [0.0, 1.0, 1.0, 1.0]);

        let custom = gd_level::parse_level_data("kS38,1_12_2_34_3_56_6_1005;");
        let runtime = gd_sim::TriggerRuntime::new(gd_sim::TriggerScene::from_level(&custom));
        let channels = level_color_channels(&runtime);
        let primary = channels.get(&1005).unwrap().rgba;
        assert!((primary[0] - 12.0 / 255.0).abs() < 0.000_001);
        assert!((primary[1] - 34.0 / 255.0).abs() < 0.000_001);
        assert!((primary[2] - 56.0 / 255.0).abs() < 0.000_001);
    }

    #[test]
    fn hsv_pulse_scales_relative_adjustments_by_progress() {
        let adjust = scaled_hsv(
            HsvAdjust {
                h: 20.0,
                s: 2.0,
                v: 0.5,
                s_abs: false,
                v_abs: true,
            },
            0.5,
        );
        assert_eq!(adjust.h, 10.0);
        assert_eq!(adjust.s, 1.5);
        assert_eq!(adjust.v, 0.25);
    }

    #[test]
    fn group_pulse_respects_main_and_detail_gates() {
        let mut main_only = pulse(1.0);
        main_only.main_only = true;
        let pulses = [&main_only];
        assert_eq!(apply_group_pulses([1.0; 4], false, &pulses)[1], 0.0);
        assert_eq!(apply_group_pulses([1.0; 4], true, &pulses)[1], 1.0);
    }
}
