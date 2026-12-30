//! Interactive windowed level player.
//!
//! Renders the level through the same sprite library/compositing vocabulary as the
//! headless pipeline and drives the full `GameplayKernel` at the canonical 240 Hz
//! fixed step. Visual trigger effects (move/rotate tween rendering, pulses,
//! particles, text objects) are static or absent in this first version; every
//! physics-affecting system executes fully because it runs inside the simulation
//! kernel. The simplifications are documented in VISUAL_PARITY.md.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use anyhow::{Context, Result};
use gd_level::LevelPackage;
use gd_render::assets::{
    SpriteLibrary, load_object_visuals, supplement_missing_visuals, synthesize_glow_frame,
};
use gd_render::particles::{ParticleEmitter, load_particle_spec, strong_color};
use gd_render::sprites::{SpriteInstance, SpriteRenderer, SpriteTextureId};
use gd_render::zorder::object_depths;
use gd_render::CameraStateLike;
use gd_sim::{
    FollowCamera, GameplayKernel, InputState, PhysicsKernel, PlayerState, StaticLevelCollision,
    TriggerRuntime, TriggerScene,
};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use super::{configure_gameplay_kernel, header_value, platformer_mode, start_mode, start_speed};

const FIXED_DT: f64 = 1.0 / 240.0;

pub(crate) struct PlayRequest {
    pub path: PathBuf,
    pub assets: PathBuf,
    pub objects: PathBuf,
}

struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    sprites: SpriteRenderer,
}

struct StaticSprite {
    depth: i32,
    z_order: i32,
    instance: SpriteInstance,
    object_index: usize,
    role: String,
    ordinal: usize,
    static_width: f32,
    static_height: f32,
    texture_name: String,
    object_id: i32,
}

struct StartParams {
    speed: gd_sim::PlayerSpeed,
    platformer: bool,
    collision: StaticLevelCollision,
    start_mode: gd_sim::GameMode,
    mini: bool,
    upside_down: bool,
    trigger_scene: TriggerScene,
}

struct Resources {
    package: LevelPackage,
    visuals: std::collections::HashMap<u32, gd_render::assets::ObjectVisuals>,
}

struct PlayApp {
    resources: Option<Resources>,
    window: Option<Arc<Window>>,
    gpu: Option<Gpu>,
    library: SpriteLibrary,
    statics: Vec<StaticSprite>,
    white_texture: Option<SpriteTextureId>,
    line_texture: Option<SpriteTextureId>,
    ground_texture: Option<SpriteTextureId>,
    bg_texture: Option<SpriteTextureId>,
    icon_textures: std::collections::HashMap<String, SpriteTextureId>,
    texture_cache: std::collections::HashMap<String, SpriteTextureId>,
    animations: std::collections::HashMap<i32, gd_render::assets::ObjectAnimation>,
    animation_clock: f64,
    assets_dir: PathBuf,
    kernel: GameplayKernel,
    start_params: StartParams,
    drag_particles: Option<ParticleEmitter>,
    land_particles: Option<[ParticleEmitter; 2]>,
    ship_drag_particles: Option<ParticleEmitter>,
    explode_particles: Option<ParticleEmitter>,
    land_particle_index: usize,
    previous_on_ground: Option<bool>,
    square_texture: Option<SpriteTextureId>,
    explosion: Option<gd_render::explosion::DeathExplosion>,
    explosion_textures: Vec<SpriteTextureId>,
    bubble_texture: Option<SpriteTextureId>,
    /// Live jump ring/pad activation flashes: (x, y, age_seconds). The original
    /// pulses a quick expanding additive ring at the activation point.
    activation_flashes: Vec<(f32, f32, f32)>,
    /// Resolved level music file (resources backup mp3) and the playback child.
    music_path: Option<std::path::PathBuf>,
    music_child: Option<std::process::Child>,
    music_booted: bool,
    /// Level end x used for the top progress bar fill fraction.
    level_end_x: f32,
    /// Attempt counter and the screen-center ATTEMPT flash texture/age. The
    /// original flashes the attempt number at every respawn for ~1.2 seconds.
    attempt_number: u32,
    attempt_texture: Option<SpriteTextureId>,
    attempt_flash_age: f32,
    attempt_size: [f32; 2],
    trail_texture: Option<SpriteTextureId>,
    trail_history: Vec<(f32, f32)>,
    tick_count: u64,
    was_dead: bool,
    player: PlayerState,
    camera: FollowCamera,
    sim_camera: gd_sim::CameraState,
    camera_state: CameraStateLike,
    trigger_runtime: TriggerRuntime,
    jump_held: bool,
    left_held: bool,
    right_held: bool,
    accumulator: f64,
    last_frame: Instant,
    dead_timer: f64,
    bg: [f32; 4],
    ground_tint: [f32; 4],
    line_tint: [f32; 4],
}

fn channel_rgb(package: &LevelPackage, key: &str, fallback: [f32; 3]) -> [f32; 3] {
    let Some(raw) = header_value(package, key) else {
        return fallback;
    };
    // kA6/kA7 encode "r,g,b" ints semicolon/comma separated in modern levels;
    // legacy levels use packed integers. Accept the common triple form.
    let parts: Vec<f32> = raw
        .split([',', ';', '_'])
        .filter_map(|part| part.parse::<f32>().ok())
        .collect();
    if parts.len() >= 3 {
        [parts[0] / 255.0, parts[1] / 255.0, parts[2] / 255.0]
    } else {
        fallback
    }
}

fn resources_level_name(package: &LevelPackage) -> Option<String> {
    package.metadata_text("k2").map(str::to_owned)
}

/// Official soundtrack file names indexed by the custom-level kA8 song id.
/// Song names are camel-cased level names except for a few irregular files.
fn official_song_file(song_id: u32) -> Option<&'static str> {
    Some(match song_id {
        0 => "StereoMadness.mp3",
        1 => "BackOnTrack.mp3",
        2 => "Polargeist.mp3",
        3 => "DryOut.mp3",
        4 => "BaseAfterBase.mp3",
        5 => "CantLetGo.mp3",
        6 => "Jumper.mp3",
        7 => "TimeMachine.mp3",
        8 => "Cycles.mp3",
        9 => "xStep.mp3",
        10 => "Clutterfunk.mp3",
        11 => "TheoryOfEverything.mp3",
        12 => "Electroman.mp3",
        13 => "Clubstep.mp3",
        14 => "Electrodynamix.mp3",
        15 => "HexagonForce.mp3",
        16 => "BlastProcessing.mp3",
        17 => "TheoryOfEverything2.mp3",
        18 => "GeometricalDominator.mp3",
        19 => "Deadlocked.mp3",
        20 => "Fingerdash.mp3",
        21 => "Dash.mp3",
        _ => return None,
    })
}

fn camelize_level_name(name: &str) -> String {
    name.split(|c: char| c == '-' || c == ' ' || c == '_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

fn resolve_music_path(
    assets: &std::path::Path,
    level_name: Option<&str>,
    package: &LevelPackage,
) -> Option<std::path::PathBuf> {
    // 1. Level-name match (official levels carry their name in metadata k2).
    if let Some(name) = level_name {
        let camel = camelize_level_name(name);
        let candidate = assets.join(format!("{camel}.mp3"));
        if candidate.exists() {
            return Some(candidate);
        }
    }
    // 2. Custom-level embedded song id (header kA8); absent means the default
    //    Stereo Madness only when the level actually uses it — kA8 0 is the default
    //    value in the header even when unused, so require a nonzero id here.
    if let Some(id) = header_value(package, "kA8").and_then(|v| v.parse::<u32>().ok()) {
        if id > 0 {
            if let Some(file) = official_song_file(id) {
                let candidate = assets.join(file);
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

fn spawn_music(path: &std::path::Path) -> Option<std::process::Child> {
    std::process::Command::new("ffplay")
        .args(["-nodisp", "-autoexit", "-loglevel", "quiet"])
        .arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()
}

pub(crate) fn play_command(request: PlayRequest) -> Result<()> {
    let PlayRequest { path, assets, objects } = request;
    let boot = std::time::Instant::now();

    let package = LevelPackage::open(&path)
        .with_context(|| format!("failed to load {}", path.display()))?;
    let mut visuals = load_object_visuals(&objects)
        .with_context(|| format!("failed to load {}", objects.display()))?;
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
    {
        let library_ref = &library;
        supplement_missing_visuals(&mut visuals, |name| {
            library_ref.frame(name).map(|frame| (frame.width(), frame.height()))
        });
    }

    let animations = gd_render::assets::load_object_animations(objects.with_file_name("animations.json"))
        .unwrap_or_default();
    eprintln!("[play] load+assets {:?}", boot.elapsed());
    let collision = StaticLevelCollision::from_level(&package.level);
    let trigger_scene = TriggerScene::from_level(&package.level);
    let mut kernel = GameplayKernel::normal_speed();
    kernel.set_speed(start_speed(&package));
    kernel.set_platformer(platformer_mode(&package));
    configure_gameplay_kernel(&mut kernel, &collision);
    let mut player = PlayerState {
        y: 105.0,
        ..PlayerState::default()
    };
    kernel.set_start_mode(&mut player, start_mode(&package));
    player.mini = header_value(&package, "kA3") == Some("1");
    player.scale = if player.mini { 0.6 } else { 1.0 };
    player.upside_down = header_value(&package, "kA11") == Some("1");
    let start_params = StartParams {
        speed: start_speed(&package),
        platformer: platformer_mode(&package),
        collision: collision.clone(),
        start_mode: start_mode(&package),
        mini: player.mini,
        upside_down: player.upside_down,
        trigger_scene: trigger_scene.clone(),
    };
    let trigger_runtime = TriggerRuntime::new(trigger_scene);

    let drag_particles = load_particle_spec(assets.join("dragEffect.plist"))
        .ok()
        .map(|spec| ParticleEmitter::new(spec, 0x4744_5253_5452_u64));
    let land_particles = load_particle_spec(assets.join("landEffect.plist"))
        .ok()
        .map(|spec| {
            [
                ParticleEmitter::new(spec, 0x4744_4c41_4e44_u64),
                ParticleEmitter::new(spec, 0x4744_4c41_4e45_u64),
            ]
        });
    let ship_drag_particles = load_particle_spec(assets.join("shipDragEffect.plist"))
        .ok()
        .map(|spec| ParticleEmitter::new(spec, 0x4744_5348_4950_u64));
    let explode_particles = load_particle_spec(assets.join("explodeEffect.plist"))
        .ok()
        .map(|spec| ParticleEmitter::new(spec, 0x4744_4558_504c_u64));

    let bg_rgb = channel_rgb(&package, "kA6", [0.04, 0.16, 0.63]);
    let ground_rgb = channel_rgb(&package, "kA7", [0.05, 0.20, 0.75]);

    // Music resolution: official levels carry no embedded song id, so the file is
    // matched by level name (metadata k2) against the resources backup mp3 set.
    // Custom-level kA8 song indices map onto the same official soundtrack files.
    let level_name = resources_level_name(&package);
    let music_path = resolve_music_path(&assets, level_name.as_deref(), &package);
    // Level end: furthest object x plus the original's end-wall margin.
    let level_end_x = package
        .level
        .objects
        .iter()
        .filter_map(|object| object.get("2").and_then(|x| x.parse::<f32>().ok()))
        .fold(0.0_f32, f32::max)
        + 200.0;

    let event_loop = EventLoop::new().context("failed to create event loop")?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = PlayApp {
        assets_dir: assets.clone(),
        resources: Some(Resources { package, visuals }),
        window: None,
        gpu: None,
        library,
        statics: Vec::new(),
        white_texture: None,
        line_texture: None,
        ground_texture: None,
        bg_texture: None,
        icon_textures: std::collections::HashMap::new(),
        explosion: None,
        explosion_textures: Vec::new(),
        bubble_texture: None,
        activation_flashes: Vec::new(),
        music_child: None,
        music_booted: false,
        music_path,
        level_end_x,
        attempt_number: 1,
        attempt_texture: None,
        attempt_flash_age: 0.0,
        attempt_size: [120.0, 24.0],
        trail_texture: None,
        trail_history: Vec::new(),
        tick_count: 0,
        was_dead: false,
        texture_cache: std::collections::HashMap::new(),
        animations,
        animation_clock: 0.0,
        kernel,
        start_params,
        drag_particles,
        land_particles,
        ship_drag_particles,
        explode_particles,
        land_particle_index: 0,
        previous_on_ground: None,
        square_texture: None,
        player,
        camera: FollowCamera::default(),
        sim_camera: gd_sim::CameraState::default(),
        camera_state: CameraStateLike {
            x: 285.0,
            y: 90.0,
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            rotation_degrees: 0.0,
            mirrored: false,
        },
        trigger_runtime,
        jump_held: false,
        left_held: false,
        right_held: false,
        accumulator: 0.0,
        last_frame: Instant::now(),
        dead_timer: 0.0,
        bg: [bg_rgb[0], bg_rgb[1], bg_rgb[2], 1.0],
        ground_tint: [ground_rgb[0], ground_rgb[1], ground_rgb[2], 1.0],
        line_tint: [1.0, 1.0, 1.0, 1.0],
    };
    event_loop
        .run_app(&mut app)
        .context("event loop terminated with an error")
}

impl PlayApp {
    fn compose_statics(&mut self) {
        let compose_start = std::time::Instant::now();
        let Some(resources) = self.resources.take() else {
            return;
        };
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        let mut statics = Vec::new();
        let mut texture_cache = std::mem::take(&mut self.texture_cache);
        let color_channels = crate::render_level::level_color_channels(&self.trigger_runtime);
        let font_id = crate::header_value(&resources.package, "kA18")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(1);
        let bitmap_font = gd_render::font::BitmapFont::load(&self.assets_dir, font_id).ok();
        let ui_layout = gd_sim::ui::compute_ui_layout(&resources.package.level);
        for (object_index, object) in resources.package.level.objects.iter().enumerate() {
            let Some(id) = object.id() else { continue };
            if id == 914 {
                // Text objects have no object.json visual; they rasterize through the
                // bitmap font and layer at the batch-table depth for id 914.
                let (Some(font), Some(text)) = (bitmap_font.as_ref(), object.text_content())
                else {
                    continue;
                };
                if text.trim().is_empty() {
                    continue;
                }
                let (Some(x), Some(y)) = (object.x(), object.y()) else {
                    continue;
                };
                let image = font.rasterize(&text);
                let texture = gpu.sprites.upload_texture(&gpu.device, &gpu.queue, &image);
                let uniform_scale = object
                    .get("32")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0);
                let scale_x = object
                    .get("128")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0)
                    * uniform_scale;
                let scale_y = object
                    .get("129")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(1.0)
                    * uniform_scale;
                let rotation = object
                    .get("6")
                    .and_then(|value| value.parse::<f32>().ok())
                    .unwrap_or(0.0);
                let depth = object_depths(
                    914,
                    crate::render_level::object_channel(object, "24", 3),
                    false,
                    false,
                    false,
                )
                .0;
                statics.push(StaticSprite {
                    object_index,
                    role: "text".to_string(),
                    z_order: crate::render_level::object_channel(object, "25", 0),
                    ordinal: object.ordinal,
                    static_width: image.width() as f32 / font.quality() as f32 * scale_x.abs(),
                    static_height: image.height() as f32 / font.quality() as f32 * scale_y.abs(),
                    texture_name: String::new(),
                    object_id: id,
                    depth,
                    instance: SpriteInstance {
                        texture,
                        center_x: x,
                        center_y: y + 90.0,
                        width: image.width() as f32 / font.quality() as f32 * scale_x.abs(),
                        height: image.height() as f32 / font.quality() as f32 * scale_y.abs(),
                        rotation_degrees: rotation,
                        rotation_delta_degrees: object.rotation_delta_degrees(),
                        flip_x: object.get("4") == Some("1"),
                        flip_y: object.get("5") == Some("1"),
                        tint: [1.0, 1.0, 1.0, 1.0],
                        screen_space: false,
                        additive: false,
                    },
                });
                continue;
            }
            let Some(visual) = resources.visuals.get(&(id as u32)) else {
                continue;
            };
            if visual.texture_name.starts_with("edit_") {
                continue;
            }
            let (Some(x), Some(y)) = (object.x(), object.y()) else {
                continue;
            };
            let rotation = object
                .get("6")
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(0.0);
            let flip_x = object.get("4").is_some_and(|value| value == "1");
            let flip_y = object.get("5").is_some_and(|value| value == "1");
            let scale = object
                .get("32")
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(1.0)
                .abs();
            let z_layer = object
                .get("24")
                .and_then(|value| value.parse::<i32>().ok())
                .unwrap_or(visual.default_z_layer);
            let z_order = object
                .get("25")
                .and_then(|value| value.parse::<i32>().ok())
                .unwrap_or(visual.default_z_order);
            let scale_x_key = object
                .get("128")
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(1.0)
                * scale;
            let scale_y_key = object
                .get("129")
                .and_then(|value| value.parse::<f32>().ok())
                .unwrap_or(1.0)
                * scale;
            let rotation_delta = object.rotation_delta_degrees();
            let primary_channel =
                crate::render_level::object_channel(object, "21", visual.default_primary_channel);
            let secondary_channel = crate::render_level::object_channel(
                object,
                "22",
                visual.default_secondary_channel,
            );
            let has_detail = visual.sprites.iter().any(|part| part.role == "detail");
            let primary_blend = color_channels
                .get(&primary_channel)
                .is_some_and(|channel| channel.blend);
            let detail_blend = color_channels
                .get(&secondary_channel)
                .is_some_and(|channel| channel.blend);
            let (main_depth, detail_depth) =
                object_depths(id as u32, z_layer, primary_blend, has_detail, detail_blend);
            for part in &visual.sprites {
                if part.role == "glow" && object.get("96") == Some("1") {
                    continue;
                }
                let Some(frame) = self.library.frame(&part.texture_name) else {
                    continue;
                };
                let frame_width = frame.width() as f32 * 0.5;
                let frame_height = frame.height() as f32 * 0.5;
                let texture = *texture_cache
                    .entry(part.texture_name.clone())
                    .or_insert_with(|| {
                        gpu.sprites
                            .upload_texture(&gpu.device, &gpu.queue, frame)
                    });
                let additive = part.role == "glow";
                let detail = part.role == "detail";
                let depth = if detail {
                    detail_depth.unwrap_or(main_depth)
                } else {
                    main_depth
                };
                let composed_flip_x = flip_x ^ part.flip_x;
                let composed_flip_y = flip_y ^ part.flip_y;
                let placement_off_x = if composed_flip_x { -part.off[0] } else { part.off[0] };
                let placement_off_y = if composed_flip_y { -part.off[1] } else { part.off[1] };
                let local_center_x =
                    (part.x + placement_off_x + part.w * 0.5) * scale_x_key;
                let local_center_y =
                    (part.y + placement_off_y + part.h * 0.5) * scale_y_key;
                let x_axis_angle = -rotation.to_radians();
                let y_axis_angle = -(rotation + rotation_delta).to_radians();
                let rotated_center_x = local_center_x * x_axis_angle.cos()
                    + local_center_y * -y_axis_angle.sin();
                let rotated_center_y = local_center_x * x_axis_angle.sin()
                    + local_center_y * y_axis_angle.cos();
                let ui_position = ui_layout.positions.get(&object.ordinal).copied();
                let depth = if ui_position.is_some() { 10_000 } else { depth };
                let [base_cx, base_cy] = match ui_position {
                    Some([ux, uy]) => [ux + rotated_center_x, uy + rotated_center_y],
                    None => [x + rotated_center_x, y + 90.0 + rotated_center_y],
                };
                statics.push(StaticSprite {
                    object_index,
                    role: part.role.clone(),
                    z_order,
                    ordinal: object.ordinal,
                    static_width: frame_width * scale_x_key.abs() * part.sx.abs(),
                    static_height: frame_height * scale_y_key.abs() * part.sy.abs(),
                    texture_name: part.texture_name.clone(),
                    object_id: id,
                    depth,
                    instance: SpriteInstance {
                        texture,
                        center_x: base_cx,
                        center_y: base_cy,
                        width: frame_width * scale_x_key.abs() * part.sx.abs(),
                        height: frame_height * scale_y_key.abs() * part.sy.abs(),
                        rotation_degrees: if part.keep_upright {
                            part.rot
                        } else {
                            rotation + part.rot
                        },
                        rotation_delta_degrees: rotation_delta,
                        flip_x: composed_flip_x,
                        flip_y: composed_flip_y,
                        tint: [1.0, 1.0, 1.0, 1.0],
                        screen_space: ui_position.is_some(),
                        additive,
                    },
                });
            }
        }
        statics.sort_by_key(|sprite| (sprite.depth, sprite.z_order, sprite.ordinal));
        eprintln!("[play] compose_statics {:?} ({} sprites)", compose_start.elapsed(), statics.len());
        self.statics = statics;

        // Environment textures.
        let white = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 255, 255, 255]));
        self.white_texture =
            Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, &white));
        if let Ok(square) = image::open(self.assets_dir.join("square.png")) {
            let square = square.to_rgba8();
            self.square_texture =
                Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, &square));
        }
        if let Some(frame) = self.library.frame("floorLine_001.png") {
            self.line_texture =
                Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, frame));
        }
        let assets_dir = self.assets_dir.clone();
        let ground_id = header_value(&resources.package, "kA7")
            .and_then(|value| value.parse::<u32>().ok())
            .filter(|id| (1..=22).contains(id))
            .unwrap_or(1);
        let ground_name = format!("groundSquare_{ground_id:02}_001");
        if let Some(ground_image) = ["-hd", "-uhd", ""]
            .iter()
            .map(|suffix| assets_dir.join(format!("{ground_name}{suffix}.png")))
            .find(|path| path.exists())
            .and_then(|path| image::open(path).ok())
            .map(|image| image.to_rgba8())
        {
            self.ground_texture =
                Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, &ground_image));
        }
        let background_id = header_value(&resources.package, "kA6")
            .and_then(|value| value.parse::<u32>().ok())
            .filter(|id| (1..=59).contains(id))
            .unwrap_or(1);
        let background_name = format!("game_bg_{background_id:02}_001");
        if let Some(background_image) = ["-hd", "-uhd", ""]
            .iter()
            .map(|suffix| assets_dir.join(format!("{background_name}{suffix}.png")))
            .find(|path| path.exists())
            .and_then(|path| image::open(path).ok())
            .map(|image| image.to_rgba8())
        {
            self.bg_texture =
                Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, &background_image));
        }
        let icon_names = crate::player_icon::all_icon_frame_names();
        for name in icon_names {
            if let Some(frame) = self.library.frame(name) {
                let texture = gpu.sprites.upload_texture(&gpu.device, &gpu.queue, frame);
                self.icon_textures.insert(name.to_string(), texture);
            }
        }
        // Death explosion fragment textures: the primary and secondary cube layers
        // sliced into a 3x3 grid, mirroring the original break-apart pieces.
        for frame_name in ["player_01_001.png", "player_01_2_001.png"] {
            if let Some(frame) = self.library.frame(frame_name) {
                self.bubble_texture = Some(gpu.sprites.upload_texture(
                    &gpu.device,
                    &gpu.queue,
                    &gd_render::explosion::bubble_texture(128),
                ));
                if let Ok(streak_image) = image::open(self.assets_dir.join("streak_01_001.png")) {
                    self.trail_texture = Some(gpu.sprites.upload_texture(
                        &gpu.device,
                        &gpu.queue,
                        &streak_image.to_rgba8(),
                    ));
                }
                for piece in gd_render::explosion::slice_icon_frame(frame, 3) {
                    self.explosion_textures.push(gpu.sprites.upload_texture(
                        &gpu.device,
                        &gpu.queue,
                        &piece,
                    ));
                }
            }
        }
        self.texture_cache = texture_cache;
        self.resources = Some(resources);
    }


    fn step_simulation(&mut self) {
        let input = InputState {
            jump_held: self.jump_held,
            player2_jump_held: false,
            move_left_held: self.left_held,
            move_right_held: self.right_held,
        };
        self.kernel.step(&mut self.player, input, FIXED_DT);
        for (fx, fy, _kind) in self.kernel.cube.activation_events.drain(..) {
            self.activation_flashes.push((fx as f32, fy as f32, 0.0));
        }
        for flash in self.activation_flashes.iter_mut() {
            flash.2 += FIXED_DT as f32;
        }
        self.activation_flashes.retain(|flash| flash.2 < 0.3);
        self.attempt_flash_age += FIXED_DT as f32;
        let padding = self.trigger_runtime.camera_mode_padding as f32;
        let camera = FollowCamera {
            padding,
            free_mode: self.trigger_runtime.camera_free_mode,
            mode_easing: self.trigger_runtime.camera_mode_easing as f32,
            ..self.camera
        };
        camera.update_with_dt(&self.player, &mut self.sim_camera, FIXED_DT as f32);
        self.camera = camera;
        self.trigger_runtime.advance_with_player_input(
            self.player.x,
            self.player.y,
            FIXED_DT,
            input.jump_held && self.player.tick <= 2,
            input.jump_held,
        );
        self.kernel
            .sync_dynamic_collision(&self.trigger_runtime.scene, self.player.x, None);
        // Drag and landing particles mirror the headless pipeline exactly: stock
        // 2.2091 plist emitters with primary-colored additive square particles.
        let flying = matches!(
            self.player.mode,
            gd_sim::GameMode::Ship | gd_sim::GameMode::Ufo | gd_sim::GameMode::Wave | gd_sim::GameMode::Swing
        );
        if let Some(emitter) = self.drag_particles.as_mut() {
            emitter.active = self.player.on_ground && !self.player.dead && !flying;
            let primary = strong_color([0.0, 0.85, 1.0]);
            emitter.spec.start_color = [primary[0], primary[1], primary[2], 1.0];
            let scale = self.player.scale as f32;
            let vertical_offset = (if self.player.upside_down { 13.0 } else { -13.0 }) * scale;
            emitter.set_position(
                self.player.x as f32 - 10.0 * scale,
                self.player.y as f32 + vertical_offset,
            );
            emitter.update(FIXED_DT as f32);
        }
        if let Some(emitter) = self.ship_drag_particles.as_mut() {
            // Ship/UFO/Swing flight trail: continuous emission at the vehicle center,
            // active exactly while airborne-mode piloting (the original keys it on
            // the vehicle modes regardless of ground contact).
            emitter.active = matches!(
                self.player.mode,
                gd_sim::GameMode::Ship | gd_sim::GameMode::Ufo | gd_sim::GameMode::Swing
            ) && !self.player.dead;
            let primary = strong_color([0.0, 0.85, 1.0]);
            emitter.spec.start_color = [primary[0], primary[1], primary[2], 1.0];
            let scale = self.player.scale as f32;
            emitter.set_position(
                self.player.x as f32 - 12.0 * scale,
                self.player.y as f32,
            );
            emitter.update(FIXED_DT as f32);
        }
        if let Some(emitter) = self.explode_particles.as_mut() {
            if self.player.dead && !self.was_dead {
                emitter.set_position(self.player.x as f32, self.player.y as f32);
                emitter.reset_system();
            }
            emitter.update(FIXED_DT as f32);
        }
        if let Some(emitters) = self.land_particles.as_mut() {
            let primary = strong_color([0.0, 0.85, 1.0]);
            let flip = if self.player.upside_down { -1.0 } else { 1.0 };
            let scale = self.player.scale as f32;
            for emitter in emitters.iter_mut() {
                emitter.spec.start_color = [primary[0], primary[1], primary[2], 1.0];
                emitter.spec.angle_degrees = 90.0 * flip;
                emitter.spec.gravity[1] = -500.0 * flip;
                emitter.set_position(
                    self.player.x as f32,
                    self.player.y as f32 - 15.0 * flip * scale,
                );
            }
            if self.player.on_ground
                && self.previous_on_ground == Some(false)
                && !self.player.dead
            {
                emitters[self.land_particle_index].reset_system();
                self.land_particle_index ^= 1;
            }
            for emitter in emitters.iter_mut() {
                emitter.update(FIXED_DT as f32);
            }
        }
        if self.player.dead && !self.was_dead {
            // Death transition: the player icon breaks into grid-sliced fragments that
            // fly outward under gravity; positions start at each piece's offset within
            // the composed icon (frame pixels halved to GD units, matching the icon
            // composer scale).
            let mut explosion = gd_render::explosion::DeathExplosion::spawn(
                self.player.x as f32,
                self.player.y as f32,
                9,
                self.player.tick.max(1),
            );
            for fragment in &mut explosion.fragments {
                let piece_in_layer = fragment.piece % 9;
                let (offset_x, offset_y) = gd_render::explosion::piece_offset(
                    piece_in_layer,
                    3,
                    30.0 * self.player.scale as f32,
                    30.0 * self.player.scale as f32,
                );
                fragment.x += offset_x;
                fragment.y += offset_y;
            }
            self.explosion = Some(explosion);
        }
        self.was_dead = self.player.dead;
        if let Some(explosion) = self.explosion.as_mut() {
            explosion.update(FIXED_DT as f32);
            if !explosion.alive() {
                self.explosion = None;
            }
        }
        self.animation_clock += FIXED_DT;
        self.tick_count += 1;
        if !self.player.dead {
            self.trail_history.push((self.player.x as f32, self.player.y as f32));
        }
        if self.trail_history.len() > 84 {
            let excess = self.trail_history.len() - 84;
            self.trail_history.drain(..excess);
        }
        self.previous_on_ground = Some(self.player.on_ground);
        if self.player.dead {
            self.dead_timer += FIXED_DT;
            if self.dead_timer > 0.6 {
                self.reset_attempt();
            }
        } else {
            self.dead_timer = 0.0;
        }
    }

    fn reset_attempt(&mut self) {
        // Full attempt reset mirroring the original respawn: fresh kernel (ring
        // contact memory, checkpoints and orb state clear), fresh trigger runtime
        // (triggers re-arm), fresh camera, and the player back at spawn in the
        // level's start configuration.
        let params = &self.start_params;
        let mut kernel = GameplayKernel::normal_speed();
        kernel.set_speed(params.speed);
        kernel.set_platformer(params.platformer);
        configure_gameplay_kernel(&mut kernel, &params.collision);
        let mut player = PlayerState {
            y: 105.0,
            ..PlayerState::default()
        };
        kernel.set_start_mode(&mut player, params.start_mode);
        player.mini = params.mini;
        player.scale = if params.mini { 0.6 } else { 1.0 };
        player.upside_down = params.upside_down;
        self.kernel = kernel;
        self.player = player;
        // The original restarts the song from the beginning on every respawn.
        if let Some(mut child) = self.music_child.take() {
            let _ = child.kill();
        }
        self.music_child = self.music_path.as_deref().and_then(spawn_music);
        self.trigger_runtime = TriggerRuntime::new(params.trigger_scene.clone());
        self.sim_camera = gd_sim::CameraState::default();
        self.camera = FollowCamera::default();
        if let Some(emitter) = self.drag_particles.as_mut() {
            emitter.clear();
        }
        if let Some(emitter) = self.ship_drag_particles.as_mut() {
            emitter.clear();
        }
        if let Some(emitter) = self.explode_particles.as_mut() {
            emitter.clear();
        }
        if let Some(emitters) = self.land_particles.as_mut() {
            for emitter in emitters.iter_mut() {
                emitter.clear();
            }
        }
        self.previous_on_ground = None;
        self.dead_timer = 0.0;
        self.was_dead = false;
        self.trail_history.clear();
        self.activation_flashes.clear();
        self.attempt_number += 1;
        self.attempt_flash_age = 0.0;
        self.attempt_texture = None;
    }

    fn render_frame(&mut self) {
        // Music starts with the first presented frame, matching the original's
        // attempt-start audio sync (asset composition can take seconds beforehand).
        if self.music_child.is_none() && !self.music_booted {
            self.music_booted = true;
            if let Some(path) = self.music_path.clone() {
                self.music_child = spawn_music(&path);
            }
        }
        let (Some(window), Some(gpu)) = (&self.window, &mut self.gpu) else {
            return;
        };
        let frame = match gpu.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture)
            | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                gpu.surface.configure(&gpu.device, &gpu.config);
                return;
            }
            _ => return,
        };
        let view = frame
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // Camera center in world units; y offset by the original 90-unit baseline.
        let center_x = self.camera_state.x;
        let center_y = self.camera_state.y;

        let width = gpu.config.width;
        let height = gpu.config.height;
        let view_height_units = 360.0_f32;
        let view_width_units = view_height_units * width as f32 / height as f32;

        let mut instances: Vec<SpriteInstance> = Vec::with_capacity(self.statics.len() + 64);

        // Environment composition mirroring the headless pipeline exactly:
        // parallax background tiles, black below-ground fill, tiled ground row,
        // floor line strip.
        let color_channels = crate::render_level::level_color_channels(&self.trigger_runtime);
        let view_bottom: f32 = center_y - view_height_units * 0.5;
        let view_left: f32 = center_x - view_width_units * 0.5;
        let view_right: f32 = center_x + view_width_units * 0.5;
        let ground_tint = color_channels
            .get(&1001)
            .map(|channel| channel.rgba)
            .unwrap_or(self.ground_tint);
        if let Some(bg) = self.bg_texture {
            let background_tint = color_channels
                .get(&1000)
                .map(|channel| channel.rgba)
                .unwrap_or([1.0, 1.0, 1.0, 1.0]);
            let tile_size = 600.0_f32;
            let tile_y_offset = -8.3_f32;
            let parallax_left = view_left + center_x * 0.9;
            let first = (parallax_left / tile_size).floor() as i32 - 1;
            let last = ((parallax_left + view_width_units) / tile_size).ceil() as i32 + 1;
            let row_first = (view_bottom / tile_size).floor() as i32 - 1;
            let row_last = ((view_bottom + view_height_units) / tile_size).ceil() as i32 + 1;
            for row in row_first..=row_last {
                for index in first..=last {
                    instances.push(SpriteInstance {
                        texture: bg,
                        center_x: index as f32 * tile_size + tile_size * 0.5 - center_x * 0.9,
                        center_y: row as f32 * tile_size + tile_size * 0.5 + tile_y_offset,
                        width: tile_size,
                        height: tile_size,
                        rotation_degrees: 0.0,
                        rotation_delta_degrees: 0.0,
                        flip_x: false,
                        flip_y: row % 2 != 0,
                        tint: background_tint,
                        screen_space: false,
                        additive: false,
                    });
                }
            }
        }
        if let Some(white) = self.white_texture {
            instances.push(SpriteInstance {
                texture: white,
                center_x,
                center_y: (90.0 + view_bottom) * 0.5,
                width: view_width_units,
                height: (90.0 - view_bottom).max(0.0),
                rotation_degrees: 0.0,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: [0.0, 0.0, 0.0, 1.0],
                screen_space: false,
                additive: false,
            });
        }
        if let Some(ground) = self.ground_texture {
            let first = (view_left / 128.0).floor() as i32 - 1;
            let last = (view_right / 128.0).ceil() as i32 + 1;
            for index in first..=last {
                instances.push(SpriteInstance {
                    texture: ground,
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
                });
            }
        } else if let Some(white) = self.white_texture {
            instances.push(SpriteInstance {
                texture: white,
                center_x,
                center_y: 26.0,
                width: view_width_units,
                height: 128.0,
                rotation_degrees: 0.0,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: ground_tint,
                screen_space: false,
                additive: false,
            });
        }
        if let Some(line) = self.line_texture {
            instances.push(SpriteInstance {
                texture: line,
                center_x,
                center_y: 90.0,
                width: view_width_units,
                height: 3.0,
                rotation_degrees: 0.0,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: self.line_tint,
                screen_space: false,
                additive: false,
            });
        }

        // Static level sprites within horizontal view, tinted through the same
        // color-channel resolution as the headless pipeline.
        let scene_by_ordinal: std::collections::HashMap<usize, usize> = self
            .trigger_runtime
            .scene
            .objects
            .iter()
            .enumerate()
            .map(|(index, object)| (object.ordinal, index))
            .collect();
        if let Some(resources) = self.resources.as_ref() {
            for sprite in &self.statics {
                if (sprite.instance.center_x - center_x).abs() > view_width_units * 0.5 + 240.0 {
                    continue;
                }
                let mut instance = sprite.instance;
                if let Some(object) = resources.package.level.objects.get(sprite.object_index)
                    && let Some(id) = object.id()
                    && let Some(visual) = resources.visuals.get(&(id as u32))
                {
                    instance.tint = crate::render_level::part_tint(
                        &sprite.role,
                        object,
                        visual,
                        &color_channels,
                    );
                }
                // Animated objects swap their texture to the current animation frame.
                if let Some(animation) = self.animations.get(&sprite.object_id)
                    && let Some(animated_name) =
                        animation.frame_for(&sprite.texture_name, self.animation_clock as f32)
                    && animated_name != sprite.texture_name
                {
                    if let Some(texture) = self.texture_cache.get(animated_name).copied() {
                        instance.texture = texture;
                    } else if let Some(frame) = self.library.frame(animated_name) {
                        let texture =
                            gpu.sprites.upload_texture(&gpu.device, &gpu.queue, frame);
                        self.texture_cache.insert(animated_name.to_string(), texture);
                        instance.texture = texture;
                    }
                }
                // Dynamic trigger transforms: move/rotate/scale tween state shifts
                // the statically composed part exactly like the headless pipeline.
                if let Some(scene_object) = scene_by_ordinal
                    .get(&sprite.ordinal)
                    .map(|index| &self.trigger_runtime.scene.objects[*index])
                {
                    let [tx, ty] = scene_object.transformed_position();
                    instance.center_x += (tx - scene_object.x) as f32;
                    instance.center_y += (ty - scene_object.y) as f32;
                    let dynamic_scale_x =
                        (scene_object.scale_multiplier[0] * scene_object.area_scale[0]) as f32;
                    let dynamic_scale_y =
                        (scene_object.scale_multiplier[1] * scene_object.area_scale[1]) as f32;
                    instance.width = sprite.static_width * dynamic_scale_x.abs();
                    instance.height = sprite.static_height * dynamic_scale_y.abs();
                    instance.rotation_degrees +=
                        scene_object.visual_rotation_offset() as f32;
                    let dynamic_opacity = scene_object.groups.iter().fold(1.0_f32, |opacity, group| {
                        opacity
                            * self
                                .trigger_runtime
                                .group_opacity
                                .get(group)
                                .copied()
                                .unwrap_or(1.0) as f32
                    }) * scene_object.area_opacity as f32;
                    let detail = sprite.role == "detail";
                    let group_pulses: Vec<&gd_sim::PulseEffect> = scene_object
                        .groups
                        .iter()
                        .flat_map(|group| {
                            self.trigger_runtime.pulses.iter().filter(move |pulse| {
                                pulse.is_group
                                    && pulse.target == *group
                                    && pulse.progress() > 0.0
                            })
                        })
                        .collect();
                    instance.tint =
                        crate::render_level::apply_group_pulses(instance.tint, detail, &group_pulses);
                    instance.tint = crate::render_level::apply_area_tints(
                        instance.tint,
                        detail,
                        &scene_object.area_tints,
                        &color_channels,
                    );
                    instance.tint[3] *= dynamic_opacity;
                }
                if crate::render_level::GAMEPLAY_INVISIBLE_OBJECT_IDS.contains(&sprite.object_id) {
                    instance.tint[3] *= crate::render_level::invisible_object_opacity(
                        instance.center_x,
                        self.player.x as f32,
                    );
                }
                instances.push(instance);
            }
        }

        if let Some(square) = self.square_texture {
            let particle_visuals = self
                .drag_particles
                .iter()
                .flat_map(|emitter| emitter.visuals())
                .chain(self.ship_drag_particles.iter().flat_map(|emitter| emitter.visuals()))
                .chain(self.explode_particles.iter().flat_map(|emitter| emitter.visuals()))
                .chain(
                    self.land_particles
                        .iter()
                        .flat_map(|emitters| emitters.iter())
                        .flat_map(|emitter| emitter.visuals()),
                );
            for particle in particle_visuals {
                instances.push(SpriteInstance {
                    texture: square,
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
                });
            }
        }

        // Death explosion fragments: grid-sliced icon pieces in flight, tinted by
        // layer and faded over the final third of their lifetime.
        if self.trail_history.len() > 2 {
            if let Some(streak_tex) = self.trail_texture {
                let count = self.trail_history.len();
                for pair_index in 0..count - 1 {
                    let (x0, y0) = self.trail_history[pair_index];
                    let (x1, y1) = self.trail_history[pair_index + 1];
                    let dx = x1 - x0;
                    let dy = y1 - y0;
                    let length = (dx * dx + dy * dy).sqrt();
                    if length < 0.05 {
                        continue;
                    }
                    let age_fraction = (count - 1 - pair_index) as f32 / 84.0;
                    let alpha = (1.0 - age_fraction) * 0.18;
                    if alpha <= 0.01 {
                        continue;
                    }
                    let angle = dy.atan2(dx).to_degrees();
                    instances.push(SpriteInstance {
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
        // Attempt flash: rasterized lazily (the texture upload needs the gpu
        // handoff point), shown screen-center for 1.2s with a fade-out tail.
        if self.attempt_texture.is_none() && self.attempt_flash_age < 1.5 {
            // The original's attempt splash uses the big bold font (font id 0).
            if let Ok(font) = gd_render::font::BitmapFont::load(&self.assets_dir, 0) {
                let image = font.rasterize(&format!("ATTEMPT {}", self.attempt_number));
                let quality = font.quality() as f32;
                self.attempt_size = [
                    image.width() as f32 / quality * 0.5,
                    image.height() as f32 / quality * 0.5,
                ];
                self.attempt_texture =
                    Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, &image));
            }
        }
        if self.attempt_flash_age < 1.5 {
            if let Some(texture) = self.attempt_texture {
                let alpha = if self.attempt_flash_age < 0.9 {
                    1.0
                } else {
                    (1.5 - self.attempt_flash_age) / 0.6
                };
                instances.push(SpriteInstance {
                    texture,
                    center_x: view_width_units * 0.5,
                    center_y: view_height_units * 0.62,
                    width: self.attempt_size[0],
                    height: self.attempt_size[1],
                    rotation_degrees: 0.0,
                    rotation_delta_degrees: 0.0,
                    flip_x: false,
                    flip_y: false,
                    tint: [1.0, 1.0, 1.0, alpha],
                    screen_space: true,
                    additive: false,
                });
            }
        }
        // Progress bar: thin screen-space bar at the top edge mirroring the
        // original's in-level progress indicator (dark backing, bright fill
        // proportional to x / level end).
        if let Some(white) = self.white_texture {
            let bar_width = view_width_units * 0.45;
            let bar_height = 3.2_f32;
            let bar_x = view_width_units * 0.5;
            let bar_y = view_height_units - 4.5;
            let fraction = (self.player.x as f32 / self.level_end_x).clamp(0.0, 1.0);
            instances.push(SpriteInstance {
                texture: white,
                center_x: bar_x,
                center_y: bar_y,
                width: bar_width,
                height: bar_height,
                rotation_degrees: 0.0,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: [0.0, 0.0, 0.0, 0.55],
                screen_space: true,
                additive: false,
            });
            if fraction > 0.002 {
                instances.push(SpriteInstance {
                    texture: white,
                    center_x: bar_x - bar_width * 0.5 + bar_width * fraction * 0.5,
                    center_y: bar_y,
                    width: bar_width * fraction,
                    height: bar_height,
                    rotation_degrees: 0.0,
                    rotation_delta_degrees: 0.0,
                    flip_x: false,
                    flip_y: false,
                    tint: [1.0, 1.0, 1.0, 0.9],
                    screen_space: true,
                    additive: false,
                });
            }
        }
        // Jump ring/pad activation flashes: a quick expanding additive ring at the
        // activation point, matching the original's activation pulse visuals.
        if let Some(texture) = self.bubble_texture {
            for &(fx, fy, age) in &self.activation_flashes {
                let frac = age / 0.3;
                let radius = 8.0 + frac * 34.0;
                let alpha = (1.0 - frac) * 0.85;
                if alpha <= 0.01 {
                    continue;
                }
                instances.push(SpriteInstance {
                    texture,
                    center_x: fx,
                    center_y: fy,
                    width: radius * 2.0,
                    height: radius * 2.0,
                    rotation_degrees: 0.0,
                    rotation_delta_degrees: 0.0,
                    flip_x: false,
                    flip_y: false,
                    tint: [1.0, 1.0, 1.0, alpha],
                    screen_space: false,
                    additive: true,
                });
            }
        }
        if let Some(explosion) = &self.explosion {
            let bubble_opacity = gd_render::explosion::bubble_opacity(explosion.age_seconds);
            if bubble_opacity > 0.0 {
                if let Some(texture) = self.bubble_texture {
                    let radius = gd_render::explosion::bubble_radius(explosion.age_seconds);
                    instances.push(SpriteInstance {
                        texture,
                        center_x: explosion.origin_x,
                        center_y: explosion.origin_y,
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
            }
            let opacity = explosion.opacity();
            let scale = self.player.scale as f32;
            for fragment in &explosion.fragments {
                let piece_in_layer = fragment.piece % 9;
                let texture_index = fragment.layer * 9 + piece_in_layer;
                let Some(&texture) = self.explosion_textures.get(texture_index) else {
                    continue;
                };
                let mut tint = if fragment.layer == 0 {
                    [175.0 / 255.0, 1.0, 0.0, 1.0]
                } else {
                    [0.0, 1.0, 1.0, 1.0]
                };
                tint[3] *= opacity;
                // The secondary icon layer (26x26 frame) is much smaller than the
                // primary body (121px frame); its explosion pieces scale with the
                // frame ratio so fragments match the composed icon proportions.
                let piece_size = if fragment.layer == 0 {
                    10.0
                } else {
                    10.0 * 26.0 / 121.0
                };
                instances.push(SpriteInstance {
                    texture,
                    center_x: fragment.x,
                    center_y: fragment.y,
                    width: piece_size * scale,
                    height: piece_size * scale,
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

        // Layered player icon through the shared composer, matching the headless
        // pipeline exactly (vehicle + rider parts, primary/secondary tinting).
        if !self.player.dead {
            let mut players = vec![];
            players.push(self.player.clone());
            if let Some(dual) = self.player.dual_player.as_deref() {
                players.push(dual.clone());
            }
            for render_state in players {
                let icon_textures = &self.icon_textures;
                let insertion = instances.len();
                crate::player_icon::insert_player_icon(
                    &mut instances,
                    &mut |name, _frame| {
                        icon_textures
                            .get(name)
                            .copied()
                            .or(self.white_texture)
                            .unwrap()
                    },
                    &self.library,
                    &render_state,
                    insertion,
                    [175.0 / 255.0, 1.0, 0.0, 1.0],
                    [0.0, 1.0, 1.0, 1.0],
                );
            }
        }

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("play frame"),
            });
        let camera = CameraStateLike {
            x: center_x,
            y: center_y,
            mirrored: self.kernel.mirrored,
            ..self.camera_state
        };
        let _ = gpu.sprites.draw(
            &gpu.device,
            &gpu.queue,
            &mut encoder,
            &view,
            &instances,
            camera,
            width,
            height,
            [
                self.bg[0] as f64,
                self.bg[1] as f64,
                self.bg[2] as f64,
                1.0,
            ],
        );
        gpu.queue.submit([encoder.finish()]);
        gpu.queue.present(frame);
        window.request_redraw();
    }
}

impl Drop for PlayApp {
    fn drop(&mut self) {
        if let Some(mut child) = self.music_child.take() {
            let _ = child.kill();
        }
    }
}

impl ApplicationHandler for PlayApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("GDRust")
            .with_inner_size(winit::dpi::LogicalSize::new(1139.0, 640.0));
        let window = Arc::new(
            event_loop
                .create_window(attributes)
                .expect("window creation failed"),
        );

        let instance = wgpu::Instance::default();
        let surface = instance
            .create_surface(window.clone())
            .expect("surface creation failed");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::None,
            force_fallback_adapter: true,
            compatible_surface: Some(&surface),
            apply_limit_buckets: true,
        }))
        .expect("no suitable wgpu adapter");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .expect("device request failed");
        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let format = caps
            .formats
            .iter()
            .copied()
            .find(|format| matches!(format, wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Bgra8Unorm))
            .unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            color_space: wgpu::SurfaceColorSpace::Auto,
        };
        surface.configure(&device, &config);
        let sprites = SpriteRenderer::new(&device, format);
        self.gpu = Some(Gpu {
            device,
            queue,
            surface,
            config,
            sprites,
        });
        self.window = Some(window);
        self.compose_statics();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = self.gpu.as_mut()
                    && size.width > 0
                    && size.height > 0
                {
                    gpu.config.width = size.width;
                    gpu.config.height = size.height;
                    gpu.surface.configure(&gpu.device, &gpu.config);
                }
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let pressed = event.state == ElementState::Pressed;
                match event.physical_key {
                    PhysicalKey::Code(KeyCode::Space | KeyCode::ArrowUp | KeyCode::KeyW) => {
                        self.jump_held = pressed;
                    }
                    PhysicalKey::Code(KeyCode::ArrowLeft | KeyCode::KeyA) => {
                        self.left_held = pressed;
                    }
                    PhysicalKey::Code(KeyCode::ArrowRight | KeyCode::KeyD) => {
                        self.right_held = pressed;
                    }
                    PhysicalKey::Code(KeyCode::KeyR) if pressed => self.reset_attempt(),
                    PhysicalKey::Code(KeyCode::Escape) if pressed => event_loop.exit(),
                    _ => {}
                }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if matches!(button, MouseButton::Left | MouseButton::Right) {
                    self.jump_held = state == ElementState::Pressed;
                }
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let elapsed = now.duration_since(self.last_frame).as_secs_f64();
                self.last_frame = now;
                self.accumulator = (self.accumulator + elapsed).min(0.25);
                while self.accumulator >= FIXED_DT {
                    self.step_simulation();
                    self.accumulator -= FIXED_DT;
                }
                let aspect = self
                    .gpu
                    .as_ref()
                    .map(|gpu| gpu.config.width as f32 / gpu.config.height as f32)
                    .unwrap_or(1139.0 / 640.0);
                // Camera trigger effects mirror the headless pipeline: zoom clamps
                // and constraints apply to the simulation camera before the view
                // center is derived, and offset/rotation flow into the shader.
                let zoom = self.trigger_runtime.camera_transform.zoom.max(0.05) as f32;
                self.trigger_runtime
                    .apply_camera_constraints(&mut self.sim_camera, f64::from(zoom));
                let view_width = 360.0 * aspect / zoom;
                self.camera_state.x = self.sim_camera.x + view_width * 0.5;
                self.camera_state.y = self.sim_camera.y + 180.0 / zoom;
                self.camera_state.zoom = zoom;
                self.camera_state.offset_x = (self.trigger_runtime.camera_transform.offset[0]
                    + self.trigger_runtime.camera_shake_offset[0])
                    as f32;
                self.camera_state.offset_y = (self.trigger_runtime.camera_transform.offset[1]
                    + self.trigger_runtime.camera_shake_offset[1])
                    as f32;
                self.camera_state.rotation_degrees =
                    self.trigger_runtime.camera_transform.rotation_degrees as f32;
                self.render_frame();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}
