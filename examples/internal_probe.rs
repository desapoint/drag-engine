use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels,powertrain_internals::Hardware};
fn main(){
    if std::env::args().any(|a|a=="valvetrain"){valvetrain_probe();return}
    if std::env::args().any(|a|a=="crank"){crank_probe();return}
    println!("package,profile,et,foul,block_damage,rod_damage,block_peak_load,rod_peak_load");
    let mut low_et=None;
    for pkg in [0,7] {
        for (name,block,rod,rpm) in [("stock",340.,300.,7400.),("forged",650.,610.,8500.),("drag",1050.,1000.,10000.),("worn_stock",340.,300.,7400.)] {
            let health=if name=="worn_stock"{0.3}else{1.};
            let internals=Hardware{enabled:true,block_nm:block,rods_nm:rod,rods_rpm:rpm,block_health:health,rods_health:health,..Hardware::LEGACY};
            let stock=CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]};
            let car=CarSpec{internals,wheels:Wheels::FWD,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},..campaign::apply(pkg,stock)};
            let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
            let mut green=0;
            for tick in 0..12000{
                let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.858=>Action::Shift,_=>Action::None};
                let f=r.step_controlled(cmd,1.);
                if let Some(end)=f.result{
                    let a=r.internal_state();
                    println!("{pkg},{name},{:.3},{},{:.3},{:.3},{:.3},{:.3}",end.et,end.foul,a.damage[0],a.damage[1],a.peak_load[0],a.peak_load[1]);
                    if pkg==0&&health==1.{assert_eq!(a.damage,[0.;5]);if let Some(et)=low_et{assert_eq!(et,end.et);}else{low_et=Some(end.et);}}
                    if pkg==7&&name=="stock"{assert!(a.damage[0]>25.&&a.damage[1]>25.);}
                    if pkg==7&&name=="worn_stock"{assert_eq!(end.foul,4);}
                    if name=="drag"{assert_eq!(a.damage,[0.;5]);assert_eq!(end.foul,0);}
                    break
                }
                assert!(tick<11999);
            }
        }
    }
}

fn crank_probe(){
    println!("package,profile,et,foul,crank_damage,crank_peak_load,rod_damage,stroke,inertia");
    for pkg in [0,7]{
        let mut et=None;
        for (name,nm,stroke,inertia) in [("stock",420.,1.,0.10),("forged",850.,1.,0.11),("light",1050.,1.,0.08),("stroker",900.,1.15,0.125)]{
            let internals=Hardware{enabled:true,crank_enabled:true,crank_nm:nm,stroke_ratio:stroke,crank_inertia:inertia,block_nm:1050.,rods_nm:1000.,rods_rpm:9500.,..Hardware::LEGACY};
            let stock=CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]};
            let car=CarSpec{internals,wheels:Wheels::FWD,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()+internals.inertia_delta()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},fuel_pump:1.85,fuel_injectors:1.85,..campaign::apply(pkg,stock)};
            let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
            let mut green=0;
            for tick in 0..12000{
                let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.858=>Action::Shift,_=>Action::None};
                let f=r.step_controlled(cmd,1.);
                if let Some(end)=f.result{
                    let a=r.internal_state();println!("{pkg},{name},{:.3},{},{:.3},{:.3},{:.3},{:.3},{:.3}",end.et,end.foul,a.damage[2],a.peak_load[2],a.damage[1],stroke,car.clutch.inertia);
                    if name=="stock"{et=Some(end.et);}
                    if name=="forged"||name=="light"{assert_eq!(a.damage[2],0.);if pkg==0{assert!((end.et-et.unwrap()).abs()<0.1);}}
                    if name=="stroker"{assert_eq!(a.damage[2],0.);}
                    break
                }
                assert!(tick<11999);
            }
        }
    }
}

fn valvetrain_probe(){
    println!("profile,ecu_limit,charge2500,charge6900,et,foul,head_damage,cam_damage,head_peak,cam_peak");
    let stock=Hardware{enabled:true,valve_enabled:true,block_nm:1050.,rods_nm:1000.,rods_rpm:10000.,..Hardware::LEGACY};
    let hi=Hardware{cam_charge:[0.88,1.02,1.22],cam_rpm:9500.,..stock};
    for redline in [6900.,9000.]{
        for (name,internals) in [("stock",stock),("torque",Hardware{cam_charge:[1.10,1.03,0.91],..stock}),("street",Hardware{head_flow:1.12,head_rpm:8250.,cam_charge:[0.98,1.06,1.12],cam_rpm:8250.,..stock}),("cam_only",hi),("matched",Hardware{head_flow:1.25,head_rpm:9600.,..hi})]{
            // Synthetic limiter fixture for physical validation, not a purchasable tune.
            let base=CarSpec{id:"probe",name:"probe",drive:0.51,redline,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]};
            let car=CarSpec{internals,redline,wheels:Wheels::FWD,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},fuel_pump:2.5,fuel_injectors:2.5,..campaign::apply(7,base)};
            let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
            let mut green=0;
            for tick in 0..12000{
                let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.94=>Action::Shift,_=>Action::None};
                let f=r.step_controlled(cmd,1.);
                if let Some(end)=f.result{
                    let a=r.internal_state();
                    println!("{name},{redline},{:.3},{:.3},{:.3},{},{:.3},{:.3},{:.3},{:.3}",internals.breathing(2500.),internals.breathing(6900.),end.et,end.foul,a.damage[3],a.damage[4],a.peak_load[3],a.peak_load[4]);
                    if redline==6900.{assert_eq!(a.damage[3..],[0.;2]);}
                    if name=="matched"{assert_eq!(a.damage[3..],[0.;2]);assert_eq!(end.foul,0);}
                    break
                }
                assert!(tick<11999);
            }
        }
    }
}
