//! Matched actual wheel-solver traces for the paired front CV assemblies.
use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels};
fn main(){
 println!("package,seed,shaft,rating_nm,health,et,trap,finished,damage,overload_s,left_peak_nm,right_peak_nm");
 for package in [0,7] {for seed in [7,45,91] {for (p,health) in [(Part::StockHalfshafts,1.),(Part::StockHalfshafts,0.12),(Part::StreetHalfshafts,1.),(Part::SportHalfshafts,1.),(Part::DragHalfshafts,1.)] {
  let c=campaign::apply(package,CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]});
  let car=CarSpec{wheels:Wheels{peak_mu:if package==7{2.7}else{1.45},front_weight:0.70,cg_height_m:0.32,..Wheels::FWD},clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,shaft_nm:p.shaft_rating(),shaft_health:health,..Gears::REFERENCE},..c};
  let mut r=Race::new(seed,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
  let mut green=0;let mut n=0;
  let end=loop{let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.858=>Action::Shift,_=>Action::None};
    let f=r.step_controlled(cmd,1.);n+=1;if let Some(e)=f.result{break e;}assert!(n<12000);
  };
  let g=r.gear_state();
  println!("{package},{seed},{p:?},{},{health},{:.3},{:.3},{},{:.3},{:.3},{:.1},{:.1}",p.shaft_rating(),end.et,end.trap,end.foul==0,g.shaft_damage,g.shaft_overload_s,g.shaft_peak_nm[0],g.shaft_peak_nm[1]);
 }}}
}
