//! Deterministic straight-line runoff in SI units. Temperatures are normalized
//! gameplay indices; speeds, metres and times are real units, not OEM estimates.
pub const DT: f32=1./120.;
pub const SAMPLE_EVERY:u32=4;
pub const BOARD:f32=198.;
pub const fn pavement(tier:u32)->f32 {if tier<=1{400.}else if tier==2{600.}else{800.}}
#[derive(Clone,Copy,Default,Debug,PartialEq)]
pub struct Thermal { pub rotor:f32, pub fluid:f32 }
impl Thermal {
    pub fn cool(&mut self,factor:f32) {self.rotor*=factor;self.fluid*=factor.sqrt();}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware {
    pub grip:f32,pub health:f32,pub fluid_health:f32,pub bite:f32,pub fade:f32,pub cooling:f32,
    pub wear:u8,
}
#[derive(Clone,Copy,Default,Debug,PartialEq)]
pub struct Sample {pub x:f32,pub v:f32,pub angles:[f32;4],pub slip:[f32;4],pub omega:[f32;4],pub pressure:f32,pub rotor:f32,pub fluid:f32,pub smoke:[f32;4],pub rpm:f32,pub chute:f32}
#[derive(Clone,Default,Debug,PartialEq)]
pub struct Runoff {
    pub samples:Vec<Sample>,pub paved:f32,pub thermal:Thermal,pub entry:f32,pub wear:u8,
    pub tires:u8,pub chassis:u8,pub hot:bool,pub boil:bool,pub missed:bool,
    pub axle_thermal:Option<[Thermal;2]>,pub component_wear:[f32;6],
    pub physical:bool,pub tire_temperatures:[f32;4],pub rotor_work:[f32;4],pub max_brake_slip:[f32;4],pub lock_seconds:[f32;4],pub tire_work_j:f32,pub slip_wear_points:f32,pub peak_rotor:f32,pub seconds:f32,
}
#[derive(Clone,Copy)]
struct Car {x:f32,v:f32,b:f32,time:f32,thermal:Thermal,entry:f32, peak:f32,boil:bool,work:f32,heat_dose:f32}
#[derive(Clone,Copy)]
struct Plan {coast:f32,service:f32,grip:f32,hardware:f32,paved:f32,fade:f32,cooling:f32,boil_at:f32}
impl Car {
    fn new(v:f32,thermal:Thermal)->Self {Self{x:0.,v,b:0.,time:0.,thermal,entry:0.,peak:thermal.rotor,boil:false,work:0.,heat_dose:0.}}
    fn step(&mut self,p:Plan) {
        let mut left=DT;
        while self.v>0. && left>1e-7 {
            let gravel=self.x>=p.paved;
            let boil=((self.thermal.fluid-p.boil_at)/0.4).clamp(0.,0.7);
            self.boil |= boil>0.03;
            let fade=1.-p.fade*((self.thermal.rotor-0.32)/0.67).clamp(0.,1.);
            let grip=if gravel{p.grip*0.52}else{p.grip};
            let limit=grip.min(p.hardware*fade*(1.-boil));
            let demand=if self.time<p.coast{0.}else{p.service.min(limit).min((10.4*self.v).sqrt())};
            self.b=(self.b+(demand-self.b).clamp(-5.2*left,3.8*left)).min(limit);
            let resistance=if gravel{3.15+0.021*self.v}else{0.075};
            let decel=resistance+0.00045*self.v*self.v+self.b;
            let mut used=left.min(self.v/decel);
            let mut hit=false;
            if !gravel && (self.v-0.5*decel*used)*used>=p.paved-self.x {
                let remaining=p.paved-self.x;
                used=2.*remaining/(self.v+(self.v*self.v-2.*decel*remaining).max(0.).sqrt());
                hit=true;
            }
            let next=(self.v-decel*used).max(0.);
            let distance=(self.v+next)*0.5*used;
            self.work+=self.b*distance;
            self.thermal.rotor=(self.thermal.rotor+self.b*distance/2050.-
                used*self.thermal.rotor*(0.06+self.v*0.0013)*p.cooling).max(0.);
            self.thermal.fluid=(self.thermal.fluid+used*(0.18*(self.thermal.rotor-self.thermal.fluid)-0.024*self.thermal.fluid*p.cooling)).max(0.);
            self.peak=self.peak.max(self.thermal.rotor);
            self.heat_dose+=used*(self.thermal.rotor-0.58).max(0.);
            self.x+=distance;
            if hit{self.x=p.paved;self.entry=next;}
            self.time+=used;
            left-=used;
            self.v=next;
            if !hit && self.v<1e-5 {self.v=0.;}
        }
    }
}
fn plan(car:Car,h:Hardware,paved:f32)->Plan{
    let mut p=Plan{coast:0.,service:0.,grip:9.81*h.grip*0.86,
        hardware:8.5*(0.21+0.79*h.health.clamp(0.,1.))*h.bite,paved,fade:h.fade,cooling:h.cooling,
        boil_at:0.52+0.20*h.fluid_health.clamp(0.,1.)};
    let max=p.grip.min(p.hardware);
    let comfort=max.min(5.3);
    let distance=|coast,service| {
        let mut trial=car;
        // Open pavement while choosing the board target. The actual run below
        // uses the real length, not a target that magically catches the car.
        for _ in 0..14400 {if trial.v==0.{break;}trial.step(Plan{coast,service,paved:f32::INFINITY,..p});}
        trial.x
    };
    let search=|mut lo:f32,mut hi:f32,keep_low:&dyn Fn(f32)->bool| {
        for _ in 0..13 {let mid=(lo+hi)*0.5;if keep_low(mid){lo=mid;}else{hi=mid;}}
        (lo+hi)*0.5
    };
    if distance(0.,comfort)>BOARD {
        p.service=if distance(0.,max)>BOARD{max}else{search(comfort,max,&|x|distance(0.,x)>BOARD)};
    } else {
        p.service=comfort;p.coast=search(0.,18.,&|t|distance(t,comfort)<BOARD);
    }
    p
}
pub fn simulate(v:f32, thermal:Thermal,h:Hardware,paved:f32)->Runoff{
    let mut car=Car::new(v,thermal);
    if !(v>0.){return Runoff{samples:vec![Sample::default()],paved,thermal,..Runoff::default()};}
    let p=plan(car,h,paved);
    let mut samples=vec![Sample{x:0.,v,..Sample::default()}];
    for i in 1..=14400 {
        car.step(p);
        if i%SAMPLE_EVERY==0 || car.v==0.{samples.push(Sample{x:car.x,v:car.v,..Sample::default()});}
        if car.v==0.{break;}
    }
    let entry_energy=0.5*car.entry*car.entry; // J/kg, no assumed vehicle mass
    let tires=(entry_energy/23.).round().min(100.) as u8;
    let chassis=((entry_energy-35.).max(0.)/29.).round().min(100.) as u8;
    let wear=((car.work/(0.5*45.*45.))*f32::from(h.wear)+car.heat_dose*2.0).round().min(100.) as u8;
    Runoff{samples,paved,thermal:car.thermal,entry:car.entry,wear,tires,chassis,
        hot:car.peak>=0.49,boil:car.boil,missed:car.x>BOARD+5.,seconds:car.time,peak_rotor:car.peak,..Runoff::default()}
}


/// Interpolate actual physics samples for presentation; unwrapped wheel
/// angles avoid the wrong direction when crossing a full rotation.
impl Runoff{
    pub fn at(&self,tick:u32)->Sample{
        let n=self.samples.len();if n==0{return Sample::default()}
        let i=(tick/SAMPLE_EVERY) as usize;let a=self.samples[i.min(n-1)];let b=self.samples[(i+1).min(n-1)];
        let f=(tick%SAMPLE_EVERY)as f32/SAMPLE_EVERY as f32;
        let l=|a:f32,b:f32|a+(b-a)*f;
        Sample{x:l(a.x,b.x),v:l(a.v,b.v),angles:std::array::from_fn(|i|l(a.angles[i],b.angles[i])),
            slip:std::array::from_fn(|i|l(a.slip[i],b.slip[i])),omega:std::array::from_fn(|i|l(a.omega[i],b.omega[i])),
            pressure:l(a.pressure,b.pressure),rotor:l(a.rotor,b.rotor),fluid:l(a.fluid,b.fluid),smoke:std::array::from_fn(|i|l(a.smoke[i],b.smoke[i])),rpm:l(a.rpm,b.rpm),chute:l(a.chute,b.chute)}
    }
}

/// Real four-contact shutdown. The old scalar planner is used only to
/// choose a comfortable initial coast; it cannot alter the physical stop.
/// Actual brake/road work, load transfer, lock and heat are integrated.
#[derive(Clone,Copy)]
pub struct CoastEngine{pub inertia:f32,pub idle_rpm:f32,pub redline:f32}
impl Default for CoastEngine{fn default()->Self{Self{inertia:0.27,idle_rpm:828.,redline:6900.}}}
pub fn simulate_physical(v:f32,thermal:Thermal,h:Hardware,paved:f32,
    wheels:crate::powertrain_wheels::Hardware,pass:crate::powertrain_wheels::State,
    rear_temperatures:[f32;2],asymmetry:f32)->Runoff{
    simulate_coupled(v,thermal,h,paved,wheels,pass,rear_temperatures,asymmetry,CoastEngine::default())
}
pub fn simulate_coupled(v:f32,thermal:Thermal,h:Hardware,paved:f32,
    wheels:crate::powertrain_wheels::Hardware,pass:crate::powertrain_wheels::State,
    rear_temperatures:[f32;2],asymmetry:f32,engine:CoastEngine)->Runoff{
    simulate_axles(v,thermal,h,paved,wheels,pass,rear_temperatures,asymmetry,engine,None)
}
/// The independent assemblies use the same four-wheel solver and retain
/// distinct axle heat and wear. None preserves the previous package path.
pub fn simulate_axles(v:f32,mut thermal:Thermal,h:Hardware,paved:f32,
    wheels:crate::powertrain_wheels::Hardware,pass:crate::powertrain_wheels::State,
    rear_temperatures:[f32;2],asymmetry:f32,engine:CoastEngine,
    split:Option<([crate::brake_parts::Axle;2],[Thermal;2])>)->Runoff{
    let mut axle_t=split.map_or([thermal;2],|(_,t)|t);
    let mut component_wear=[0.;6];
    use crate::powertrain_wheels::{BrakingState,RPM_TO_RAD};
    let wheels=wheels.finite();
    let mut state=BrakingState::from_pass(wheels,pass,v,rear_temperatures);
    let mut rpm=(pass.engine_omega/RPM_TO_RAD).max(engine.idle_rpm);
    let spin_down=|rpm:f32,dt:f32|{
        let drag=(5.+20.*(rpm/engine.redline.max(1000.)).clamp(0.,1.))*((rpm-engine.idle_rpm)/250.).clamp(0.05,1.);
        (rpm-drag*dt/(engine.inertia.max(0.08)*RPM_TO_RAD)).max(engine.idle_rpm)
    };
    let mut x=0.;let mut time=0.;let mut pressure=0.;let mut entry=0.;let mut peak=thermal.rotor;
    let mut boil=false;let mut heat_dose=0.;let mut started=false;let mut modulation=[1.;4];
    let p=if v>0.{plan(Car::new(v,thermal),h,paved)}else{Plan{coast:0.,service:0.,grip:0.,hardware:0.,paved,fade:h.fade,cooling:h.cooling,boil_at:0.72}};
    let sample=|x:f32,s:&BrakingState,pressure:f32,t:Thermal,rpm:f32,time:f32|Sample{x,v:s.speed,angles:s.wheels.map(|w|w.angle),
        slip:s.wheels.map(|w|w.slip),omega:s.wheels.map(|w|w.omega),pressure,rotor:t.rotor,fluid:t.fluid,
        smoke:std::array::from_fn(|i|s.wheel_smoke(wheels,i)),rpm,chute:if wheels.parachute_cda>0.{crate::chassis::parachute_fraction(time,s.speed)}else{0.}};
    let mut samples=vec![sample(x,&state,pressure,thermal,rpm,time)];let mut crossed=false;
    let mass=wheels.mass_kg;let radius=wheels.radius_m;let dt=DT/4.;
    for tick in 1..=14400{
        if state.speed==0.{break;}
        for _ in 0..4 {
            let v=state.speed;let gravel=x>=paved;
            let resistance=(if gravel{3.15+0.021*v+0.00045*v*v}else{0.075+0.00045*v*v})+crate::chassis::parachute_force(wheels.parachute_cda,v,crate::chassis::parachute_fraction(time,v))/mass;
            let boiling=((thermal.fluid-p.boil_at)/0.4).clamp(0.,0.7);boil|=boiling>0.03;
            let fade=1.-p.fade*((thermal.rotor-0.32)/0.67).clamp(0.,1.);
            let axle_cap=split.map(|(parts,_)|std::array::from_fn::<_,2,_>(|i|{
                let b=((axle_t[i].fluid-p.boil_at)/0.4).clamp(0.,0.7);boil|=b>0.03;
                parts[i].capacity(axle_t[i].rotor,b)
            }));
            let capacity=axle_cap.map_or(p.hardware*fade*(1.-boiling),|c|c[0].max(c[1]));
            // The controller is limited by real hydraulic capacity, jerk and
            // measured slip. It aims at the board but can overshoot naturally.
            let remaining=BOARD-x;
            let required=(v*v/(2.*remaining.max(0.10))-resistance).max(0.);
            if time>=p.coast||required>p.service.max(0.1){started=true;}
            let demanded=if !started{0.}else if remaining<=0.{capacity}else{
                let ramp=(required-pressure).max(0.)/3.8;
                let effective=(remaining-v*ramp*0.5).max(0.10);
                (v*v/(2.*effective)-resistance).max(0.).min(capacity)
            };
            // If already beyond the board, taper naturally as velocity falls.
            let demanded=if remaining<=0.{demanded.min((10.4*v).sqrt())}else{demanded};
            pressure=(pressure+(demanded-pressure).clamp(-5.2*dt,3.8*dt)).clamp(0.,capacity.max(0.));
            for i in 0..4{
                let slip=-state.wheels[i].slip;
                // Automated pedal/slip regulator, not an assumed ideal ABS.
                let change=if slip>wheels.peak_slip*1.45{-9.5}else if slip<wheels.peak_slip*0.85{3.5}else{0.};
                modulation[i]=(modulation[i]+change*dt).clamp(0.08,1.);
            }
            // Fixed 70/30 braking bias (synthetic FWD base vehicle).
            let total=pressure*mass*radius;
            let torque=std::array::from_fn(|i|{
                let limited=axle_cap.map_or(total,|c|pressure.min(c[i/2])*mass*radius);
                limited*if i<2{0.35}else{0.15}*modulation[i]
            });
            let mu=h.grip*0.86/wheels.peak_mu*if gravel{0.52}else{1.};
            let a=asymmetry.clamp(0.,0.25);
            let grip=[mu*(1.-a),mu*(1.+a),mu*(1.-a),mu*(1.+a)];
            let before_corners=state.rotor_work;let before=state.rotor_work.iter().sum::<f32>();
            state.step(wheels,grip,torque,resistance,dt);
            // Clutch opened after the beam. Engine inertia and motoring drag
            // return it to idle; no invented engine braking on the wheels.
            rpm=spin_down(rpm,dt);
            let work=(state.rotor_work.iter().sum::<f32>()-before).max(0.);
            let next=state.speed;let distance=(v+next)*0.5*dt;
            if !crossed&&x<paved&&x+distance>=paved{
                let f=((paved-x)/distance.max(0.0001)).clamp(0.,1.);entry=v+(next-v)*f;crossed=true;
            }
            x+=distance;time+=dt;
            if let Some((parts,_))=split{
                for a in 0..2{
                    let k=a*2;let j=(state.rotor_work[k]+state.rotor_work[k+1]-before_corners[k]-before_corners[k+1]).max(0.);
                    let part=parts[a];let t=&mut axle_t[a];
                    // Front and rear thermal masses scale with the original
                    // brake bias, but energy is measured at each wheel.
                    let bias=if a==0{0.70}else{0.30};
                    t.rotor=(t.rotor+j/(mass*2050.*bias*part.heat_capacity)-dt*t.rotor*(0.06+next*0.0013)*part.cooling).max(0.);
                    t.fluid=(t.fluid+dt*(0.18*(t.rotor-t.fluid)-0.024*t.fluid*part.cooling)).max(0.);
                    let work_ratio=j/(mass*0.5*45.*45.*0.70);
                    let heat=dt*(t.rotor-0.58).max(0.);
                    component_wear[a*3]+=work_ratio*part.pad_wear+heat*1.5;
                    component_wear[a*3+1]+=work_ratio*part.rotor_wear+heat*0.35;
                    component_wear[a*3+2]+=work_ratio*0.06+heat*0.10;
                }
                thermal=Thermal{rotor:axle_t[0].rotor.max(axle_t[1].rotor),fluid:axle_t[0].fluid.max(axle_t[1].fluid)};
            }else{
            thermal.rotor=(thermal.rotor+work/(mass*2050.)-dt*thermal.rotor*(0.06+next*0.0013)*p.cooling).max(0.);
            thermal.fluid=(thermal.fluid+dt*(0.18*(thermal.rotor-thermal.fluid)-0.024*thermal.fluid*p.cooling)).max(0.);
            }
            peak=peak.max(thermal.rotor);heat_dose+=dt*(thermal.rotor-0.58).max(0.);
            if next==0.{break;}
        }
        if tick%SAMPLE_EVERY==0||state.speed==0.{samples.push(sample(x,&state,pressure,thermal,rpm,time));}
        if state.speed==0.{break;}
    }
    // Receipt opens immediately at the stop. Continue sampling only the
    // free engine's audible idle settling, without extending physical
    // stopping distance, heat state, or calendar/service time.
    if v>0.&&state.speed==0.{
        for _ in 0..450{
            if rpm<=engine.idle_rpm{break;}
            for _ in 0..SAMPLE_EVERY*4{rpm=spin_down(rpm,dt);}
            samples.push(sample(x,&state,0.,thermal,rpm,time));
        }
    }
    let entry_energy=0.5*entry*entry;
    let tire_work_j=state.wheels.iter().map(|w|w.energy_j).sum::<f32>();
    let slip_wear_points=(tire_work_j/(4.*wheels.wear_energy_j)).clamp(0.,15.);
    let slip_wear=slip_wear_points.floor()as u8;
    let tires=((entry_energy/23.).round().min(100.)as u8).saturating_add(slip_wear).min(100);
    let chassis=((entry_energy-35.).max(0.)/29.).round().min(100.)as u8;
    let work=state.rotor_work.iter().sum::<f32>()/mass;
    let wear=(work/(0.5*45.*45.)*f32::from(h.wear)+heat_dose*2.0).round().min(100.)as u8;
    Runoff{samples,paved,thermal,entry,wear,tires,chassis,hot:peak>=0.49,boil,missed:x>BOARD+5.,
        axle_thermal:split.map(|_|axle_t),component_wear,physical:true,tire_temperatures:state.wheels.map(|w|w.temperature),rotor_work:state.rotor_work,
        max_brake_slip:state.max_brake_slip,lock_seconds:state.lock_seconds,tire_work_j,slip_wear_points,peak_rotor:peak,seconds:time}
}

#[cfg(test)]
mod tests {
    use super::*;
    fn standard()->Hardware{Hardware{grip:0.88,health:1.,fluid_health:1.,bite:1.,fade:0.60,cooling:1.,wear:3}}
    fn actual(v:f32,h:Hardware,t:Thermal,p:f32)->Runoff{
        let w=crate::powertrain_wheels::Hardware::FWD;
        let mut drive=crate::powertrain_wheels::State::new(w,4000.);
        drive.speed=v;for tire in &mut drive.driven{tire.omega=v/w.radius_m;}
        simulate_physical(v,t,h,p,w,drive,[22.;2],0.06)
    }
    #[test]
    fn four_contact_board_target_and_risk_are_physical(){
        let cold=actual(43.,standard(),Thermal::default(),400.);
        assert!((cold.samples.last().unwrap().x-BOARD).abs()<1.);
        assert!(cold.physical&&cold.samples.last().unwrap().v==0.&&cold.seconds>0.);
        assert!(cold.rotor_work.iter().all(|w|*w>0.));
        assert!(cold.rotor_work[0]+cold.rotor_work[1]>cold.rotor_work[2]+cold.rotor_work[3]);
        assert!(cold.tire_work_j>0.&&cold.tire_temperatures.iter().any(|&t|t>22.));
        let weak=Hardware{health:0.4,fluid_health:0.4,..standard()};
        let short=actual(80.,weak,Thermal::default(),400.);
        let long=actual(80.,weak,Thermal::default(),800.);
        assert!(short.missed&&short.entry>0.&&short.tires>0&&short.chassis>0);
        assert_eq!(long.entry,0.);assert_eq!(long.chassis,0);
        assert_eq!(short,actual(80.,weak,Thermal::default(),400.));
        assert!(short.samples.windows(2).all(|a|a[0].x<=a[1].x&&a[1].v<=a[0].v+0.005));
    }
    #[test]
    fn real_brake_work_fade_and_thermal_history(){
        let h=Hardware{health:0.75,fluid_health:0.35,..standard()};
        let cold=actual(58.,h,Thermal::default(),400.);
        let hot=actual(58.,h,Thermal{rotor:0.92,fluid:0.94},400.);
        assert!(hot.hot&&hot.boil);
        assert!(hot.samples.last().unwrap().x>cold.samples.last().unwrap().x);
        assert!(hot.entry>0.&&cold.entry==0.);
        assert!(hot.wear>cold.wear);
        let zero=actual(0.,h,hot.thermal,400.);
        assert_eq!(zero.thermal,hot.thermal);assert_eq!(zero.wear,0);
    }
    #[test]
    fn board_is_not_a_wall_and_arrestor_is_energy_dependent() {
        let cool=Thermal::default();
        let healthy=simulate(43.,cool,standard(),pavement(1));
        assert!((healthy.samples.last().unwrap().x-BOARD).abs()<0.7);
        assert_eq!((healthy.entry,healthy.tires,healthy.chassis),(0.,0,0));
        let weaker=Hardware{health:0.6,..standard()};
        let missed=simulate(58.,cool,weaker,pavement(1));
        assert!(missed.missed && missed.samples.last().unwrap().x<400.);
        assert_eq!((missed.entry,missed.tires,missed.chassis),(0.,0,0));
        let low=simulate(80.,cool,weaker,pavement(1));
        let high=simulate(90.,cool,weaker,pavement(1));
        assert!(low.entry>0.&&high.entry>low.entry);
        assert!(high.tires>low.tires&&high.chassis>low.chassis);
        let end=high.samples.last().unwrap();
        assert!(end.x>400.&&end.v==0.);
        for pair in high.samples.windows(2) {
            assert!(pair[0].x<=pair[1].x&&pair[0].v>=pair[1].v);
            assert!(pair[1].x-pair[0].x<=pair[0].v/30.+0.001);
        }
        let long=simulate(75.,cool,weaker,pavement(2));
        assert_eq!(long.entry,0.);
    }
    #[test]
    fn hot_weak_fluid_softens_brakes_and_energy_wears_them() {
        let h=Hardware{health:0.75,fluid_health:0.35,..standard()};
        let cold=simulate(61.,Thermal::default(),h,400.);
        let hot=simulate(61.,Thermal{rotor:0.92,fluid:0.94},h,400.);
        assert!(hot.hot&&hot.boil);
        assert!(hot.samples.last().unwrap().x>cold.samples.last().unwrap().x);
        assert!(hot.wear>cold.wear);
        assert_eq!(hot,simulate(61.,Thermal{rotor:0.92,fluid:0.94},h,400.));
        let zero=simulate(0.,hot.thermal,h,400.);
        assert_eq!((zero.wear,zero.tires,zero.chassis),(0,0,0));
        assert_eq!(zero.thermal,hot.thermal);
    }
}
