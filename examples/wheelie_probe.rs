//! Engineering fixture compares physical high-load rear launches. No career vehicle
//! or OEM fitment claims; adjustable bar changes geometry and support only.
use drag_engine::{driveline::DriveLayout,powertrain_wheels::{Hardware,State},powertrain_gears::Hardware as Gear,wheelie::Hardware as Bar};
fn main(){
 println!("fixture,bar_length_m,clearance_m,peak_pitch_deg,bar_contact_s,minimum_front_n,maximum_bar_n,minimum_rear_n,terminal_mps,peak_slip,tip_limit");
 for (name,bar) in [("unrestrained",Bar::FREE),("high",Bar{bar_clearance_m:0.20,..Bar::DRAG_BAR}),("low",Bar::DRAG_BAR)]{
  let h=Hardware{layout:DriveLayout::Rear,front_weight:0.35,cg_height_m:0.78,wheelbase_m:2.4,peak_mu:2.5,wheelie:bar,..Hardware::FWD};
  let mut s=State::new(h,6000.);let gear=Gear{bias:5.,preload_nm:60.,..Gear::REFERENCE};
  let mut min_front=f32::MAX;let mut max_bar=0.0_f32;let mut min_rear=f32::MAX;let mut peak_slip=0.0_f32;
  for _ in 0..720{
   let engine=if s.engine_omega>7500./60.*std::f32::consts::TAU{0.}else{800.};
   s.step_four(h,12.,gear,0.27,engine,850.,0.9,[1.4;4],1./480.);
   min_front=min_front.min(s.driven.iter().map(|w|w.normal_n).sum());
   max_bar=max_bar.max(s.wheelie.bar_normal_n);min_rear=min_rear.min(s.rear.iter().map(|w|w.normal_n).sum());
   peak_slip=peak_slip.max(s.rear.iter().map(|w|w.slip.abs()).fold(0.,f32::max));
   if s.wheelie.beyond_model{break;}
  }
  println!("{name},{:.2},{:.2},{:.3},{:.3},{:.1},{:.1},{:.1},{:.3},{:.3},{}",bar.bar_length_m,bar.bar_clearance_m,s.wheelie.peak_rad.to_degrees(),s.wheelie.contact_s,min_front,max_bar,min_rear,s.speed,peak_slip,s.wheelie.beyond_model);
 }
}
