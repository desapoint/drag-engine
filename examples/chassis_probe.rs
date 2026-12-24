use drag_engine::{CARS,campaign,race::{Race,Action,Phase,CarSpec},f_garage::{ClutchKind,RunningPartKind as Part},powertrain_gears::Hardware as Gears,powertrain_wheels::Hardware as Wheels};
fn main(){
    println!("suspension,rims,package,mass_kg,inertia_kgm2,camber_deg,et,trap,front_peak_slip,front_min_load_n");
    for pkg in [0,7]{
        for (susp,rims) in [(Part::StockSuspension,Part::StockRims),(Part::StockSuspension,Part::ForgedRims),(Part::StockSuspension,Part::SteelRims),(Part::StreetCoilovers,Part::StockRims),(Part::DragCoilovers,Part::StockRims),(Part::DragCoilovers,Part::ForgedRims)]{
            let (mass,i)=rims.rim_profile();let (pitch_omega,pitch_damping,cg_height_m,camber_deg)=susp.suspension_profile();
            let wheels=Wheels{mass_kg:1040.+4.*(mass-7.5),inertia_kgm2:0.95+(i-0.31),pitch_omega,pitch_damping,cg_height_m,camber_deg,..Wheels::FWD};
            let stock=CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]};
            let car=CarSpec{wheels,clutch:ClutchKind::Drag.profile().hardware(1.,22.,Part::StockFlywheel.flywheel_inertia()),gears:Gears{bias:3.,gearbox_nm:1800.,axle_nm:10000.,..Gears::REFERENCE},..campaign::apply(pkg,stock)};
            let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
            let(mut green,mut min)=(0,10000_f32);
            for tick in 0..12000{
                let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>car.redline*0.858=>Action::Shift,_=>Action::None};
                let f=r.step_controlled(cmd,1.);let w=r.wheel_state();
                if f.phase==Phase::Racing{min=min.min(w.driven[0].normal_n+w.driven[1].normal_n);}
                if let Some(end)=f.result{assert_eq!(end.foul,0);println!("{susp:?},{rims:?},{pkg},{:.1},{:.3},{:.2},{:.3},{:.3},{:.3},{:.1}",wheels.mass_kg,wheels.inertia_kgm2,wheels.camber_deg,end.et,end.trap,w.driven[0].peak_slip.max(w.driven[1].peak_slip),min);break}
                assert!(tick<11999);
            }
        }
    }
}
