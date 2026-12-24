//! Actual quarter-mile engineering fixtures only, never career market listings.
use drag_engine::{driveline::{self,TransferCase,CenterMode},race::{Race,Action,Phase,CarSpec}};
fn main(){
 println!("fixture,seed,et_s,trap_m_s,foul,primary_peak_nm,rear_peak_nm,center_peak_nm,center_damage,rear_damage,center_temperature_c,primary_damage,front_torque_nm,rear_torque_nm");
 for seed in [7,45,91]{
  let rwd=driveline::RWD_REFERENCE.engineering_car();
  let awd=driveline::AWD_REFERENCE.engineering_car();
  for (name,car) in [
    ("rwd",rwd),("awd-open",CarSpec{gears:drag_engine::powertrain_gears::Hardware{center:TransferCase{mode:CenterMode::Open,..TransferCase::MECHANICAL},..awd.gears},..awd}),
    ("awd-mechanical",awd),("awd-auto",CarSpec{gears:drag_engine::powertrain_gears::Hardware{center:TransferCase::ELECTRONIC,..awd.gears},..awd}),
    ("awd-adjustable-30-front",CarSpec{gears:drag_engine::powertrain_gears::Hardware{center:TransferCase::ADJUSTABLE.adjust_split(0.30).unwrap(),..awd.gears},..awd}),
    ("awd-adjustable-70-front",CarSpec{gears:drag_engine::powertrain_gears::Hardware{center:TransferCase::ADJUSTABLE.adjust_split(0.70).unwrap(),..awd.gears},..awd}),
    ("awd-fixed-lock",CarSpec{gears:drag_engine::powertrain_gears::Hardware{center:TransferCase::LOCKED,..awd.gears},..awd}),
    ("awd-worn-transfer",CarSpec{gears:drag_engine::powertrain_gears::Hardware{center:TransferCase{input_nm:80.,health:0.08,..TransferCase::MECHANICAL},..awd.gears},..awd})
  ]{
   let mut race=Race::new(seed,car,50.,1.);race.configure_launch(true,0);race.configure_strict_launch_motion(true);race.configure_traction_feedback();
   let mut green=0;let mut n=0;let mut front:f32=0.;let mut rear:f32=0.;
   let end=loop{let f=race.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.858=>Action::Shift,_=>Action::None};
     let f=race.step_controlled(cmd,1.);n+=1;let wheels=race.wheel_state();front=front.max((wheels.driven[0].torque_nm+wheels.driven[1].torque_nm).abs());rear=rear.max((wheels.rear[0].torque_nm+wheels.rear[1].torque_nm).abs());if let Some(e)=f.result{break e}assert!(n<12000);
   };
   let g=race.gear_state();
   println!("{name},{seed},{:.4},{:.3},{},{:.1},{:.1},{:.1},{:.3},{:.3},{:.2},{:.3},{front:.1},{rear:.1}",end.et,end.trap,end.foul,g.peak_axle_nm,g.rear_peak_nm,g.center_peak_nm,g.center_damage,g.rear_damage,g.center_temp,g.axle_damage);
  }
 }
}
