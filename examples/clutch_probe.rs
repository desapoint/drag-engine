use drag_engine::{race::{Race,Action,Phase,CarSpec},CARS,campaign,f_garage::{ClutchKind,RunningPartKind}};
fn main(){
 match std::env::args().nth(1).as_deref(){Some("--trace")=>{trace();return},Some("--flywheel")=>{flywheel();return},_=>{}}

 println!("package,nominal,health,boost,et,peak_slip_rpm,clutch_j,peak_temp,wear,trap,shifts");
 for package in [0,3,5,7]{for kind in [ClutchKind::Standard,ClutchKind::Reinforced,ClutchKind::Competition,ClutchKind::Drag]{for health in [1.,0.65,0.30]{for boost in [0.,7.]{
 let stock=CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]};
 let nominal=kind.capacity_nm();let car=CarSpec{clutch:kind.profile().hardware(health,22.,RunningPartKind::StockFlywheel.flywheel_inertia()),induction_kind:if boost>0.{1}else{0},boost_psi:boost,fuel_pump:1.85,fuel_injectors:1.85,..campaign::apply(package,stock)};
 let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
 let mut n=0;let mut green=0;let mut shifts=0;
 let end=loop{let f=r.frame();let a=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=20{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>f.shift_low+0.65*(f.shift_high-f.shift_low)=>Action::Shift,_=>Action::None};
 let f=r.step_controlled(a,1.);if f.event==4{shifts+=1;}n+=1;if let Some(s)=f.result{break s;}assert!(n<12000);};
 let c=r.clutch_state();println!("{package},{nominal},{health},{boost},{:.3},{:.0},{:.0},{:.1},{},{:.2},{shifts}",end.et,c.peak_rpm,c.energy_j,c.peak_temperature,c.wear(car.clutch),end.trap);
 }}}}
}

fn trace(){
 println!("setup,tick,time,gear,rpm,coupling_target_rpm,speed_mps,throttle,tire_slip,clutch_excess_rpm,clutch_temp,clutch_energy_j,clutch_overload_seconds,requested_nm,transmitted_nm,event");
 for (name,kind) in [("undersized",ClutchKind::Standard),("supported",ClutchKind::Competition)]{
 let stock=CarSpec{id:"probe",name:"probe",drive:0.51,redline:6900.,spread:0.82,grip:-0.035,shift_lag:0.06,..CARS[0]};
 let car=CarSpec{clutch:kind.profile().hardware(0.65,22.,RunningPartKind::StockFlywheel.flywheel_inertia()),induction_kind:1,boost_psi:7.,fuel_pump:1.85,fuel_injectors:1.85,..campaign::apply(5,stock)};
 let mut r=Race::new(7,car,50.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
 let mut green=0;let mut lift=0;let mut lifted=false;let mut n=0;
 loop{let f=r.frame();if f.phase==Phase::Racing&&f.elapsed>3.0&&!lifted{lift=90;lifted=true;}
 let throttle=if lift>0{lift-=1;0.15}else{1.};
 let a=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=20{Action::Launch}else{Action::None}},Phase::Racing if f.gear<5&&f.rpm>f.shift_low+0.65*(f.shift_high-f.shift_low)&&lift==0=>Action::Shift,_=>Action::None};
 let f=r.step_controlled(a,throttle);let c=r.clutch_state();n+=1;
 println!("{name},{},{:.4},{},{:.3},{:.3},{:.4},{throttle},{:.4},{:.3},{:.3},{:.3},{:.4},{:.3},{:.3},{}",f.tick,f.tick as f32/120.,f.gear,f.rpm,r.coupling_target_rpm(),f.speed,f.slip,c.excess_rpm,c.temperature,c.energy_j,c.overload_seconds,r.clutch_torque().0,r.clutch_torque().1,f.event);
 if f.result.is_some(){break}assert!(n<12000);
 }
 }
}

fn flywheel(){
 println!("kind,mass_kg,flywheel_inertia_kgm2,total_inertia_kgm2,rpm_after_50_ticks,rpm_after_20_lift_ticks");
 for kind in [RunningPartKind::StockFlywheel,RunningPartKind::LightFlywheel,RunningPartKind::HeavyFlywheel]{
 let car=CarSpec{clutch:ClutchKind::Standard.profile().hardware(1.,22.,kind.flywheel_inertia()),..CARS[0]};
 let mut r=Race::new(5,car,40.,1.);r.configure_launch(true,0);
 for _ in 0..50{r.step_controlled(Action::None,0.65);}
 let high=r.frame().rpm;for _ in 0..20{r.step_controlled(Action::None,0.);}
 println!("{},{:.1},{:.5},{:.5},{:.1},{:.1}",kind as u8,kind.flywheel_mass(),kind.flywheel_inertia(),car.clutch.inertia,high,r.frame().rpm);
 }
}
