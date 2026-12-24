//! Matched synthetic RWD/AWD quarter-mile passes with physically distinct
//! rear prop shafts. Torque rating is pre-final-drive; no career car listing.
use drag_engine::{driveline::{RWD_REFERENCE,AWD_REFERENCE,PropShaft,RearAxle,TransferCase},race::{Race,CarSpec,Phase,Action}};
fn main(){
 println!("layout,seed,configuration,et,trap,foul,prop_rating_nm,prop_peak_nm,prop_damage,prop_overload_s,ring_peak_nm,halfshaft_peak_nm,prop_mass,prop_inertia");
 for (name,platform) in [("rwd",RWD_REFERENCE),("awd",AWD_REFERENCE)]{for seed in [7,45,91]{
  let base=platform.engineering_car();for (config,prop) in [("stock",PropShaft::STOCK),("drag",PropShaft::DRAG),("critically-worn",PropShaft{rating_nm:200.,health:0.005,..PropShaft::STOCK})]{
   let c=CarSpec{power:0.65,clutch:drag_engine::powertrain_clutch::Hardware{nominal_nm:750.,..base.clutch},
    gears:drag_engine::powertrain_gears::Hardware{prop,gearbox_nm:1250.,axle_nm:12000.,shaft_nm:6000.,rear:RearAxle{ring_nm:12000.,shaft_nm:6000.,..base.gears.rear},center:if name=="awd"{TransferCase::ADJUSTABLE}else{base.gears.center},..base.gears},
    wheels:drag_engine::powertrain_wheels::Hardware{peak_mu:2.1,..base.wheels},..base};
   let mut r=Race::new(seed,c,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();r.configure_shift_assist(true);let mut green=0;let mut n=0;
   let end=loop{let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},_=>Action::None};let f=r.step_controlled(cmd,1.);n+=1;if let Some(e)=f.result{break e}assert!(n<12000);};
   let g=r.gear_state();let (ring,shaft)=if name=="awd"{(g.rear_peak_nm,g.rear_shaft_peak_nm[0].max(g.rear_shaft_peak_nm[1]))}else{(g.peak_axle_nm,g.shaft_peak_nm[0].max(g.shaft_peak_nm[1]))};
   println!("{name},{seed},{config},{:.3},{:.3},{},{},{:.1},{:.3},{:.3},{ring:.1},{shaft:.1},{},{}",end.et,end.trap,end.foul,prop.rating_nm,g.prop_peak_nm,g.prop_damage,g.prop_overload_s,prop.mass_kg,prop.inertia_kgm2);
  }
 }}
}
