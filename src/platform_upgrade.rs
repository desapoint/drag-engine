//! Model-qualified replacement parts, sized to the actual platform, not to
//! the historic Civic. Values are synthetic initial game balance fixtures.
use crate::{driveline::{DriveLayout,GearboxFamily},vehicle_platform::ModelId,workshop::FitQuote};
pub const FIRST:u16=300;
pub const LAST:u16=380;
pub const TARGETS:u32=27;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Upgrade{pub target:u8,pub grade:u8}
impl Upgrade{
    pub fn from_id(id:u16)->Option<Self>{let n=id.checked_sub(FIRST)?;if n>=3*TARGETS as u16{return None}Some(Self{target:(n/3)as u8,grade:(n%3)as u8})}
    pub fn id(self)->u16{FIRST+3*self.target as u16+self.grade as u16}
    pub fn supported(self,model:ModelId)->bool{
        if self.grade>2||model==ModelId::CivicLegacy{return false}
        let m=model.model();match self.target{
            1|3|6..=13|19..=26=>true,
            2=>matches!(m.gearbox,GearboxFamily::Manual|GearboxFamily::Sequential),
            14|15=>m.drive==DriveLayout::AllWheel,_=>false
        }
    }
    pub fn name(self)->String{
        let family=match self.target{1=>"Boîte",2=>"Embrayage",3=>"Pneus",6=>"Plaquettes AV",7=>"Disques AV",8=>"Étriers AV",9=>"Plaquettes AR",10=>"Disques AR",11=>"Étriers AR",12=>"Différentiel",13=>"Demi-arbres",14=>"Différentiel AR",15=>"Demi-arbres AR",19=>"Admission / suralimentation",20=>"Pompe à carburant",21=>"Injecteurs",22=>"Refroidissement",23=>"Bas moteur",24=>"Culasse",25=>"Arbres à cames",26=>"Collecteur admission",_=>"Pièce"};
        format!("{family} · {}",["Origine","Sport","Drag"][self.grade.min(2)as usize])
    }
    pub fn quote(self,model:ModelId)->Option<(u32,FitQuote)>{
        if !self.supported(model){return None}
        let m=model.model();let grade=self.grade as usize;
        let (prices,labor,ticks,xp)=match self.target{
            1=>([32,83,155],12,8,6),2=>([22,58,115],10,6,5),
            3=>([20,42,76],5,2,2),6|9=>([12,24,44],5,2,2),
            7|10=>([18,38,70],6,3,3),8|11=>([22,47,88],7,3,4),
            12|14=>([32,72,132],11,6,5),13|15=>([28,61,110],8,4,4),
            19=>([20,92,166],14,8,6),20=>([18,42,78],5,3,3),
            21=>([20,48,84],6,3,4),22=>([20,48,87],6,3,3),
            23=>([55,123,220],20,12,8),24=>([40,86,148],18,9,7),25=>([27,59,96],12,6,5),26=>([22,48,82],8,4,4),_=>return None
        };
        let scale=match self.target{3=>m.fit.rim_width_mm as f32/178.,6..=8=>m.fit.brake_diameter_mm as f32/280.,9..=11=>model.identity().map_or(m.fit.brake_diameter_mm,|i|i.rear_brake_mm) as f32/280.,_=>1.};
        let material=(prices[grade]as f32*scale).ceil()as u32;
        Some((material,FitQuote{labor,professional_ticks:ticks,self_ticks:ticks+ticks.div_ceil(2),expertise_required:xp}))
    }
}
