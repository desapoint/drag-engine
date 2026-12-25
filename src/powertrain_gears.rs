//! Lumped gear mesh and axle differential. Synthetic, not OEM ratings.
//! A meshing gear cannot slip continuously: overload accumulates fatigue,
//! not engine flare. The legacy drag envelope already includes reference losses.
/// An exact six- or seven-speed transaxle can have different final-drive reductions
/// on its two output shafts. Only the effective axle ratios must descend;
/// the individual internal ratios need not (e.g. Forte gears 5 and 6).
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Gearset7 { pub internal:[f32;7],pub final_drive:[f32;7] }
impl Gearset7 {
    pub fn axle_ratio(self,gear:usize)->Option<f32>{
        let i=gear.checked_sub(1)?;
        let q=*self.internal.get(i)? * *self.final_drive.get(i)?;
        (q.is_finite()&&q>0.).then_some(q)
    }
    pub fn valid(self)->bool {
        self.valid_for_count(7)
    }
    pub fn valid_for_count(self,count:usize)->bool{
        if !matches!(count,6|7){return false}
        self.internal[..count].iter().all(|&v|v.is_finite()&&(0.2..=6.).contains(&v))
            &&self.final_drive[..count].iter().all(|&v|v.is_finite()&&(2.0..=6.).contains(&v))
            &&self.internal[count..].iter().all(|&v|v==0.)
            &&self.final_drive[count..].iter().all(|&v|v==0.)
            &&(1..count).all(|g|self.axle_ratio(g).unwrap()>self.axle_ratio(g+1).unwrap())
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hardware {
    pub gear_scale:[f32;6],pub final_scale:f32,pub exact_gearset:Option<Gearset7>,
    pub gearbox_nm:f32,pub axle_nm:f32,pub mesh_eff:f32,pub axle_eff:f32,
    pub bias:f32,pub preload_nm:f32,pub locked:bool,pub gearbox_health:f32,pub axle_health:f32,
    pub gearbox_temp:f32,pub axle_temp:f32,
    pub shaft_nm:f32,pub shaft_health:f32,
    pub center:crate::driveline::TransferCase,pub rear:crate::driveline::RearAxle,
    pub transmission:crate::powertrain_transmission::Hardware,pub prop:crate::driveline::PropShaft,
}
impl Hardware {
    pub const REFERENCE:Self=Self{gear_scale:[1.;6],final_scale:1.,exact_gearset:None,gearbox_nm:1e6,axle_nm:1e6,mesh_eff:0.96,axle_eff:0.97,bias:1.,preload_nm:0.,locked:false,gearbox_health:1.,axle_health:1.,gearbox_temp:22.,axle_temp:22.,shaft_nm:1e6,shaft_health:1.,center:crate::driveline::TransferCase::NONE,rear:crate::driveline::RearAxle::REFERENCE,transmission:crate::powertrain_transmission::Hardware::LEGACY_MANUAL,prop:crate::driveline::PropShaft::NONE};
    pub fn multiplier(self,gear:usize)->f32{self.gear_scale[gear.saturating_sub(1).min(5)]*self.final_scale}
    pub fn gearbox_capacity(self)->f32{self.gearbox_nm*(0.65+0.35*self.gearbox_health.clamp(0.,1.))}
    pub fn axle_capacity(self)->f32{self.axle_nm*(0.65+0.35*self.axle_health.clamp(0.,1.))}
    pub fn shaft_capacity(self)->f32{self.shaft_nm*(0.65+0.35*self.shaft_health.clamp(0.,1.))}
    pub fn relative_efficiency(self)->f32{self.mesh_eff*self.axle_eff/(0.96*0.97)}
    pub fn total_efficiency(self,layout:crate::driveline::DriveLayout)->f32{let two=self.mesh_eff*self.axle_eff;if layout==crate::driveline::DriveLayout::AllWheel{two*self.center.efficiency}else{two}}
    pub fn finite(mut self)->Self{
        let f=|x:f32,d:f32,l:f32,h:f32|if x.is_finite(){x.clamp(l,h)}else{d};
        self.gear_scale=self.gear_scale.map(|x|f(x,1.,0.7,1.35));self.final_scale=f(self.final_scale,1.,0.7,1.3);
        self.gearbox_nm=f(self.gearbox_nm,1e6,50.,1e6);self.axle_nm=f(self.axle_nm,1e6,50.,1e6);
        self.mesh_eff=f(self.mesh_eff,0.96,0.7,1.);self.axle_eff=f(self.axle_eff,0.97,0.7,1.);
        self.bias=f(self.bias,1.,1.,8.);self.preload_nm=f(self.preload_nm,0.,0.,500.);self.gearbox_health=f(self.gearbox_health,1.,0.,1.);self.axle_health=f(self.axle_health,1.,0.,1.);
        self.shaft_nm=f(self.shaft_nm,1e6,50.,1e6);self.shaft_health=f(self.shaft_health,1.,0.,1.);
        self.gearbox_temp=f(self.gearbox_temp,22.,22.,300.);self.axle_temp=f(self.axle_temp,22.,22.,300.);self.center=self.center.finite();self.rear=self.rear.finite();self.transmission=self.transmission.finite();
        let exact_count=self.transmission.forward_gears;
        let family=self.transmission.family;
        let exact_supported=matches!((family,exact_count),(crate::driveline::GearboxFamily::DualClutch,7)|(crate::driveline::GearboxFamily::Manual,6)|(crate::driveline::GearboxFamily::ConverterAutomatic,6));
        if !exact_supported||!self.exact_gearset.is_some_and(|s|s.valid_for_count(exact_count)){self.exact_gearset=None;self.transmission.forward_gears=self.transmission.forward_gears.min(6);}
        self.prop=self.prop.finite();self
    }
}
/// Maximum torque for two contacts, limited by the bias ratio. Equal surfaces
/// are equal regardless of differential.
pub fn axle_contact(demand:f32,left_cap:f32,right_cap:f32,bias:f32)->(f32,f32){axle_contact_with_preload(demand,left_cap,right_cap,bias,0.)}
pub fn axle_contact_with_preload(demand:f32,left_cap:f32,right_cap:f32,bias:f32,preload:f32)->(f32,f32){
    let lo=left_cap.min(right_cap).max(0.);let hi=left_cap.max(right_cap).max(0.);
    let max=lo+hi.min(lo*bias.max(1.)+preload.max(0.));
    let total=demand.max(0.).min(max);
    let low=((total-preload.max(0.))/(1.+bias.max(1.))).max(total-hi).min(lo).max(0.);
    // Prefer equal split until one contact reaches its limit.
    let low=(total*0.5).min(lo).max(low);
    let high=(total-low).min(hi);
    if left_cap<=right_cap{(low,high)}else{(high,low)}
}
/// A solid spool has no torque-bias ratio: each tire can use its own contact capacity.
pub fn axle_contact_locked(demand:f32,left_cap:f32,right_cap:f32)->(f32,f32){
    let left=left_cap.max(0.);let right=right_cap.max(0.);let total=demand.max(0.).min(left+right);
    let l=(total*0.5).min(left).max(total-right);(l,total-l)
}
pub fn cool(t:f32,seconds:f32)->f32{22.+(t-22.).max(0.)*(-seconds.max(0.)/420.).exp()}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct State{pub prop_active:bool,pub prop_damage:f32,pub prop_peak_nm:f32,pub prop_overload_s:f32,pub multi_axle:bool,pub rear_temp:f32,pub center_temp:f32,pub rear_damage:f32,pub center_damage:f32,pub rear_shaft_damage:f32,pub rear_peak_nm:f32,pub center_peak_nm:f32,pub rear_shaft_peak_nm:[f32;2],pub rear_overload_s:f32,pub center_overload_s:f32,pub gearbox_temp:f32,pub axle_temp:f32,pub peak_gearbox:f32,pub peak_axle:f32,pub peak_input_nm:f32,pub peak_axle_nm:f32,pub gear_damage:f32,pub axle_damage:f32,pub gear_overload_s:f32,pub axle_overload_s:f32,pub shaft_damage:f32,pub shaft_peak_nm:[f32;2],pub shaft_overload_s:f32}
impl State{
    pub fn new(h:Hardware)->Self{Self{prop_active:false,prop_damage:0.,prop_peak_nm:0.,prop_overload_s:0.,multi_axle:false,rear_temp:h.rear.temperature,center_temp:h.center.temperature,rear_damage:0.,center_damage:0.,rear_shaft_damage:0.,rear_peak_nm:0.,center_peak_nm:0.,rear_shaft_peak_nm:[0.;2],rear_overload_s:0.,center_overload_s:0.,gearbox_temp:h.gearbox_temp,axle_temp:h.axle_temp,peak_gearbox:h.gearbox_temp,peak_axle:h.axle_temp,peak_input_nm:0.,peak_axle_nm:0.,gear_damage:0.,axle_damage:0.,gear_overload_s:0.,axle_overload_s:0.,shaft_damage:0.,shaft_peak_nm:[0.;2],shaft_overload_s:0.}}
    /// Gearbox sees clutch output; differential ring gear sees multiplied
    /// transfer. Input power loss is split between mesh and differential.
    pub fn step(&mut self,h:Hardware,input_nm:f32,rpm:f32,reduction:f32,dt:f32){
        let torque=input_nm.max(0.);let axle=torque*reduction*h.mesh_eff;
        let input_w=torque*rpm.max(0.)*std::f32::consts::TAU/60.;
        self.gearbox_temp=(cool(self.gearbox_temp,dt)+input_w*(1.-h.mesh_eff)*dt/14000.).min(300.);
        self.axle_temp=(cool(self.axle_temp,dt)+input_w*h.mesh_eff*(1.-h.axle_eff)*dt/9500.).min(300.);
        self.peak_gearbox=self.peak_gearbox.max(self.gearbox_temp);self.peak_axle=self.peak_axle.max(self.axle_temp);
        self.peak_input_nm=self.peak_input_nm.max(torque);self.peak_axle_nm=self.peak_axle_nm.max(axle);
        let g=(torque/h.gearbox_capacity()-1.).max(0.);let a=(axle/h.axle_capacity()-1.).max(0.);
        if g>0.{self.gear_overload_s+=dt;}if a>0.{self.axle_overload_s+=dt;}
        // Nonlinear cumulative stress, not fake friction slippage.
        self.gear_damage+=dt*(1.5*g+3.*g*g+((self.gearbox_temp-125.)/30.).max(0.));
        self.axle_damage+=dt*(0.12*(axle/h.axle_capacity()).powi(2)+1.5*a+3.*a*a+((self.axle_temp-125.)/30.).max(0.));
    }
    /// RWD/AWD loading is taken from solved wheel-side torque, with actual
    /// independent ring/shaft capacities and center input before final drives.
    pub fn step_topology(&mut self,h:Hardware,wheels:crate::powertrain_wheels::State,input_nm:f32,shaft_rpm:f32,reduction:f32,dt:f32){
        use crate::driveline::DriveLayout;
        if wheels.layout==DriveLayout::Front&&!wheels.used_four_contacts{
            self.step(h,input_nm.abs(),shaft_rpm,reduction,dt);
            self.shaft_step(h,wheels.driven.map(|w|w.torque_nm),dt);
            self.axle_temp=(self.axle_temp+wheels.differential_work_j/9500.).min(300.);
            self.peak_axle=self.peak_axle.max(self.axle_temp);
            return
        }
        let all=wheels.layout==DriveLayout::AllWheel;self.multi_axle=all;
        let torque=input_nm.abs();let input_w=torque*shaft_rpm.max(0.)*std::f32::consts::TAU/60.;
        let front=wheels.driven.map(|w|w.torque_nm);let rear=wheels.rear.map(|w|w.torque_nm);
        let front_primary=wheels.layout!=DriveLayout::Rear;let primary=if front_primary{front}else{rear};let ring=(primary[0]+primary[1]).abs();
        let other=(rear[0]+rear[1]).abs();let sum=(ring+if all{other}else{0.}).max(0.001);
        self.gearbox_temp=(cool(self.gearbox_temp,dt)+input_w*(1.-h.mesh_eff)*dt/14000.).min(300.);
        let after_center=if all{h.center.efficiency}else{1.};
        let loss=input_w*h.mesh_eff*after_center*(1.-h.axle_eff)*dt;
        let primary_work=if front_primary{wheels.differential_work_j}else{wheels.rear_work_j};
        self.axle_temp=(cool(self.axle_temp,dt)+(loss*ring/sum+primary_work)/9500.).min(300.);
        self.peak_gearbox=self.peak_gearbox.max(self.gearbox_temp);self.peak_axle=self.peak_axle.max(self.axle_temp);
        self.peak_input_nm=self.peak_input_nm.max(torque);self.peak_axle_nm=self.peak_axle_nm.max(ring);
        let g=(torque/h.gearbox_capacity()-1.).max(0.);let a=(ring/h.axle_capacity()-1.).max(0.);
        if g>0.{self.gear_overload_s+=dt}if a>0.{self.axle_overload_s+=dt}
        self.gear_damage+=dt*(1.5*g+3.*g*g+((self.gearbox_temp-125.)/30.).max(0.));
        self.axle_damage+=dt*(0.12*(ring/h.axle_capacity()).powi(2)+1.5*a+3.*a*a+((self.axle_temp-125.)/30.).max(0.));
        self.shaft_step(h,primary,dt);
        if wheels.layout!=DriveLayout::Front&&h.prop.rating_nm<100_000.{
            self.prop_active=true;
            let final_ratio=if all{h.center.final_ratio}else{3.8*h.final_scale};
            let load=(rear[0]+rear[1]).abs()/final_ratio.max(1.);
            self.prop_peak_nm=self.prop_peak_nm.max(load);
            let relative=load/h.prop.capacity();let over=(relative-1.).max(0.);
            if over>0.{self.prop_overload_s+=dt;}
            self.prop_damage+=dt*(0.08*relative*relative+3.*over+7.*over*over);
        }
        if all{
            self.rear_temp=(cool(self.rear_temp,dt)+(loss*other/sum+wheels.rear_work_j)/9500.).min(300.);
            self.rear_peak_nm=self.rear_peak_nm.max(other);
            let a=(other/h.rear.ring_capacity()-1.).max(0.);if a>0.{self.rear_overload_s+=dt;}
            self.rear_damage+=dt*(0.12*(other/h.rear.ring_capacity()).powi(2)+1.5*a+3.*a*a+((self.rear_temp-125.)/30.).max(0.));
            let loads=rear.map(f32::abs);for i in 0..2{self.rear_shaft_peak_nm[i]=self.rear_shaft_peak_nm[i].max(loads[i]);}
            if h.rear.shaft_nm<100_000.{let load=loads[0].max(loads[1])/h.rear.shaft_capacity();let over=(load-1.).max(0.);self.rear_shaft_damage+=dt*(0.08*load*load+3.*over+7.*over*over);}
            // The centre sees gearbox output torque before the axle gears;
            // internal coupling also loads the case even during transient slip.
            let input=torque*reduction*h.mesh_eff/h.center.final_ratio;
            let load=input.max(wheels.center_transfer_nm.abs());self.center_peak_nm=self.center_peak_nm.max(load);
            self.center_temp=(cool(self.center_temp,dt)+(input_w*h.mesh_eff*(1.-h.center.efficiency)*dt+wheels.center_work_j)/12000.).min(300.);
            let c=(load/h.center.input_capacity()-1.).max(0.);if c>0.{self.center_overload_s+=dt;}
            self.center_damage+=dt*(0.12*(load/h.center.input_capacity()).powi(2)+1.5*c+3.*c*c+((self.center_temp-125.)/30.).max(0.));
        }
    }
    /// CV axles transmit signed wheel torque including the differential's
    /// coupling impulse; tire force alone omits accelerating wheel inertia.
    /// The serviceable pair is scored by its more stressed side.
    pub fn shaft_step(&mut self,h:Hardware,torques:[f32;2],dt:f32){
        if h.shaft_nm>=100_000.{return}
        let loads=torques.map(f32::abs);
        for i in 0..2{self.shaft_peak_nm[i]=self.shaft_peak_nm[i].max(loads[i]);}
        let load=loads[0].max(loads[1])/h.shaft_capacity();
        let overload=(load-1.).max(0.);
        if overload>0.{self.shaft_overload_s+=dt;}
        self.shaft_damage+=dt*(0.08*load*load+3.*overload+7.*overload*overload);
    }
    pub fn broken(self,h:Hardware)->bool{ (self.prop_active&&self.prop_damage>=h.prop.health*100.)||self.gear_damage>=h.gearbox_health*100.||self.axle_damage>=h.axle_health*100.||(h.shaft_nm<100_000.&&self.shaft_damage>=h.shaft_health*100.)||(self.multi_axle&&(self.rear_damage>=h.rear.health*100.||self.center_damage>=h.center.health*100.||(h.rear.shaft_nm<100_000.&&self.rear_shaft_damage>=h.rear.shaft_health*100.))) }
    pub fn wear(self)->(u8,u8){(self.gear_damage.floor().clamp(0.,100.) as u8,self.axle_damage.floor().clamp(0.,100.) as u8)}
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn differential_bias_only_when_contact_is_limited(){
  assert_eq!(axle_contact(500.,500.,500.,1.),(250.,250.));
  assert_eq!(axle_contact(500.,500.,500.,3.),(250.,250.));
  assert_eq!(axle_contact(800.,100.,600.,1.),(100.,100.));
  assert_eq!(axle_contact(800.,100.,600.,3.),(100.,300.));
  assert_eq!(axle_contact(800.,600.,0.,3.),(0.,0.));
  assert_eq!(axle_contact_with_preload(800.,600.,0.,4.,140.),(140.,0.));
 }
 #[test]fn stress_uses_input_and_multiplied_axle_torque_and_energy(){
  let h=Hardware{gearbox_nm:400.,axle_nm:2500.,..Hardware::REFERENCE};
  let mut s=State::new(h);for _ in 0..1200{s.step(h,500.,5500.,9.,1./120.);}
  assert!(s.gear_overload_s>9.&&s.axle_overload_s>9.);assert!(s.wear().0>0&&s.wear().1>0);assert!(s.gearbox_temp>22.&&s.axle_temp>22.);
  let mut w=State::new(h);for _ in 0..1200{w.step(h,200.,5500.,9.,1./120.);}assert_eq!(w.wear(),(0,0));
 }
}

#[cfg(test)]
mod shaft_tests {
    use super::*;
    #[test]fn per_side_torque_not_total_traction_decides_shaft_damage(){
        let h=Hardware{shaft_nm:1600.,..Hardware::REFERENCE};
        let strong=Hardware{shaft_nm:5200.,..h};
        let mut equal=State::new(h);let mut asymmetric=State::new(h);let mut drag=State::new(strong);let mut disabled=State::new(Hardware::REFERENCE);
        for _ in 0..1200 {
            equal.shaft_step(h,[1400.,1400.],1./120.);
            asymmetric.shaft_step(h,[2700.,-100.],1./120.);
            drag.shaft_step(strong,[2700.,-100.],1./120.);
            disabled.shaft_step(Hardware::REFERENCE,[10000.,0.],1./120.);
        }
        assert_eq!(equal.shaft_overload_s,0.);
        assert!(asymmetric.shaft_overload_s>9.);
        assert!(asymmetric.shaft_damage>equal.shaft_damage*10.);
        assert_eq!(asymmetric.shaft_peak_nm,[2700.,100.]);
        assert!(drag.shaft_damage<1.&&drag.shaft_overload_s==0.);
        assert_eq!(disabled.shaft_damage,0.);
        assert_eq!(h.relative_efficiency(),strong.relative_efficiency());
    }
    #[test]fn worn_undersized_shaft_breaks_under_torque_without_fake_slip(){
        let h=Hardware{shaft_nm:800.,shaft_health:0.1,..Hardware::REFERENCE};
        let mut s=State::new(h);
        for _ in 0..120{s.shaft_step(h,[-3000.,1000.],1./120.);}
        assert!(s.broken(h));assert_eq!(s.gear_damage,0.);assert_eq!(s.axle_damage,0.);
    }
}
