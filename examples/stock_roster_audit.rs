//! Deterministic showroom/used-start physical audit. No cards, injected cash or altered opponent outcomes.
use drag_engine::{f_garage::{Garage,Policy},vehicle_platform::{ModelId,PlatformDrive,StarterOffer},race::{Race,Action,Phase,TICK_HZ}};
fn ek_spec()->drag_engine::race::CarSpec{
 let base=ModelId::CivicLegacy.model().factory_spec();
 // Same stock garage policy used by the actual current physical career.
 let g=Garage::new(Policy{starting_credits:24,job_credits:12,job_ticks:2,ticks_per_day:8,service_ticks:1,prices:[55,42,26,22,12],standard_ticks:16,express_ticks:8,express_cost:10,wear_per_pass:[7,5,12,8,6]}).unwrap();
 let healthy=drag_engine::race::CarSpec{
   wheels:g.wheel_hardware(true,true),clutch:g.clutch_hardware(true),gears:g.gear_hardware(true),
   shift_lag:base.shift_lag+g.healthy_clutch_lag()+g.gear_shift_lag(),..base
 };
 g.current_setup(healthy).unwrap()
}
fn main(){
 println!("id,key,condition,source,class,price,remaining_budget,rated_hp,rated_nm,mass_kg,radius_m,layout,gearbox,ratios,final_drive,trap_kmh,et_s,zero100_s,foul,gear_stress_s,axle_stress_s,shaft_stress_s,fuel_l,peak_coolant_c,peak_oil_c,peak_intake_c,peak_crank_nm,peak_crank_hp,converter_temp_c,curb_kg,tank_l,front_weight,wheelbase_m,front_brake_mm,rear_brake_mm,rim_inches,rim_width_mm,source_url");
 for id in ModelId::ALL.into_iter().filter(|id|*id==ModelId::CivicLegacy||id.is_daily_roster()){
  let m=id.model();
  for starter in [false,true]{
   let offer=StarterOffer::by_model(id);
   if starter&&(offer.is_none()||id==ModelId::CivicLegacy){continue}
   let c=if id==ModelId::CivicLegacy{ek_spec()}else if starter{PlatformDrive::starter(id).unwrap().race_spec()}else{PlatformDrive::new(id).unwrap().healthy_spec()};
   let mut r=Race::new(123,c,30.,1.);r.configure_traction_feedback();r.configure_shift_assist(true);
   if c.wheels.enabled{r.configure_launch(true,0);r.configure_strict_launch_motion(true);}
   let mut green=None;let mut launch=None;let mut zero100=None;
   let mut result=None;let mut peak_t=0_f32;let mut peak_hp=0_f32;
   for _ in 0..(96*TICK_HZ){
    let pre=r.frame();if pre.event==2{green=Some(pre.tick)}
    let act=if pre.phase==Phase::Ready{Action::Stage}else if pre.phase==Phase::Staged&&pre.gear==0&&green.is_some_and(|g|pre.tick-g>=14){Action::Launch}else{Action::None};
    let f=if c.wheels.enabled{r.step_controlled(act,1.)}else{r.step(act)};
    if f.gear!=0&&launch.is_none(){launch=Some(f.tick);}
    if f.speed>=100./3.6&&zero100.is_none(){zero100=launch.map(|l|(f.tick-l)as f32/TICK_HZ as f32)}
    let (t,_)=r.clutch_torque();peak_t=peak_t.max(t);peak_hp=peak_hp.max(t*f.rpm*std::f32::consts::TAU/60./745.7);
    if let Some(res)=f.result{result=Some(res);break}
   }
   let stress=r.gear_state();let hp=id.identity().map_or(0.,|i|i.engine.rated_hp);let nm=id.identity().map_or(0.,|i|i.engine.peak_nm);
   let gears=(1..=if id==ModelId::CivicLegacy{5}else{m.forward_gears as usize}).map(|g|if id==ModelId::CivicLegacy{6900.*std::f32::consts::TAU/60.*0.285*c.gears.multiplier(g)/([0.,15.,24.,35.,47.,62.][g]*c.spread)}else{c.gears.exact_gearset.and_then(|s|s.axle_ratio(g)).unwrap_or_else(||m.ratios[g-1]*m.final_drive)}).map(|x|format!("{x:.3}")).collect::<Vec<_>>().join("/");
   println!("{},{},{},{},{},{},{},{:.2},{:.2},{:.2},{:.5},{:?},{:?},{},{:.3},{:.2},{:.3},{:.3},{},{:.3},{:.3},{:.3},{:.3},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2},{:.3},{:.3},{},{},{},{},\"{}\"",
    id as u16,m.key,if starter{"used"}else{"factory"},if id.is_daily_roster(){"OEM anchors"}else{"EK-inspired fixture"},if starter{1}else{id.factory_class()},
    if starter{offer.unwrap().price}else{m.base_price},if starter{offer.unwrap().remaining_credits()}else{0},hp,nm,c.wheels.mass_kg,c.wheels.radius_m,m.drive,m.gearbox,gears,m.final_drive,
    result.map_or(-1.,|x|x.trap*3.6),result.map_or(-1.,|x|x.et-x.reaction),zero100.unwrap_or(-1.),result.map_or(99,|x|x.foul),
    stress.gear_overload_s,stress.axle_overload_s,stress.shaft_overload_s,r.fuel_used_l(),r.peak_temperatures().coolant,r.peak_temperatures().oil,r.peak_temperatures().intake,peak_t,peak_hp,r.transmission_state().peak_temp,m.curb_kg,m.tank_l,m.front_weight,m.wheelbase_m,m.fit.brake_diameter_mm,id.identity().map_or(m.fit.brake_diameter_mm,|i|i.rear_brake_mm),m.fit.rim_inches,m.fit.rim_width_mm,id.identity().map_or("unassigned fixture",|i|i.source));
  }
 }
}
