//! پنجره و لمس با winit. روی اندروید و دسکتاپ یکی است.
use crate::{gpu::Painter, ui::Ui};
use std::{sync::Arc, time::Instant};
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

struct Live {
    window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    painter: Painter,
}

/// حاشیه‌ی امن بالا و پایین بر حسب پیکسل، از روی ارتفاع پنجره.
pub type Insets = Box<dyn Fn(u32) -> (u32, u32)>;

struct App {
    ui: Ui,
    insets: Insets,
    live: Option<Live>,
    finger: Option<u64>,
    mouse: (f32, f32),
    last: Instant,
    moving: bool,
}

async fn start(window: Arc<Window>) -> Result<Live, String> {
    // بدون لایه‌ی اعتبارسنجی؛ روی گوشی فقط فریم را پایین می‌آورد.
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { flags: wgpu::InstanceFlags::empty(), ..wgpu::InstanceDescriptor::new_without_display_handle() });
    let surface = instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() })
        .await
        .map_err(|e| e.to_string())?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() })
        .await
        .map_err(|e| e.to_string())?;
    let size = window.inner_size();
    let mut config = surface.get_default_config(&adapter, size.width.max(1), size.height.max(1)).ok_or("surface unsupported")?;
    let formats = surface.get_capabilities(&adapter).formats;
    let format = formats.iter().copied().find(|f| f.is_srgb()).unwrap_or(config.format);
    config.format = format;
    config.present_mode = wgpu::PresentMode::Fifo;
    surface.configure(&device, &config);
    let painter = Painter::new(&device, format);
    Ok(Live { window, surface, device, queue, config, painter })
}

impl App {
    fn redraw(&mut self) {
        let Some(live) = self.live.as_mut() else { return };
        let (w, h) = (live.config.width, live.config.height);
        let (top, bottom) = (self.insets)(h);
        self.ui.resize(w, h, top, bottom);
        let frame = match live.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
            _ => {
                live.surface.configure(&live.device, &live.config);
                live.window.request_redraw();
                return;
            }
        };
        let now = Instant::now();
        let dt = (now - self.last).as_secs_f32().min(1.0 / 30.0);
        self.last = now;
        let moving = self.ui.scene.update(dt);
        let busy = self.ui.tick(dt);
        self.moving = moving || busy;
        let view = frame.texture.create_view(&Default::default());
        live.painter.draw(&live.device, &live.queue, &view, &mut self.ui);
        live.queue.present(frame);
        self.ui.frame_done();
        // فقط تا وقتی فنر شیشه حرکت می‌کند فریم تازه می‌خواهیم؛ بیکار یعنی صفر فریم.
        if self.moving || self.ui.dirty() {
            live.window.request_redraw();
        }
    }

    fn touch(&mut self, phase: TouchPhase, x: f32, y: f32) {
        match phase {
            TouchPhase::Started => self.ui.down(x, y),
            TouchPhase::Moved => self.ui.moved(x, y),
            TouchPhase::Ended | TouchPhase::Cancelled => self.ui.up(x, y),
        }
        // فقط وقتی چیزی عوض شده فریم تازه می‌خواهیم.
        if self.ui.dirty() {
            if !self.moving {
                self.last = Instant::now();
            }
            if let Some(l) = &self.live {
                l.window.request_redraw();
            }
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        let window = Arc::new(el.create_window(Window::default_attributes().with_title("پارا")).expect("window"));
        match pollster::block_on(start(window)) {
            Ok(live) => {
                live.window.request_redraw();
                self.live = Some(live);
                self.ui.invalidate();
            }
            Err(e) => {
                log::error!("GPU: {e}");
                el.exit();
            }
        }
    }

    fn suspended(&mut self, _: &ActiveEventLoop) {
        self.live = None;
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => {
                if let Some(l) = self.live.as_mut() {
                    l.config.width = s.width.max(1);
                    l.config.height = s.height.max(1);
                    l.surface.configure(&l.device, &l.config);
                    l.window.request_redraw();
                }
            }
            WindowEvent::RedrawRequested => self.redraw(),
            WindowEvent::Touch(t) => {
                // فقط یک انگشت
                if t.phase == TouchPhase::Started && self.finger.is_none() {
                    self.finger = Some(t.id);
                }
                if self.finger == Some(t.id) {
                    if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                        self.finger = None;
                    }
                    self.touch(t.phase, t.location.x as f32, t.location.y as f32);
                }
            }
            WindowEvent::CursorMoved { position, .. } => {
                self.mouse = (position.x as f32, position.y as f32);
                self.touch(TouchPhase::Moved, self.mouse.0, self.mouse.1);
            }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => {
                let phase = if state == ElementState::Pressed { TouchPhase::Started } else { TouchPhase::Ended };
                self.touch(phase, self.mouse.0, self.mouse.1);
            }
            _ => {}
        }
    }
}

pub fn run(event_loop: EventLoop<()>, ui: Ui, insets: Insets) {
    event_loop.set_control_flow(ControlFlow::Wait);
    let mut app = App { ui, insets, live: None, finger: None, mouse: (0.0, 0.0), last: Instant::now(), moving: false };
    if let Err(e) = event_loop.run_app(&mut app) {
        log::error!("event loop: {e}");
    }
}
