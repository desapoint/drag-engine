use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels,powertrain_internals::Hardware,powertrain_ecu::{Tune,Calibration}};
fn main(){
    println!("profile,boost,et,foul,peak_rpm,oil_deficit,timing_wear,rod_wear,peak_coolant_c,peak_oil_c");
    let base=Hardware{enabled:true,valve_enabled:true,block_nm:1050.,rods_nm:1000.,rods_rpm:10000.,head_flow:1.25,head_rpm:9600.,cam_rpm:9500.,intake_enabled:true,..Hardware::LEGACY};
    let base=Hardware{cam_charge:[0.93,1.05,1.22],intake_charge:[0.95,1.02,1.15],intake_flow:1.30,..base};
    let with=|ids:[u32;5]|base.with_service(ids.map(|id|drag_engine::f_garage::RunningPart{id:id as u16,kind:Part::from_id(id).unwrap(),health:100}),true,true);
    let stock=with([115,119,123,127,131]);let pump=with([117,119,123,127,131]);let pan=with([115,121,123,127,131]);let cool=with([115,119,125,129,131]);let timing=with([115,119,123,127,133]);let all=with([117,121,125,129,133]);
    assert!(all.service.oil_supply(9500.,15.,1.,1.2,130.)>stock.service.oil_supply(9500.,15.,1.,1.2,130.));
    assert!(all.service.coolant_limit(2.)>stock.service.coolant_limit(2.));
    let mut results=Vec::new();
    for (name,hardware,b,limiter) in [("stock",stock,0.,6900),("all_stock_rpm",all,0.,6900),("high_stock",stock,15.,9500),("high_pump",pump,15.,9500),("high_pan",pan,15.,9500),("high_cooling",cool,15.,9500),("high_timing",timing,15.,9500),("high_all",all,15.,9500)]{
        let car=Calibration{enabled:true,tune:Tune{rpm:limiter,..Tune::STOCK}}.apply(CarSpec{internals:hardware,wheels:Wheels::FWD,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},fuel_pump:4.,fuel_injectors:4.,cooling:drag_engine::powertrain_thermal::Hardware{radiator:2.,oil:2.,charge:2.},heat:drag_engine::powertrain_thermal::State{coolant:105.,oil:125.,intake:45.},boost_psi:b,induction_kind:if b>0.{1}else{0},..campaign::apply(7,CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]})});
        let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
        let mut green=0;let mut peak=0f32;
        for tick in 0..12000{
            let f=r.frame();peak=peak.max(f.rpm);let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.94=>Action::Shift,_=>Action::None};
            let f=r.step_controlled(cmd,1.);
            if let Some(end)=f.result{
                let a=r.internal_state();println!("{name},{b},{:.3},{},{peak:.1},{:.3},{:.3},{:.3},{:.3},{:.3}",end.et,end.foul,a.oil_deficit,a.service_damage[4],a.damage[1],r.peak_temperatures().coolant,r.peak_temperatures().oil);
                assert_eq!(end.foul,0);results.push((end.et,a.oil_deficit,a.service_damage[4]));break
            }
            assert!(tick<11999);
        }
    }
    assert_eq!(results.len(),8);
    assert!(results[2].1>results[7].1);
    assert!(results[2].2>results[7].2);
}
