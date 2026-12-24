//! Chassis mass / moment fixtures, not manufacturer or official homologation data.
pub const FUEL_KG_L:f32=0.74;
/// Front-axle load fraction and height in metres for each added/removed group.
pub const fn location(slot:usize)->(f32,f32){match slot{0=>(0.45,0.55),1=>(0.20,0.30),2=>(0.50,0.90),3=>(0.55,0.55),4=>(0.55,0.65),5=>(0.63,0.72),6=>(0.05,0.45),_=>(0.12,0.93)}}
/// Parachute inflates after beam; reefed drag area grows continuously with time.
pub fn parachute_fraction(seconds:f32,speed:f32)->f32{
    ((seconds-0.25)/0.75).clamp(0.,1.)*(speed/8.).clamp(0.,1.)
}
/// rho = 1.20 kg/m3. Dissipative force, no propulsion or ET change.
pub fn parachute_force(cda:f32,speed:f32,fraction:f32)->f32{0.60*cda.max(0.)*speed.max(0.).powi(2)*fraction.clamp(0.,1.)}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn parachute_is_dissipative_and_does_not_deploy_before_beam(){
   assert_eq!(parachute_fraction(0.,70.),0.);
   assert!(parachute_force(4.2,70.,1.)>parachute_force(4.2,35.,1.)*3.9);
   assert_eq!(parachute_force(4.2,0.,1.),0.);
   use crate::{powertrain_wheels::{Hardware,State},f_shutdown::{simulate_physical,Hardware as Brake,Thermal}};
   let h=Hardware::FWD;let mut pass=State::new(h,6500.);pass.speed=70.;for w in &mut pass.driven{w.omega=70./h.radius_m;}
   let brake=Brake{grip:0.65,health:0.6,fluid_health:0.8,bite:0.7,fade:0.6,cooling:1.,wear:4};
   let base=simulate_physical(70.,Thermal::default(),brake,800.,h,pass,[22.;2],0.0);
   let chute=simulate_physical(70.,Thermal::default(),brake,800.,Hardware{parachute_cda:4.2,..h},pass,[22.;2],0.0);
   assert!(chute.samples.iter().any(|s|s.chute>0.9));
   assert!(base.samples.iter().all(|s|s.chute==0.));
   assert!(chute.samples.last().unwrap().x<base.samples.last().unwrap().x);
   assert!(chute.rotor_work.iter().sum::<f32>()<base.rotor_work.iter().sum::<f32>());
 }
}
