use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels,powertrain_internals::Hardware,powertrain_boost::Hardware as Boost};
fn main(){
 println!("profile,et,foul,used_kg,peak_shot");
 let mut results=Vec::new();
 for (name,gas,automatic,manual,fuel) in [("dry",0.,true,false,4.),("auto",1.8,true,false,4.),("manual_off",1.8,false,false,4.),("manual_on",1.8,false,true,4.),("fuel_limited",1.8,true,false,0.65),("nearly_empty",0.005,true,false,4.)]{
  let control=Boost{enabled:true,shot:0.16,bottle_kg:1.8,remaining_kg:gas,automatic,..Boost::LEGACY};
  let car=CarSpec{internals:Hardware{boost_control:control,..Hardware::LEGACY},wheels:Wheels{peak_mu:2.7,front_weight:0.70,cg_height_m:0.32,sliding_ratio:0.9,..Wheels::FWD},clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},fuel_pump:fuel,fuel_injectors:fuel,..campaign::apply(7,CARS[0])};
  let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
  let mut green=0;let mut peak=0f32;
  for tick in 0..12000{
   let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.94=>Action::Shift,_=>Action::None};
   r.set_nitrous_request(manual);let f=r.step_controlled(cmd,1.);let a=r.internal_state();peak=peak.max(a.nitrous_fraction);
   if let Some(end)=f.result{println!("{name},{:.3},{},{:.5},{peak:.3}",end.et,end.foul,a.nitrous_used);assert_eq!(end.foul,0);results.push((end.et,a.nitrous_used));break}assert!(tick<11999);
  }
 }
 assert_eq!(results.len(),6);assert_eq!(results[0].1,0.);assert_eq!(results[2].1,0.);assert!(results[1].1>0.);assert!(results[3].1>0.);assert!(results[5].1<=0.00501);assert!(results[1].0<results[0].0);assert!(results[4].0>results[1].0);
}
