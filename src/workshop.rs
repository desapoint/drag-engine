//! Shared fitting metadata. Rates are synthetic alpha economy fixtures, not
//! real labor quotes. One calendar tick is 1/8 of a game day in the career.
use crate::f_garage::{ClutchKind, Component, RunningPartKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FitQuote {
    pub labor: u32,
    pub professional_ticks: u32,
    pub self_ticks: u32,
    pub expertise_required: u32,
}
impl FitQuote {
    const fn new(labor:u32,professional_ticks:u32,expertise_required:u32)->Self {
        Self{labor,professional_ticks,self_ticks:(professional_ticks*3+1)/2,expertise_required}
    }
    /// Separate future progression modifier from earned mechanical expertise.
    /// Bounded ceil rounding ensures no installation can become instantaneous.
    pub fn with_time_discount(self, percent:u32)->Self {
        let scale=100-percent.min(60);
        Self{professional_ticks:(self.professional_ticks*scale).div_ceil(100).max(1),
            self_ticks:(self.self_ticks*scale).div_ceil(100).max(1),..self}
    }
    pub fn self_available(self,xp:u32)->bool{xp>=self.expertise_required}
}
/// Previous purchase prices represented the complete ready-to-race service,
/// because fitting was free. Split that budget into material and paid labor.
/// A tiny floor prevents a part becoming free, even for heavily worn offers.
pub fn part_only(previous:u32,labor:u32,enabled:bool)->u32{
    if enabled{previous.saturating_sub(labor).max(3)}else{previous}
}
pub fn generic_quote(component:Component)->FitQuote{
    match component{
        Component::Engine=>FitQuote::new(8,8,8),
        Component::Gearbox=>FitQuote::new(7,6,6),
        Component::Clutch=>FitQuote::new(5,4,4),
        Component::Tires=>FitQuote::new(1,1,0),
        Component::Fluids=>FitQuote::new(1,1,0),
    }
}
pub fn clutch_quote(_kind:ClutchKind)->FitQuote{generic_quote(Component::Clutch)}
pub fn running_quote(kind:RunningPartKind)->FitQuote{
    match kind.family(){
        0=>generic_quote(Component::Tires),
        1=>FitQuote::new(3,2,1),
        2=>FitQuote::new(5,4,4),
        3|4=>FitQuote::new(2,2,2),
        5..=7=>FitQuote::new(2,2,2),
        8=>FitQuote::new(5,4,4),
        9=>generic_quote(Component::Gearbox),
        10=>FitQuote::new(5,4,4),
        17=>FitQuote::new(6,5,4),
        18=>FitQuote::new(3,2,1),
        19=>FitQuote::new(18,16,12),20=>FitQuote::new(15,12,10),21=>FitQuote::new(20,20,14),22=>FitQuote::new(13,10,9),23=>FitQuote::new(8,6,7),24=>FitQuote::new(5,3,5),25=>FitQuote::new(3,2,3),26=>FitQuote::new(5,4,5),27=>FitQuote::new(2,2,2),28=>FitQuote::new(6,5,6),29=>FitQuote::new(4,4,3),30=>FitQuote::new(7,6,6),31=>FitQuote::new(5,4,5),32=>FitQuote::new(5,4,5),33=>FitQuote::new(4,3,4),34=>FitQuote::new(13,10,9),35=>FitQuote::new(3,3,3),36=>FitQuote::new(2,2,2),37=>FitQuote::new(7,5,5),38=>FitQuote::new(6,4,4),
        45=>FitQuote::new(4,4,2),46=>FitQuote::new(6,6,5),47=>FitQuote::new(9,8,7),48=>FitQuote::new(3,3,3),49=>FitQuote::new(3,3,4),50=>FitQuote::new(6,5,4),51=>FitQuote::new(8,6,6),52=>FitQuote::new(3,3,2),
        11..=16=>match (kind.family()-11)%3{0=>FitQuote::new(1,1,1),1=>FitQuote::new(1,2,2),_=>FitQuote::new(2,2,2)},
        _=>unreachable!("catalogue family"),
    }
}
/// Compact journal/query key space: base generic components, clutch model IDs
/// 100+, running model IDs 200+. An incompatible item has no valid quote.
pub const MANUAL_BUILD_MATERIAL:u32=42;
pub fn manual_build_quote()->FitQuote{FitQuote::new(12,10,10)}
pub fn differential_quote(weld:bool)->FitQuote{if weld{FitQuote::new(12,6,7)}else{FitQuote::new(4,2,5)}}
pub const WELD_DIY_MATERIAL:u32=4;
pub fn suspension_tune_quote()->FitQuote{FitQuote::new(4,3,4)}
pub fn wheel_pair_quote()->FitQuote{FitQuote::new(4,3,2)}
pub fn brake_trio_quote()->FitQuote{FitQuote::new(6,4,4)}
pub fn crank_pair_quote()->FitQuote{FitQuote::new(27,24,14)}
pub fn catalogue_quote(key:u32)->Option<FitQuote>{
    let component=match key{0=>Some(Component::Engine),1=>Some(Component::Gearbox),2=>Some(Component::Clutch),3=>Some(Component::Tires),4=>Some(Component::Fluids),_=>None};
    if let Some(c)=component{return Some(generic_quote(c));}
    if let Some(k)=key.checked_sub(100).and_then(ClutchKind::from_id).filter(|k|k.compatible()){return Some(clutch_quote(k));}
    key.checked_sub(200).and_then(RunningPartKind::from_id).filter(|k|k.compatible()).map(running_quote)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn every_catalogue_item_has_a_quote_or_explicit_incompatibility(){
        for k in 1..=5 {let c=ClutchKind::from_id(k).unwrap();assert_eq!(catalogue_quote(100+k).is_some(),c.compatible());}
        for k in (1..=155).chain(180..=205).chain(210..=212) {let c=RunningPartKind::from_id(k).unwrap();assert_eq!(catalogue_quote(200+k).is_some(),c.compatible());}
        for k in 0..=4{let q=catalogue_quote(k).unwrap();assert!(q.labor>0&&q.professional_ticks>0&&q.self_ticks>=q.professional_ticks);}
        assert!(catalogue_quote(999).is_none());
    }
    #[test]fn duration_discount_never_erases_labor_or_time(){
        for k in 0..=4 {let q=catalogue_quote(k).unwrap();let d=q.with_time_discount(100);assert!(d.professional_ticks>0&&d.self_ticks>=d.professional_ticks);assert_eq!(d.labor,q.labor);assert_eq!(d.expertise_required,q.expertise_required);}
    }
}

/// Commercial kit identity is not a manufactured part. Each recipe references
/// independently serviceable catalogue entries, which retain their IDs.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct RunningKit { pub id:u32, pub parts:Vec<RunningPartKind> }
impl RunningKit {
    pub fn valid(&self)->bool{
        self.id>0&&!self.parts.is_empty()&&self.parts.len()<=11&&self.parts.iter().all(|k|k.compatible())&&
            self.parts.iter().enumerate().all(|(i,k)|!self.parts[..i].iter().any(|p|p.family()==k.family()))
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum KitItem {
    Installed(crate::f_garage::RunningPart),
    Spare(crate::f_garage::RunningPart),
    Reserved(crate::f_garage::RunningPart),
    Incoming{part:crate::f_garage::RunningPart,ready_at:u64},
    Missing{kind:RunningPartKind,standard:u32,express:u32},
}

/// Current catalogue proof recipes only. They exercise the same group contract
/// before the approved brake-axle and engine assemblies exist.
pub fn kit_definition(id:u32)->Option<RunningKit>{
    use RunningPartKind::*;
    let parts=match id{
        1=>vec![LargeRadiator,OilCooler],
        2=>vec![HighFlowPump,HighFlowInjectors],
        3..=11=>{let i=id-3;let grade=i%3;let (start,len)=match i/3{0=>(0,3),1=>(3,3),_=>(0,6)};(start..start+len).map(|slot|RunningPartKind::from_id(43+3*slot+grade).unwrap()).collect()},
        12=>vec![StrokerCrank,StrokerPistonRods],13=>vec![SportTire16,SportRim16],14=>vec![WideDragTire15,WideDragRim15],15=>vec![BigFrontPad,BigFrontRotor,BigFrontCaliper],
        _=>return None
    };
    Some(RunningKit{id,parts})
}
