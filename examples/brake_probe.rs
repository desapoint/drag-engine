//! Actual post-finish four-wheel solver, synthetic component references.
use drag_engine::{f_shutdown::{self,Hardware,Thermal},powertrain_wheels::{self,State},f_garage::RunningPartKind};
fn main(){
 let trace=std::env::args().any(|x|x=="--trace");
 if trace{println!("setup,tick,x,v,front_l_omega,front_r_omega,rear_l_omega,rear_r_omega,front_l_slip,front_r_slip,rear_l_slip,rear_r_slip,pressure,rotor,fluid");}
 else{println!("setup,entry_speed,pavement,stop_x,stop_speed,seconds,entry,rotor_peak,fluid,wear,tires,chassis,work_j,tire_work_j,front_work_share,peak_slip,lock_seconds,missed");}
 let standard=Hardware{grip:0.88,health:1.,fluid_health:1.,bite:1.,fade:0.6,cooling:1.,wear:3};
 let w=powertrain_wheels::Hardware::FWD;
 let part=|kind:RunningPartKind|{let (bite,fade,cooling)=kind.brake_profile();Hardware{bite,fade,cooling,wear:kind.brake_wear(),..standard}};
 for (name,v,p,h,t,asym) in [
  ("stock43",43.,400.,standard,Thermal::default(),0.06),
  ("stock58",58.,400.,standard,Thermal::default(),0.06),
  ("stock80",80.,400.,standard,Thermal::default(),0.06),
  ("weak58",58.,400.,Hardware{health:0.6,..standard},Thermal::default(),0.06),
  ("weak80",80.,400.,Hardware{health:0.4,fluid_health:0.4,..standard},Thermal::default(),0.06),
  ("hot58",58.,400.,Hardware{health:0.75,fluid_health:0.35,..standard},Thermal{rotor:0.92,fluid:0.94},0.06),
  ("cold58",58.,400.,Hardware{health:0.75,fluid_health:0.35,..standard},Thermal::default(),0.06),
  ("sprint58",58.,400.,part(RunningPartKind::SprintBrake),Thermal::default(),0.06),
  ("endurance58",58.,400.,part(RunningPartKind::EnduranceBrake),Thermal::default(),0.06),
  ("split58",58.,400.,standard,Thermal::default(),0.25),
  ("weak80-long",80.,800.,Hardware{health:0.4,fluid_health:0.4,..standard},Thermal::default(),0.06),
  ("grip-low58",58.,400.,Hardware{grip:0.44,..standard},Thermal::default(),0.20),
  ("very-low-speed",5.,400.,standard,Thermal::default(),0.06),
 ] {
  let mut s=State::new(w,4000.);s.speed=v;for wheel in &mut s.driven{wheel.omega=v/w.radius_m;}
  let r=f_shutdown::simulate_physical(v,t,h,p,w,s,[22.;2],asym);
  if trace{for (i,a) in r.samples.iter().enumerate(){println!("{name},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4}",i*4,a.x,a.v,a.omega[0],a.omega[1],a.omega[2],a.omega[3],a.slip[0],a.slip[1],a.slip[2],a.slip[3],a.pressure,a.rotor,a.fluid);}}
  else{let a=r.samples.last().unwrap();let work=r.rotor_work.iter().sum::<f32>();println!("{name},{v},{p},{:.3},{:.5},{:.3},{:.3},{:.4},{:.4},{},{},{},{:.1},{:.1},{:.3},{:.4},{:.4},{}",a.x,a.v,r.seconds,r.entry,r.peak_rotor,r.thermal.fluid,r.wear,r.tires,r.chassis,work,r.tire_work_j,(r.rotor_work[0]+r.rotor_work[1])/work.max(1.),r.max_brake_slip.iter().copied().fold(0.,f32::max),r.lock_seconds.iter().sum::<f32>(),r.missed)}
 }
}
