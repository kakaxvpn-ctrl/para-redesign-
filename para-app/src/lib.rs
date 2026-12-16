pub mod app;
mod bg;
mod blob;
pub mod core;
pub mod gpu;
pub mod motion;
pub mod pages;
mod paint;
pub mod store;
pub mod ui;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(android: winit::platform::android::activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info).with_tag("para"));
    let path = android.internal_data_path().map(|p| p.join("glass.txt"));
    let inner = android.clone();
    let android_for_dir = android.clone();
    let insets: app::Insets = Box::new(move |height| {
        let r = inner.content_rect();
        let (top, bottom) = (r.top.max(0) as u32, height.saturating_sub(r.bottom.max(0) as u32));
        // تا پیش از آماده شدن پنجره، مستطیل صفر است.
        if r.bottom <= r.top { (0, 0) } else { (top, bottom) }
    });
    let event_loop = winit::event_loop::EventLoop::builder().with_android_app(android).build().expect("event loop");
    let mut ui = ui::Ui::new(path);
    ui.set_backup_dir(android_for_dir.external_data_path());
    app::run(event_loop, ui, insets);
}
