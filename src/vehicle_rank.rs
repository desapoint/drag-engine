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

thread_local!{static ESTIMATE_CACHE:std::cell::RefCell<std::collections::VecDeque<(CarSpec,u32,bool,Option<f32>)>>=std::cell::RefCell::new(std::collections::VecDeque::new());}
fn exact_et(car:CarSpec,forward_gears:u32,traction:bool)->Option<f32>{
    if let Some(et)=ESTIMATE_CACHE.with(|cache|cache.borrow().iter().find(|(c,g,t,_)|*c==car&&*g==forward_gears&&*t==traction).map(|x|x.3)){return et}
    let et=reference_result_with_traction(crate::civic::SEED,car,forward_gears,traction).and_then(|r|(r.foul==0).then_some(r.et-r.reaction));
    ESTIMATE_CACHE.with(|cache|{let mut cache=cache.borrow_mut();if cache.len()>=64{cache.pop_front();}cache.push_back((car,forward_gears,traction,et));});et
}
pub(crate) fn estimate_for_rules(healthy:CarSpec,current:CarSpec,forward_gears:u32,thresholds:Thresholds,traction:bool)->Option<Rating>{
    let et=|car|exact_et(car,forward_gears,traction);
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
