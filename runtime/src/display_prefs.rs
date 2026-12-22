//! UI-only display preferences. No stored simulation values are converted.
use serde::{Serialize,Deserialize};
const KEY:&str="drag-runtime-display-v1";
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(default)]
pub struct Display{pub compact:bool,pub distance:u8,pub speed:u8,pub torque:u8,pub power:u8,pub boost:u8}
impl Display{
    pub fn load(s:Option<&dyn eframe::Storage>)->Self{s.and_then(|s|s.get_string(KEY)).and_then(|s|serde_json::from_str::<Self>(&s).ok()).filter(|v|v.distance<3&&v.speed<2&&v.torque<2&&v.power<3&&v.boost<3).unwrap_or_default()}
    pub fn save(self,s:&mut dyn eframe::Storage){s.set_string(KEY,serde_json::to_string(&self).unwrap());}
    pub fn speed_unit(self)->&'static str{if self.speed==1{"mph"}else{"km/h"}}
    pub fn speed(self,ms:f32)->f32{ms*if self.speed==1{3600./1609.344}else{3.6}}
    pub fn torque(self)->(f64,&'static str){if self.torque==1{(0.737562149,"lb·pi")}else{(1.,"N·m")}}
    pub fn power(self)->(f64,&'static str){match self.power{1=>(745.699872/1000.,"kW"),2=>(745.699872/735.49875,"ch"),_=>(1.,"hp")}}
    // The existing alpha exports no live optional sensor; preserve the
    // preference for the fitted-gauge implementation without inventing readings.
    #[allow(dead_code)]
    pub fn boost(self)->(f64,&'static str){match self.boost{1=>(0.0689475729,"bar"),2=>(6.89475729,"kPa"),_=>(1.,"psi")}}
    pub fn distance(self,m:f32)->String{match self.distance{1=>{let n=m/1609.344;if (n-0.25).abs()<0.00001{"¼ mi".into()}else{format!("{n:.3} mi").replace(".",",")}},2=>format!("{:.0} pi",m/0.3048),_=>format!("{m:.1} m").replace(".",",")}}
}
/// Localized presentation numbers only; no stored SI value is modified.
pub(super) fn number(v:f32,n:usize)->String{if v<0.||!v.is_finite(){"—".into()}else{format!("{v:.n$}").replace(".",",")}}
pub(super) fn value_unit(v:f32,n:usize,unit:&str)->String{if v<0.||!v.is_finite(){"—".into()}else{format!("{} {unit}",number(v,n))}}
pub(super) fn day_text(t:u32,per_day:u32)->String{let d=per_day.max(1);if t%d==0{format!("{} j",t/d)}else{format!("{} j {}/{}",t/d,t%d,d)}}
#[cfg(test)]mod tests{use super::*;#[test]fn independent_units(){let p=Display{speed:1,torque:1,power:2,boost:2,distance:1,..Default::default()};assert_eq!(p.speed_unit(),"mph");assert_eq!(p.torque().1,"lb·pi");assert_eq!(p.power().1,"ch");assert_eq!(p.boost().1,"kPa");assert_eq!(p.distance(402.336),"¼ mi");assert!((p.speed(1.)-2.236936).abs()<1e-6);}}
