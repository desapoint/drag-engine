use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels};
fn main(){
 let trace=std::env::args().any(|a|a=="--trace");
 if trace{println!("setup,tick,time,gear,speed,rpm,shaft_rpm,left_w,right_w,left_slip,right_slip,left_torque,right_torque,left_force,right_force,left_load,right_load,left_temp,right_temp,clutch_nm,transfer_nm");}
 else{println!("setup,package,et,rt,trap,reason,peak_left_slip,peak_right_slip,peak_transfer,clutch_work,gear_damage,axle_damage,left_energy,right_energy");}
 for (name,package,bias,preload,grip,clutch) in [("stock",0,1.,0.,0.,ClutchKind::Standard),("modified",0,1.,0.,0.,ClutchKind::Standard),("club",3,1.,0.,0.,ClutchKind::Reinforced),("sport",4,1.,0.,0.,ClutchKind::Competition),("competition",5,3.,0.,0.,ClutchKind::Competition),("pro",6,3.,0.,0.,ClutchKind::Drag),("drag",7,4.,140.,0.,ClutchKind::Drag),("drag-open",7,1.,0.,0.,ClutchKind::Drag),("drag-helical",7,3.,0.,0.,ClutchKind::Drag),("weak-clutch",7,3.,0.,0.,ClutchKind::Standard),("drag-tire",7,3.,0.,0.18,ClutchKind::Drag)]{
  let stock=CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]};
  let mut c=campaign::apply(package,stock);if name=="modified"{c.power+=0.23;c.grip+=0.024;}
  let car=CarSpec{wheels:Wheels::FWD,clutch:clutch.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias,preload_nm:preload,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},grip:c.grip+grip,..c};
  let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
  let mut green=0;let mut n=0;
  let end=loop{let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.858=>Action::Shift,_=>Action::None};
    let f=r.step_controlled(cmd,1.);n+=1;let s=r.wheel_state();let [l,a]=s.driven;
    if trace{println!("{name},{},{:.4},{},{:.3},{:.3},{:.3},{:.4},{:.4},{:.4},{:.4},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1},{:.2},{:.2},{:.3},{:.3}",f.tick,f.tick as f32/120.,f.gear,f.speed,f.rpm,r.coupling_target_rpm(),l.omega,a.omega,l.slip,a.slip,l.torque_nm,a.torque_nm,l.force_n,a.force_n,l.normal_n,a.normal_n,l.temperature,a.temperature,r.clutch_torque().1,s.differential_transfer_nm);}
    if let Some(e)=f.result{break e;}assert!(n<12000);
  };let s=r.wheel_state();let [l,a]=s.driven;let g=r.gear_state();
  if !trace{println!("{name},{package},{:.3},{:.3},{:.3},{},{:.3},{:.3},{:.1},{:.1},{:.1},{:.1},{:.0},{:.0}",end.et,end.reaction,end.trap,end.foul,l.peak_slip,a.peak_slip,s.peak_transfer_nm,r.clutch_state().energy_j,g.gear_damage,g.axle_damage,l.energy_j,a.energy_j);}
 }
}
