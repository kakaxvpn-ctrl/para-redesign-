//! دسکتاپ: اجرای پنجره، یا با آرگومان `shots` گرفتن عکس و شبیه‌سازی لمس بدون پنجره.
use para::{app, gpu::Painter, pages::Page, ui::{Action, Ui}};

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
    let _ = std::fs::remove_file(settings.with_file_name("data.json"));
    let _ = std::fs::remove_file(settings.with_file_name("para-backup.csv"));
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

    // لمس واقعی: مرکز ناحیه‌ی هر عمل
    let _ = refresh;
    let settle = |ui: &mut Ui, seconds: f32| {
        ui.prepare();
        for _ in 0..(seconds * 60.0) as usize {
            ui.scene.update(1.0 / 60.0);
            ui.tick(1.0 / 60.0);
        }
        refresh(ui);
    };
    let nav = |ui: &mut Ui, j: usize| {
        refresh(ui);
        let (x, y) = ui.center(Action::Element(0)).expect("nav");
        let x = x + (1.0 - j as f32) * 322.0 / 3.0 * (SIZE.0 as f32 / 390.0);
        ui.down(x, y);
        ui.up(x, y);
    };
    let swipe = |ui: &mut Ui, x: f32, y0: f32, y1: f32| {
        ui.down(x, y0);
        for i in 1..=6 {
            ui.moved(x, y0 + (y1 - y0) * i as f32 / 6.0);
        }
        ui.up(x, y1);
    };
    let type_text = |ui: &mut Ui, text: &str| {
        for ch in text.chars() {
            if ch == ' ' {
                tap(ui, Action::Space);
            } else {
                tap(ui, Action::Char(ch));
            }
        }
    };
    let keys = |ui: &mut Ui, digits: &str| {
        for d in digits.chars() {
            tap(ui, Action::Key(d.to_digit(10).unwrap() as u8));
        }
    };

    ui.set_today(para::core::from_jalali(1405, 9, 24));
    let data_file = settings.with_file_name("data.json");
    let _ = std::fs::remove_file(&data_file);
    assert!(ui.data.txs.is_empty(), "دفتر تازه باید خالی باشد");
    shot(&mut ui, "00-empty");
    ui.load_demo();
    ui.invalidate();
    settle(&mut ui, 0.6);
    shot(&mut ui, "01-book");

    // حباب مایع: کشیدن از بالا و باز شدن
    ui.down(500.0, 800.0);
    for i in 1..=8 {
        ui.moved(500.0, 800.0 + 60.0 * i as f32);
    }
    shot(&mut ui, "02a-pull");
    ui.up(500.0, 1280.0);
    settle(&mut ui, 1.0);
    shot(&mut ui, "02b-blob-open");
    ui.down(500.0, 300.0);
    ui.up(500.0, 300.0);
    settle(&mut ui, 1.0);
    shot(&mut ui, "02c-blob-closed");

    // پیمایش فهرست
    swipe(&mut ui, 500.0, 1700.0, 900.0);
    settle(&mut ui, 1.5);
    shot(&mut ui, "03-scrolled");
    swipe(&mut ui, 500.0, 900.0, 1900.0);
    settle(&mut ui, 1.5);

    // ثبت هزینه‌ی واقعی
    let before = ui.data.txs.len();
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.5);
    keys(&mut ui, "1850");
    tap(&mut ui, Action::Key(10));
    tap(&mut ui, Action::Field(para::pages::Target::Note));
    settle(&mut ui, 0.4);
    type_text(&mut ui, "شام دوستانه");
    shot(&mut ui, "04-keyboard");
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.4);
    tap(&mut ui, Action::Importance(1));
    shot(&mut ui, "05-record");
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.8);
    assert_eq!(ui.data.txs.len(), before + 1, "تراکنش ثبت نشد");
    let tx = ui.data.txs.iter().max_by_key(|t| t.id).unwrap();
    assert_eq!((tx.amount, tx.imp, tx.note.as_str()), (1_850_000, 1, "شام دوستانه"));
    shot(&mut ui, "06-saved");

    // تقویم
    let id = tx_id(&ui);
    tap(&mut ui, Action::EditTx(id));
    settle(&mut ui, 0.4);
    tap(&mut ui, Action::PickDate(false));
    settle(&mut ui, 0.4);
    shot(&mut ui, "07-calendar");
    tap(&mut ui, Action::DateDay(para::core::from_jalali(1405, 9, 20)));
    settle(&mut ui, 0.4);
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.6);
    assert_eq!(ui.data.txs.iter().max_by_key(|t| t.id).unwrap().day, para::core::from_jalali(1405, 9, 20));

    // تحلیل و جستجو
    tap(&mut ui, Action::Element(2));
    settle(&mut ui, 0.8);
    shot(&mut ui, "08-insights");
    tap(&mut ui, Action::Back);
    settle(&mut ui, 0.4);
    tap(&mut ui, Action::Element(3));
    settle(&mut ui, 0.4);
    tap(&mut ui, Action::Field(para::pages::Target::Search));
    settle(&mut ui, 0.4);
    type_text(&mut ui, "شام");
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.5);
    shot(&mut ui, "09-search");
    assert_eq!(ui.data.search("شام").len(), 1);

    // تعهدات: ثبت پرداخت و تعهد تازه
    tap(&mut ui, Action::Back);
    settle(&mut ui, 0.4);
    nav(&mut ui, 1);
    settle(&mut ui, 0.9);
    shot(&mut ui, "10-debts");
    let loan = ui.data.debts.iter().find(|d| d.name == "وام بانک").unwrap().clone();
    tap(&mut ui, Action::PayDebt(loan.id));
    settle(&mut ui, 0.4);
    shot(&mut ui, "11-pay");
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.6);
    let after = ui.data.debts.iter().find(|d| d.id == loan.id).unwrap();
    assert_eq!(after.paid, loan.paid + loan.installment);
    assert!(after.due > loan.due);
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.4);
    tap(&mut ui, Action::Field(para::pages::Target::DebtName));
    type_text(&mut ui, "علی");
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.4);
    keys(&mut ui, "6");
    tap(&mut ui, Action::Key(10));
    tap(&mut ui, Action::Count(1));
    tap(&mut ui, Action::Count(1));
    shot(&mut ui, "12-debt-form");
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.6);
    assert!(ui.data.debts.iter().any(|d| d.name == "علی" && d.total == 6000 && d.installment == 2000), "{:?}", ui.data.debts);

    // تنظیمات: دسته‌ی تازه، پشتیبان
    nav(&mut ui, 2);
    settle(&mut ui, 0.9);
    shot(&mut ui, "13-settings");
    tap(&mut ui, Action::Go(Page::Cats));
    settle(&mut ui, 0.5);
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.4);
    tap(&mut ui, Action::Field(para::pages::Target::CatName));
    type_text(&mut ui, "ورزش");
    tap(&mut ui, Action::Element(1));
    tap(&mut ui, Action::Icon(11));
    shot(&mut ui, "14-cat-form");
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.5);
    assert!(ui.data.cats.iter().any(|c| c.name == "ورزش" && c.icon == 11));
    shot(&mut ui, "15-cats");
    tap(&mut ui, Action::Back);
    settle(&mut ui, 0.5);
    swipe(&mut ui, 500.0, 1900.0, 500.0);
    settle(&mut ui, 1.5);
    shot(&mut ui, "15b-settings-scrolled");
    tap(&mut ui, Action::Backup);
    assert!(settings.with_file_name("para-backup.csv").exists());

    // نقره‌ای و تیره و پس‌زمینه‌ی ارزها
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Tab(3));
    tap(&mut ui, Action::Palette(1));
    tap(&mut ui, Action::Bg(4));
    shot(&mut ui, "16-silver-panel");
    tap(&mut ui, Action::Close);
    nav(&mut ui, 0);
    settle(&mut ui, 0.9);
    shot(&mut ui, "17-silver-coins");
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Theme(1));
    tap(&mut ui, Action::Close);
    settle(&mut ui, 0.6);
    shot(&mut ui, "18-silver-dark");
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Palette(0));
    tap(&mut ui, Action::Close);
    settle(&mut ui, 0.6);
    shot(&mut ui, "19-turquoise-dark");
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Palette(2));
    tap(&mut ui, Action::Bg(5));
    tap(&mut ui, Action::Close);
    nav(&mut ui, 0);
    settle(&mut ui, 0.9);
    shot(&mut ui, "20-system-dark");
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Theme(0));
    tap(&mut ui, Action::Close);
    nav(&mut ui, 0);
    settle(&mut ui, 0.5);
    nav(&mut ui, 1);
    settle(&mut ui, 0.07);
    shot(&mut ui, "21-lens-mid");
    settle(&mut ui, 0.8);
    shot(&mut ui, "22-lens-debts");
    nav(&mut ui, 2);
    settle(&mut ui, 0.8);
    shot(&mut ui, "23-lens-settings");

    nav(&mut ui, 2);
    tap(&mut ui, Action::Fps);
    settle(&mut ui, 0.3);
    shot(&mut ui, "25-fps");
    tap(&mut ui, Action::Fps);

    // قابلیت‌های تازه (با طرح دفتر)
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Tab(3));
    shot(&mut ui, "33-panel-bg");
    tap(&mut ui, Action::Palette(3));
    tap(&mut ui, Action::Bg(6));
    tap(&mut ui, Action::Theme(0));
    tap(&mut ui, Action::Close);
    settle(&mut ui, 0.4);
    for (page, name) in [(Page::Budgets, "26-budgets"), (Page::Goals, "27-goals"), (Page::Recs, "28-recs"), (Page::Loan, "29-loan")] {
        nav(&mut ui, 2);
        tap(&mut ui, Action::Go(page));
        settle(&mut ui, 0.6);
        shot(&mut ui, name);
        tap(&mut ui, Action::Back);
        settle(&mut ui, 0.4);
    }
    nav(&mut ui, 2);
    tap(&mut ui, Action::Go(Page::Budgets));
    settle(&mut ui, 0.4);
    let food = ui.cat_id("خوراک");
    tap(&mut ui, Action::OpenBudget(food));
    settle(&mut ui, 0.5);
    shot(&mut ui, "30-budget-amount");
    for k in [11u8, 11, 11, 11, 11, 11, 11, 11, 5, 10] {
        tap(&mut ui, Action::Key(k));
    }
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.5);
    assert_eq!(ui.budget_limit(food), 5000, "سقف باید ذخیره شود");
    tap(&mut ui, Action::Back);
    settle(&mut ui, 0.4);
    nav(&mut ui, 2);
    tap(&mut ui, Action::Go(Page::Loan));
    tap(&mut ui, Action::LoanEdit(1));
    for k in [11u8, 11, 1, 8] {
        tap(&mut ui, Action::Key(k));
    }
    tap(&mut ui, Action::Element(1));
    settle(&mut ui, 0.5);
    shot(&mut ui, "31-loan-edited");
    tap(&mut ui, Action::Back);
    settle(&mut ui, 0.4);
    nav(&mut ui, 0);
    tap(&mut ui, Action::Go(Page::Insights));
    settle(&mut ui, 0.5);
    shot(&mut ui, "32-insights-compare");
    tap(&mut ui, Action::Back);
    settle(&mut ui, 0.4);

    // مقدارهای خام شیشه
    tap(&mut ui, Action::Tune);
    tap(&mut ui, Action::Tab(4));
    tap(&mut ui, Action::RawT(1));
    tap(&mut ui, Action::RawOn);
    tap(&mut ui, Action::RawSlider(1));
    assert!(ui.settings_raw_on(1));
    shot(&mut ui, "24-raw-panel");
    tap(&mut ui, Action::Close);
    settle(&mut ui, 0.5);

    // ماندگاری: دوباره باز کردن برنامه همان داده را می‌دهد.
    let again = Ui::new(Some(settings.clone()));
    assert_eq!(again.data.txs.len(), ui.data.txs.len());
    assert_eq!(again.data.debts.len(), ui.data.debts.len());
    let saved = std::fs::read_to_string(&settings).expect("saved settings");
    assert!(saved.contains("dark=0") && saved.contains("palette=3"), "{saved}");
    println!("ok");
}

fn tx_id(ui: &Ui) -> u32 {
    ui.data.txs.iter().max_by_key(|t| t.id).unwrap().id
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
