//! UI-only display preferences. No stored simulation values are converted.
use serde::{Serialize,Deserialize};
const KEY:&str="drag-runtime-display-v1";
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,Serialize,Deserialize)]
#[serde(default)]
pub struct Display{pub distance:u8,pub speed:u8,pub torque:u8,pub power:u8,pub boost:u8}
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
    pub fn distance(self,m:f32)->String{match self.distance{1=>{let n=m/1609.344;if (n-0.25).abs()<0.00001{"¼ mi".into()}else{value_unit(n,3,"mi")}},2=>value_unit(m/0.3048,0,"pi"),_=>value_unit(m,1,"m")}}
}
/// Localized presentation numbers only; never round the simulated state.
pub(super) const UNMEASURED:&str="Non mesuré";
pub(super) fn condition_percent(value:Option<u32>)->String{value.map_or_else(||UNMEASURED.to_owned(),|v|format!("{} %",super::ui_type::grouped_integer(v)))}
pub(super) fn number64(v:f64,n:usize)->String{
    if v<0.||!v.is_finite(){return "—".into()}
    let v=if v==0.{0.}else{v};let raw=format!("{v:.n$}");
    let (whole,fraction)=raw.split_once('.').unwrap_or((&raw,""));
    let mut out=String::new();for(i,c)in whole.chars().enumerate(){if i>0&&(whole.len()-i)%3==0{out.push(' ');}out.push(c);}
    if !fraction.is_empty(){out.push(',');out.push_str(fraction);}out
}
pub(super) fn value_unit64(v:f64,n:usize,unit:&str)->String{if v<0.||!v.is_finite(){"—".into()}else{format!("{} {unit}",number64(v,n))}}
pub(super) fn number(v:f32,n:usize)->String{number64(v as f64,n)}
pub(super) fn value_unit(v:f32,n:usize,unit:&str)->String{value_unit64(v as f64,n,unit)}
pub(super) fn day_text(t:u32,per_day:u32)->String{let d=per_day.max(1);if t%d==0{format!("{} j",t/d)}else{format!("{} j {}/{}",t/d,t%d,d)}}
#[cfg(test)]mod tests{use super::*;#[test]fn independent_units(){let p=Display{speed:1,torque:1,power:2,boost:2,distance:1,..Default::default()};assert_eq!(p.speed_unit(),"mph");assert_eq!(p.torque().1,"lb·pi");assert_eq!(p.power().1,"ch");assert_eq!(p.boost().1,"kPa");assert_eq!(p.distance(402.336),"¼ mi");assert!((p.speed(1.)-2.236936).abs()<1e-6);}
#[test]fn localized_precision_and_unknown(){assert_eq!(number64(3722.,0),"3 722");assert_eq!(number64(1320.125,3),"1 320,125");assert_eq!(number64(0.,3),"0,000");assert_eq!(value_unit64(-1.,3,"s"),"—");assert_eq!(condition_percent(None),UNMEASURED);assert_eq!(condition_percent(Some(0)),"0 %");assert_eq!(Display{distance:2,..Default::default()}.distance(402.336),"1 320 pi");}}
