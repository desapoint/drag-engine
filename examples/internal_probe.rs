use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels,powertrain_internals::Hardware};
fn main(){
    println!("package,profile,et,foul,block_damage,rod_damage,block_peak_load,rod_peak_load");
    let mut low_et=None;
    for pkg in [0,7] {
        for (name,block,rod,rpm) in [("stock",340.,300.,7400.),("forged",650.,610.,8500.),("drag",1050.,1000.,10000.),("worn_stock",340.,300.,7400.)] {
            let health=if name=="worn_stock"{0.3}else{1.};
            let internals=Hardware{enabled:true,block_nm:block,rods_nm:rod,rods_rpm:rpm,block_health:health,rods_health:health};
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
                    if pkg==0&&health==1.{assert_eq!(a.damage,[0.;2]);if let Some(et)=low_et{assert_eq!(et,end.et);}else{low_et=Some(end.et);}}
                    if pkg==7&&name=="stock"{assert!(a.damage[0]>25.&&a.damage[1]>25.);}
                    if pkg==7&&name=="worn_stock"{assert_eq!(end.foul,4);}
                    if name=="drag"{assert_eq!(a.damage,[0.;2]);assert_eq!(end.foul,0);}
                    break
                }
                assert!(tick<11999);
            }
        }
    }
}
