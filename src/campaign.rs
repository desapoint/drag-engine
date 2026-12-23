//! Provisional campaign balancing, separate from the race solver.
//! All ETs include the opponent's reaction; healthy rank uses driving ET.
use crate::{race::CarSpec,vehicle_rank::{Rank,Thresholds}};
pub const RANKS:[Rank;7]=[Rank::F,Rank::E,Rank::D,Rank::C,Rank::B,Rank::A,Rank::S];
pub const THRESHOLDS:[f32;6]=[16.15,14.5,13.5,12.5,11.5,10.5];
pub fn thresholds()->Thresholds {Thresholds::new(THRESHOLDS).expect("ordered campaign thresholds")}
pub fn rank(tier:u32)->Option<Rank>{tier.checked_sub(1).and_then(|i|RANKS.get(i as usize)).copied()}
pub const FINAL_SEED:u32=0x5346_494e;
pub const FINAL_ET:f32=10.15;
pub const FINAL_TIER:u32=8;
pub const EDITION_WIN:[u32;7]=[50,50,90,120,150,185,220];
pub const EDITION_SECOND:[u32;7]=[35,35,65,85,105,130,160];
pub fn edition_reward(tier:u32,first:bool)->u32{
    (if first{EDITION_WIN}else{EDITION_SECOND})[(tier.clamp(1,7)-1)as usize]
}
pub fn tree_credits(tier:u32,base:u32)->u32{base+8*tier.saturating_sub(2)}

#[derive(Clone,Copy)]
pub struct Tier {
    pub tree_et:f32,pub step:f32,pub reputation:u32,pub opponents:[f32;4],
}
pub const TIERS:[Tier;7]=[
    Tier{tree_et:20.8,step:0.13,reputation:50,opponents:[0.,18.7,16.8,19.8]},
    Tier{tree_et:20.7,step:0.45,reputation:65,opponents:[0.,17.55,15.,17.9]},
    Tier{tree_et:16.5,step:0.29,reputation:75,opponents:[0.,14.95,13.45,15.25]},
    Tier{tree_et:15.3,step:0.29,reputation:85,opponents:[0.,13.85,12.4,14.15]},
    Tier{tree_et:14.2,step:0.28,reputation:95,opponents:[0.,12.85,11.4,13.05]},
    Tier{tree_et:13.2,step:0.28,reputation:105,opponents:[0.,11.85,10.45,12.1]},
    Tier{tree_et:12.2,step:0.28,reputation:115,opponents:[0.,10.85,9.3,11.1]},
];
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
