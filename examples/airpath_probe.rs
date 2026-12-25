use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels,powertrain_internals::Hardware,powertrain_ecu::{Tune,Calibration}};
fn main(){
    println!("profile,boost,et,foul,peak_rpm,inlet_wear,header_wear,line_wear,peak_intake_c");
    let base=Hardware{enabled:true,valve_enabled:true,block_nm:1050.,rods_nm:1000.,rods_rpm:10000.,head_flow:1.25,head_rpm:9600.,cam_rpm:9500.,intake_enabled:true,..Hardware::LEGACY};
    let base=Hardware{cam_charge:[0.93,1.05,1.22],intake_charge:[0.95,1.02,1.15],intake_flow:1.30,..base};
    let with=|ids:[u32;3]|base.with_airpath(ids.map(|id|drag_engine::f_garage::RunningPart{id:id as u16,kind:Part::from_id(id).unwrap(),health:100}),true,true);
    let stock=with([103,107,111]);let inlet=with([105,107,111]);let header=with([103,109,111]);let all=with([105,109,113]);let cold=with([104,108,112]);
    assert!(all.breathing(7400.)>stock.breathing(7400.));
    assert!(all.breathing(7400.)>inlet.breathing(7400.));
    assert!(cold.airpath.inlet_delta()<stock.airpath.inlet_delta());
    let mut results=Vec::new();
    for (name,hardware,b,limiter) in [("stock",stock,0.,9000),("inlet_only",inlet,0.,9000),("header_only",header,0.,9000),("all_drag",all,0.,9000),("stock_boost",stock,7.,9000),("cold_street_boost",cold,7.,9000),("all_drag_boost",all,7.,9000)]{
        let car=Calibration{enabled:true,tune:Tune{rpm:limiter,..Tune::STOCK}}.apply(CarSpec{internals:hardware,wheels:Wheels::FWD,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},fuel_pump:4.,fuel_injectors:4.,boost_psi:b,induction_kind:if b>0.{1}else{0},..campaign::apply(7,CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]})});
        let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
        let mut green=0;let mut peak=0f32;
        for tick in 0..12000{
            let f=r.frame();peak=peak.max(f.rpm);let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.94=>Action::Shift,_=>Action::None};
            let f=r.step_controlled(cmd,1.);
            if let Some(end)=f.result{
                let a=r.internal_state();println!("{name},{b},{:.3},{},{peak:.1},{:.3},{:.3},{:.3},{:.3}",end.et,end.foul,a.airpath_damage[0],a.airpath_damage[1],a.airpath_damage[2],r.peak_temperatures().intake);
                assert_eq!(end.foul,0);results.push(end.et);break
            }
            assert!(tick<11999);
        }
    }
    assert_eq!(results.len(),7);
    assert!((results[0]-results[3]).abs()>0.01);
    assert!((results[4]-results[6]).abs()>0.01);
}
