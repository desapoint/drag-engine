// Actual deterministic quarter-mile, identical driver actions by RPM band;
// synthetic fitted reference parts, not measured real car specifications.
use drag_engine::{race::{Race,Action,Phase,CarSpec},CARS,campaign,f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::{Hardware,axle_contact_with_preload}};
fn main(){
 if std::env::args().any(|a|a=="--contacts"){
    println!("type,demand_nm,left_capacity,right_capacity,delivered_left,delivered_right");
    for (name,bias,preload) in [("open",1.,0.),("helical",3.,0.),("plated",4.,140.)]{
        for (left,right) in [(500.,500.),(100.,600.),(0.,600.)]{for demand in [150.,400.,800.]{let (l,r)=axle_contact_with_preload(demand,left,right,bias,preload);println!("{name},{demand},{left},{right},{l},{r}");}}
    }return
 }
 let trace=std::env::args().any(|a|a=="--trace");
 if trace{println!("setup,tick,time,gear,speed_mps,rpm,target_rpm,clutch_excess_rpm,clutch_nm,gear_temp,axle_temp,gear_damage,axle_damage,left_contact_nm,right_contact_nm");}
 else{println!("setup,gearbox_nm,axle_nm,gear_eff,final_ratio,et,trap_mps,gear_peak_nm,axle_peak_nm,gear_overload_s,axle_overload_s,gear_temp,axle_temp,gear_wear,axle_wear");}
 for (name,g,a) in [("stock",Part::StockGearbox,Part::StockDifferential),("stock-worn",Part::StockGearbox,Part::StockDifferential),("reinforced",Part::ReinforcedGearbox,Part::HelicalDifferential),("short",Part::CloseGearbox,Part::ShortDifferential),("long",Part::ReinforcedGearbox,Part::LongDifferential),("drag",Part::DragGearbox,Part::PlatedDifferential)]{
  let (gear_scale,gearbox_nm,mesh_eff,lag)=g.gearbox_profile();let (final_scale,axle_nm,axle_eff,bias)=a.differential_profile();
  let h=Hardware{gear_scale,gearbox_nm,axle_nm,mesh_eff,axle_eff,bias,final_scale,preload_nm:if a==Part::PlatedDifferential{140.}else{0.},gearbox_health:if name=="stock-worn"{0.30}else{0.70},axle_health:0.70,..Hardware::REFERENCE};
  let stock=CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06+lag,..CARS[0]};
  let car=CarSpec{clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:h,induction_kind:1,boost_psi:7.,fuel_pump:1.85,fuel_injectors:1.85,..campaign::apply(7,stock)};
  let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
  let mut green=0;let mut n=0;
  let end=loop{let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=20{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>f.shift_low+0.65*(f.shift_high-f.shift_low)=>Action::Shift,_=>Action::None};
      let f=r.step_controlled(cmd,1.);n+=1;
      if trace{let s=r.gear_state();let [l,a]=r.axle_contact();println!("{name},{},{:.4},{},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3},{:.3}",f.tick,f.tick as f32/120.,f.gear,f.speed,f.rpm,r.coupling_target_rpm(),r.clutch_state().excess_rpm,r.clutch_torque().1,s.gearbox_temp,s.axle_temp,s.gear_damage,s.axle_damage,l,a);}
      if let Some(e)=f.result{break e;}assert!(n<12000);
  };let s=r.gear_state();let (gw,aw)=s.wear();
  if !trace{println!("{name},{gearbox_nm},{axle_nm},{:.4},{final_scale},{:.3},{:.3},{:.1},{:.1},{:.2},{:.2},{:.2},{:.2},{gw},{aw}",h.relative_efficiency(),end.et,end.trap,s.peak_input_nm,s.peak_axle_nm,s.gear_overload_s,s.axle_overload_s,s.peak_gearbox,s.peak_axle);}
 }
}
