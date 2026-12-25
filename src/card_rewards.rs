//! Cumulative, run-wide bonus cards. The fitted physical components live in
//! Garage; requirements only gate a perk's active effects, never ownership.
use crate::{f_garage::{ClutchKind,Garage,RunningPartKind},race::CarSpec};
pub const KIT:u16=18;
pub const BOOST:u16=19;
pub const PROMOTION_OFFSET:u16=100;
pub const MAX_LEVEL:u8=3;
pub const MAX_CARD:u16=20;
pub const CASH_FALLBACK:u32=18;
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord)]
#[repr(u8)]
pub enum Rarity{Common=1,Rare=2,Epic=3,Legendary=4}
impl Rarity{
    pub fn from_id(id:u8)->Self{match id{2=>Self::Rare,3=>Self::Epic,4=>Self::Legendary,_=>Self::Common}}
    pub fn name(self)->&'static str{match self{Self::Common=>"Commune",Self::Rare=>"Rare",Self::Epic=>"Épique",Self::Legendary=>"Légendaire"}}
    pub fn weight(self)->u32{match self{Self::Common=>12,Self::Rare=>6,Self::Epic=>3,Self::Legendary=>1}}
    pub fn multiplier(self)->f32{match self{Self::Common=>1.,Self::Rare=>1.15,Self::Epic=>1.32,Self::Legendary=>1.50}}
    pub fn next(self)->Option<Self>{match self{Self::Common=>Some(Self::Rare),Self::Rare=>Some(Self::Epic),Self::Epic=>Some(Self::Legendary),_=>None}}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Requirement{None,ReinforcedClutch,DragTire,EnduranceTire,SprintBrake,EnduranceBrake,Turbo,Supercharger}
impl Requirement{
    pub fn label(self)->&'static str{match self{Self::None=>"Aucun",Self::ReinforcedClutch=>"Embrayage renforcé",Self::DragTire=>"Pneus départ",Self::EnduranceTire=>"Pneus endurance",Self::SprintBrake=>"Freins sprint",Self::EnduranceBrake=>"Freins endurance",Self::Turbo=>"Turbo",Self::Supercharger=>"Compresseur"}}
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Equipment{pub reinforced_clutch:bool,pub drag_tire:bool,pub endurance_tire:bool,pub sprint_brake:bool,pub endurance_brake:bool,pub turbo:bool,pub supercharger:bool}
impl Equipment{
    pub fn fitted(g:&Garage)->Self{
        let tire=g.fitted_running(false).kind;let brake=g.fitted_running(true).kind;
        Self{reinforced_clutch:matches!(g.fitted_clutch().kind,ClutchKind::Reinforced|ClutchKind::Competition|ClutchKind::Drag),drag_tire:tire==RunningPartKind::Drag,endurance_tire:tire==RunningPartKind::EnduranceTire,sprint_brake:brake==RunningPartKind::SprintBrake,endurance_brake:brake==RunningPartKind::EnduranceBrake,turbo:g.fitted_induction().kind==RunningPartKind::StreetTurbo,supercharger:g.fitted_induction().kind==RunningPartKind::RootsSupercharger}
    }
    pub fn satisfies(self,r:Requirement)->bool{match r{Requirement::None=>true,Requirement::ReinforcedClutch=>self.reinforced_clutch,Requirement::DragTire=>self.drag_tire,Requirement::EnduranceTire=>self.endurance_tire,Requirement::SprintBrake=>self.sprint_brake,Requirement::EnduranceBrake=>self.endurance_brake,Requirement::Turbo=>self.turbo,Requirement::Supercharger=>self.supercharger}}
}
#[derive(Clone,Copy,Debug)]
pub struct Definition{pub id:u16,pub name:&'static str,pub rarity:Rarity,pub requirement:Requirement,pub description:&'static str}
use Rarity::{Common,Rare,Epic};
use Requirement::{None as Any,ReinforcedClutch,DragTire,EnduranceTire,SprintBrake,EnduranceBrake,Turbo,Supercharger};
pub const DEFINITIONS:[Definition;20]=[
    Definition{id:1,name:"Cartographie fine",rarity:Common,requirement:Any,description:"Couple + · Usure moteur +"},
    Definition{id:2,name:"Fiabilité moteur",rarity:Common,requirement:Any,description:"Usure moteur − · Couple −"},
    Definition{id:3,name:"Synchronisation",rarity:Common,requirement:Any,description:"Rapports + · Usure boîte +"},
    Definition{id:4,name:"Refroidissement",rarity:Common,requirement:Any,description:"Refroidissement +"},
    Definition{id:5,name:"Pneus ménagés",rarity:Common,requirement:Any,description:"Usure pneus − · Adhérence −"},
    Definition{id:6,name:"Fluides préservés",rarity:Common,requirement:Any,description:"Usure fluides −"},
    Definition{id:7,name:"Motricité fine",rarity:Rare,requirement:Any,description:"Adhérence + · Départ −"},
    Definition{id:8,name:"Freinage dosé",rarity:Common,requirement:Any,description:"Fading − · Mordant −"},
    Definition{id:9,name:"Carto agressive",rarity:Rare,requirement:Any,description:"Couple + · Usure embrayage +"},
    Definition{id:10,name:"Haut régime",rarity:Rare,requirement:Any,description:"Régime max. + · Usure moteur +"},
    Definition{id:11,name:"Passages éclair",rarity:Rare,requirement:ReinforcedClutch,description:"Rapports + · Usure boîte +"},
    Definition{id:12,name:"Départ préparé",rarity:Rare,requirement:DragTire,description:"Adhérence + · Usure pneus +"},
    Definition{id:13,name:"Endurance gomme",rarity:Rare,requirement:EnduranceTire,description:"Adhérence + · Usure pneus −"},
    Definition{id:14,name:"Départ explosif",rarity:Epic,requirement:Any,description:"Départ + · Usure embrayage +"},
    Definition{id:15,name:"Gestion thermique",rarity:Rare,requirement:Any,description:"Refroidissement + · Mordant −"},
    Definition{id:16,name:"Attaque freinage",rarity:Rare,requirement:SprintBrake,description:"Mordant + · Fading +"},
    Definition{id:17,name:"Freins maîtrisés",rarity:Epic,requirement:EnduranceBrake,description:"Refroidissement + · Fading −"},
    Definition{id:18,name:"Kit secours",rarity:Rare,requirement:Any,description:"État 100 % · refroidissement complet"},
    Definition{id:19,name:"Boost augmenté",rarity:Rare,requirement:Turbo,description:"Boost + · Usure moteur +"},
    Definition{id:20,name:"Poulie courte",rarity:Rare,requirement:Supercharger,description:"Boost + · Usure moteur +"},
];
pub fn promotion_id(id:u16,rarity:Rarity)->u16{id+PROMOTION_OFFSET*rarity as u16}
pub fn promoted_rarity(id:u16)->Option<Rarity>{
    let tier=id/PROMOTION_OFFSET;let base=id%PROMOTION_OFFSET;
    if (2..=4).contains(&tier)&&(1..=MAX_CARD).contains(&base){Some(Rarity::from_id(tier as u8))}else{None}
}
pub fn base_id(id:u16)->u16{if promoted_rarity(id).is_some(){id%PROMOTION_OFFSET}else{id}}
pub fn promotion(id:u16)->bool{id!=base_id(id)}
pub fn definition(id:u16)->Option<&'static Definition>{DEFINITIONS.get(base_id(id).checked_sub(1)? as usize)}
/// The turbo card enters the neutral pool now that compatible hardware exists.
pub const TURBO_CATALOGUE_AVAILABLE:bool=true;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub struct Owned{pub level:u8,pub rarity:u8}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Collection{cards:[Owned;20]}
impl Default for Collection{fn default()->Self{Self{cards:[Owned::default();20]}}}
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Effects{
    pub power:f32,pub redline:f32,pub grip:f32,pub launch:f32,pub shift_lag:f32,
    pub bite:f32,pub fade:f32,pub cooling:f32,pub boost_multiplier:f32,pub wear:[f32;5],
}
impl Effects{
    pub fn apply(self,mut c:CarSpec)->CarSpec{
        let power_factor=|x:f32|1.+x/(1.+x*0.85);let reference=power_factor(c.power);let redline=c.redline;
        c.power=(c.power+self.power).clamp(-0.4,1.8);c.redline=(c.redline+self.redline).clamp(1200.,15000.);
        c.grip=(c.grip+self.grip).clamp(-0.35,0.75);c.launch=(c.launch+self.launch).clamp(0.,0.85);
        c.fuel_demand_scale*=power_factor(c.power)/reference.max(0.1)*c.redline/redline.max(1.);
        c.shift_lag=(c.shift_lag+self.shift_lag).clamp(-0.06,0.5);c.boost_psi=(c.boost_psi*(1.+self.boost_multiplier)).clamp(0.,c.maximum_boost_psi());c
    }
    pub fn wear_points(self)->[i16;5]{self.wear.map(|v|v.round().clamp(-25.,25.) as i16)}
    fn add(&mut self,id:u16,x:f32){
        match id{
            1=>{self.power+=0.035*x;self.wear[0]+=1.*x},
            2=>{self.power-=0.015*x;self.wear[0]-=1.*x},
            3=>{self.shift_lag-=0.010*x;self.wear[1]+=1.*x},
            4=>self.cooling+=0.12*x,
            5=>{self.wear[3]-=1.5*x;self.grip-=0.015*x},
            6=>{self.wear[4]-=1.5*x;self.wear[0]-=0.5*x},
            7=>{self.grip+=0.035*x;self.launch-=0.015*x},
            8=>{self.fade-=0.035*x;self.bite-=0.01*x},
            9=>{self.power+=0.10*x;self.wear[2]+=2.*x;self.wear[0]+=1.*x},
            10=>{self.redline+=200.*x;self.power+=0.035*x;self.wear[0]+=2.*x},
            11=>{self.shift_lag-=0.020*x;self.wear[1]+=2.*x},
            12=>{self.grip+=0.075*x;self.wear[3]+=2.*x},
            13=>{self.wear[3]-=2.*x;self.grip+=0.025*x},
            14=>{self.launch+=0.06*x;self.grip+=0.025*x;self.wear[2]+=2.*x},
            15=>{self.cooling+=0.15*x;self.fade-=0.05*x;self.bite-=0.04*x},
            16=>{self.bite+=0.08*x;self.fade+=0.04*x},
            17=>{self.cooling+=0.20*x;self.fade-=0.07*x;self.bite-=0.02*x},
            19|20=>{self.boost_multiplier+=0.08*x;self.wear[0]+=1.*x},
            _=>{}
        }
    }
}
impl Collection{
    pub fn owned(self,id:u16)->Owned{definition(id).map_or(Owned::default(),|d|self.cards[(d.id-1)as usize])}
    pub fn count(self)->u32{self.cards.iter().filter(|p|p.level>0).count()as u32}
    pub fn next(self,id:u16)->Option<Owned>{
        let def=definition(id)?;if def.id==KIT{return None}
        let old=self.owned(id);
        if promotion(id){if old.level==0{return None}let r=promoted_rarity(id)?;if r as u8<=old.rarity{return None}Some(Owned{level:old.level,rarity:r as u8})}
        else if old.level<MAX_LEVEL{Some(Owned{level:old.level+1,rarity:if old.level==0{def.rarity as u8}else{old.rarity}})}
        else{None}
    }
    pub fn obtain(&mut self,id:u16)->bool{
        let Some(next)=self.next(id)else{return false};let Some(def)=definition(id)else{return false};
        self.cards[(def.id-1)as usize]=next;true
    }
    pub fn offers(self,kits:u8,include_kit:bool)->Vec<(u16,u32)>{
        let mut out=vec![];
        for def in DEFINITIONS{
            if def.id==BOOST&&!TURBO_CATALOGUE_AVAILABLE{continue}
            if def.id==KIT {if include_kit&&kits<2{out.push((KIT,def.rarity.weight()));}continue}
            for id in [def.id,promotion_id(def.id,Rarity::Rare),promotion_id(def.id,Rarity::Epic),promotion_id(def.id,Rarity::Legendary)]{
                if let Some(n)=self.next(id){let weight=Rarity::from_id(n.rarity).weight();
                    out.push((id,weight));}
            }
        }
        out
    }
    pub fn effects(self,e:Equipment)->Effects{
        let mut out=Effects::default();
        for def in DEFINITIONS{
            let own=self.owned(def.id);if own.level==0||!e.satisfies(def.requirement){continue}
            let level=[0.,1.,1.60,2.0][own.level.min(MAX_LEVEL)as usize];out.add(def.id,level*Rarity::from_id(own.rarity).multiplier());
        }
        out
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn distinct_bonuses_accumulate_and_promotion_is_independent(){
        let mut c=Collection::default();assert!(c.obtain(1));let initial=c.effects(Equipment::default());
        assert!(c.obtain(9));assert!(c.effects(Equipment::default()).power>initial.power);
        assert!(c.obtain(promotion_id(1,Rarity::Rare)));assert_eq!(c.owned(1),Owned{level:1,rarity:2});
        assert!(c.obtain(1));assert_eq!(c.owned(1),Owned{level:2,rarity:2});assert_eq!(c.owned(9).level,1);
        assert!(c.obtain(1));assert!(!c.obtain(1));assert!(c.obtain(promotion_id(1,Rarity::Legendary)));assert!(!c.obtain(promotion_id(1,Rarity::Epic)));assert!(!c.obtain(promotion_id(1,Rarity::Legendary)));
        assert_eq!(c.owned(1),Owned{level:3,rarity:4});
    }
    #[test]fn inactive_equipment_requirements_never_remove_earned_cards(){
        let mut c=Collection::default();assert!(c.obtain(11));assert!(c.obtain(BOOST));assert!(c.obtain(promotion_id(BOOST,Rarity::Epic)));
        let no=c.effects(Equipment::default());assert_eq!(no,Effects::default());
        let yes=c.effects(Equipment{reinforced_clutch:true,turbo:true,..Default::default()});assert!(yes.shift_lag<0.);assert!(yes.boost_multiplier>0.);assert!(yes.wear[0]>0.);
        assert_eq!(c.effects(Equipment::default()),no);assert_eq!(c.owned(BOOST).rarity,3);
        assert!(c.offers(0,true).iter().any(|&(id,_)|base_id(id)==BOOST));
    }
    #[test]fn unowned_promotions_never_appear_but_owned_level_one_can_promote(){
        let mut c=Collection::default();assert!(c.offers(0,true).iter().all(|&(id,_)|!promotion(id)));assert!(c.obtain(1));
        assert!(c.offers(0,false).iter().any(|&(id,_)|id==201));
        let level=c.owned(1).level;assert!(c.obtain(201));assert_eq!(c.owned(1).level,level);
    }
}
