//! Lumped friction clutch, in engine-side N m, rad/s and joules.
//! Parameters are alpha fixtures, not measurements for a particular OEM part.
pub const AMBIENT:f32=22.;
pub const RPM_TO_RAD:f32=std::f32::consts::TAU/60.;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware{pub nominal_nm:f32,pub health:f32,pub temperature:f32,pub inertia:f32,pub kinetic_ratio:f32,pub fade_start:f32,pub fade_end:f32,pub heat_capacity:f32,pub wear_energy_j:f32}
impl Hardware{
    // Standalone legacy audio/test fixtures do not specify a clutch.
    pub const UNLIMITED:Self=Self{nominal_nm:1.0e6,health:1.,temperature:AMBIENT,inertia:0.27,kinetic_ratio:0.86,fade_start:135.,fade_end:300.,heat_capacity:6400.,wear_energy_j:90_000.};
    pub fn capacity(self,temperature:f32)->f32{
        let h=self.health.clamp(0.,1.);
        // A partly worn friction lining still clamps normally. Capacity
        // collapses as lining approaches its service limit.
        let health=if h<=0.{0.}else if h<0.40{0.35+0.50*h/0.40}else{0.85+0.15*(h-0.40)/0.60};
        let fade=1.-0.55*((temperature-self.fade_start)/(self.fade_end-self.fade_start).max(1.)).clamp(0.,1.);
        self.nominal_nm.max(0.)*health*fade
    }
    pub fn finite(self)->Self{Self{nominal_nm:if self.nominal_nm.is_finite(){self.nominal_nm.clamp(0.,1.0e6)}else{1.0e6},health:if self.health.is_finite(){self.health.clamp(0.,1.)}else{1.},temperature:if self.temperature.is_finite(){self.temperature.clamp(AMBIENT,450.)}else{AMBIENT},inertia:if self.inertia.is_finite(){self.inertia.clamp(0.08,0.8)}else{0.27},kinetic_ratio:self.kinetic_ratio.clamp(0.5,1.),fade_start:self.fade_start.clamp(80.,300.),fade_end:self.fade_end.clamp(150.,450.),heat_capacity:self.heat_capacity.clamp(1500.,20000.),wear_energy_j:self.wear_energy_j.clamp(20_000.,500_000.)}}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Profile{
    pub friction:f32,pub kinetic_ratio:f32,pub clamp_n:f32,pub inner_m:f32,pub outer_m:f32,
    pub faces:u8,pub assembly_kg:f32,pub fade_start:f32,pub fade_end:f32,pub heat_capacity:f32,pub wear_energy_j:f32,
}
impl Profile{
    /// Uniform-wear effective radius and one friction force per working face.
    pub fn torque_nm(self)->f32{self.friction*self.clamp_n*f32::from(self.faces)*(self.inner_m+self.outer_m)*0.5}
    pub fn inertia(self)->f32{0.5*self.assembly_kg*(self.inner_m*self.inner_m+self.outer_m*self.outer_m)}
    pub fn hardware(self,health:f32,temperature:f32,flywheel_inertia:f32)->Hardware{
        // 0.1026 kg m² base effective crank/reciprocating contribution;
        // stock flywheel + stock clutch yield ~0.27 kg m² total.
        Hardware{nominal_nm:self.torque_nm().round(),health,temperature,inertia:0.1026+self.inertia()+flywheel_inertia,kinetic_ratio:self.kinetic_ratio,fade_start:self.fade_start,fade_end:self.fade_end,heat_capacity:self.heat_capacity,wear_energy_j:self.wear_energy_j}
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct State{pub excess_rpm:f32,pub temperature:f32,pub energy_j:f32,pub peak_rpm:f32,pub peak_temperature:f32,pub overload_seconds:f32}
impl State{
    pub fn new(h:Hardware)->Self{Self{excess_rpm:0.,temperature:h.temperature,energy_j:0.,peak_rpm:0.,peak_temperature:h.temperature,overload_seconds:0.}}
    /// Resolve positive engine/shaft speed difference with Coulomb friction.
    /// When locked, all input torque transmits up to static capacity. During
    /// slip the lower kinetic friction coefficient applies; stored engine
    /// rotational energy is dissipated or drives the shaft during recovery.
    pub fn step(&mut self,h:Hardware,requested:f32,base_rpm:f32,redline:f32,dt:f32)->f32{
        let requested=requested.max(0.);let cap=h.capacity(self.temperature);
        if requested>cap{self.overload_seconds+=dt;}
        if self.excess_rpm<=0.01&&requested<=cap{self.excess_rpm=0.;self.cool(dt);return requested;}
        let inertia=h.inertia; // engine, pressure assembly and flywheel kg m²
        let omega=self.excess_rpm*RPM_TO_RAD;
        let kinetic=cap*h.kinetic_ratio;
        let available=omega*inertia/dt.max(0.0001);
        let transmitted=kinetic.min(requested+available);
        // Redline cuts combustion: surplus cannot create unlimited speed/
        // energy once the engine reaches the limiting RPM.
        let next=(omega+(requested-transmitted)/inertia*dt).max(0.)
            .min((redline-base_rpm).max(0.)*RPM_TO_RAD);
        let slip_rad=(omega+next)*0.5;
        self.excess_rpm=next/RPM_TO_RAD;
        self.add_heat(h,transmitted,slip_rad,dt);
        self.peak_rpm=self.peak_rpm.max(self.excess_rpm);
        transmitted
    }
    pub fn add_heat(&mut self,h:Hardware,torque:f32,slip_rad:f32,dt:f32){
        let joules=(torque*slip_rad*dt).max(0.);
        self.energy_j+=joules;
        self.temperature=(self.temperature+joules/h.heat_capacity).min(450.);
        self.peak_temperature=self.peak_temperature.max(self.temperature);
        self.cool(dt);
    }
    pub fn cool(&mut self,seconds:f32){self.temperature=cool(self.temperature,seconds);}
    pub fn wear(self,h:Hardware)->u8{(self.energy_j/h.wear_energy_j+(self.peak_temperature-h.fade_start-15.).max(0.)/35.).floor().clamp(0.,20.) as u8}
}
pub fn cool(t:f32,seconds:f32)->f32{AMBIENT+(t-AMBIENT)*(-seconds.max(0.)/450.).exp()}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn lock_slip_recovery_and_heat(){
        let h=Hardware{nominal_nm:300.,health:1.,temperature:22.,..Hardware::UNLIMITED};
        let mut s=State::new(h);
        assert_eq!(s.step(h,200.,3000.,7000.,1./120.),200.);
        assert_eq!(s.excess_rpm,0.);
        for _ in 0..120{assert!(s.step(h,450.,3000.,7000.,1./120.)<=300.);}
        assert!(s.excess_rpm>1000.&&s.energy_j>10000.&&s.temperature>22.);
        let peak=s.peak_rpm;
        for _ in 0..240{s.step(h,0.,3000.,7000.,1./120.);}
        assert_eq!(s.excess_rpm,0.);assert!(peak>0.);
        assert!(h.capacity(220.)<h.capacity(22.));
    }
}
