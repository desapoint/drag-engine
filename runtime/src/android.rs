//! Native Android entry. All game UI and physics remain in the shared Rust runtime.
use std::{path::{Path,PathBuf},sync::{OnceLock,atomic::{AtomicBool,AtomicU64,Ordering}}};
use eframe::egui;
use winit::platform::android::activity::AndroidApp;
static DATA:OnceLock<PathBuf>=OnceLock::new();
static ACTIVE:AtomicBool=AtomicBool::new(false);
static EPOCH:AtomicU64=AtomicU64::new(0);
static CUTOUT:std::sync::Mutex<[i32;4]>=std::sync::Mutex::new([0;4]);
#[no_mangle]
pub extern "system" fn Java_com_desapoint_dragengine_DragActivity_nativeCutout(
    _env:*mut core::ffi::c_void,_class:*mut core::ffi::c_void,left:i32,top:i32,right:i32,bottom:i32
){
    let mut v=CUTOUT.lock().unwrap();
    let next=[left,top,right,bottom];if *v!=next{*v=next;EPOCH.fetch_add(1,Ordering::AcqRel);}
}
pub(super) fn safe_rect(ctx:&egui::Context,r:egui::Rect)->egui::Rect{
    let points=ctx.pixels_per_point().max(0.001);
    crate::Layout::safe(r,CUTOUT.lock().unwrap().map(|px|px.max(0)as f32/points))
}
pub(super) fn active()->bool { ACTIVE.load(Ordering::Acquire) }
pub(super) fn data_dir()->Option<&'static Path>{DATA.get().map(PathBuf::as_path)}
// The Android Activity is the authority for focus (including backgrounding).
// Keep an epoch so a quick suspend/resume cannot preserve stale touch fingers.
#[no_mangle]
pub extern "system" fn Java_com_desapoint_dragengine_DragActivity_nativeFocus(
    _env:*mut core::ffi::c_void,_class:*mut core::ffi::c_void,active:u8
){
    let previous=ACTIVE.swap(active!=0,Ordering::AcqRel);
    if previous!=(active!=0) { EPOCH.fetch_add(1,Ordering::AcqRel); }
}
pub(super) fn reset_required(ctx:&egui::Context)->bool{
    let state=(EPOCH.load(Ordering::Acquire),ctx.screen_rect().size());
    let id=egui::Id::new("android-lifecycle");
    let previous=ctx.data_mut(|d|{let previous=d.get_temp::<(u64,egui::Vec2)>(id);d.insert_temp(id,state);previous});
    previous!=Some(state)
}
#[no_mangle]
pub fn android_main(app:AndroidApp) {
    // Native eframe storage_dir deliberately returns None on Android.
    // Both preferences and canonical race journals must use app-private files.
    let data=app.internal_data_path().expect("Android private files directory");
    std::fs::create_dir_all(&data).expect("Android private files directory writable");
    let _=DATA.set(data.clone());
    let mut opts=eframe::NativeOptions{
        renderer:eframe::Renderer::Wgpu,
        android_app:Some(app),
        persistence_path:Some(data.join("preferences.ron")),
        persist_window:false,
        viewport:egui::ViewportBuilder::default().with_app_id("com.desapoint.dragengine"),
        ..Default::default()
    };
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup)=&mut opts.wgpu_options.wgpu_setup {
        setup.device_descriptor=std::sync::Arc::new(|adapter|eframe::wgpu::DeviceDescriptor{
            label:Some("Drag Engine Android"),
            required_features:eframe::wgpu::Features::empty(),
            required_limits:adapter.limits(),
            memory_hints:eframe::wgpu::MemoryHints::default(),
        });
    }
    if let Err(error)=eframe::run_native("Drag Engine",opts,Box::new(|cc|Ok(Box::new(crate::Runtime::new(cc))))) {
        eprintln!("Drag Engine Android runtime: {error}");
    }
}
