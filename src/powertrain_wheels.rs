//! Longitudinal two-wheel axle, clutch and chassis. SI units. Fixed-step
//! projected impulses with finite tire contact stiffness and a friction cap.
//! These are synthetic reference tire/chassis values, not OEM fit parameters.
pub const G:f32=9.81;
pub const AMBIENT:f32=22.;
pub const RPM_TO_RAD:f32=std::f32::consts::TAU/60.;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware{
    pub enabled:bool,pub fuel_l:f32,pub fuel_position:f32,pub parachute_cda:f32,pub mass_kg:f32,pub radius_m:f32,pub inertia_kgm2:f32,
    pub peak_mu:f32,pub peak_slip:f32,pub sliding_ratio:f32,
    pub front_weight:f32,pub wheelbase_m:f32,pub cg_height_m:f32,
    pub pitch_omega:f32,pub pitch_damping:f32,pub rebound_damping:f32,pub camber_deg:f32,
    pub rolling_coeff:f32,pub temperatures:[f32;2],pub wear_energy_j:f32,
}
impl Hardware{
    pub const LEGACY:Self=Self{enabled:false,fuel_l:-1.,fuel_position:0.2,parachute_cda:0.,mass_kg:1040.,radius_m:0.285,inertia_kgm2:0.95,peak_mu:1.45,peak_slip:0.105,sliding_ratio:0.77,front_weight:0.62,wheelbase_m:2.62,cg_height_m:0.48,pitch_omega:0.,pitch_damping:1.,rebound_damping:0.,camber_deg:0.,rolling_coeff:0.015,temperatures:[AMBIENT;2],wear_energy_j:100_000.};
    pub const FWD:Self=Self{enabled:true,..Self::LEGACY};
    pub fn finite(mut self)->Self{
        let f=|x:f32,d:f32,l:f32,h:f32|if x.is_finite(){x.clamp(l,h)}else{d};
        self.fuel_l=f(self.fuel_l,-1.,-1.,100.);self.fuel_position=f(self.fuel_position,0.2,0.,1.);self.parachute_cda=f(self.parachute_cda,0.,0.,12.);self.mass_kg=f(self.mass_kg,1040.,500.,3500.);self.radius_m=f(self.radius_m,0.285,0.15,0.65);self.inertia_kgm2=f(self.inertia_kgm2,0.95,0.2,5.);
        self.peak_mu=f(self.peak_mu,1.45,0.25,3.);self.peak_slip=f(self.peak_slip,0.105,0.035,0.30);self.sliding_ratio=f(self.sliding_ratio,0.77,0.3,1.);
        self.front_weight=f(self.front_weight,0.62,0.35,0.75);self.wheelbase_m=f(self.wheelbase_m,2.62,1.6,4.);self.cg_height_m=f(self.cg_height_m,0.48,0.2,0.9);
        self.pitch_omega=f(self.pitch_omega,0.,0.,20.);self.pitch_damping=f(self.pitch_damping,1.,0.4,2.);self.rebound_damping=f(self.rebound_damping,0.,0.,2.);self.camber_deg=f(self.camber_deg,0.,0.,6.);
        self.rolling_coeff=f(self.rolling_coeff,0.015,0.005,0.05);self.temperatures=self.temperatures.map(|t|f(t,AMBIENT,AMBIENT,260.));self.wear_energy_j=f(self.wear_energy_j,100000.,20000.,500000.);self
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Wheel{pub omega:f32,pub angle:f32,pub slip:f32,pub force_n:f32,pub torque_nm:f32,pub normal_n:f32,pub temperature:f32,pub peak_temperature:f32,pub energy_j:f32,pub peak_slip:f32}
impl Wheel{fn new(t:f32)->Self{Self{omega:0.,angle:0.,slip:0.,force_n:0.,torque_nm:0.,normal_n:0.,temperature:t,peak_temperature:t,energy_j:0.,peak_slip:0.}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct State{pub driven:[Wheel;2],pub rear_angle:f32,pub speed:f32,pub accel:f32,pub engine_omega:f32,pub clutch_nm:f32,pub clutch_work_j:f32,pub differential_transfer_nm:f32,pub differential_work_j:f32,pub peak_transfer_nm:f32,pub pitch_accel:f32,pub pitch_rate:f32,pub locked:bool}
impl State{
    pub fn new(h:Hardware,idle_rpm:f32)->Self{Self{driven:h.temperatures.map(Wheel::new),rear_angle:0.,speed:0.,accel:0.,engine_omega:idle_rpm*RPM_TO_RAD,clutch_nm:0.,clutch_work_j:0.,differential_transfer_nm:0.,differential_work_j:0.,peak_transfer_nm:0.,pitch_accel:0.,pitch_rate:0.,locked:false}}
    pub fn shaft_omega(self,ratio:f32)->f32{0.5*(self.driven[0].omega+self.driven[1].omega)*ratio}
    pub fn smoke(self,h:Hardware)->f32{self.driven.iter().map(|w|(((w.omega*h.radius_m-self.speed).abs()-0.8)/7.0).clamp(0.,1.)*((w.slip.abs()-h.peak_slip*0.85)/0.30).clamp(0.,1.)).fold(0.,f32::max)}
    pub fn wear(self,h:Hardware)->u8{(self.driven.iter().map(|w|w.energy_j).sum::<f32>()/(2.*h.wear_energy_j)).floor().clamp(0.,15.)as u8}
    /// One substep. Clutch, differential and tire impulses share the same
    /// wheel angular momenta; no scripted wheelspin or duplicated inertia.
    /// Clutch friction can reverse sign when wheels back-drive the engine.
    pub fn step(&mut self,h:Hardware,ratio:f32,efficiency:f32,bias:f32,preload:f32,
        engine_inertia:f32,engine_torque:f32,clutch_cap:f32,kinetic_ratio:f32,
        grip:[f32;2],dt:f32){
        self.step_with_lock(h,ratio,efficiency,bias,preload,false,engine_inertia,engine_torque,clutch_cap,kinetic_ratio,grip,dt)
    }
    pub fn step_with_lock(&mut self,h:Hardware,ratio:f32,efficiency:f32,bias:f32,preload:f32,locked:bool,
        engine_inertia:f32,engine_torque:f32,clutch_cap:f32,kinetic_ratio:f32,grip:[f32;2],dt:f32){
        self.locked=locked;let old_v=self.speed;let h=h.finite();let r=h.radius_m;
        let mass=h.mass_kg+2.*h.inertia_kgm2/(r*r); // passive rear wheels reflected into chassis
        let iw=h.inertia_kgm2;let ie=engine_inertia.max(0.08);
        let g=ratio.max(0.01);let eta=efficiency.clamp(0.5,1.);
        let transfer_accel=pitch_step(h,self.accel,&mut self.pitch_accel,&mut self.pitch_rate,dt);
        let front=(h.mass_kg*(G*h.front_weight-transfer_accel*h.cg_height_m/h.wheelbase_m)).clamp(h.mass_kg*G*0.08,h.mass_kg*G*0.95);
        let omega_before=[self.driven[0].omega,self.driven[1].omega];let shaft_before=self.shaft_omega(g);let engine_before=self.engine_omega;
        let slip_before=engine_before-shaft_before;
        // Constant viscous/aero fixture + rolling resistance; nonnegative speed
        // guard is a static stop, not a speed/gear cap.
        self.speed=(old_v-(h.rolling_coeff*G+0.12+0.00032*old_v*old_v)*dt).max(0.);
        self.engine_omega=(self.engine_omega+engine_torque*dt/ie).max(0.);
        let mut omega=omega_before;
        let mut clutch_impulse=0.;let mut diff_impulse=0.;let mut tire_imp=[0.;2];
        let cap=clutch_cap.max(0.)*dt*if slip_before.abs()>12.{kinetic_ratio.clamp(0.5,1.)}else{1.};
        let mut limits=[0.;2];let mut softness=[0.;2];
        for i in 0..2{
            let (limit,soft)=contact_limits(h,grip[i],front*0.5,self.driven[i].temperature,omega[i],old_v,dt);
            limits[i]=limit;softness[i]=soft;
        }
        // Sequential impulse projection. A shared clutch impulse is limited
        // once per substep, not once per iteration. All tire forces act on car.
        for _ in 0..7{
            let c=self.engine_omega-g*(omega[0]+omega[1])*0.5;
            let j=(clutch_impulse+c/(1./ie+eta*g*g/(2.*iw))).clamp(-cap,cap);
            let delta=j-clutch_impulse;clutch_impulse=j;
            self.engine_omega-=delta/ie;let half=delta*eta*g*0.5/iw;omega[0]+=half;omega[1]+=half;
            // Differential transfers from the faster side only. Bounded
            // bias ratio and separate preload (in output Nm); no torque is
            // created and differential friction dissipates relative motion.
            let drive=(clutch_impulse*eta*g).abs();
            let bound=drive*0.5*(bias-1.).max(0.)/(bias+1.).max(2.)+preload.max(0.)*dt*0.5;
            let diff=if locked{diff_impulse+(omega[0]-omega[1])/(2./iw)}else{(diff_impulse+(omega[0]-omega[1])/(2./iw+0.03)).clamp(-bound,bound)};
            let dj=diff-diff_impulse;diff_impulse=diff;
            omega[0]-=dj/iw;omega[1]+=dj/iw;
            for i in 0..2{
                let relative=omega[i]*r-self.speed;
                let j=(tire_imp[i]+(relative-softness[i]*tire_imp[i])/(r*r/iw+1./mass+softness[i])).clamp(-limits[i],limits[i]);
                let dj=j-tire_imp[i];tire_imp[i]=j;
                omega[i]-=dj*r/iw;self.speed+=dj/mass;
            }
        }
        // The final tire solve can leave the solid axle with a tiny relative
        // velocity. Project it onto the exact gear constraint, conserving angular momentum.
        if locked{let dj=(omega[0]-omega[1])*(iw*0.5);diff_impulse+=dj;omega[0]-=dj/iw;omega[1]+=dj/iw;}
        // Guards at standstill only; straight-line forward-only player model.
        self.speed=self.speed.max(0.);self.engine_omega=self.engine_omega.max(0.);
        self.accel=0.72*self.accel+0.28*(self.speed-old_v)/dt;
        let shaft_after=g*(omega[0]+omega[1])*0.5;
        self.clutch_nm=clutch_impulse/dt;self.differential_transfer_nm=diff_impulse/dt;
        self.clutch_work_j=(clutch_impulse*((slip_before+(self.engine_omega-shaft_after))*0.5)).max(0.);
        self.differential_work_j=if locked{0.}else{(diff_impulse*((omega_before[0]-omega_before[1]+omega[0]-omega[1])*0.5)).max(0.)};
        self.peak_transfer_nm=self.peak_transfer_nm.max(self.differential_transfer_nm.abs());
        for i in 0..2{
            let wheel=&mut self.driven[i];wheel.omega=omega[i];
            wheel.angle=(wheel.angle+(omega_before[i]+wheel.omega)*0.5*dt).rem_euclid(std::f32::consts::TAU);
            wheel.slip=slip_ratio(wheel.omega*r,self.speed);wheel.peak_slip=wheel.peak_slip.max(wheel.slip.abs());
            wheel.force_n=tire_imp[i]/dt;wheel.torque_nm=(clutch_impulse*eta*g*0.5+if i==0{-diff_impulse}else{diff_impulse})/dt;
            wheel.normal_n=front*0.5;
            let slip_speed=((omega_before[i]+wheel.omega)*0.5*r-(old_v+self.speed)*0.5).abs();
            let work=(tire_imp[i]*slip_speed).abs();wheel.energy_j+=work;
            wheel.temperature=(cool(wheel.temperature,dt)+work/4200.).min(260.);wheel.peak_temperature=wheel.peak_temperature.max(wheel.temperature);
        }
        self.rear_angle=(self.rear_angle+(old_v+self.speed)*0.5/r*dt).rem_euclid(std::f32::consts::TAU);
    }
}
/// Shared longitudinal contact model for acceleration and braking.
/// Road-specific multipliers are supplied by the caller, never copied
/// from the strip to a different pavement without a surface adjustment.
fn contact_limits(h:Hardware,grip:f32,normal:f32,temperature:f32,omega:f32,speed:f32,dt:f32)->(f32,f32){
    let k=slip_ratio(omega*h.radius_m,speed);
    let beyond=((k.abs()-h.peak_slip)/0.30).max(0.);
    let slide=h.sliding_ratio+(1.-h.sliding_ratio)/(1.+beyond*beyond);
    let thermal=(1.-0.30*((temperature-95.)/120.).clamp(0.,1.)).max(0.5);
    let camber_contact=(1.-0.018*h.camber_deg.powi(2)).max(0.5);
    let peak=h.peak_mu*grip.clamp(0.,2.5)*thermal*normal*camber_contact;
    let kvel=peak/(h.peak_slip*speed.abs().max(1.5));
    (peak*slide*dt,1./(dt*kvel.max(1.)))
}
/// Four independent rolling contacts for the post-finish vehicle. At the
/// beam the driveline is released (clutch open); no brake torque can change
/// an already committed timing slip. Wheel order FL, FR, RL, RR.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct BrakingState {
    pub wheels:[Wheel;4],pub speed:f32,pub accel:f32,
    pub pitch_accel:f32,pub pitch_rate:f32,pub locked_front:bool,pub rotor_work:[f32;4],pub lock_seconds:[f32;4],pub max_brake_slip:[f32;4],
}
impl BrakingState {
    pub fn from_pass(h:Hardware,pass:State,speed:f32,rear_temperatures:[f32;2])->Self {
        let h=h.finite();let speed=if speed.is_finite(){speed.clamp(0.,150.)}else{0.};
        let mut wheels=[pass.driven[0],pass.driven[1],Wheel::new(rear_temperatures[0]),Wheel::new(rear_temperatures[1])];
        // Reset runoff-only work counters. Angular state and temperature are continuous.
        for i in 0..4{
            if i>=2{wheels[i].omega=speed/h.radius_m;wheels[i].angle=pass.rear_angle;}
            wheels[i].energy_j=0.;wheels[i].peak_slip=0.;wheels[i].torque_nm=0.;
        }
        Self{wheels,speed,accel:pass.accel,pitch_accel:pass.pitch_accel,pitch_rate:pass.pitch_rate,locked_front:pass.locked,rotor_work:[0.;4],lock_seconds:[0.;4],max_brake_slip:[0.;4]}
    }
    pub fn wheel_smoke(&self,h:Hardware,i:usize)->f32{
        let w=self.wheels[i];if self.speed<0.6{return 0.}
        (((self.speed-w.omega*h.radius_m)-0.8)/7.0).clamp(0.,1.)*((-w.slip-h.peak_slip*0.85)/0.30).clamp(0.,1.)
    }
    /// Brake torque is a bounded, dissipative wheel impulse. The contact
    /// force uses the same stiffness/sliding law as the driven axle; load
    /// moves from rear to front during deceleration. No ideal-grip speed cap.
    pub fn step(&mut self,h:Hardware,grip:[f32;4],torque:[f32;4],resistance:f32,dt:f32){
        let h=h.finite();let old_v=self.speed;let r=h.radius_m;let mass=h.mass_kg;let iw=h.inertia_kgm2;
        let old=self.wheels.map(|w|w.omega);
        let transfer_accel=pitch_step(h,self.accel,&mut self.pitch_accel,&mut self.pitch_rate,dt);
        let front=(mass*(G*h.front_weight-transfer_accel*h.cg_height_m/h.wheelbase_m)).clamp(mass*G*0.08,mass*G*0.95);
        let rear=mass*G-front;let normals=[front*0.5,front*0.5,rear*0.5,rear*0.5];
        self.speed=(self.speed-resistance.max(0.)*dt).max(0.);
        let mut omega=old;let mut brake=[0.;4];let mut tire=[0.;4];let mut limits=[0.;4];let mut soft=[0.;4];
        for i in 0..4{(limits[i],soft[i])=contact_limits(h,grip[i],normals[i],self.wheels[i].temperature,omega[i],old_v,dt);}
        for _ in 0..5 {
            for i in 0..4{
                let j=(brake[i]+omega[i]*iw).clamp(0.,torque[i].max(0.)*dt);
                omega[i]-=(j-brake[i])/iw;brake[i]=j;
                let relative=omega[i]*r-self.speed;
                let j=(tire[i]+(relative-soft[i]*tire[i])/(r*r/iw+1./mass+soft[i])).clamp(-limits[i],limits[i]);
                let dj=j-tire[i];tire[i]=j;omega[i]-=dj*r/iw;self.speed+=dj/mass;
            }
            if self.locked_front{let mean=(omega[0]+omega[1])*0.5;omega[0]=mean;omega[1]=mean;}
        }
        self.speed=self.speed.max(0.);
        // No reversal at the stationary contact, no artificial distance snap.
        for i in 0..4{omega[i]=omega[i].max(0.);}
        if self.speed<0.02&&omega.iter().all(|&w|w*r<0.035){self.speed=0.;omega=[0.;4];}
        self.accel=0.72*self.accel+0.28*(self.speed-old_v)/dt;
        for i in 0..4{
            let w=&mut self.wheels[i];let mid=(old[i]+omega[i])*0.5;
            w.omega=omega[i];w.angle+=mid*dt;w.slip=slip_ratio(w.omega*r,self.speed);
            w.normal_n=normals[i];w.force_n=tire[i]/dt;w.torque_nm=-brake[i]/dt;
            let work=(tire[i]*(mid*r-(old_v+self.speed)*0.5)).abs();
            w.energy_j+=work;w.temperature=(cool(w.temperature,dt)+work/4200.).min(260.);w.peak_temperature=w.peak_temperature.max(w.temperature);
            self.rotor_work[i]+=(brake[i]*mid).max(0.);
            if self.speed>1.5{self.max_brake_slip[i]=self.max_brake_slip[i].max(-w.slip);if w.slip< -0.85{self.lock_seconds[i]+=dt;}}
        }
    }
}
/// Lumped sprung pitch response; static transfer is unchanged at steady acceleration.
fn pitch_step(h:Hardware,target:f32,value:&mut f32,rate:&mut f32,dt:f32)->f32{
    if h.pitch_omega==0.{*value=target;*rate=0.;return target}
    let damping=if h.rebound_damping>0.&&*rate<0.{h.rebound_damping}else{h.pitch_damping};
    *rate+=(h.pitch_omega.powi(2)*(target-*value)-2.*damping*h.pitch_omega* *rate)*dt;
    *value+=*rate*dt;*value
}
pub fn slip_ratio(surface:f32,speed:f32)->f32{(surface-speed)/speed.abs().max(1.5)}
pub fn cool(t:f32,seconds:f32)->f32{AMBIENT+(t-AMBIENT)*(-seconds.max(0.)/180.).exp()}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn brake_lock_is_a_real_contact_condition_not_a_speed_cap(){
    let h=Hardware::FWD;let mut drive=State::new(h,4000.);drive.speed=30.;for w in &mut drive.driven{w.omega=30./h.radius_m;}
    let mut brakes=BrakingState::from_pass(h,drive,30.,[22.;2]);
    let energy=|s:BrakingState|0.5*h.mass_kg*s.speed*s.speed+0.5*h.inertia_kgm2*s.wheels.iter().map(|w|w.omega*w.omega).sum::<f32>();
    let before=energy(brakes);
    for _ in 0..240{brakes.step(h,[0.12,1.,1.,1.],[2500.,450.,200.,200.],0.1,1./480.);}
    assert!(brakes.lock_seconds[0]>0.&&brakes.max_brake_slip[0]>0.85);
    assert!(brakes.wheels[0].omega<brakes.wheels[1].omega);
    assert!(brakes.wheels[0].energy_j>0.&&brakes.wheels[0].temperature>22.);
    assert!(brakes.wheels[0].normal_n>h.mass_kg*G*h.front_weight/2.);
    assert!(energy(brakes)<before);
 }
 #[test]fn contact_and_differential_conserve_torque_and_response(){
    let h=Hardware::FWD;let run=|bias|{let mut s=State::new(h,4000.);for _ in 0..2400{s.step(h,10.,0.95,bias,0.,0.27,220.,250.,0.86,[0.25,1.1],1./480.);}s};
    let a=run(1.);let b=run(3.);
    assert!((a.driven[0].torque_nm-a.driven[1].torque_nm).abs()<0.001);
    assert!((b.driven[0].torque_nm+b.driven[1].torque_nm-b.clutch_nm*9.5).abs()<0.01);
    assert!(a.driven[0].omega>a.driven[1].omega);assert!(b.speed>a.speed);
    assert!(b.peak_transfer_nm>0.);
 }
 #[test]fn passive_system_dissipates_energy_no_free_torque(){
    let h=Hardware::FWD;let mut s=State::new(h,4000.);s.speed=25.;s.driven[0].omega=100.;s.driven[1].omega=75.;
    let energy=|s:State|0.5*(h.mass_kg+2.*h.inertia_kgm2/h.radius_m.powi(2))*s.speed.powi(2)+0.5*h.inertia_kgm2*(s.driven[0].omega.powi(2)+s.driven[1].omega.powi(2))+0.5*0.27*s.engine_omega.powi(2);
    let before=energy(s);for _ in 0..480{s.step(h,6.,0.93,3.,140.,0.27,0.,300.,0.86,[0.8,1.1],1./480.);}
    assert!(energy(s)<before);assert!(s.speed.is_finite()&&s.engine_omega.is_finite());
 }
 #[test]fn equal_grip_no_bias_and_load_transfer(){
    let h=Hardware::FWD;let mut s=State::new(h,3500.);
    for _ in 0..960{s.step(h,10.,0.95,3.,0.,0.27,180.,300.,0.86,[1.,1.],1./480.);}
    assert!((s.driven[0].omega-s.driven[1].omega).abs()<0.01);
    assert!(s.driven[0].normal_n<h.mass_kg*G*h.front_weight/2.);
    assert!(s.speed>0.&&s.driven[0].energy_j>0.&&s.driven[0].temperature>AMBIENT);
 }
}

#[cfg(test)]
mod suspension_tests{
    use super::*;
    #[test]fn dynamic_transfer_converges_to_static_without_free_normal_force(){
        let h=Hardware{pitch_omega:7.,pitch_damping:0.9,..Hardware::FWD};
        let(mut value,mut rate)=(0.,0.);
        let first=pitch_step(h,8.,&mut value,&mut rate,1./480.);
        assert!(first>0.&&first<0.1);
        for _ in 0..2400{pitch_step(h,8.,&mut value,&mut rate,1./480.);}
        assert!((value-8.).abs()<0.001);
        let mut drive=State::new(h,3500.);
        for _ in 0..480{drive.step(h,10.,0.95,1.,0.,0.27,220.,260.,0.85,[1.;2],1./480.);}
        let mut brakes=BrakingState::from_pass(h,drive,drive.speed,[22.;2]);
        assert_eq!(brakes.pitch_accel,drive.pitch_accel);
        brakes.step(h,[1.;4],[300.;4],0.1,1./480.);
        assert!((brakes.wheels.iter().map(|w|w.normal_n).sum::<f32>()-h.mass_kg*G).abs()<0.01);
    }
    #[test]fn camber_is_a_contact_penalty_not_power(){
        let h=Hardware::FWD;
        let (straight,_)=contact_limits(h,1.,2600.,22.,10.,2.,1./480.);
        let (tilted,_)=contact_limits(Hardware{camber_deg:3.,..h},1.,2600.,22.,10.,2.,1./480.);
        assert!(tilted<straight&&tilted>0.);
    }
}

#[cfg(test)]mod locked_axle_tests{
 use super::*;
 #[test]fn adjusted_coupling_changes_split_grip_not_engine_torque(){
  let h=Hardware::FWD;
  let run=|preset|{let (bias,preload)=crate::f_garage::RunningPartKind::AdjustableDifferential.differential_coupling(preset);let mut state=State::new(h,4000.);for _ in 0..2400{state.step(h,10.,0.95,bias,preload,0.27,220.,250.,0.86,[0.25,1.1],1./480.);}state};
  let road=run(0);let sport=run(1);let drag=run(2);
  assert!(sport.speed>road.speed&&drag.speed>sport.speed);
  assert!(drag.peak_transfer_nm>sport.peak_transfer_nm&&sport.peak_transfer_nm>road.peak_transfer_nm);
 }
 #[test]fn solid_axle_enforces_equal_omega_and_transfers_not_creates_torque(){
  let h=Hardware::FWD;let mut locked=State::new(h,4000.);let mut open=locked;
  for _ in 0..2400{
   locked.step_with_lock(h,10.,0.95,8.,0.,true,0.27,220.,250.,0.86,[0.25,1.1],1./480.);
   open.step(h,10.,0.95,1.,0.,0.27,220.,250.,0.86,[0.25,1.1],1./480.);
   assert!((locked.driven[0].omega-locked.driven[1].omega).abs()<0.001);
   assert!((locked.driven[0].torque_nm+locked.driven[1].torque_nm-locked.clutch_nm*9.5).abs()<0.1);
  }
  assert_eq!(locked.differential_work_j,0.);assert!(locked.speed>open.speed);assert!(locked.peak_transfer_nm>0.);
  let mut braking=BrakingState::from_pass(h,locked,locked.speed,[22.;2]);
  for _ in 0..120{braking.step(h,[0.25,1.1,1.,1.],[1500.,500.,300.,300.],0.2,1./480.);assert!((braking.wheels[0].omega-braking.wheels[1].omega).abs()<0.001);}
  assert!(braking.speed<locked.speed);
 }
}


#[cfg(test)]mod adjustable_pitch_tests{
 use super::*;
 #[test]fn separate_compression_and_rebound_change_directional_response(){
   let base=Hardware{pitch_omega:8.,pitch_damping:0.8,rebound_damping:0.8,..Hardware::FWD};
   let unequal=Hardware{pitch_damping:1.25,rebound_damping:0.45,..base};
   let(mut a,mut ar,mut b,mut br)=(0.,0.,0.,0.);
   for _ in 0..80{pitch_step(base,8.,&mut a,&mut ar,1./480.);pitch_step(unequal,8.,&mut b,&mut br,1./480.);}
   assert!(a>b);
   // Same initial negative pitch velocity: softer rebound dissipates less.
   let(mut c,mut cr,mut d,mut dr)=(3.,-5.,3.,-5.);
   pitch_step(base,0.,&mut c,&mut cr,1./480.);pitch_step(unequal,0.,&mut d,&mut dr,1./480.);
   assert!(dr<cr);
 }
}
