use bytemuck::{Pod, Zeroable};
use image::RgbaImage;
use wgpu::util::DeviceExt;

use crate::{CameraStateLike, Result};

pub type SpriteTextureId = usize;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpriteInstance {
    pub texture: SpriteTextureId,
    pub center_x: f32,
    pub center_y: f32,
    pub width: f32,
    pub height: f32,
    pub rotation_degrees: f32,
    /// Difference between the object's y-axis angle and x-axis angle. Zero is ordinary
    /// rotation; nonzero values produce the Geometry Dash 2.2 warp/shear transform.
    pub rotation_delta_degrees: f32,
    pub flip_x: bool,
    pub flip_y: bool,
    pub tint: [f32; 4],
    /// UILayer screen-space coordinates rather than camera-transformed world coordinates.
    pub screen_space: bool,
    /// GD additive glow blending (`GL_SRC_ALPHA, GL_ONE`) rather than normal alpha blending.
    pub additive: bool,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Vertex {
    position: [f32; 2],
    uv: [f32; 2],
    tint: [f32; 4],
}

struct TextureEntry {
    bind_group: wgpu::BindGroup,
}

pub struct SpriteRenderer {
    pipeline: wgpu::RenderPipeline,
    additive_pipeline: wgpu::RenderPipeline,
    bind_group_layout: wgpu::BindGroupLayout,
    sampler: wgpu::Sampler,
    textures: Vec<TextureEntry>,
}

impl SpriteRenderer {
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("gd sprite shader"),
            source: wgpu::ShaderSource::Wgsl(
                r#"
struct VertexInput {
    @location(0) position: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) tint: vec4<f32>,
}
struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) tint: vec4<f32>,
}
@vertex
fn vertex_main(input: VertexInput) -> VertexOutput {
    var output: VertexOutput;
    output.position = vec4<f32>(input.position, 0.0, 1.0);
    output.uv = input.uv;
    output.tint = input.tint;
    return output;
}
@group(0) @binding(0) var sprite_texture: texture_2d<f32>;
@group(0) @binding(1) var sprite_sampler: sampler;
@fragment
fn fragment_main(input: VertexOutput) -> @location(0) vec4<f32> {
    return textureSample(sprite_texture, sprite_sampler, input.uv) * input.tint;
}
"#
                .into(),
            ),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("gd sprite texture layout"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Float { filterable: true },
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("gd sprite pipeline layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let make_pipeline = |label: &str, additive: bool| {
            let blend = if additive {
                wgpu::BlendState {
                    color: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                    alpha: wgpu::BlendComponent {
                        src_factor: wgpu::BlendFactor::SrcAlpha,
                        dst_factor: wgpu::BlendFactor::One,
                        operation: wgpu::BlendOperation::Add,
                    },
                }
            } else {
                wgpu::BlendState::ALPHA_BLENDING
            };
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&pipeline_layout),
                vertex: wgpu::VertexState {
                    module: &shader,
                    entry_point: Some("vertex_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers: &[Some(wgpu::VertexBufferLayout {
                        array_stride: size_of::<Vertex>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4],
                    })],
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    strip_index_format: None,
                    front_face: wgpu::FrontFace::Ccw,
                    cull_mode: None,
                    unclipped_depth: false,
                    polygon_mode: wgpu::PolygonMode::Fill,
                    conservative: false,
                },
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                fragment: Some(wgpu::FragmentState {
                    module: &shader,
                    entry_point: Some("fragment_main"),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format,
                        blend: Some(blend),
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
        };
        let pipeline = make_pipeline("gd sprite pipeline", false);
        let additive_pipeline = make_pipeline("gd additive sprite pipeline", true);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("gd sprite sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            address_mode_w: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::MipmapFilterMode::Nearest,
            ..Default::default()
        });
        Self {
            pipeline,
            additive_pipeline,
            bind_group_layout,
            sampler,
            textures: Vec::new(),
        }
    }

    pub fn upload_texture(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        image: &RgbaImage,
    ) -> SpriteTextureId {
        let size = wgpu::Extent3d {
            width: image.width(),
            height: image.height(),
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("gd sprite texture"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        queue.write_texture(
            texture.as_image_copy(),
            image.as_raw(),
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(image.width() * 4),
                rows_per_image: Some(image.height()),
            },
            size,
        );
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("gd sprite bind group"),
            layout: &self.bind_group_layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&self.sampler),
                },
            ],
        });
        self.textures.push(TextureEntry { bind_group });
        self.textures.len() - 1
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target_view: &wgpu::TextureView,
        instances: &[SpriteInstance],
        camera: CameraStateLike,
        viewport_width: u32,
        viewport_height: u32,
        clear: [f64; 4],
    ) -> Result<()> {
        let mut vertices = Vec::with_capacity(instances.len() * 6);
        // Geometry Dash uses a fixed 360-unit vertical viewport and derives horizontal
        // visibility from aspect ratio, so world-to-pixel scale is uniform.
        let scale = viewport_height as f32 / 360.0;
        let scale_x = scale;
        let scale_y = scale;
        for instance in instances {
            let Some(_) = self.textures.get(instance.texture) else {
                continue;
            };
            push_sprite_vertices(
                &mut vertices,
                *instance,
                camera,
                viewport_width,
                viewport_height,
                scale_x,
                scale_y,
            );
        }
        if vertices.is_empty() {
            return Ok(());
        }
        let vertex_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("gd sprite vertex buffer"),
            contents: bytemuck::cast_slice(&vertices),
            usage: wgpu::BufferUsages::VERTEX,
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("gd sprite pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: clear[0],
                            g: clear[1],
                            b: clear[2],
                            a: clear[3],
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_vertex_buffer(0, vertex_buffer.slice(..));
            let mut vertex_offset = 0usize;
            let mut index = 0usize;
            while index < instances.len() {
                let texture = instances[index].texture;
                let additive = instances[index].additive;
                let mut end = index + 1;
                while end < instances.len()
                    && instances[end].texture == texture
                    && instances[end].additive == additive
                {
                    end += 1;
                }
                if let Some(entry) = self.textures.get(texture) {
                    pass.set_pipeline(if additive {
                        &self.additive_pipeline
                    } else {
                        &self.pipeline
                    });
                    pass.set_bind_group(0, &entry.bind_group, &[]);
                    let start_vertex = vertex_offset as u32;
                    let count = ((end - index) * 6) as u32;
                    pass.draw(start_vertex..start_vertex + count, 0..1);
                }
                vertex_offset += (end - index) * 6;
                index = end;
            }
        }
        let _ = queue;
        Ok(())
    }
}

fn push_sprite_vertices(
    vertices: &mut Vec<Vertex>,
    instance: SpriteInstance,
    camera: CameraStateLike,
    viewport_width: u32,
    viewport_height: u32,
    scale_x: f32,
    scale_y: f32,
) {
    // Mirror portals flip the gameplay layer horizontally: positions are
    // mirrored below, and the sprite geometry itself must mirror-image —
    // rotation direction inverts (F·R(θ) = R(-θ)·F) and local x negates,
    // which also mirror-images the texture through the corner uv mapping.
    let mirror_world = camera.mirrored && !instance.screen_space;
    let rotation_sign = if mirror_world { 1.0 } else { -1.0 };
    let x_axis_angle = rotation_sign * instance.rotation_degrees.to_radians();
    let y_axis_angle =
        rotation_sign * (instance.rotation_degrees + instance.rotation_delta_degrees).to_radians();
    let x_basis_x = x_axis_angle.cos();
    let x_basis_y = x_axis_angle.sin();
    let y_basis_x = -y_axis_angle.sin();
    let y_basis_y = y_axis_angle.cos();
    let hw = instance.width * 0.5;
    let hh = instance.height * 0.5;
    let corners = [
        (-hw, -hh, 0.0, 1.0),
        (hw, -hh, 1.0, 1.0),
        (hw, hh, 1.0, 0.0),
        (-hw, -hh, 0.0, 1.0),
        (hw, hh, 1.0, 0.0),
        (-hw, hh, 0.0, 0.0),
    ];
    for (lx, ly, mut u, mut v) in corners {
        let lx = if mirror_world { -lx } else { lx };
        if instance.flip_x {
            u = 1.0 - u;
        }
        if instance.flip_y {
            v = 1.0 - v;
        }
        let wx = instance.center_x + lx * x_basis_x + ly * y_basis_x;
        let wy = instance.center_y + lx * x_basis_y + ly * y_basis_y;
        let zoom = camera.zoom.max(0.05);
        let center_x = viewport_width as f32 * 0.5;
        let center_y = viewport_height as f32 * 0.5;
        let (screen_x, screen_y) = if instance.screen_space {
            (wx * scale_x, wy * scale_y)
        } else {
            let px = (wx - camera.x - camera.offset_x) * scale_x * zoom + center_x;
            let py_up = (wy - camera.y - camera.offset_y) * scale_y * zoom + center_y;
            let rotation = -camera.rotation_degrees.to_radians();
            let (rotation_sin, rotation_cos) = rotation.sin_cos();
            let rotated_x =
                (px - center_x) * rotation_cos - (py_up - center_y) * rotation_sin + center_x;
            let rotated_y =
                (px - center_x) * rotation_sin + (py_up - center_y) * rotation_cos + center_y;
            let screen_x = if camera.mirrored {
                viewport_width as f32 - rotated_x
            } else {
                rotated_x
            };
            (screen_x, rotated_y)
        };
        let ndc_x = screen_x / viewport_width as f32 * 2.0 - 1.0;
        let ndc_y = 1.0 - (viewport_height as f32 - screen_y) / viewport_height as f32 * 2.0;
        vertices.push(Vertex {
            position: [ndc_x, ndc_y],
            uv: [u, v],
            tint: instance.tint,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera() -> CameraStateLike {
        CameraStateLike {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
            offset_x: 0.0,
            offset_y: 0.0,
            rotation_degrees: 0.0,
            mirrored: false,
        }
    }

    fn instance(x: f32, y: f32) -> SpriteInstance {
        SpriteInstance {
            texture: 0,
            center_x: x,
            center_y: y,
            width: 10.0,
            height: 10.0,
            rotation_degrees: 0.0,
            rotation_delta_degrees: 0.0,
            flip_x: false,
            flip_y: false,
            tint: [1.0; 4],
            screen_space: false,
            additive: false,
        }
    }

    #[test]
    fn camera_center_projects_to_ndc_origin() {
        let mut vertices = Vec::new();
        push_sprite_vertices(&mut vertices, instance(0.0, 0.0), camera(), 570, 640, 1.0, 1.0);
        let mean_x = vertices.iter().map(|vertex| vertex.position[0]).sum::<f32>() / 6.0;
        let mean_y = vertices.iter().map(|vertex| vertex.position[1]).sum::<f32>() / 6.0;
        assert!(mean_x.abs() < 0.02, "mean_x={mean_x}");
        assert!(mean_y.abs() < 0.02, "mean_y={mean_y}");
    }

    #[test]
    fn nonzero_rotation_delta_shears_y_axis() {
        let mut warped = instance(0.0, 0.0);
        warped.rotation_delta_degrees = 90.0;
        let mut vertices = Vec::new();
        push_sprite_vertices(&mut vertices, warped, camera(), 570, 640, 1.0, 1.0);
        assert!(
            vertices[2].position[0] > vertices[1].position[0],
            "top-right x {} should shear right of bottom-right x {}",
            vertices[2].position[0],
            vertices[1].position[0]
        );
    }

    #[test]
    fn screen_space_ui_ignores_camera_transform() {
        let mut ui = instance(284.8, 160.0);
        ui.screen_space = true;
        let mut camera = camera();
        camera.x = 500.0;
        camera.y = 200.0;
        camera.rotation_degrees = 90.0;
        camera.mirrored = true;
        let mut vertices = Vec::new();
        push_sprite_vertices(&mut vertices, ui, camera, 570, 320, 570.0 / 569.6, 1.0);
        let mean_x = vertices.iter().map(|vertex| vertex.position[0]).sum::<f32>() / 6.0;
        let mean_y = vertices.iter().map(|vertex| vertex.position[1]).sum::<f32>() / 6.0;
        assert!(mean_x.abs() < 0.02, "mean_x={mean_x}");
        assert!(mean_y.abs() < 0.02, "mean_y={mean_y}");
    }

    #[test]
    fn positive_world_y_projects_upward() {
        let mut vertices = Vec::new();
        push_sprite_vertices(&mut vertices, instance(0.0, 20.0), camera(), 570, 640, 1.0, 2.0);
        let mean_y = vertices.iter().map(|vertex| vertex.position[1]).sum::<f32>() / 6.0;
        assert!(mean_y > 0.1, "mean_y={mean_y}");
    }
}
