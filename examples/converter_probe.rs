//! Actual automatic-transmission passes on the RWD engineering fixture.
use drag_engine::{driveline::RWD_AUTOMATIC,powertrain_transmission::{Converter,Controller,TcuTune},race::{CarSpec,Race,Phase,Action}};
fn main(){
 println!("seed,converter,tcu,assisted,et,trap,foul,gear,peak_pump_nm,peak_turbine_nm,peak_ratio,max_slip_rpm,peak_temp,converter_damage,internal_damage,gear_damage");
 for seed in [7,45,91]{for (name,part,tune) in [
 ("stock",Converter::STOCK,TcuTune::Stock),("street",Converter::STREET,TcuTune::Street),("drag",Converter::DRAG,TcuTune::Drag),("stock-worn",Converter{health:0.05,..Converter::STOCK},TcuTune::Stock),("stock-critically-worn",Converter{health:0.005,..Converter::STOCK},TcuTune::Stock),("drag-reinforced",Converter::DRAG,TcuTune::Drag)]{
 let base=RWD_AUTOMATIC.engineering_car();let mut transmission=base.gears.transmission.set_converter(part).unwrap();transmission.controller=Controller::PROGRAMMABLE;transmission=transmission.tune(tune).unwrap();if name=="drag-reinforced"{transmission=drag_engine::powertrain_transmission::Part::AutomaticClutchesDrag.apply(transmission,RWD_AUTOMATIC).unwrap();}
 let c=CarSpec{gears:drag_engine::powertrain_gears::Hardware{transmission,..base.gears},..base};
 for assisted in [false,true]{
 let mut race=Race::new(seed,c,50.,1.);race.configure_launch(true,0);race.configure_strict_launch_motion(true);race.configure_traction_feedback();race.configure_shift_assist(assisted);
 let mut green=0;let mut n=0;
 let end=loop{let f=race.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if !assisted&&f.gear<5&&f.rpm>c.redline*0.858=>Action::Shift,_=>Action::None};
 let f=race.step_controlled(cmd,1.);n+=1;if let Some(e)=f.result{break e}assert!(n<12000);};
 let st=race.transmission_state();println!("{seed},{name},{tune:?},{assisted},{:.3},{:.3},{},{},{:.1},{:.1},{:.3},{:.1},{:.2},{:.3},{:.3},{:.3}",end.et,end.trap,end.foul,race.frame().gear,st.peak_pump_nm,st.peak_turbine_nm,st.peak_ratio,st.max_slip_rpm,st.peak_temp,st.converter_damage,st.internal_damage,race.gear_state().gear_damage);
 }
 }}
}
