//! Provisional campaign balancing, separate from the race solver.
//! All ETs include the opponent's reaction; healthy rank uses driving ET.
use crate::{race::CarSpec,vehicle_rank::{Rank,Thresholds}};
pub const RANKS:[Rank;7]=[Rank::F,Rank::E,Rank::D,Rank::C,Rank::B,Rank::A,Rank::S];
pub const THRESHOLDS:[f32;6]=[16.15,14.5,13.5,12.5,11.5,10.5];
pub const WHEEL_THRESHOLDS:[f32;6]=[16.15,15.45,14.75,14.15,13.6,12.45];
pub fn wheel_thresholds()->Thresholds{Thresholds::new(WHEEL_THRESHOLDS).expect("ordered physical thresholds")}
pub fn thresholds()->Thresholds {Thresholds::new(THRESHOLDS).expect("ordered campaign thresholds")}
pub fn rank(tier:u32)->Option<Rank>{tier.checked_sub(1).and_then(|i|RANKS.get(i as usize)).copied()}
// Easy remains more forgiving, not a guaranteed victory.
pub const RIVAL_TIME_MULTIPLIER:[f32;3]=[1.005,0.985,0.955];
// A modest baseline handicap for the persistent mode, not an adaptive or
// guaranteed defeat. Bought progression changes opportunities, not rival dice.
pub const META_RIVAL_FACTOR:f32=0.995;
pub const FINAL_SEED:u32=0x5346_494e;
pub const FINAL_ET:f32=10.55;
// Final rivals have their own reference pace; a prepared build has a
// real advantage over an immediately qualified stock package.
pub const FINAL_TIME_MULTIPLIER:[f32;3]=[0.975,0.945,0.935];

// Physical-rule Easy rivals retain the tested F opener, with a static
// allowance once the starter bracket is passed. No player-state scaling.
pub const WHEEL_EASY_RIVAL_TIME_MULTIPLIER:f32=1.025;
pub const WHEEL_EASY_FINAL_TIME_MULTIPLIER:f32=1.015;
// M44: static physical D–S calibration. No scaling by player state,
// equipment, odds or previous results. F/E and Easy are unchanged.
pub const WHEEL_HARD_RIVAL_TIME_MULTIPLIER:f32=0.975;
pub const WHEEL_FINAL_TIME_MULTIPLIER:[f32;3]=[WHEEL_EASY_FINAL_TIME_MULTIPLIER,0.965,0.945];
pub fn rival_time_multiplier(physical:bool,difficulty:u32,tier:u32)->f32{
    if physical&&difficulty==0&&tier>=2{WHEEL_EASY_RIVAL_TIME_MULTIPLIER}else if physical&&difficulty==2&&tier>=3{WHEEL_HARD_RIVAL_TIME_MULTIPLIER}else{RIVAL_TIME_MULTIPLIER[difficulty as usize]}
}
pub fn final_time_multiplier(physical:bool,difficulty:u32)->f32{
    if physical{WHEEL_FINAL_TIME_MULTIPLIER[difficulty as usize]}else{FINAL_TIME_MULTIPLIER[difficulty as usize]}
}
/// Fixed current-roster Easy ordinary-tree curve, calibrated from actual
/// rank-specific terminal rivalry margins. Championship brackets and lane
/// spacing retain their original values; Normal/Hard and old journals are
/// unchanged. These constants never depend on car health or player history.
pub const ROSTER_EASY_TREE_TIME:[f32;7]=[1.005,1.025,1.030,1.035,1.040,1.050,1.060];
pub const ROSTER_EASY_FINAL_TIME:f32=1.055;
pub fn roster_tree_time_multiplier(physical:bool,difficulty:u32,tier:u32,roster:bool)->f32{
    if physical&&roster&&difficulty==0{ROSTER_EASY_TREE_TIME[(tier.clamp(1,7)-1)as usize]}else{rival_time_multiplier(physical,difficulty,tier)}
}
pub fn roster_final_time_multiplier(physical:bool,difficulty:u32,roster:bool)->f32{
    if physical&&roster&&difficulty==0{ROSTER_EASY_FINAL_TIME}else{final_time_multiplier(physical,difficulty)}
}
/// Experimental first-place prize bracket paces, absolute total ET before
/// the existing persistent-mode factor. A prize opponent should be within
/// the physically achievable range of an eligible E/B car, not faster than
/// the next rank's cutoff by construction. Other championship opponents,
/// all other editions, and the actual qualifying/final rules remain fixed.
pub fn prize_hard_opponent(tier:u32,difficulty:u32)->Option<f32>{
    match tier{2=>[16.15,16.02,15.90].get(difficulty as usize).copied(),
        5=>[14.45,14.26,14.12].get(difficulty as usize).copied(),_=>None}
}
pub const FINAL_TIER:u32=8;
pub const EDITION_WIN:[u32;7]=[50,50,110,145,185,230,280];
pub const EDITION_SECOND:[u32;7]=[35,35,80,110,140,175,215];
pub fn edition_reward(tier:u32,first:bool)->u32{
    (if first{EDITION_WIN}else{EDITION_SECOND})[(tier.clamp(1,7)-1)as usize]
}
// Central tunable economy/route pacing. The simulation, UI and benchmark
// reference the same compiled constants; the save rules version changes
// when a balance edit affects eligible competition.
pub const TREE_CREDIT_BASE:u32=36;
pub const RIVAL_CREDIT_BASE:u32=46;
pub const CHALLENGE_CREDIT_BASE:u32=44;
pub const MYSTERY_CREDIT_BASE:[u32;3]=[12,28,65];
pub const TREE_CREDIT_FLAT:u32=4;
pub const TREE_CREDIT_RANK_STEP:u32=12;
/// Current roster economy's routine maintenance floor. Mechanical
/// slip, thermal load, fatigue and risky parts/card effects are added
/// separately. This is a gameplay cadence, not real component life.
pub const ROSTER_SERVICE_WEAR:[u8;5]=[5,3,7,6,4];
pub const AUTO_TOP_PERCENT:u32=70;
pub const SECOND_CAR_WEIGHT_AFTER_MEDAL:usize=5;
pub fn tree_credits(tier:u32,base:u32)->u32{base+TREE_CREDIT_FLAT+TREE_CREDIT_RANK_STEP*tier.saturating_sub(2)}
/// Separate fictional whole-dollar rewards. These are initial calibration
/// values, not a conversion factor for legacy journal amounts.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CashReward { Race, Rival, Challenge, MysterySmall, MysteryMedium, MysteryOverflow, CardFallback }
impl CashReward {
    pub fn amount(self,version:crate::economy::EconomyVersion,tier:u32)->u32{
        use CashReward::*;
        let (legacy,dollars)=match self {
            Race=>(TREE_CREDIT_BASE,[900,1250,1800,2500,3400,4700,6500]),
            Rival=>(RIVAL_CREDIT_BASE,[1200,1700,2450,3400,4700,6500,8800]),
            Challenge=>(CHALLENGE_CREDIT_BASE,[1000,1400,2050,2850,3950,5400,7200]),
            MysterySmall=>(MYSTERY_CREDIT_BASE[0],[300,400,550,750,1000,1450,2000]),
            MysteryMedium=>(MYSTERY_CREDIT_BASE[1],[450,650,900,1250,1800,2500,3400]),
            MysteryOverflow=>(MYSTERY_CREDIT_BASE[2],[1000,1400,2000,2800,3900,5400,7300]),
            CardFallback=>(crate::card_rewards::CASH_FALLBACK,[350,500,700,1050,1450,2050,2800]),
        };
        if version==crate::economy::EconomyVersion::DollarV1{
            dollars[(tier.clamp(1,7)-1)as usize]
        }else{tree_credits(tier,legacy)}
    }
    pub fn mystery(index:usize)->Option<Self>{[Self::MysterySmall,Self::MysteryMedium,Self::MysteryOverflow].get(index).copied()}
}
pub fn edition_cash(version:crate::economy::EconomyVersion,tier:u32,first:bool)->u32{
    if version==crate::economy::EconomyVersion::LegacyCredits{return edition_reward(tier,first)}
    let tiers=if first{[3000,5000,7800,11000,16500,24000,34000]}else{[1600,2700,4200,6000,9000,13000,18500]};
    tiers[(tier.clamp(1,7)-1)as usize]
}
pub fn package_cash(version:crate::economy::EconomyVersion,tier:u32)->Option<u32>{
    let p=package(tier)?;
    Some(if version==crate::economy::EconomyVersion::DollarV1{[6500,9500,14000,20500,29500][(tier-3)as usize]}else{p.price})
}


#[derive(Clone,Copy)]
pub struct Tier {
    pub tree_et:f32,pub step:f32,pub reputation:u32,pub opponents:[f32;4],
}
pub const TIERS:[Tier;7]=[
    Tier{tree_et:20.8,step:0.13,reputation:50,opponents:[0.,18.95,16.8,19.8]},
    Tier{tree_et:20.7,step:0.38,reputation:65,opponents:[0.,17.55,15.,17.9]},
    Tier{tree_et:17.30,step:0.27,reputation:75,opponents:[0.,15.5,13.45,16.1]},
    Tier{tree_et:15.95,step:0.255,reputation:85,opponents:[0.,14.20,12.4,14.55]},
    Tier{tree_et:14.85,step:0.24,reputation:95,opponents:[0.,13.15,11.4,13.50]},
    Tier{tree_et:13.80,step:0.23,reputation:105,opponents:[0.,12.17,10.45,12.50]},
    Tier{tree_et:12.25,step:0.26,reputation:115,opponents:[0.,10.85,9.3,11.1]},
];
pub const WHEEL_TIERS:[Tier;7]=[
    Tier{tree_et:20.8,step:0.13,reputation:50,opponents:[0.,18.95,16.8,19.8]},
    Tier{tree_et:20.7,step:0.38,reputation:65,opponents:[0.,17.55,15.3,17.9]},
    Tier{tree_et:17.90,step:0.24,reputation:75,opponents:[0.,16.1,14.3,16.4]},
    Tier{tree_et:16.95,step:0.22,reputation:85,opponents:[0.,15.25,13.6,15.6]},
    Tier{tree_et:16.45,step:0.18,reputation:95,opponents:[0.,14.5,13.0,14.9]},
    Tier{tree_et:15.50,step:0.19,reputation:105,opponents:[0.,13.7,12.4,14.1]},
    Tier{tree_et:13.80,step:0.22,reputation:115,opponents:[0.,12.65,11.1,13.0]},
];
pub const WHEEL_FINAL_ET:f32=12.85;
pub fn wheel_tier(n:u32)->Tier{WHEEL_TIERS[(n.clamp(1,7)-1)as usize]}
pub fn tier(n:u32)->Tier{TIERS[(n.clamp(1,7)-1) as usize]}
/// Temporary complete-build workshop packages for Phase 1. These are
/// unbadged, simulated assemblies, not claimed OEM data or individual parts.
/// A new assembly replaces the previous calibration on the same car;
/// installed wear, inventory, independent reward perks and tires remain.
#[derive(Clone,Copy)]
pub struct Package{
    pub name:&'static str,pub price:u32,pub drive:f32,pub power:f32,pub grip:f32,pub spread:f32,
}
pub const PACKAGES:[Package;5]=[
    Package{name:"Préparation club",price:70,drive:0.62,power:0.25,grip:0.055,spread:0.88},
    Package{name:"Préparation sport",price:95,drive:0.72,power:0.32,grip:0.10,spread:0.93},
    Package{name:"Préparation compétition",price:120,drive:0.82,power:0.38,grip:0.15,spread:1.0},
    Package{name:"Préparation pro",price:150,drive:0.95,power:0.45,grip:0.20,spread:1.06},
    Package{name:"Préparation drag",price:190,drive:1.30,power:0.62,grip:0.32,spread:1.2},
];
pub fn package(n:u32)->Option<Package>{n.checked_sub(3).and_then(|i|PACKAGES.get(i as usize)).copied()}
pub fn apply(n:u32,mut car:CarSpec)->CarSpec{
    if let Some(p)=package(n){car.drive=p.drive;car.power=p.power;car.grip=p.grip;car.spread=p.spread;}
    car
}

#[cfg(test)]
mod pacing_tests {
    use super::*;
    #[test]
    fn current_easy_tree_and_final_curve_leaves_legacy_normal_hard_qualifiers_unchanged(){
        for tier in 1..=7{
            for difficulty in 0..=2{
                assert_eq!(roster_tree_time_multiplier(true,difficulty,tier,false),rival_time_multiplier(true,difficulty,tier));
                assert_eq!(roster_tree_time_multiplier(false,difficulty,tier,true),rival_time_multiplier(false,difficulty,tier));
                if difficulty!=0{assert_eq!(roster_tree_time_multiplier(true,difficulty,tier,true),rival_time_multiplier(true,difficulty,tier));}
            }
            assert!(roster_tree_time_multiplier(true,0,tier,true)*META_RIVAL_FACTOR>roster_tree_time_multiplier(true,1,tier,true));
        }
        for difficulty in 0..=2{
            assert_eq!(roster_final_time_multiplier(true,difficulty,false),final_time_multiplier(true,difficulty));
            assert_eq!(roster_final_time_multiplier(false,difficulty,true),final_time_multiplier(false,difficulty));
            if difficulty!=0{assert_eq!(roster_final_time_multiplier(true,difficulty,true),final_time_multiplier(true,difficulty));}
        }
        assert_eq!(ROSTER_EASY_TREE_TIME,[1.005,1.025,1.030,1.035,1.040,1.050,1.060]);
        assert!(ROSTER_EASY_FINAL_TIME*WHEEL_FINAL_ET>13.55&&ROSTER_EASY_FINAL_TIME*WHEEL_FINAL_ET<13.56);
    }
    #[test]
    fn physical_rank_and_final_calibration_keeps_legacy_and_difficulty_order() {
        for tier in 1..=7 {
            for difficulty in 0..=2 {
                assert_eq!(rival_time_multiplier(false,difficulty,tier),RIVAL_TIME_MULTIPLIER[difficulty as usize]);
                let expected=match (difficulty,tier) {
                    (0,2..=7)=>WHEEL_EASY_RIVAL_TIME_MULTIPLIER,
                    (2,3..=7)=>WHEEL_HARD_RIVAL_TIME_MULTIPLIER,
                    _=>RIVAL_TIME_MULTIPLIER[difficulty as usize],
                };
                assert_eq!(rival_time_multiplier(true,difficulty,tier),expected);
            }
            // Even the fresh persistent mode remains easier on the lower
            // difficulty than standard mode on the next higher difficulty.
            for difficulty in 0..2 {
                assert!(rival_time_multiplier(true,difficulty,tier)*META_RIVAL_FACTOR>rival_time_multiplier(true,difficulty+1,tier));
            }
        }
        for difficulty in 0..=2 {
            assert_eq!(final_time_multiplier(false,difficulty),FINAL_TIME_MULTIPLIER[difficulty as usize]);
            assert_eq!(final_time_multiplier(true,difficulty),WHEEL_FINAL_TIME_MULTIPLIER[difficulty as usize]);
        }
        assert_eq!(WHEEL_FINAL_TIME_MULTIPLIER,[1.015,0.965,0.945]);
        assert_eq!(WHEEL_HARD_RIVAL_TIME_MULTIPLIER,0.975);
        for difficulty in 0..2 {
            assert!(final_time_multiplier(true,difficulty)*META_RIVAL_FACTOR>final_time_multiplier(true,difficulty+1));
        }
    }
}
