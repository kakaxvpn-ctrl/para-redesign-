//! محتوا ← liquid-rust ← لایه‌ی نوشته‌ها.
use crate::ui::{Overlay, Ui};
use liquid_rust::{Frame, Renderer};

const SHADER: &str = r#"
@group(0) @binding(0) var t: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}
fn linear(c: vec3f) -> vec3f {
    return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}
@fragment fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    let c = textureLoad(t, vec2i(pos.xy), 0);
    if (c.a <= 0.0) { discard; }
    return vec4f(linear(c.rgb / c.a) * c.a, c.a);
}
"#;

struct Textures {
    size: (u32, u32),
    content: wgpu::Texture,
    overlay: wgpu::Texture,
    content_view: wgpu::TextureView,
    bind: wgpu::BindGroup,
}

pub struct Painter {
    renderer: Renderer,
    pipeline: wgpu::RenderPipeline,
    textures: Option<Textures>,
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
        Self { renderer: Renderer::new(device, format), pipeline, textures: None }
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
        let bind = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&overlay.create_view(&Default::default())) }],
        });
        Textures { size, content_view: content.create_view(&Default::default()), content, overlay, bind }
    }

    pub fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::TextureView, ui: &mut Ui) {
        let size = (ui.content.width(), ui.content.height());
        let fresh = self.textures.as_ref().is_none_or(|t| t.size != size);
        if fresh {
            self.textures = Some(self.textures(device, size));
        }
        let rebuilt = ui.draw();
        let changed = ui.take_content_refresh() || rebuilt || fresh;
        // لایه‌ی رویی فقط وقتی لازم است کشیده می‌شود و فقط تکه‌ی تغییرکرده‌اش بالا می‌رود.
        let overlay = if ui.overlay_dirty || changed { ui.draw_overlay(changed) } else { Overlay::Nothing };
        let t = self.textures.as_ref().expect("textures");
        let extent = wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 };
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * size.0), rows_per_image: Some(size.1) };
        if changed {
            queue.write_texture(t.content.as_image_copy(), ui.content.data(), layout, extent);
        }
        match overlay {
            Overlay::Nothing => {}
            Overlay::Full => queue.write_texture(t.overlay.as_image_copy(), ui.overlay.data(), layout, extent),
            Overlay::Parts(parts) => {
                for (x, y, w, h) in parts {
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo { texture: &t.overlay, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
                        ui.overlay.data(),
                        wgpu::TexelCopyBufferLayout { offset: ((y * size.0 + x) * 4) as u64, bytes_per_row: Some(4 * size.0), rows_per_image: Some(h) },
                        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                    );
                }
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
            pass.set_bind_group(0, &t.bind, &[]);
            pass.draw(0..3, 0..1);
        }
        queue.submit([encoder.finish()]);
    }
}
