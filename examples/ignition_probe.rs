use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels,powertrain_internals::Hardware,powertrain_ecu::{Tune,Calibration}};
fn main(){
    println!("profile,boost,et,foul,peak_rpm,ignition_wear,peak_demand");
    let base=Hardware{enabled:true,valve_enabled:true,block_nm:1050.,rods_nm:1000.,rods_rpm:10000.,head_flow:1.25,head_rpm:9600.,cam_rpm:9500.,ignition_enabled:true,..Hardware::LEGACY};
    let sport=Hardware{ignition_pressure:1.65,ignition_rpm:8500.,..base};
    let drag=Hardware{ignition_pressure:2.25,ignition_rpm:10500.,..base};
    let mut results=Vec::new();
    for (name,hardware,b,limiter) in [("NA_stock",base,0.,6900),("NA_sport",sport,0.,6900),("boost_stock",base,7.,6900),("boost_sport",sport,7.,6900),("high_rpm_stock",base,7.,9000),("high_rpm_drag",drag,7.,9000)]{
        let car=Calibration{enabled:true,tune:Tune{rpm:limiter,..Tune::STOCK}}.apply(CarSpec{internals:hardware,wheels:Wheels::FWD,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},fuel_pump:2.5,fuel_injectors:2.5,boost_psi:b,induction_kind:if b>0.{1}else{0},..campaign::apply(7,CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]})});
        let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
        let mut green=0;let mut peak=0f32;
        for tick in 0..12000{
            let f=r.frame();peak=peak.max(f.rpm);let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.94=>Action::Shift,_=>Action::None};
            let f=r.step_controlled(cmd,1.);
            if let Some(end)=f.result{
                let a=r.internal_state();println!("{name},{b},{:.3},{},{peak:.1},{:.3},{:.3}",end.et,end.foul,a.ignition_damage,a.ignition_peak);
                assert_eq!(end.foul,0);results.push((end.et,a.ignition_damage));break
            }
            assert!(tick<11999);
        }
    }
    assert_eq!(results.len(),6);
    assert_eq!(results[0],results[1],"adequately supported NA gains no additional output");
    assert!(results[2].0>results[3].0&&results[2].1>results[3].1);
    assert!(results[4].0>results[5].0&&results[4].1>results[5].1);
}
