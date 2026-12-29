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
use gd_render::sprites::{SpriteInstance, SpriteRenderer, SpriteTextureId};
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
    instance: SpriteInstance,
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
    player_texture: Option<SpriteTextureId>,
    kernel: GameplayKernel,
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
    primary: [f32; 4],
    secondary: [f32; 4],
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

pub(crate) fn play_command(request: PlayRequest) -> Result<()> {
    let PlayRequest { path, assets, objects } = request;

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
    let trigger_runtime = TriggerRuntime::new(trigger_scene);

    let bg_rgb = channel_rgb(&package, "kA6", [0.04, 0.16, 0.63]);
    let ground_rgb = channel_rgb(&package, "kA7", [0.05, 0.20, 0.75]);

    let event_loop = EventLoop::new().context("failed to create event loop")?;
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = PlayApp {
        resources: Some(Resources { package, visuals }),
        window: None,
        gpu: None,
        library,
        statics: Vec::new(),
        white_texture: None,
        line_texture: None,
        ground_texture: None,
        player_texture: None,
        kernel,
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
        primary: [0.0, 0.8, 1.0, 1.0],
        secondary: [0.0, 1.0, 0.4, 1.0],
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
        let Some(resources) = self.resources.take() else {
            return;
        };
        let Some(gpu) = self.gpu.as_mut() else {
            return;
        };
        let mut statics = Vec::new();
        for object in &resources.package.level.objects {
            let Some(id) = object.id() else { continue };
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
            for part in &visual.sprites {
                let Some(frame) = self.library.frame(&part.texture_name) else {
                    continue;
                };
                let texture =
                    gpu.sprites
                        .upload_texture(&gpu.device, &gpu.queue, frame);
                let additive = part.role == "glow";
                let depth = z_layer * 100 + z_order + if additive { 1 } else { 0 };
                statics.push(StaticSprite {
                    depth,
                    instance: SpriteInstance {
                        texture,
                        center_x: x as f32 + part.x * scale,
                        center_y: y as f32 + part.y * scale,
                        width: part.w * scale * part.sx,
                        height: part.h * scale * part.sy,
                        rotation_degrees: rotation + part.rot,
                        rotation_delta_degrees: 0.0,
                        flip_x: flip_x ^ part.flip_x,
                        flip_y: flip_y ^ part.flip_y,
                        tint: [1.0, 1.0, 1.0, 1.0],
                        screen_space: false,
                        additive,
                    },
                });
            }
        }
        statics.sort_by_key(|sprite| sprite.depth);
        self.statics = statics;

        // Environment textures.
        let white = image::RgbaImage::from_pixel(2, 2, image::Rgba([255, 255, 255, 255]));
        self.white_texture =
            Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, &white));
        if let Some(frame) = self.library.frame("floorLine_001.png") {
            self.line_texture =
                Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, frame));
        }
        for candidate in ["groundSquare_01_001.png", "groundSquare_001.png"] {
            if let Some(frame) = self.library.frame(candidate) {
                self.ground_texture =
                    Some(gpu.sprites.upload_texture(&gpu.device, &gpu.queue, frame));
                break;
            }
        }
    }

    fn step_simulation(&mut self) {
        let input = InputState {
            jump_held: self.jump_held,
            player2_jump_held: false,
            move_left_held: self.left_held,
            move_right_held: self.right_held,
        };
        self.kernel.step(&mut self.player, input, FIXED_DT);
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
        let mode = self.player.mode;
        self.player = PlayerState {
            y: 105.0,
            mode,
            ..PlayerState::default()
        };
        self.player.mini = false;
        self.player.scale = 1.0;
        self.dead_timer = 0.0;
    }

    fn render_frame(&mut self) {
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

        // Background fill handled through clear color; ground strip + floor line.
        if let Some(white) = self.white_texture {
            instances.push(SpriteInstance {
                texture: white,
                center_x: center_x,
                center_y: 26.0,
                width: view_width_units,
                height: 128.0,
                rotation_degrees: 0.0,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: false,
                tint: self.ground_tint,
                screen_space: false,
                additive: false,
            });
        }
        if let Some(line) = self.line_texture {
            instances.push(SpriteInstance {
                texture: line,
                center_x: center_x,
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

        // Static level sprites within horizontal view.
        for sprite in &self.statics {
            if (sprite.instance.center_x - center_x).abs() > view_width_units * 0.5 + 240.0 {
                continue;
            }
            instances.push(sprite.instance.clone());
        }

        // Player cube: simple single-frame icon in v1 (layered vehicle icons are
        // exercised through the headless pipeline; the interactive player uses the
        // base cube frame per mode family).
        let cube_frame = match self.player.mode {
            gd_sim::GameMode::Cube | gd_sim::GameMode::Robot | gd_sim::GameMode::Spider => {
                "player_01_001.png"
            }
            gd_sim::GameMode::Ship | gd_sim::GameMode::Swing => "ship_01_001.png",
            gd_sim::GameMode::Ball => "ball_01_001.png",
            gd_sim::GameMode::Ufo => "bird_01_001.png",
            gd_sim::GameMode::Wave => "dart_01_001.png",
        };
        if let Some(frame) = self.library.frame(cube_frame) {
            let texture = if cube_frame == "player_01_001.png" {
                *self.player_texture.get_or_insert_with(|| {
                    gpu.sprites.upload_texture(&gpu.device, &gpu.queue, frame)
                })
            } else {
                gpu.sprites.upload_texture(&gpu.device, &gpu.queue, frame)
            };
            instances.push(SpriteInstance {
                texture,
                center_x: self.player.x as f32,
                center_y: self.player.y as f32,
                width: frame.width() as f32 * 0.5 * self.player.scale as f32,
                height: frame.height() as f32 * 0.5 * self.player.scale as f32,
                rotation_degrees: self.player.rotation as f32,
                rotation_delta_degrees: 0.0,
                flip_x: false,
                flip_y: self.player.upside_down,
                tint: self.primary,
                screen_space: false,
                additive: false,
            });
        }

        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("play frame"),
            });
        let camera = CameraStateLike {
            x: center_x,
            y: center_y,
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            rotation_degrees: 0.0,
            mirrored: false,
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
                if let Some(gpu) = self.gpu.as_mut() {
                    if size.width > 0 && size.height > 0 {
                        gpu.config.width = size.width;
                        gpu.config.height = size.height;
                        gpu.surface.configure(&gpu.device, &gpu.config);
                    }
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
                let view_width = 360.0 * aspect;
                self.camera_state.x = self.sim_camera.x + view_width * 0.5;
                self.camera_state.y = self.sim_camera.y + 180.0;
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
