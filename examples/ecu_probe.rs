use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels,powertrain_internals::Hardware,powertrain_ecu::{Tune,Calibration}};
fn main(){
    println!("profile,limiter,et,foul,peak_rpm,rod_wear,head_wear,cam_wear,block_wear");
    let stock=Hardware{enabled:true,valve_enabled:true,block_nm:1050.,rods_nm:1000.,..Hardware::LEGACY};
    let matched=Hardware{rods_rpm:10000.,head_flow:1.25,head_rpm:9600.,cam_charge:[0.88,1.02,1.22],cam_rpm:9500.,..stock};
    for (name,hardware,tune) in [
        ("stock",stock,Tune::STOCK),("stock_overrev",stock,Tune{rpm:9000,..Tune::STOCK}),
        ("matched_stock",matched,Tune::STOCK),("matched_safe",matched,Tune{rpm:9000,..Tune::STOCK}),
        ("matched_risky",matched,Tune{rpm:9000,spark:3,fuel:-3,..Tune::STOCK})]{
        let base=CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]};
        let car=Calibration{enabled:true,tune}.apply(CarSpec{internals:hardware,wheels:Wheels::FWD,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},fuel_pump:2.5,fuel_injectors:2.5,..campaign::apply(7,base)});
        let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
        let mut green=0;let mut peak=0f32;
        for tick in 0..12000{
            let f=r.frame();peak=peak.max(f.rpm);let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.94=>Action::Shift,_=>Action::None};
            let f=r.step_controlled(cmd,1.);
            if let Some(end)=f.result{
                let a=r.internal_state();println!("{name},{},{:.3},{},{peak:.1},{:.3},{:.3},{:.3},{:.3}",tune.rpm,end.et,end.foul,a.damage[1],a.damage[3],a.damage[4],a.damage[0]);
                if name=="stock_overrev"{assert!(a.damage[3]>0.&&a.damage[4]>0.);}
                if name=="matched_safe"{assert_eq!(a.damage,[0.;5]);assert_eq!(end.foul,0);}
                if name=="matched_risky"{assert!(a.damage[0]>0.);}
                assert!(peak<=car.redline+300.);break
            }
            assert!(tick<11999);
        }
    }
}
