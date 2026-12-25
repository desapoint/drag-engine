use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels,powertrain_internals::Hardware,powertrain_ecu::{Tune,Calibration}};
fn main(){
    println!("profile,boost,et,foul,peak_rpm,manifold_wear,peak_pressure_load");
    let base=Hardware{enabled:true,valve_enabled:true,block_nm:1050.,rods_nm:1000.,rods_rpm:10000.,head_flow:1.25,head_rpm:9600.,cam_rpm:9500.,intake_enabled:true,..Hardware::LEGACY};
    let torque=Hardware{intake_charge:[1.07,1.025,0.94],intake_flow:1.04,intake_pressure:1.65,..base};
    let high=Hardware{cam_charge:[0.88,1.02,1.22],..base};
    let drag=Hardware{intake_charge:[0.91,1.015,1.10],intake_flow:1.30,intake_pressure:2.50,..high};
    let mut results=Vec::new();
    for (name,hardware,b,limiter) in [("NA_stock",base,0.,6900),("NA_torque",torque,0.,6900),("high_stock",high,7.,6900),("high_drag",drag,7.,6900),("high_rpm_stock",high,7.,9000),("high_rpm_drag",drag,7.,9000)]{
        let car=Calibration{enabled:true,tune:Tune{rpm:limiter,..Tune::STOCK}}.apply(CarSpec{internals:hardware,wheels:Wheels::FWD,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},fuel_pump:4.,fuel_injectors:4.,boost_psi:b,induction_kind:if b>0.{1}else{0},..campaign::apply(7,CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]})});
        let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
        let mut green=0;let mut peak=0f32;
        for tick in 0..12000{
            let f=r.frame();peak=peak.max(f.rpm);let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.94=>Action::Shift,_=>Action::None};
            let f=r.step_controlled(cmd,1.);
            if let Some(end)=f.result{
                let a=r.internal_state();println!("{name},{b},{:.3},{},{peak:.1},{:.3},{:.3}",end.et,end.foul,a.intake_damage,a.intake_peak);
                assert_eq!(end.foul,0);results.push((end.et,a.intake_damage));break
            }
            assert!(tick<11999);
        }
    }
    assert_eq!(results.len(),6);
    assert!(results[1].0<results[0].0);
    // Full-pass results need not follow the peak dyno ranking, due to launch and gearing.
    assert!((results[2].0-results[3].0).abs()>0.01);
    assert!((results[4].0-results[5].0).abs()>0.01);
}
