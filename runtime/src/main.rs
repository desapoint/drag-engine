#![cfg_attr(target_os="windows", windows_subsystem="windows")]
#[cfg(not(target_arch="wasm32"))]
fn main()->eframe::Result<()>{
    let args:Vec<_>=std::env::args().collect();
    if args.len()==4&&matches!(args[1].as_str(),"--capture-offscreen"|"--capture-offscreen-s24")&&drag_runtime::PARITY_SCENES.contains(&args[2].as_str()){
        let path=std::path::Path::new(&args[3]);let result=if args[1]=="--capture-offscreen-s24"{drag_runtime::offscreen::capture_size(&args[2],path,1560,720)}else{drag_runtime::offscreen::capture(&args[2],path)};if let Err(e)=result{let _=std::fs::write(format!("{}.error.txt",path.display()),format!("{e:?}"));eprintln!("Offscreen capture: {e}");std::process::exit(4);}return Ok(());
    }
    let capture=if args.len()==4&&args[1]=="--capture-parity"&&drag_runtime::PARITY_SCENES.contains(&args[2].as_str()){Some((args[2].clone(),std::path::PathBuf::from(&args[3])))}else{None};
    let mut options=eframe::NativeOptions {
        renderer:eframe::Renderer::Wgpu,
        viewport:eframe::egui::ViewportBuilder::default().with_inner_size([1280.,720.]).with_min_inner_size([800.,450.]).with_app_id("drag-engine-rust-preview"),
        ..Default::default()
    };
    if capture.is_some(){
        options.viewport=eframe::egui::ViewportBuilder::default().with_app_id("drag-engine-rust-parity").with_inner_size([1920.,1080.]).with_clamp_size_to_monitor_size(false).with_decorations(false).with_position([0.,0.]);
        options.persist_window=false;
        options.persistence_path=Some(std::env::temp_dir().join("drag-engine-rust-parity-storage.ron"));
    }
    let error_path=capture.as_ref().map(|(_,p)|std::path::PathBuf::from(format!("{}.error.txt",p.display())));
    let result=eframe::run_native("Drag Engine — Rust runtime",options,Box::new(move |cc|Ok(Box::new(match capture{Some((scene,path))=>drag_runtime::Runtime::capture_fixture(cc,&scene,path),None=>drag_runtime::Runtime::new(cc)}))));
    if let (Some(path),Err(e))=(error_path,&result){let _=std::fs::write(path,format!("{e:?}"));}
    result
}
#[cfg(target_arch="wasm32")] fn main(){}
