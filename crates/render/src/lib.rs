use image::RgbaImage;
use sprites::{SpriteInstance, SpriteRenderer, SpriteTextureId};

pub mod assets;
pub mod explosion;
pub mod font;
pub mod particles;
pub mod sprites;
pub mod zorder;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CameraStateLike {
    /// View center x in internal simulation coordinates.
    pub x: f32,
    /// View center y in internal simulation coordinates. Machine camera output is a bottom-left
    /// corner; callers must add half the view height before converting to this representation.
    pub y: f32,
    pub zoom: f32,
    pub offset_x: f32,
    pub offset_y: f32,
    pub rotation_degrees: f32,
    /// Horizontal screen mirroring produced by mirror portals.
    pub mirrored: bool,
}

use thiserror::Error;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("no compatible GPU adapter: {0}")]
    NoAdapter(String),
    #[error("GPU device request failed: {0}")]
    Device(String),
    #[error("GPU operation failed: {0}")]
    Gpu(String),
    #[error("asset loading failed: {0}")]
    Asset(String),
    #[error("image encoding failed: {0}")]
    Image(#[from] image::ImageError),
}

pub type Result<T> = std::result::Result<T, RenderError>;

/// Headless wgpu renderer foundation. This intentionally starts small: the first parity harness
/// needs deterministic offscreen captures before object sprites, blending and camera state exist.
pub struct HeadlessRenderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    target: wgpu::Texture,
    target_view: wgpu::TextureView,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
    sprites: SpriteRenderer,
}

impl HeadlessRenderer {
    pub fn new(width: u32, height: u32) -> Result<Self> {
        pollster::block_on(Self::new_async(width, height))
    }

    async fn new_async(width: u32, height: u32) -> Result<Self> {
        if width == 0 || height == 0 {
            return Err(RenderError::Gpu(
                "render target dimensions must be non-zero".into(),
            ));
        }
        let instance = wgpu::Instance::default();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::None,
                force_fallback_adapter: true,
                compatible_surface: None,
                apply_limit_buckets: true,
            })
            .await
            .map_err(|error| RenderError::NoAdapter(error.to_string()))?;
        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .map_err(|error| RenderError::Device(error.to_string()))?;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let (target, target_view) = create_target(&device, width, height, format);
        let sprites = SpriteRenderer::new(&device, format);
        Ok(Self {
            device,
            queue,
            target,
            target_view,
            width,
            height,
            format,
            sprites,
        })
    }

    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        if width == 0 || height == 0 {
            return Err(RenderError::Gpu(
                "render target dimensions must be non-zero".into(),
            ));
        }
        self.width = width;
        self.height = height;
        let (target, target_view) = create_target(&self.device, width, height, self.format);
        self.target = target;
        self.target_view = target_view;
        Ok(())
    }

    pub fn clear(&mut self, color: [f64; 4]) -> Result<()> {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("gd clear encoder"),
            });
        {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("gd clear pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.target_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: color[0],
                            g: color[1],
                            b: color[2],
                            a: color[3],
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }
        self.queue.submit(std::iter::once(encoder.finish()));
        Ok(())
    }

    pub fn readback(&self) -> Result<RgbaImage> {
        let unpadded_row = self.width * 4;
        let padded_row = unpadded_row.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT)
            * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("gd readback buffer"),
            size: padded_row as u64 * self.height as u64,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("gd readback encoder"),
            });
        encoder.copy_texture_to_buffer(
            self.target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row),
                    rows_per_image: Some(self.height),
                },
            },
            wgpu::Extent3d {
                width: self.width,
                height: self.height,
                depth_or_array_layers: 1,
            },
        );
        self.queue.submit(std::iter::once(encoder.finish()));

        let (sender, receiver) = std::sync::mpsc::channel();
        buffer
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |result| {
                let _ = sender.send(result);
            });
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|error| RenderError::Gpu(format!("readback polling failed: {error}")))?;
        receiver
            .recv()
            .map_err(|error| RenderError::Gpu(format!("readback callback failed: {error}")))?
            .map_err(|error| RenderError::Gpu(format!("readback mapping failed: {error}")))?;

        let mapped = buffer
            .slice(..)
            .get_mapped_range()
            .map_err(|error| RenderError::Gpu(format!("readback range failed: {error}")))?;
        let mut pixels = vec![0u8; (unpadded_row * self.height) as usize];
        for row in 0..self.height as usize {
            let source = row * padded_row as usize;
            let target = row * unpadded_row as usize;
            pixels[target..target + unpadded_row as usize]
                .copy_from_slice(&mapped[source..source + unpadded_row as usize]);
        }
        drop(mapped);
        buffer.unmap();

        RgbaImage::from_raw(self.width, self.height, pixels)
            .ok_or_else(|| RenderError::Gpu("readback image dimensions were invalid".into()))
    }

    pub fn upload_sprite(&mut self, image: &RgbaImage) -> SpriteTextureId {
        self.sprites
            .upload_texture(&self.device, &self.queue, image)
    }

    pub fn draw_sprites(
        &mut self,
        instances: &[SpriteInstance],
        camera: CameraStateLike,
        clear: [f64; 4],
    ) -> Result<()> {
        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("gd sprite encoder"),
            });
        self.sprites.draw(
            &self.device,
            &self.queue,
            &mut encoder,
            &self.target_view,
            instances,
            camera,
            self.width,
            self.height,
            clear,
        )?;
        self.queue.submit(std::iter::once(encoder.finish()));
        Ok(())
    }

    pub fn capture_png(
        &mut self,
        color: [f64; 4],
        path: impl AsRef<std::path::Path>,
    ) -> Result<()> {
        self.clear(color)?;
        self.readback()?.save(path)?;
        Ok(())
    }

    pub fn adapter_report(&self) -> String {
        format!("{}x{} {:?}", self.width, self.height, self.format)
    }
}

fn create_target(
    device: &wgpu::Device,
    width: u32,
    height: u32,
    format: wgpu::TextureFormat,
) -> (wgpu::Texture, wgpu::TextureView) {
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("gd headless target"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());
    (target, view)
}
