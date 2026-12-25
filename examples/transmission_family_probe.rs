//! Actual DCT, CVT and sequential engineering runs, not market vehicle sales.
use drag_engine::{driveline::{FWD_DCT,FWD_CVT,RWD_SEQUENTIAL},powertrain_transmission::{Controller,TcuTune,DualClutchPack,Variator},race::{Race,Action,Phase,CarSpec}};
fn main(){
 println!("case,seed,assist,et,trap,foul,gear,overlap_steps,clutch_a_nm,clutch_b_nm,clutch_a_wear,clutch_b_wear,ratio_low,ratio_high,belt_peak_nm,belt_slip_rpm,belt_wear,belt_temp");
 let d=FWD_DCT.engineering_car();let v=FWD_CVT.engineering_car();let q=RWD_SEQUENTIAL.engineering_car();
 let td=d.gears.transmission;let tv=v.gears.transmission;
 let tune=|h:drag_engine::powertrain_transmission::Hardware|drag_engine::powertrain_transmission::Hardware{controller:Controller::PROGRAMMABLE,..h}.tune(TcuTune::Drag).unwrap();
 for seed in [7,45,91] {for (name,b,h) in [
 ("dct-stock",d,td),("dct-street",d,drag_engine::powertrain_transmission::Hardware{dual:DualClutchPack::STREET,..td}),
 ("dct-drag",d,drag_engine::powertrain_transmission::Hardware{dual:DualClutchPack::DRAG,..td}),
 ("dct-drag-tcu",d,tune(drag_engine::powertrain_transmission::Hardware{dual:DualClutchPack::DRAG,..td})),
 ("dct-worn",d,drag_engine::powertrain_transmission::Hardware{dual:DualClutchPack{health:[0.005,0.005],..DualClutchPack::STOCK},..td}),
 ("cvt-stock",v,tv),("cvt-street",v,drag_engine::powertrain_transmission::Hardware{variator:Variator::STREET,..tv}),
 ("cvt-drag",v,drag_engine::powertrain_transmission::Hardware{variator:Variator::DRAG,..tv}),
 ("cvt-drag-tcu",v,tune(drag_engine::powertrain_transmission::Hardware{variator:Variator::DRAG,..tv})),
 ("cvt-weak",v,drag_engine::powertrain_transmission::Hardware{variator:Variator{health:0.005,rating_nm:100.,..Variator::STOCK},..tv}),
 ("sequential",q,q.gears.transmission)
 ]{
 let c=CarSpec{gears:drag_engine::powertrain_gears::Hardware{transmission:h,..b.gears},..b};
 for assist in [false,true]{let mut race=Race::new(seed,c,50.,1.);race.configure_launch(true,0);race.configure_strict_launch_motion(true);race.configure_traction_feedback();race.configure_shift_assist(assist);let mut green=0;let mut n=0;
 let end=loop{let f=race.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if !assist&&f.gear<h.forward_gears as u32&&f.rpm>c.redline*0.858=>Action::Shift,_=>Action::None};let f=race.step_controlled(cmd,1.);n+=1;if let Some(e)=f.result{break e}assert!(n<12000);};
 let s=race.transmission_state();let cv=h.family==drag_engine::driveline::GearboxFamily::Cvt;
 println!("{name},{seed},{assist},{:.3},{:.3},{},{},{},{:.1},{:.1},{:.3},{:.3},{:.3},{:.3},{:.1},{:.1},{:.3},{:.2}",end.et,end.trap,end.foul,race.frame().gear,s.overlap_steps,s.dual_peak_nm[0],s.dual_peak_nm[1],s.dual_damage[0],s.dual_damage[1],if cv{s.variator_min_seen}else{0.},if cv{s.variator_max_seen}else{0.},s.variator_peak_nm,s.variator_slip_rpm,s.variator_damage,s.variator_temperature);
 }
 }}
}
