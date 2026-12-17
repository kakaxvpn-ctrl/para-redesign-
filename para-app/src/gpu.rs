//! محتوا ← liquid-rust ← لایه‌ی نوشته‌ها.
use crate::ui::Ui;
use liquid_rust::{Frame, Renderer};

const SHADER: &str = r#"
@group(0) @binding(0) var t: texture_2d<f32>;
@group(0) @binding(1) var<uniform> u: vec4f;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}
fn linear(c: vec3f) -> vec3f {
    return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let p = vec2i(pos.xy) - vec2i(i32(u.x), 0);
    let d = vec2i(textureDimensions(t));
    if (p.x < 0 || p.x >= d.x || p.y < 0 || p.y >= d.y) { discard; }
    let c = textureLoad(t, p, 0);
    if (c.a <= 0.0) { discard; }
    let a = c.a * u.y;
    return vec4f(linear(c.rgb / c.a) * a, a);
}
"#;

struct Textures {
    size: (u32, u32),
    content: wgpu::Texture,
    overlay: wgpu::Texture,
    content_view: wgpu::TextureView,
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
}

/// عکس صفحه‌ی قبل؛ جابه‌جایی و محو شدنش کاملاً روی GPU و با یک عدد انجام می‌شود.
struct Snap {
    bind: wgpu::BindGroup,
    uniform: wgpu::Buffer,
}

pub struct Painter {
    snap: Option<Snap>,
    renderer: Renderer,
    pipeline: wgpu::RenderPipeline,
    textures: Option<Textures>,
    /// آن‌چه الان روی GPU است؛ فقط ردیف‌های تغییرکرده فرستاده می‌شوند.
    sent: Vec<u8>,
}

impl Painter {
    /// `format` باید sRGB باشد.
    pub fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(SHADER.into()) });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("labels"),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self { renderer: Renderer::new(device, format), pipeline, textures: None, sent: Vec::new(), snap: None }
    }

    fn textures(&self, device: &wgpu::Device, size: (u32, u32)) -> Textures {
        let make = |format| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            })
        };
        let content = make(wgpu::TextureFormat::Rgba8UnormSrgb);
        let overlay = make(wgpu::TextureFormat::Rgba8Unorm);
        let (bind, uniform) = self.bind(device, &overlay.create_view(&Default::default()), [0.0, 1.0, 0.0, 0.0]);
        Textures { size, content_view: content.create_view(&Default::default()), content, overlay, bind, uniform }
    }

    fn bind(&self, device: &wgpu::Device, view: &wgpu::TextureView, init: [f32; 4]) -> (wgpu::BindGroup, wgpu::Buffer) {
        let uniform = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: true });
        uniform.slice(..).get_mapped_range_mut().expect("map").copy_from_slice(&init.iter().flat_map(|v| v.to_ne_bytes()).collect::<Vec<u8>>());
        uniform.unmap();
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(view) },
                wgpu::BindGroupEntry { binding: 1, resource: uniform.as_entire_binding() },
            ],
        });
        (bind, uniform)
    }

    pub fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::TextureView, ui: &mut Ui) {
        let size = (ui.content.width(), ui.content.height());
        let fresh = self.textures.as_ref().is_none_or(|t| t.size != size);
        if fresh {
            self.textures = Some(self.textures(device, size));
        }
        ui.prepare();
        if let Some(pix) = ui.take_snapshot() {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: pix.width(), height: pix.height(), depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(tex.as_image_copy(), pix.data(), wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * pix.width()), rows_per_image: Some(pix.height()) }, wgpu::Extent3d { width: pix.width(), height: pix.height(), depth_or_array_layers: 1 });
            let (bind, uniform) = self.bind(device, &tex.create_view(&Default::default()), [0.0, 1.0, 0.0, 0.0]);
            self.snap = Some(Snap { bind, uniform });
        }
        let trans = ui.transition();
        if trans.is_none() {
            self.snap = None;
        }
        if ui.overlay_dirty() {
            ui.draw_overlay();
        }
        let (content_stale, overlay_stale) = ui.take_stale();
        let changed = content_stale || fresh;
        let t = self.textures.as_ref().expect("textures");
        let row = 4 * size.0 as usize;
        let layout = |rows| wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * size.0), rows_per_image: Some(rows) };
        let extent = |rows| wgpu::Extent3d { width: size.0, height: rows, depth_or_array_layers: 1 };
        if changed {
            queue.write_texture(t.content.as_image_copy(), ui.content.data(), layout(size.1), extent(size.1));
        }
        if overlay_stale || fresh {
            let data = ui.overlay.data();
            if fresh {
                self.sent.clear();
                self.sent.resize(data.len(), 1);
            }
            let differs = |y: &usize| data[y * row..(y + 1) * row] != self.sent[y * row..(y + 1) * row];
            if let Some(first) = (0..size.1 as usize).find(differs) {
                let last = (0..size.1 as usize).rfind(differs).unwrap_or(first);
                let rows = (last - first + 1) as u32;
                let mut dst = t.overlay.as_image_copy();
                dst.origin.y = first as u32;
                let part = &data[first * row..(last + 1) * row];
                queue.write_texture(dst, part, layout(rows), extent(rows));
                self.sent[first * row..(last + 1) * row].copy_from_slice(part);
            }
        }
        let mut encoder = device.create_command_encoder(&Default::default());
        let frame = Frame { content: &t.content_view, target, size, scale: size.0 as f32 / crate::paint::W, content_changed: changed };
        self.renderer.render(device, queue, &mut encoder, &frame, &ui.scene);
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("labels"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: target, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            if let (Some(s), Some((dx, a))) = (&self.snap, trans) {
                let bytes: Vec<u8> = [dx, a, 0.0, 0.0].iter().flat_map(|v| v.to_ne_bytes()).collect();
                queue.write_buffer(&s.uniform, 0, &bytes);
                pass.set_bind_group(0, &s.bind, &[]);
                pass.draw(0..3, 0..1);
            }
            pass.set_bind_group(0, &t.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
    }
}
