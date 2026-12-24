//! Guided and individually adjustable suspension settings + dimensioned fitment
//! for the existing synthetic EK fixture. Dimensions are fixtures, not OEM claims.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SuspensionTune(pub [u8;6]);
impl SuspensionTune{
    pub const NEUTRAL:Self=Self([1;6]);
    pub const fn encode(self)->u32{let a=self.0;a[0]as u32|((a[1]as u32)<<2)|((a[2]as u32)<<4)|((a[3]as u32)<<6)|((a[4]as u32)<<8)|((a[5]as u32)<<10)}
    pub fn decode(encoded:u32)->Option<Self>{if encoded>=4096{return None}let a=std::array::from_fn(|i|((encoded>>(2*i))&3)as u8);a.iter().all(|&v|v<=2).then_some(Self(a))}
    // Three physically bounded steps per adjuster. Preload changes static
    // spring-set height in this lumped pitch solver, not spring rate.
    pub fn apply(self,base:(f32,f32,f32,f32))->(f32,f32,f32,f32,f32){
        let a=self.0;let (omega,damp,height,_camber)=base;
        let spring=[0.84,1.0,1.16][a[1]as usize]; // omega ~ sqrt(k / I)
        let heights=[-0.025,0.,0.025];let preload=[-0.006,0.,0.006];
        (omega*spring,damp*[0.75,1.,1.25][a[3]as usize],damp*[0.75,1.,1.25][a[4]as usize],
          height+heights[a[2]as usize]+preload[a[5]as usize],[0.15,1.2,2.4][a[0]as usize])
    }
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Rim{pub inches:u8,pub width_in:f32,pub barrel_mm:f32,pub bolt_100:bool,pub mass:f32,pub inertia:f32}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Tire{pub bead_in:u8,pub width_mm:u16,pub aspect:u8,pub rim_min:f32,pub rim_max:f32,pub radius_m:f32,pub grip:f32,pub mass_delta:f32,pub inertia_delta:f32}
impl Tire{
    pub fn fits(self,r:Rim)->bool{r.bolt_100&&self.bead_in==r.inches&&(self.rim_min..=self.rim_max).contains(&r.width_in)}
}
pub fn rotor_fits(r:Rim,rotor_mm:f32,caliper_overhang_mm:f32)->bool{
    r.bolt_100&&r.barrel_mm>=rotor_mm+2.*caliper_overhang_mm+6. // radial running clearance
}
pub const STOCK_RIM:Rim=Rim{inches:15,width_in:6.,barrel_mm:318.,bolt_100:true,mass:7.5,inertia:0.31};
pub const STOCK_TIRE:Tire=Tire{bead_in:15,width_mm:195,aspect:55,rim_min:5.5,rim_max:7.,radius_m:0.285,grip:1.,mass_delta:0.,inertia_delta:0.};
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn bounded_tuning_and_dimension_checks(){
    assert!(SuspensionTune::decode(3).is_none());assert!(SuspensionTune::decode(4096).is_none());
    let a=SuspensionTune([0,0,0,0,2,2]);assert_eq!(SuspensionTune::decode(a.encode()),Some(a));
    let s=a.apply((9.,0.85,0.44,1.2));assert!(s.0<9.&&s.1<s.2&&s.3<0.44&&s.4<1.2);
    assert!(STOCK_TIRE.fits(STOCK_RIM));assert!(!STOCK_TIRE.fits(Rim{inches:16,..STOCK_RIM}));
    assert!(rotor_fits(STOCK_RIM,262.,19.));assert!(!rotor_fits(STOCK_RIM,300.,19.));
 }
}
