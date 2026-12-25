//! Classify a vehicle using a reference quarter mile, not a player's record.
use crate::{civic::reference_result_with_traction, race::CarSpec};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rank { F, E, D, C, B, A, S }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thresholds {
    // Maximum ET in seconds for E, D, C, B, A and S, from slowest to fastest.
    max_et: [f32; 6],
}

impl Thresholds {
    pub fn new(max_et: [f32; 6]) -> Option<Self> {
        if max_et.iter().any(|&x| !x.is_finite() || x <= 0.)
            || max_et.windows(2).any(|w| w[0] <= w[1])
        {
            return None;
        }
        Some(Self { max_et })
    }

    pub fn classify(self, seconds: f32) -> Option<Rank> {
        if !seconds.is_finite() || seconds <= 0. {
            return None;
        }
        let met = self.max_et.iter().take_while(|&&limit| seconds <= limit).count();
        [Rank::F, Rank::E, Rank::D, Rank::C, Rank::B, Rank::A, Rank::S].get(met).copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rating {
    pub rank: Rank,
    pub healthy_et_seconds: f32,
    pub current_et_seconds: Option<f32>,
}

/// Match conditions, reference reaction, and shift rule for both runs.
/// No player's inputs or passed records participate in classification.
pub fn estimate(
    healthy: CarSpec,
    current: CarSpec,
    forward_gears: u32,
    thresholds: Thresholds,
) -> Option<Rating> {
    estimate_for_rules(healthy,current,forward_gears,thresholds,false)
}

thread_local!{static ESTIMATE_CACHE:std::cell::RefCell<std::collections::VecDeque<(CarSpec,u32,bool,bool,Option<f32>)>>=std::cell::RefCell::new(std::collections::VecDeque::new());}
fn exact_et(car:CarSpec,forward_gears:u32,traction:bool,model_shift:bool)->Option<f32>{
    if let Some(et)=ESTIMATE_CACHE.with(|cache|cache.borrow().iter().find(|(c,g,t,m,_)|*c==car&&*g==forward_gears&&*t==traction&&*m==model_shift).map(|x|x.4)){return et}
    let result=if model_shift{crate::civic::reference_result_model_shift(crate::civic::SEED,car,forward_gears,traction)}
    else{reference_result_with_traction(crate::civic::SEED,car,forward_gears,traction)};
    let et=result.and_then(|r|(r.foul==0).then_some(r.et-r.reaction));
    ESTIMATE_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.len()>=64{cache.pop_front();}cache.push_back((car,forward_gears,traction,model_shift,et));});et
}
pub(crate) fn estimate_for_rules(healthy:CarSpec,current:CarSpec,forward_gears:u32,thresholds:Thresholds,traction:bool)->Option<Rating>{
    estimate_with_policy(healthy,current,forward_gears,thresholds,traction,false)
}
/// Fixed showroom/eligibility reference using the model's real shift optimum
/// and traction-feedback solver, independent of the player's assists and RNG.
pub fn estimate_model_aware(healthy:CarSpec,current:CarSpec,forward_gears:u32,thresholds:Thresholds)->Option<Rating>{
    estimate_with_policy(healthy,current,forward_gears,thresholds,true,true)
}
fn estimate_with_policy(healthy:CarSpec,current:CarSpec,forward_gears:u32,thresholds:Thresholds,traction:bool,model_shift:bool)->Option<Rating>{
    let et=|car|exact_et(car,forward_gears,traction,model_shift);
    let healthy_et_seconds = et(healthy)?;
    Some(Rating {
        rank: thresholds.classify(healthy_et_seconds)?,
        healthy_et_seconds,
        current_et_seconds: et(current),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::civic::STOCK;

    #[test]
    fn acquired_mustang_rank_matches_real_assisted_solver_not_generic_early_shift() {
        use crate::{vehicle_platform::{ModelId,PlatformDrive},card_rewards::{Collection,Equipment,promotion_id,Rarity,KIT}};
        // Same card set from seed450 Easy, no-meta prize trace. A physical
        // stock GT with those earned effects is a standalone reproducible
        // fixture: no opponent or campaign outcome injected.
        let mut cards=Collection::default();
        for id in 1..=20{if id==KIT{continue}for _ in 0..3{assert!(cards.obtain(id));}assert!(cards.obtain(promotion_id(id,Rarity::Legendary)));}
        let d=PlatformDrive::new(ModelId::MustangGt15).unwrap();
        let c=cards.effects(Equipment::default()).apply(d.healthy_spec());
        let old=estimate_for_rules(c,c,6,crate::campaign::wheel_thresholds(),true).unwrap();
        let new=estimate_model_aware(c,c,6,crate::campaign::wheel_thresholds()).unwrap();
        let direct=crate::civic::reference_result_model_shift(crate::civic::SEED,c,6,true).unwrap();
        eprintln!("mustang reference old={:?} model={:?} direct={:.6}",old,new,direct.et-direct.reaction);
        assert!(old.healthy_et_seconds-new.healthy_et_seconds>3.);
        assert!(new.rank as u32>=Rank::A as u32);
        assert_eq!(new.healthy_et_seconds,direct.et-direct.reaction);
        // Cache must distinguish policies and old result remain exact.
        assert_eq!(old,estimate_for_rules(c,c,6,crate::campaign::wheel_thresholds(),true).unwrap());
    }

    #[test]
    fn model_aware_reference_handles_all_real_gear_families() {
        use crate::vehicle_platform::{ModelId,PlatformDrive};
        for id in [ModelId::Mazda3Gx,ModelId::ForteGtLimited,ModelId::ForteEx,ModelId::CruzeLs16,ModelId::WrxBase21,ModelId::SequentialCoupe]{
            let d=PlatformDrive::new(id).unwrap();let c=d.healthy_spec();let g=c.gears.transmission.forward_gears as u32;
            let result=estimate_model_aware(c,d.race_spec(),g,crate::campaign::wheel_thresholds()).unwrap();
            let direct=crate::civic::reference_result_model_shift(crate::civic::SEED,c,g,true).unwrap();
            eprintln!("{id:?} gear={g} rank={:?}, ET={:.3}",result.rank,result.healthy_et_seconds);
            assert_eq!(direct.foul,0);
            assert_eq!(result.healthy_et_seconds,direct.et-direct.reaction);
            assert!(result.current_et_seconds.unwrap().is_finite());
        }
    }

    #[test]
    fn purely_synthetic_thresholds_validate_boundaries_without_setting_game_balance() {
        let x = Thresholds::new([16.0, 14.0, 12.0, 10.0, 8.0, 6.0]).unwrap();
        assert_eq!(x.classify(16.1), Some(Rank::F));
        assert_eq!(x.classify(16.0), Some(Rank::E));
        assert_eq!(x.classify(12.0), Some(Rank::C));
        assert_eq!(x.classify(6.0), Some(Rank::S));
        assert_eq!(x.classify(f32::NAN), None);
        assert!(Thresholds::new([16., 14., 14., 10., 8., 6.]).is_none());
    }
    #[test]
    fn a_worn_mount_changes_estimated_time_but_never_eligibility_rank() {
        let worn = CarSpec { power: -0.20, drive: STOCK.drive * 0.88, ..STOCK };
        let test_thresholds=Thresholds::new([19.,17.,15.,13.,11.,9.]).unwrap();
        let before = estimate(STOCK, STOCK, 5, test_thresholds).unwrap();
        let after = estimate(STOCK, worn, 5, test_thresholds).unwrap();
        assert_eq!(before.rank, after.rank);
        assert_eq!(before.healthy_et_seconds, after.healthy_et_seconds);
        assert!(after.current_et_seconds.unwrap() > after.healthy_et_seconds);
        assert_eq!(estimate(STOCK, STOCK, 0, test_thresholds), None);
    }
}
