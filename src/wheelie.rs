//! Optional rear-pivot longitudinal pitch/contact solver. A wheelie bar is a
//! real third support point behind the rear tire, not an adhesion multiplier.
//! These are engineering fixtures until the matching RWD/AWD career cars exist.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Hardware{
    pub enabled:bool,
    pub bar_length_m:f32,
    pub bar_clearance_m:f32,
    pub gyration_m:f32,
}
impl Hardware{
    pub const DISABLED:Self=Self{enabled:false,bar_length_m:0.,bar_clearance_m:0.,gyration_m:0.95};
    pub const FREE:Self=Self{enabled:true,..Self::DISABLED};
    pub const DRAG_BAR:Self=Self{enabled:true,bar_length_m:0.95,bar_clearance_m:0.09,gyration_m:0.95};
    pub fn finite(mut self)->Self{let f=|v:f32,d:f32,lo:f32,hi:f32|if v.is_finite(){v.clamp(lo,hi)}else{d};
        self.bar_length_m=f(self.bar_length_m,0.,0.,2.2);self.bar_clearance_m=f(self.bar_clearance_m,0.09,0.,0.6);
        self.gyration_m=f(self.gyration_m,0.95,0.35,2.);self
    }
    /// Only approved geometry may be adjusted; zero-length hardware is absent.
    pub fn adjust_clearance(self,metres:f32)->Option<Self>{if !self.enabled||self.bar_length_m<=0.05||!metres.is_finite()||!(0.04..=0.30).contains(&metres){return None}Some(Self{bar_clearance_m:metres,..self})}
    pub fn contact_angle(self)->Option<f32>{(self.bar_length_m>0.05).then(||self.bar_clearance_m.atan2(self.bar_length_m))}
}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct State{pub pitch_rad:f32,pub pitch_rate:f32,pub peak_rad:f32,pub bar_normal_n:f32,pub contact_s:f32,pub energy_lost_j:f32,pub beyond_model:bool}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Loads{pub front_n:f32,pub rear_n:f32,pub bar_n:f32}
impl State{
    /// Rigid-body rear contact pivot. The ground constrains the pitch angle
    /// rather than synthesizing front-wheel normal force in midair.
    /// Vertical heave/bouncing and rollover are outside this approximation.
    pub fn step(&mut self,hw:Hardware,mass:f32,front_fraction:f32,wheelbase:f32,cg_height:f32,accel:f32,dt:f32)->Loads{
        let hw=hw.finite();let weight=mass*9.81;
        let static_front=(mass*(9.81*front_fraction-accel*cg_height/wheelbase)).clamp(0.,weight);
        let mut bar=0.;
        if !hw.enabled{
            self.bar_normal_n=0.;let front=static_front.clamp(weight*0.08,weight*0.95);
            return Loads{front_n:front,rear_n:weight-front,bar_n:0.};
        }
        let x=wheelbase*front_fraction;let z=cg_height;
        let theta=self.pitch_rad;
        let (sin,cos)=theta.sin_cos();let x_world=x*cos-z*sin;let z_world=x*sin+z*cos;
        let moment=mass*(accel*z_world-9.81*x_world);
        let inertia=mass*(x*x+z*z+hw.gyration_m*hw.gyration_m);
        if theta<=0.&&self.pitch_rate<=0.&&moment<=0.{
            self.pitch_rad=0.;self.pitch_rate=0.;self.bar_normal_n=0.;
            return Loads{front_n:static_front,rear_n:weight-static_front,bar_n:0.};
        }
        self.pitch_rate+=moment/inertia*dt;self.pitch_rad+=self.pitch_rate*dt;
        if self.pitch_rad<=0.{
            self.energy_lost_j+=0.5*inertia*self.pitch_rate.powi(2);
            self.pitch_rad=0.;self.pitch_rate=0.;self.bar_normal_n=0.;
            return Loads{front_n:static_front,rear_n:weight-static_front,bar_n:0.};
        }
        if let Some(angle)=hw.contact_angle(){
            if self.pitch_rad>=angle&&self.pitch_rate>=0.{
                let lever=hw.bar_length_m*angle.cos()+hw.bar_clearance_m*angle.sin();
                // Contact is an inelastic angular constraint; its support
                // takes load away from the driven tires, preserving weight.
                let impulse=inertia*self.pitch_rate/lever.max(0.05);
                bar=(impulse/dt).clamp(0.,weight);
                self.energy_lost_j+=0.5*inertia*self.pitch_rate.powi(2);
                self.pitch_rad=angle;self.pitch_rate=0.;self.contact_s+=dt;
            }
        }
        // A 90° tip lies outside this planar longitudinal approximation.
        // Report a real diagnostic rather than silently creating traction.
        if self.pitch_rad>=std::f32::consts::FRAC_PI_2{
            self.beyond_model=true;self.pitch_rad=std::f32::consts::FRAC_PI_2;self.pitch_rate=0.;
        }
        self.peak_rad=self.peak_rad.max(self.pitch_rad);self.bar_normal_n=bar;
        Loads{front_n:0.,rear_n:weight-bar,bar_n:bar}
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn actual_contact_angle_and_weight_balance(){
        assert!(Hardware::FREE.adjust_clearance(0.08).is_none());assert!(Hardware::DRAG_BAR.adjust_clearance(0.01).is_none());assert!(Hardware::DRAG_BAR.adjust_clearance(0.20).unwrap().contact_angle().unwrap()>Hardware::DRAG_BAR.contact_angle().unwrap());
        let mut free=State::default();let mut limited=State::default();
        let dt=1./480.;let m=1100.;let wheelbase=2.4;
        for _ in 0..180{
            let a=free.step(Hardware::FREE,m,0.35,wheelbase,0.78,17.,dt);
            let b=limited.step(Hardware::DRAG_BAR,m,0.35,wheelbase,0.78,17.,dt);
            assert!((a.front_n+a.rear_n+a.bar_n-m*9.81).abs()<0.01);
            assert!((b.front_n+b.rear_n+b.bar_n-m*9.81).abs()<0.01);
            if b.bar_n>0.{assert_eq!(b.front_n,0.);assert!(b.rear_n<a.rear_n);}
        }
        assert!(free.peak_rad>limited.peak_rad);
        assert!((limited.peak_rad-Hardware::DRAG_BAR.contact_angle().unwrap()).abs()<1e-5);
        assert!(limited.contact_s>0.&&limited.energy_lost_j>0.);
        for _ in 0..480{limited.step(Hardware::DRAG_BAR,m,0.35,wheelbase,0.78,-2.,dt);}
        assert_eq!(limited.pitch_rad,0.);assert_eq!(limited.bar_normal_n,0.);
    }
}
