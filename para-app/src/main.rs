//! دسکتاپ: اجرای پنجره، یا با آرگومان `shots` گرفتن عکس و شبیه‌سازی لمس بدون پنجره.
use para::{app, gpu::Painter, ui::{Action, Ui}};

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const SIZE: (u32, u32) = (1080, 2340);

fn main() {
    if std::env::args().nth(1).as_deref() != Some("shots") {
        let el = winit::event_loop::EventLoop::new().expect("event loop");
        app::run(el, Ui::new(None), Box::new(|_| (0, 0)));
        return;
    }
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&Default::default())).expect("adapter");
    let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).expect("device");
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = target.create_view(&Default::default());
    let mut painter = Painter::new(&device, FORMAT);
    let settings = std::env::temp_dir().join("para-shots.txt");
    let _ = std::fs::remove_file(&settings);
    let mut ui = Ui::new(Some(settings.clone()));
    // حاشیه‌ی بالای بزرگ، مثل A56
    ui.resize(SIZE.0, SIZE.1, 250, 60);

    let mut shot = |ui: &mut Ui, name: &str| {
        let t = std::time::Instant::now();
        painter.draw(&device, &queue, &view, ui);
        device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        println!("{name}: {:?}", t.elapsed());
        save(&device, &queue, &target, &format!("out/{name}.png"));
    };
    // لمس واقعی: مرکز ناحیه‌ی هر عمل
    let refresh = |ui: &mut Ui| {
        ui.prepare();
        ui.draw_overlay();
    };
    let tap = |ui: &mut Ui, a: Action| {
        refresh(ui);
        let (x, y) = ui.center(a).unwrap_or_else(|| panic!("no target {a:?}"));
        ui.down(x, y);
        ui.up(x, y);
    };
    let drag = |ui: &mut Ui, a: Action, dx: f32| {
        refresh(ui);
        let (x, y) = ui.center(a).unwrap_or_else(|| panic!("no target {a:?}"));
        ui.down(x, y);
        ui.moved(x + dx, y);
        ui.up(x + dx, y);
    };

    shot(&mut ui, "01-book");
    tap(&mut ui, Action::Tune);
    drag(&mut ui, Action::Slider(3), -200.0);
    assert!(ui.settings.p[3] > 10.0, "frost slider did not move: {}", ui.settings.p[3]);
    shot(&mut ui, "02-params");
    // زمان یک گام کشیدن لغزنده
    drag(&mut ui, Action::Slider(3), 100.0);
    shot(&mut ui, "02b-slider-step");
    ui.settings.p[3] = 3.0;
    ui.invalidate();
    ui.prepare();
    let t = std::time::Instant::now();
    ui.draw_overlay();
    println!("cpu overlay (panel): {:?}", t.elapsed());
    ui.invalidate();
    let t = std::time::Instant::now();
    ui.prepare();
    println!("cpu bg+content+scene: {:?}", t.elapsed());
    tap(&mut ui, Action::Tab(2));
    tap(&mut ui, Action::Pick(1));
    drag(&mut ui, Action::Layout(1), 180.0);
    drag(&mut ui, Action::Layout(2), 80.0);
    assert!(ui.settings.off[1][1] < 0.0 && ui.settings.off[1][2] < 0.0, "{:?}", ui.settings.off);
    shot(&mut ui, "03-layout");
    tap(&mut ui, Action::Close);
    shot(&mut ui, "03b-moved");
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::ResetLayout);
    tap(&mut ui, Action::Tab(3));
    tap(&mut ui, Action::Bg(3));
    shot(&mut ui, "04-wave-panel");
    tap(&mut ui, Action::Close);
    shot(&mut ui, "05-wave");
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Bg(4));
    tap(&mut ui, Action::Close);
    shot(&mut ui, "06-coins");
    tap(&mut ui, Action::Element(1));
    tap(&mut ui, Action::Key(11));
    tap(&mut ui, Action::Key(7));
    shot(&mut ui, "07-record");
    tap(&mut ui, Action::Back);
    tap(&mut ui, Action::Element(2));
    shot(&mut ui, "08-insights");
    refresh(&mut ui);
    let (x, y) = ui.center(Action::Element(0)).expect("nav");
    ui.down(x, y);
    ui.up(x, y);
    shot(&mut ui, "09-debts");
    ui.down(x - 290.0, y);
    ui.up(x - 290.0, y);
    tap(&mut ui, Action::Theme(1));
    shot(&mut ui, "10-settings-dark");
    ui.down(x + 290.0, y);
    ui.up(x + 290.0, y);
    shot(&mut ui, "11-dark-coins");
    let saved = std::fs::read_to_string(&settings).expect("saved settings");
    assert!(saved.contains("bg=4") && saved.contains("dark=1"), "{saved}");
    println!("ok");
}

fn save(device: &wgpu::Device, queue: &wgpu::Queue, target: &wgpu::Texture, path: &str) {
    let (w, h) = SIZE;
    let row = (4 * w).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * h), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let mut encoder = device.create_command_encoder(&Default::default());
    encoder.copy_texture_to_buffer(target.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buffer, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(h) } }, target.size());
    queue.submit([encoder.finish()]);
    buffer.map_async(wgpu::MapMode::Read, .., |r| r.expect("map"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
    let data = buffer.get_mapped_range(..).expect("range");
    let pixels: Vec<u8> = (0..h).flat_map(|y| data[(y * row) as usize..][..(4 * w) as usize].to_vec()).collect();
    tiny_skia::Pixmap::from_vec(pixels, tiny_skia::IntSize::from_wh(w, h).unwrap()).unwrap().save_png(path).expect("png");
}
