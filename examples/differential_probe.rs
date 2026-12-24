//! Matched actual wheel-solver traces for the differential variants and adjustable coupling.
use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels};
fn main(){
 println!("package,seed,differential,preset,rating_nm,lock,et,trap,finished,axle_damage,axle_overload_s,shaft_damage,peak_coupling_nm");
 for package in [0,7] {for seed in [7,45,91] {for (p,preset) in [(Part::StockDifferential,1),(Part::HelicalDifferential,1),(Part::AdjustableDifferential,0),(Part::AdjustableDifferential,1),(Part::AdjustableDifferential,2),(Part::WeldedDifferential,1),(Part::LockedSpool,1)] {
 let(final_scale,axle_nm,axle_eff,_)=p.differential_profile();let(bias,preload_nm)=p.differential_coupling(preset);
  let c=campaign::apply(package,CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]});
  let car=CarSpec{wheels:Wheels{peak_mu:if package==7{2.7}else{1.45},front_weight:0.70,cg_height_m:0.32,..Wheels::FWD},clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias,preload_nm,locked:p.locked(),final_scale,axle_eff,gearbox_nm:1800.,axle_nm,shaft_nm:5200.,shaft_health:1.,..Gears::REFERENCE},..c};
  let mut r=Race::new(seed,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
  let mut green=0;let mut n=0;
  let end=loop{let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.858=>Action::Shift,_=>Action::None};
    let f=r.step_controlled(cmd,1.);n+=1;if let Some(e)=f.result{break e;}assert!(n<12000);
  };
  let g=r.gear_state();
  println!("{package},{seed},{p:?},{preset},{axle_nm},{},{:.3},{:.3},{},{:.3},{:.3},{:.3},{:.1}",p.locked(),end.et,end.trap,end.foul==0,g.axle_damage,g.axle_overload_s,g.shaft_damage,r.wheel_state().peak_transfer_nm);
 }}}
}
