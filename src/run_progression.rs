//! One real, paid progression tree. Same catalog in both modes; balance and
//! the save's lifetime differ. No hidden affinity is active at level zero.
use crate::{card_rewards::{self,Collection, KIT},f_draft::{Limits,BASE_LIMITS}};
pub const COUNT:usize=6;
pub const MAX_LEVEL:[u8;COUNT]=[2,3,2,3,3,3];
pub const NAMES:[&str;COUNT]=["Choix supplémentaires","Blocages supplémentaires","Relances supplémentaires","Affinité de catégorie","Synergies mécaniques","Cartes acquises"];
pub const DESCRIPTIONS:[&str;COUNT]=[
    "+1 carte par offre / niveau","+1 blocage par run / niveau","+1 relance par run / niveau",
    "+20 % poids des catégories acquises / niveau","+25 % poids des synergies / niveau","+25 % poids des améliorations acquises / niveau",
];
// Starting balance is intentionally zero in both modes. Prices and accrual
// differ and must be calibrated with the full career, not by forcing wins.
pub const STANDARD_COST:[[u32;3];COUNT]=[[14,24,0],[6,10,16],[10,18,0],[8,14,22],[8,14,22],[10,18,26]];
pub const META_COST:[[u32;3];COUNT]=[[12,22,0],[5,9,14],[8,15,0],[7,12,20],[7,12,20],[9,16,23]];
pub const STANDARD_EARN:[u32;4]=[3,6,5,10]; // ordinary win, challenge, rival, championship qualification
pub const META_EARN:[u32;4]=[1,3,2,4];
// A harder ordinary race must offer a reason to accept its extra risk.
// Challenge nodes retain their own larger reward, never double-stacking.
pub const HARD_TREE_POINT_BONUS:u32=1;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct Progression{pub meta:bool,pub points:u32,pub levels:[u8;COUNT]}
impl Progression{
    pub fn from_start(meta:bool,points:u32,packed:u32)->Option<Self>{
        let levels=unpack(packed)?;
        if !meta&&(points!=0||levels!=[0;COUNT]){return None}
        Some(Self{meta,points,levels})
    }
    pub fn cost(self,index:usize)->Option<u32>{
        let level=*self.levels.get(index)?;if level>=MAX_LEVEL[index]{return None}
        Some(if self.meta{META_COST[index][level as usize]}else{STANDARD_COST[index][level as usize]})
    }
    pub fn buy(&mut self,index:usize)->bool{
        let Some(cost)=self.cost(index)else{return false};
        if self.points<cost{return false}
        self.points-=cost;self.levels[index]+=1;true
    }
    pub fn reward(self,kind:usize,hard_ordinary:bool)->u32{
        let values=if self.meta{META_EARN}else{STANDARD_EARN};
        values.get(kind).copied().unwrap_or(0)+if kind==0&&hard_ordinary{HARD_TREE_POINT_BONUS}else{0}
    }
    pub fn award(&mut self,kind:usize)->u32{self.award_race(kind,false)}
    pub fn award_race(&mut self,kind:usize,hard_ordinary:bool)->u32{
        let n=self.reward(kind,hard_ordinary);
        let old=self.points;self.points=self.points.saturating_add(n);self.points-old
    }
    pub fn draft_limits(self)->Limits{Limits{choices:BASE_LIMITS.choices+usize::from(self.levels[0]),bans:BASE_LIMITS.bans+self.levels[1],rerolls:BASE_LIMITS.rerolls+self.levels[2]}}
    pub fn packed(self)->u32{pack(self.levels)}
    /// Stable weights, never an eligibility override; neutral at zero.
    /// Different variants of one card remain grouped by its identity.
    pub fn weights(self,collection:Collection,weights:&mut[(u16,u32)]){
        if self.levels[3..]==[0;3]||collection.count()==0{return}
        let mut occupied=0u8;
        for d in card_rewards::DEFINITIONS{
            if collection.owned(d.id).level>0{occupied|=category(d.id)}
        }
        let bonus=|id:u16|{
            let base=card_rewards::base_id(id);
            if base==KIT{return 0}
            let cat=category(base);
            let same=if cat&occupied!=0{20*u32::from(self.levels[3])}else{0};
            let related=if complements(cat)&occupied!=0{25*u32::from(self.levels[4])}else{0};
            let upgrade=if collection.owned(base).level>0{25*u32::from(self.levels[5])}else{0};
            same+related+upgrade
        };
        if weights.iter().any(|&(id,_)|bonus(id)>0){
            for (id,w) in weights{*w=w.saturating_mul(100+bonus(*id));}
        }
    }
}
pub fn pack(levels:[u8;COUNT])->u32{levels.iter().enumerate().fold(0,|v,(i,&l)|v|u32::from(l)<<(i*4))}
pub fn unpack(packed:u32)->Option<[u8;COUNT]>{
    if packed>>24!=0{return None}
    let levels=std::array::from_fn(|i|((packed>>(i*4))&15)as u8);
    levels.iter().zip(MAX_LEVEL).all(|(&v,max)|v<=max).then_some(levels)
}
// Categories: engine, driveline, tire/launch, brakes/thermal, maintenance.
// Synergy is distinct: complementary categories, not a hidden odds floor.
fn category(id:u16)->u8{match id{1|2|9|10|19|20=>1,3|11=>2,5|7|12|13|14=>4,8|15|16|17=>8,4|6=>16,_=>0}}
fn complements(cat:u8)->u8{match cat{1=>2|4|16,2=>1|4,4=>1|2|8,8=>4|16,16=>1|8,_=>0}}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn point_purchase_is_atomic_and_limits_increase(){
        let mut p=Progression::default();assert!(!p.buy(0));
        for _ in 0..5{p.award(0);}assert_eq!(p.points,15);assert!(p.buy(0));
        assert_eq!(p.points,1);assert_eq!(p.draft_limits().choices,4);
        let old=p;assert!(!p.buy(0));assert_eq!(p,old);
        assert_eq!(unpack(p.packed()),Some(p.levels));assert!(Progression::from_start(false,1,p.packed()).is_none());
        assert!(Progression::from_start(true,p.points,p.packed()).is_some());
    }
    #[test]fn hard_ordinary_risk_reward_is_previewable_and_never_stacks(){
        for meta in [false,true]{
            let mut p=Progression{meta,..Default::default()};
            let base=p.reward(0,false);assert_eq!(p.reward(0,true),base+1);
            assert_eq!(p.reward(1,false),p.reward(1,true));
            assert!(p.reward(1,false)>p.reward(0,true));
            assert_eq!(p.award_race(0,true),base+1);assert_eq!(p.points,base+1);
            assert_eq!(p.reward(2,true),p.reward(2,false));
        }
    }
    #[test]fn purchased_bias_changes_only_weights_not_eligibility(){
        let mut c=Collection::default();assert!(c.obtain(1));let pool=c.offers(0,false);let mut actual=pool.clone();
        Progression::default().weights(c,&mut actual);assert_eq!(actual,pool);
        let p=Progression{meta:true,points:0,levels:[0,0,0,1,1,1]};
        p.weights(c,&mut actual);assert_eq!(pool.iter().map(|x|x.0).collect::<Vec<_>>(),actual.iter().map(|x|x.0).collect::<Vec<_>>());
        assert!(actual.iter().all(|&(_,w)|w>0));
        let w=|id|actual.iter().find(|&&x|x.0==id).unwrap().1;
        assert!(w(1)>w(4));assert!(w(3)>0);assert!(w(2)>w(8));
    }
}
