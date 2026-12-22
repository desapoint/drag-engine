#![cfg_attr(target_os="windows", windows_subsystem="windows")]
#[cfg(not(target_arch="wasm32"))]
fn main()->eframe::Result<()>{
    let options=eframe::NativeOptions {
        renderer:eframe::Renderer::Wgpu,
        viewport:eframe::egui::ViewportBuilder::default().with_inner_size([1280.,720.]).with_min_inner_size([800.,450.]).with_app_id("drag-engine-rust-preview"),
        ..Default::default()
    };
    eframe::run_native("Drag Engine — Rust runtime",options,Box::new(|cc|Ok(Box::new(drag_runtime::Runtime::new(cc)))))
}
#[cfg(target_arch="wasm32")] fn main(){}
