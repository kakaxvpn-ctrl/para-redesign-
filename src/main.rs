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
    ui.resize(SIZE.0, SIZE.1, 90, 60);

    let mut shot = |ui: &mut Ui, name: &str| {
        let t = std::time::Instant::now();
        painter.draw(&device, &queue, &view, ui);
        device.poll(wgpu::PollType::wait_indefinitely()).expect("poll");
        println!("{name}: {:?}", t.elapsed());
        save(&device, &queue, &target, &format!("out/{name}.png"));
    };
    // لمس واقعی: مرکز ناحیه‌ی هر عمل
    let tap = |ui: &mut Ui, a: Action| {
        ui.draw();
        let (x, y) = ui.center(a).unwrap_or_else(|| panic!("no target {a:?}"));
        ui.down(x, y);
        ui.up(x, y);
    };

    shot(&mut ui, "1-note");
    tap(&mut ui, Action::Tune);
    shot(&mut ui, "2-panel");
    ui.draw();
    let (x, y) = ui.center(Action::Slider(3)).expect("frost slider");
    ui.down(x, y);
    ui.moved(x - 200.0, y);
    ui.up(x - 200.0, y);
    assert!(ui.settings.p[3] > 10.0, "frost slider did not move: {}", ui.settings.p[3]);
    let t = std::time::Instant::now();
    ui.draw();
    println!("cpu content redraw: {:?}", t.elapsed());
    ui.content_dirty = true;
    shot(&mut ui, "3-slider");
    tap(&mut ui, Action::Tab(1));
    tap(&mut ui, Action::Toggle(4));
    shot(&mut ui, "4-toggles");
    tap(&mut ui, Action::Tab(3));
    tap(&mut ui, Action::Bg(1));
    shot(&mut ui, "5-bg-panel");
    tap(&mut ui, Action::Close);
    shot(&mut ui, "6-tiles-card");
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Bg(2));
    tap(&mut ui, Action::Close);
    shot(&mut ui, "7-chart");
    // موج ساده و حالت تاریک
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Bg(3));
    tap(&mut ui, Action::Dark);
    tap(&mut ui, Action::Close);
    shot(&mut ui, "8-wave-dark");
    // چیدمان: جابه‌جایی و تغییر اندازه‌ی دکمه‌ی ثبت
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Tab(2));
    ui.draw();
    let (x, y) = ui.center(Action::Geo(3)).expect("height slider");
    ui.down(x, y);
    ui.moved(x - 100.0, y);
    ui.up(x - 100.0, y);
    assert!(ui.settings.geo[1][3] > 10.0, "layout slider did not move");
    tap(&mut ui, Action::Close);
    shot(&mut ui, "9-layout");
    // صفحه‌ها و ثبت تراکنش
    tap(&mut ui, Action::Page(2));
    shot(&mut ui, "10-settings-page");
    tap(&mut ui, Action::Dark);
    tap(&mut ui, Action::Page(0));
    tap(&mut ui, Action::Element(1));
    shot(&mut ui, "11-added");
    let saved = std::fs::read_to_string(&settings).expect("saved settings");
    assert!(saved.contains("bg=3") && saved.contains("glass4=1") && saved.contains("dark=0") && saved.contains("geo1_dh="), "{saved}");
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
