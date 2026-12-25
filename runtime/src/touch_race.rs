//! Mobile control state is UI-only; commands enter the existing race journal.
use super::*;
pub(super) fn capable()->bool {
    #[cfg(target_arch="wasm32")]
    {web_sys::window().is_some_and(|w|w.navigator().max_touch_points()>0&&w.match_media("(pointer: coarse)").ok().flatten().is_some_and(|q|q.matches()))}
    #[cfg(target_os="android")] {true}
    #[cfg(not(any(target_arch="wasm32",target_os="android")))] {false}
}
pub(super) fn active_document()->bool{
    #[cfg(target_arch="wasm32")]
    {web_sys::window().and_then(|w|w.document()).is_some_and(|d|!d.hidden()&&d.has_focus().unwrap_or(false))}
    #[cfg(target_os="android")]{crate::android::active()}
    #[cfg(not(any(target_arch="wasm32",target_os="android")))]{true}
}
#[derive(Clone,Copy)]pub(super) struct Geometry{pub pedal:Rect,pub gear:Rect,pub gas_hit:Rect,pub gear_hit:Rect,pub nitrous:Rect,pub scale:f32}
impl Geometry{pub fn new(l:Layout)->Self{Self{pedal:l.rect(92.,705.,164.,345.),gear:l.rect(1523.,666.,361.,382.),gas_hit:l.rect(52.,689.,350.,368.),gear_hit:l.rect(1480.,621.,400.,443.),nitrous:l.rect(1368.,970.,116.,70.),scale:l.scale}}}
fn gear_point(g:u32)->Vec2{match g{1=>vec2(-1.,-1.),2=>vec2(-1.,1.),3=>vec2(0.,-1.),4=>vec2(0.,1.),5=>vec2(1.,-1.),6=>vec2(1.,1.),_=>Vec2::ZERO}}
fn pose_index(v:Vec2)->usize{
    if v.y.abs()<0.25&&v.x.abs().fract()>0.25&&v.x.abs().fract()<0.75{return if v.x<0.{15}else{16}}
    ((v.x.round()+1.).clamp(0.,2.)as usize)*5+((1.-v.y.clamp(-1.,1.))*2.).round()as usize
}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]struct Finger(TouchDeviceId,TouchId);
struct Drag{finger:Finger,start:Pos2,committed:bool}
pub(super) struct State{gas:Option<(Finger,Pos2)>,gear:Option<Drag>,nitrous:Option<Finger>,throttle:u32,pedal_visual:f32,pending:bool,visual:Vec2,actual:u32,initialized:bool,max_gear:u32,show_h:bool}
impl Default for State{fn default()->Self{Self{gas:None,gear:None,nitrous:None,throttle:0,pedal_visual:0.,pending:false,visual:Vec2::ZERO,actual:0,initialized:false,max_gear:5,show_h:true}}}
impl State{
 pub fn set_gearbox(&mut self,model_id:u32){
   use drag_engine::{vehicle_platform::ModelId,driveline::GearboxFamily};
   if let Some(id)=u16::try_from(model_id).ok().and_then(ModelId::from_id).filter(|&m|m!=ModelId::CivicLegacy){
     let m=id.model();self.max_gear=u32::from(m.forward_gears.max(1));self.show_h=m.gearbox==GearboxFamily::Manual;
   }else{self.max_gear=5;self.show_h=true;}
 }
 pub fn clear(&mut self){self.gas=None;self.gear=None;self.nitrous=None;self.throttle=0;self.pedal_visual=0.;self.pending=false;}
 pub fn throttle(&self)->u32{self.throttle}
 pub fn nitrous(&self)->bool{self.nitrous.is_some()}
 pub fn take_shift(&mut self)->bool{std::mem::take(&mut self.pending)}
 pub fn update(&mut self,events:&[Event],geo:Geometry,focused:bool,phase:u32,actual:u32,assists:u32,nitrous_ready:bool,active:bool,dt:f32){
   if !self.initialized{self.initialized=true;self.visual=gear_point(actual);}
   if self.actual!=actual{self.actual=actual;}
   if !active||!focused{self.clear();self.visual=gear_point(actual);return}
   let can_shift=(phase==1&&actual==0&&assists&1==0)||(phase==2&&actual<self.max_gear&&assists&2==0);
   if !can_shift{self.gear=None;self.pending=false;}
   for e in events{
     let Event::Touch{device_id,id,phase:touch_phase,pos,..}=*e else{continue};let finger=Finger(device_id,id);
     match touch_phase{
       TouchPhase::Start=>{
         if self.gas.is_none()&&geo.gas_hit.contains(pos){self.gas=Some((finger,pos));self.throttle=100;}
         else if nitrous_ready&&self.nitrous.is_none()&&geo.nitrous.contains(pos){self.nitrous=Some(finger);}
         else if can_shift&&self.gear.is_none()&&geo.gear_hit.contains(pos){self.gear=Some(Drag{finger,start:pos,committed:false});}
       },
       TouchPhase::Move=>{
         if let Some((f,start))=self.gas{if f==finger{self.throttle=((1.-(pos.y-start.y)/(geo.gas_hit.height()*0.60))*100.).round().clamp(0.,100.)as u32;}}
         if let Some(d)=self.gear.as_mut().filter(|d|d.finger==finger&&!d.committed){
           // One upward swipe means one forward ratio, independent of
           // the H's physical direction. The cap still follows its true gate.
           let delta=pos-d.start;
           if -delta.y>=70.*geo.scale&&-delta.y>=delta.x.abs()*1.2&&can_shift{
               d.committed=true;self.pending=true;
           }
         }
       },
       TouchPhase::End|TouchPhase::Cancel=>{
         if self.gas.is_some_and(|(f,_)|f==finger){self.gas=None;self.throttle=0;}
         if self.nitrous==Some(finger){self.nitrous=None;}
         if self.gear.as_ref().is_some_and(|d|d.finger==finger){if touch_phase==TouchPhase::Cancel{self.pending=false;}self.gear=None;}
       }
     }
   }
   let target=gear_point(actual);let step=(dt*8.).clamp(0.,1.);
   self.pedal_visual+=(self.throttle as f32/100.-self.pedal_visual).clamp(-step,step);
   self.visual=approach(self.visual,target,step);
 }
}
fn approach(mut p:Vec2,target:Vec2,step:f32)->Vec2{let toward=|v:f32,t:f32|v+(t-v).clamp(-step,step);if(p.x-target.x).abs()>0.08{if p.y.abs()>0.02{p.y=toward(p.y,0.);}else{p.y=0.;p.x=toward(p.x,target.x);}}else{p.x=target.x;p.y=toward(p.y,target.y);}p}
struct Atlas{texture:TextureHandle,cols:u32,rows:u32,aspect:f32}
impl Atlas{
 fn load(ctx:&Context,label:&str,bytes:&[u8],cols:u32,rows:u32)->Self{let im=image::load_from_memory(bytes).expect("bundled touch atlas").to_rgba8();let aspect=(im.width()/cols)as f32/(im.height()/rows)as f32;let texture=crate::sprite::texture(ctx,label,im);Self{texture,cols,rows,aspect}}
 fn draw(&self,p:&Painter,r:Rect,index:usize){let x=(index as u32%self.cols)as f32;let y=(index as u32/self.cols)as f32;let uv=Rect::from_min_max(pos2(x/self.cols as f32,y/self.rows as f32),pos2((x+1.)/self.cols as f32,(y+1.)/self.rows as f32));let w=(r.height()*self.aspect).min(r.width());p.image(self.texture.id(),Rect::from_center_size(r.center(),vec2(w,w/self.aspect)),uv,WHITE);}
}
pub(super) struct Art{knob:Atlas,pedal:Atlas,styles:[u8;2]}
impl Art{
 pub fn new(ctx:&Context,prefs:display_prefs::Display)->Self{
  let kb=match prefs.touch_knob{1=>include_bytes!("../assets/touch/barrel.png").as_slice(),2=>include_bytes!("../assets/touch/pear.png").as_slice(),_=>include_bytes!("../assets/touch/round.png").as_slice()};
  let pb=if prefs.touch_pedal==1{include_bytes!("../assets/touch/suspended.png").as_slice()}else{include_bytes!("../assets/touch/floor.png").as_slice()};
  Self{knob:Atlas::load(ctx,"H gate cel-rendered poses",kb,5,4),pedal:Atlas::load(ctx,"Pedal articulated poses",pb,5,1),styles:[prefs.touch_knob,prefs.touch_pedal]}
 }
 pub fn fits(&self,prefs:display_prefs::Display)->bool{self.styles==[prefs.touch_knob,prefs.touch_pedal]}
 pub fn paint(&self,p:&Painter,l:Layout,g:Geometry,s:&State,actual:u32,phase:u32,assists:u32,nitrous:bool){
  self.pedal.draw(p,g.pedal,(s.pedal_visual*4.).round()as usize);
  if s.show_h{self.knob.draw(p,g.gear,pose_index(s.visual));}
  else{
      // A compact cel-shaded upper paddle for sequential/automatic families.
      // Keep the approved swipe hit area; no false seven-slot H gate.
      let r=l.rect(1575.,732.,258.,220.);
      let a=pos2(r.left()+r.width()*0.20,r.top());
      let b=pos2(r.right(),r.top()+r.height()*0.14);
      let c=pos2(r.right()-r.width()*0.18,r.bottom());
      let d=pos2(r.left(),r.bottom()-r.height()*0.18);
      p.add(Shape::convex_polygon(vec![a,b,c,d],Color32::from_rgb(38,49,58),Stroke::new(3.*l.scale,DIM)));
      p.line_segment([a,b],Stroke::new(7.*l.scale,Color32::from_rgb(115,137,145)));
      p.line_segment([d,c],Stroke::new(7.*l.scale,Color32::from_rgb(22,27,32)));
      p.text(r.center(),Align2::CENTER_CENTER,if actual==0{"D".into()}else if s.max_gear==1{"CVT".into()}else{format!("+  {actual}")},l.font(42.,TextRole::Mono),WHITE);
  }
  p.text(l.pos(340.,825.),Align2::CENTER_CENTER,"GAZ",l.font(19.,TextRole::Mono),DIM);p.text(l.pos(340.,858.),Align2::CENTER_CENTER,format!("{} %",s.throttle()),l.font(29.,TextRole::Mono),GREEN);
  for i in 0..8{p.rect_filled(l.rect(307.,884.+i as f32*11.,66.,7.),1.*l.scale,if i<(s.throttle()*8+50)/100{GREEN}else{Color32::from_rgb(61,81,92)});}
  let label=if phase==1&&assists&1!=0||phase==2&&assists&2!=0{"AUTO".into()}else if phase==2&&s.max_gear==1{"RAPPORT VARIABLE".into()}else if actual<s.max_gear{format!("↑ GLISSER · {}",actual+1)}else{format!("{} · MAX",s.max_gear)};
  p.text(l.pos(1704.,1054.),Align2::CENTER_CENTER,label,l.font(16.,TextRole::Mono),GREEN);
  if nitrous{p.rect_filled(g.nitrous,4.*l.scale,if s.nitrous(){Color32::from_rgb(60,89,82)}else{Color32::from_rgb(23,38,48)});p.rect_stroke(g.nitrous,4.*l.scale,Stroke::new(2.*l.scale,GREEN),StrokeKind::Inside);p.text(g.nitrous.center(),Align2::CENTER_CENTER,"N₂O",l.font(25.,TextRole::Strong),GREEN);}
 }
}
#[cfg(test)]mod tests{
 use super::*;
 fn touch(id:u64,phase:TouchPhase,x:f32,y:f32)->Event{Event::Touch{device_id:TouchDeviceId(0),id:TouchId(id),phase,pos:pos2(x,y),force:None}}
 fn geo()->Geometry{Geometry::new(Layout::uniform(Pos2::ZERO,1.))}
 #[test]fn independent_touch_and_cancel(){let mut s=State::default();let g=geo();
  s.update(&[touch(1,TouchPhase::Start,175.,800.),touch(2,TouchPhase::Start,1700.,880.)],g,true,1,0,0,false,true,0.016);assert_eq!(s.throttle(),100);
  s.update(&[touch(2,TouchPhase::Move,1636.,880.),touch(2,TouchPhase::Move,1636.,792.)],g,true,1,0,0,false,true,0.016);
  assert!(s.take_shift());assert!(!s.take_shift());assert_eq!(s.throttle(),100);
  s.update(&[touch(2,TouchPhase::End,1636.,792.)],g,true,2,1,0,false,true,0.016);assert_eq!(s.throttle(),100);
  s.update(&[touch(1,TouchPhase::Move,175.,910.)],g,true,2,1,0,false,true,0.016);assert!((40..60).contains(&s.throttle()));
  s.update(&[touch(1,TouchPhase::Cancel,175.,910.)],g,true,2,1,0,false,true,0.016);assert_eq!(s.throttle(),0);
 }
 #[test]fn upward_swipe_each_forward_ratio_and_not_held_repeat(){let mut s=State::default();let g=geo();
  for gear in [1,2]{s.update(&[touch(1,TouchPhase::Start,1700.,880.),touch(1,TouchPhase::Move,1700.,790.)],g,true,2,gear,0,false,true,0.016);assert!(s.take_shift());
  s.update(&[touch(1,TouchPhase::Move,1700.,680.)],g,true,2,gear+1,0,false,true,0.016);assert!(!s.take_shift());
  s.update(&[touch(1,TouchPhase::End,1700.,680.)],g,true,2,gear+1,0,false,true,0.016);assert!(!s.take_shift());}
 }
 #[test]fn seven_speed_touch_can_shift_to_six_and_seven_but_not_eight(){
  let mut s=State::default();let g=geo();
  s.set_gearbox(drag_engine::vehicle_platform::ModelId::ForteGtLimited as u32);
  assert_eq!(s.max_gear,7);assert!(!s.show_h);
  for gear in [5,6,7]{
    s.update(&[touch(1,TouchPhase::Start,1700.,880.),touch(1,TouchPhase::Move,1700.,790.),touch(1,TouchPhase::End,1700.,790.)],g,true,2,gear,0,false,true,0.016);
    assert_eq!(s.take_shift(),gear<7);
  }
  s.set_gearbox(1);assert_eq!(s.max_gear,5);assert!(s.show_h);
  s.set_gearbox(drag_engine::vehicle_platform::ModelId::ForteLx as u32);
  assert_eq!(s.max_gear,1);assert!(!s.show_h);
 }
 #[test]fn short_down_side_cancel_or_assistance_do_not_shift(){let mut s=State::default();let g=geo();
  for (x,y) in [(1700.,850.),(1700.,980.),(1810.,790.)]{s.update(&[touch(1,TouchPhase::Start,1700.,880.),touch(1,TouchPhase::Move,x,y),touch(1,TouchPhase::End,x,y)],g,true,2,1,0,false,true,0.016);assert!(!s.take_shift());}
  s.update(&[touch(1,TouchPhase::Start,1700.,880.),touch(1,TouchPhase::Move,1700.,790.),touch(1,TouchPhase::Cancel,1700.,790.)],g,true,2,1,0,false,true,0.016);assert!(!s.take_shift());
  s.update(&[touch(1,TouchPhase::Start,1700.,880.),touch(1,TouchPhase::Move,1700.,790.)],g,true,2,2,2,false,true,0.016);assert!(!s.take_shift());
 }
 #[test]fn physical_h_animation_uses_neutral_between_columns(){let mut p=gear_point(2);let target=gear_point(3);
  for _ in 0..4{p=approach(p,target,0.25);assert_eq!(p.x,-1.);}
  assert_eq!(p.y,0.);for _ in 0..4{p=approach(p,target,0.25);assert_eq!(p.y,0.);}
  for _ in 0..4{p=approach(p,target,0.25);}assert_eq!(p,target);
 }
 #[test]fn focus_loss_and_scene_exit_clear_all(){let mut s=State::default();let g=geo();s.update(&[touch(1,TouchPhase::Start,175.,800.),touch(2,TouchPhase::Start,1420.,1000.)],g,true,2,1,0,true,true,0.016);assert!(s.nitrous());assert_eq!(s.throttle(),100);s.update(&[],g,false,2,1,0,true,true,0.016);assert!(!s.nitrous());assert_eq!(s.throttle(),0);assert!(!s.take_shift());s.update(&[],g,true,2,1,0,true,true,0.016);assert_eq!(s.throttle(),0);}
 #[test]fn actual_gears_match_atlas_rows(){assert_eq!(pose_index(gear_point(1)),4);assert_eq!(pose_index(gear_point(2)),0);assert_eq!(pose_index(gear_point(3)),9);assert_eq!(pose_index(gear_point(4)),5);assert_eq!(pose_index(gear_point(5)),14);assert_eq!(pose_index(gear_point(0)),7);}
}
