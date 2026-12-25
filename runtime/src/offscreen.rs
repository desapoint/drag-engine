//! Actual native WGPU framebuffer test. Only reachable via the explicit
//! --capture-offscreen fixture flag; normal Windows game startup is unchanged.
//! Headless software adapters can render on CI without a desktop surface.
use eframe::{egui,egui_wgpu,wgpu};
use eframe::App;
use std::path::Path;

pub fn capture(scene:&str,path:&Path)->Result<(),Box<dyn std::error::Error>>{
    capture_size(scene,path,1920,1080)
}

pub fn capture_size(scene:&str,path:&Path,w:u32,h:u32)->Result<(),Box<dyn std::error::Error>>{
    let stride=(w*4).div_ceil(256)*256;
    let instance=wgpu::Instance::new(&wgpu::InstanceDescriptor{backends:wgpu::Backends::from_env().unwrap_or(wgpu::Backends::PRIMARY),..Default::default()});
    let adapters=instance.enumerate_adapters(wgpu::Backends::from_env().unwrap_or(wgpu::Backends::PRIMARY));
    eprintln!("Headless adapters: {:?}",adapters.iter().map(|a|a.get_info()).collect::<Vec<_>>());
    let adapter=pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions{power_preference:wgpu::PowerPreference::LowPower,force_fallback_adapter:true,compatible_surface:None}))
        .or_else(||pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())))
        .ok_or("No headless GPU or software adapter available")?;
    let info=adapter.get_info();eprintln!("Offscreen native adapter: {info:?}");
    let (device,queue)=pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor{
        label:Some("Drag Engine offscreen parity fixture"),required_features:wgpu::Features::empty(),required_limits:adapter.limits(),memory_hints:wgpu::MemoryHints::default(),
    },None))?;
    let ctx=egui::Context::default();ctx.set_pixels_per_point(1.);
    let cc=eframe::CreationContext::_new_kittest(ctx.clone());
    let mut app=crate::Runtime::fixture(&cc,scene);
    if w==1560&&h==720&&matches!(scene,"draft"|"draft-expanded"|"draft-block"){app.touch_enabled=true;}
    let mut frame=eframe::Frame::_new_kittest();
    let format=wgpu::TextureFormat::Rgba8Unorm;
    let mut renderer=egui_wgpu::Renderer::new(&device,format,None,1,true);
    let mut final_output=None;
    // Exactly the shared application draw path and fonts, not a duplicate
    // screenshot generator. Multiple frames settle layout and texture uploads.
    for i in 0..8{
        let raw=egui::RawInput{screen_rect:Some(egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(w as f32,h as f32))),time:Some(i as f64/60.),focused:true,..Default::default()};
        let out=ctx.run(raw,|ctx|app.update(ctx,&mut frame));
        for (id,delta) in &out.textures_delta.set{renderer.update_texture(&device,&queue,*id,delta);}
        for id in &out.textures_delta.free{renderer.free_texture(id);}
        final_output=Some(out);
    }
    let out=final_output.unwrap();
    let count_before=out.shapes.len();
    let start=std::time::Instant::now();
    let shapes=ctx.tessellate(out.shapes,out.pixels_per_point);
    let elapsed=start.elapsed();
    let mut meshes=0;let mut texture_switches=0;let mut previous=None;let mut vertices=0;let mut indices=0;
    for primitive in &shapes{if let egui::epaint::Primitive::Mesh(m)=&primitive.primitive{meshes+=1;vertices+=m.vertices.len();indices+=m.indices.len();if previous!=Some(m.texture_id){texture_switches+=1;previous=Some(m.texture_id);}}}
    std::fs::write(format!("{}.render.txt",path.display()),format!("shapes={count_before} meshes={meshes} texture_switches={texture_switches} vertices={vertices} indices={indices} tessellate_us={}\n",elapsed.as_micros()))?;
    let desc=egui_wgpu::ScreenDescriptor{size_in_pixels:[w,h],pixels_per_point:out.pixels_per_point};
    let texture=device.create_texture(&wgpu::TextureDescriptor{label:Some("Actual native offscreen framebuffer"),size:wgpu::Extent3d{width:w,height:h,depth_or_array_layers:1},mip_level_count:1,sample_count:1,dimension:wgpu::TextureDimension::D2,format,usage:wgpu::TextureUsages::RENDER_ATTACHMENT|wgpu::TextureUsages::COPY_SRC,view_formats:&[]});
    let view=texture.create_view(&wgpu::TextureViewDescriptor::default());
    let buffer=device.create_buffer(&wgpu::BufferDescriptor{label:Some("Capture readback"),size:u64::from(stride)*u64::from(h),usage:wgpu::BufferUsages::COPY_DST|wgpu::BufferUsages::MAP_READ,mapped_at_creation:false});
    let mut encoder=device.create_command_encoder(&wgpu::CommandEncoderDescriptor{label:Some("Fixture render")});
    let extra=renderer.update_buffers(&device,&queue,&mut encoder,&shapes,&desc);
    {
        let pass=encoder.begin_render_pass(&wgpu::RenderPassDescriptor{label:Some("Fixture paint"),color_attachments:&[Some(wgpu::RenderPassColorAttachment{view:&view,resolve_target:None,ops:wgpu::Operations{load:wgpu::LoadOp::Clear(wgpu::Color::BLACK),store:wgpu::StoreOp::Store}})],depth_stencil_attachment:None,timestamp_writes:None,occlusion_query_set:None});
        renderer.render(&mut pass.forget_lifetime(),&shapes,&desc);
    }
    encoder.copy_texture_to_buffer(wgpu::TexelCopyTextureInfo{texture:&texture,mip_level:0,origin:wgpu::Origin3d::ZERO,aspect:wgpu::TextureAspect::All},wgpu::TexelCopyBufferInfo{buffer:&buffer,layout:wgpu::TexelCopyBufferLayout{offset:0,bytes_per_row:Some(stride),rows_per_image:Some(h)}},wgpu::Extent3d{width:w,height:h,depth_or_array_layers:1});
    queue.submit(extra.into_iter().chain(std::iter::once(encoder.finish())));
    let slice=buffer.slice(..);let (tx,rx)=std::sync::mpsc::channel();slice.map_async(wgpu::MapMode::Read,move|result|{let _=tx.send(result);});
    let _=device.poll(wgpu::Maintain::Wait);rx.recv()??;
    let data=slice.get_mapped_range();let mut rgba=Vec::with_capacity((w*h*4)as usize);for row in data.chunks_exact(stride as usize).take(h as usize){rgba.extend_from_slice(&row[..(w*4)as usize]);}image::save_buffer(path,&rgba,w,h,image::ColorType::Rgba8)?;drop(data);buffer.unmap();
    std::fs::write(format!("{}.adapter.txt",path.display()),format!("{info:?}"))?;
    Ok(())
}
