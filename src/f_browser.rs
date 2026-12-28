//! Adapter for the offline F playtest; the numbers below are synthetic fixtures.
use std::cell::RefCell;
use crate::{
    championship::{PassTime, Standing},
    campaign,workshop::{self,FitQuote},
    economy::{self,EconomyVersion,parts as dollar},
    card_rewards::{self,Collection,Equipment,Effects},
    civic::STOCK,
    f_shutdown::{self,Hardware,Runoff},
    f_draft::{Draft, BASE_LIMITS},
    f_garage::{ClutchKind,RunningPartKind,Component, Garage, Policy, ReservedPart},
    f_run::{FRun, State},
    f_market::{Market,CAR_ID},
    f_tree::{Outcome, RaceNode, RewardKind, TreeSpec, seeded_tree},
    race::{Action, Frame, Phase, Race},
    driver_progress::{DriverProgress,PassSkills},
    vehicle_rank::{self,Rating},
};
const PARTS: [Component; 5] = [Component::Engine,Component::Gearbox,Component::Clutch,Component::Tires,Component::Fluids];
const DECK: [u16; 8] = [1,2,3,4,5,6,7,8];
const TRADEOFFS:[u16;9]=[9,10,11,12,13,14,15,16,17];
const REPAIR_KIT:u16=18;
// Reference opponent pace modifiers (relative to the current stage).
// These balance values are independent of the selected save difficulty.
const TREE_PACE_FACTOR:[f32;3]=[1.03,1.0,0.97];
const TREE_RIVAL_GAP_SECONDS:f32=0.05;
const CHALLENGE_ET_FACTOR:f32=0.92;
// Mystery rewards are determined by a separate, frozen seeded draw.
// Cash fallback preserves jackpot value if both rescue-kit slots are full.
const MYSTERY_REWARD_CUTOFF:[u32;2]=[50,85];
fn mystery_roll(seed:u32,tier:u32,number:u32,node:u16)->u32{
    let mut z=seed ^ tier.wrapping_mul(0x9e37_79b9) ^ number.wrapping_mul(0x85eb_ca6b)
        ^ u32::from(node).wrapping_mul(0xc2b2_ae35) ^ 0xa9df_02c1;
    z=(z^(z>>16)).wrapping_mul(0x21f0_aaad);z=(z^(z>>15)).wrapping_mul(0x735a_2d97);z^=z>>15;
    let roll=z%100;
    if roll<MYSTERY_REWARD_CUTOFF[0]{1}else if roll<MYSTERY_REWARD_CUTOFF[1]{2}else{3}
}
const DIAG_COMPONENTS:[Component;3]=[Component::Tires,Component::Engine,Component::Clutch];
const DIAG_TICKS:[u32;3]=[1,1,2];
const DIAG_LIMITS:[u8;3]=[60,60,52];
#[derive(Clone,Copy,Default)]
struct Inspection { results:[u8;3], known:u16 }

#[derive(Clone,Copy)]
struct BrakeProfile{bite:f32,fade:f32,cooling:f32}
fn brake_profile(pads:u16)->BrakeProfile{
    match pads{
        15=>BrakeProfile{bite:0.84,fade:0.26,cooling:1.18}, // Endurance: less cold bite.
        16=>BrakeProfile{bite:1.16,fade:0.84,cooling:0.83}, // Sprint: more bite, faster fade.
        17=>BrakeProfile{bite:1.00,fade:0.46,cooling:1.48}, // Vented: added mass.
        _=>BrakeProfile{bite:1.,fade:0.60,cooling:1.},
    }
}
fn extra_wear(perks:[u16;3])->[u8;5]{
    [if perks[0]==10{3}else{0},if perks[0]==11{2}else{0},if perks[0]==9{4}else{0},
     match perks[1]{12=>5,13=>2,14=>8,_=>0},0]
}
const FIXTURE: Policy = Policy {
    starting_credits: 24, job_credits: 12, job_ticks: 2, ticks_per_day: 8, service_ticks: 1,
    prices:[55,42,26,22,12], standard_ticks:16, express_ticks:8, express_cost:10,
    wear_per_pass: [7,5,12,8,6],
};
#[derive(Clone,Copy)]
enum Active { Tree(u16), Heat(usize), Final }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct WorkshopJob { part:Option<ReservedPart>, tune:Option<crate::powertrain_ecu::Tune>, differential:Option<u8>, manual_build:bool, suspension:Option<crate::chassis_tuning::SuspensionTune>, ready_at:u64, self_install:bool }
struct Session {
    vehicle_progression:bool,vehicle_prizes:u128,acquisition_model:bool,locked_prizes:[Option<crate::vehicle_platform::ModelId>;2],prize_awarded:u8,fleet:crate::vehicle_platform::Fleet,platform_shop:crate::platform_workshop::SpecialistWorkshop,
    progression:crate::run_progression::Progression,progression_grant:u32,
    workshop_jobs:[Option<WorkshopJob>;2],ecu_diagnostic:Option<(u32,usize,u64)>,mechanic_xp:u32,workshop_enabled:bool,
    packages:[u32;2],final_score:[u32;2],final_race:bool,driver:DriverProgress,pass_skills:PassSkills,driver_targets:[f32;8],
    seed:u32, difficulty:u32, assists:u32, route_model:u32, green_wait:u32, launch_delay:u32, run:FRun, garage:Garage, draft:Draft, race:Race, active:Option<Active>,
    driver_times:[f32;4], standings:Vec<Standing>, reward:u32, result:u32, reputation:u32,
    tier:u32, tree_number:u32, highest_tier:u32, rank_preference:u32, race_tier:u32, edition:u32, medals:u32, exhaust:u32, cards:[u16;2], market:Market,
    mystery_awards:Vec<(u32,u32,u16,u32)>,
    second:bool, modified:bool, parked_health:[u8;5], rating:Option<Rating>, pit_ticks:u32, runoff:Runoff, runoff_profile:[f32;5],
    revised_launch:bool, strict_launch:bool, two_step:[u32;2], reward_model:u32, cumulative:Collection, reward_cash:u32, perks:[[u16;3];2], kits:u8, offers:u32, job_available:bool,last_regular_job_day:Option<u64>, inspection:[Inspection;2],
}
fn state(s:State)->u32 { match s { State::Free=>0,State::TreePass=>1,State::Championship{..}=>2,
    State::ChampionshipTie=>3,State::Qualified(_)=>4,State::RunLost=>5,State::Final{..}=>2,State::Completed=>6 } }
fn prize(r:RewardKind)->u32 { match r {RewardKind::Credits=>1,RewardKind::PartCards=>2,RewardKind::Challenge=>3,RewardKind::Mystery=>4} }
fn time(s:f32)->PassTime { PassTime::from_seconds(s).unwrap_or(PassTime::NoTime) }
fn expanded_tree(base:u16, forks:[RewardKind;2], upper:[RewardKind;2], shortcut_reputation:u32)->TreeSpec {
    use RewardKind::{Credits as C,PartCards as P};
    let n=|id,reward_kind|RaceNode{id:base+id,reward_kind};
    // Preserve the old race IDs, reward types, and every previously valid path.
    let links=[(1,2),(1,3),(2,101),(2,4),(3,4),(3,102),(101,5),(4,5),(4,103),(4,6),
        (102,6),(5,104),(5,7),(103,7),(6,7),(6,105)];
    TreeSpec {
        stages:vec![vec![n(1,C)],vec![n(2,forks[0]),n(3,forks[1])],vec![n(101,C),n(4,P),n(102,P)],
            vec![n(5,upper[0]),n(103,C),n(6,upper[1])],vec![n(104,P),n(7,C),n(105,P)]],
        links:links.into_iter().map(|(a,b)|(base+a,base+b)).collect(),
        rival_id:base+8,shortcut_reputation,
    }
}
impl Session {
    fn new(seed:u32)->Self { Self::configured(seed,1,0) }
    fn configured(seed:u32,difficulty:u32,assists:u32)->Self {
        Self::configured_route(seed,difficulty,assists,1)
    }
    fn configured_route(seed:u32,difficulty:u32,assists:u32,route_model:u32)->Self {
        use RewardKind::{Credits as C,PartCards as P};
        let tree=if route_model==2 {seeded_tree(seed,0,50)}else{expanded_tree(0,[C,P],[C,P],50)};
        let mut s=Self {
            vehicle_progression:false,vehicle_prizes:0,acquisition_model:false,locked_prizes:[None;2],prize_awarded:0,fleet:Default::default(),platform_shop:Default::default(),
            workshop_jobs:[None;2],ecu_diagnostic:None,mechanic_xp:0,workshop_enabled:false,progression:Default::default(),progression_grant:0,packages:[0;2],final_score:[0;2],final_race:false,driver:DriverProgress::default(),pass_skills:PassSkills::default(),driver_targets:[0.;8],
            seed,difficulty,assists,route_model,green_wait:0,launch_delay:0,run:FRun::new(tree).unwrap(),
            garage:Garage::new(FIXTURE).unwrap(),draft:Draft::new(seed.into(),BASE_LIMITS),
            race:Race::new(seed,STOCK,19.4,1.),active:None,driver_times:[0.,18.7,16.8,19.8],
            standings:vec![],reward:0,result:0,reputation:0,tier:1,tree_number:1,highest_tier:1,rank_preference:0,race_tier:1,edition:1,medals:0,exhaust:0,cards:[0;2],market:Market::new(seed),
            mystery_awards:Vec::new(),second:false,modified:false,parked_health:[100;5],rating:None,pit_ticks:0,runoff:Runoff::default(),runoff_profile:[0.;5],revised_launch:true,strict_launch:false,two_step:[0;2],reward_model:1,cumulative:Collection::default(),reward_cash:0,perks:[[0;3];2],kits:0,offers:0,job_available:true,last_regular_job_day:None,inspection:[Inspection::default();2],
        };
        s.rate(); s
    }
    fn configured_starter(seed:u32,difficulty:u32,assists:u32,route_model:u32,model:crate::vehicle_platform::ModelId)->Option<Self>{
        Self::configured_starter_with_economy(seed,difficulty,assists,route_model,model,EconomyVersion::LegacyCredits)
    }
    // Explicitly versioned constructor; legacy entry points retain their old contract.
    fn configured_starter_with_economy(seed:u32,difficulty:u32,assists:u32,route_model:u32,model:crate::vehicle_platform::ModelId,version:EconomyVersion)->Option<Self>{
        use crate::vehicle_platform::{Fleet,ModelId,StarterOffer};
        let offer=StarterOffer::by_model(model)?;
        let mut s=Self::configured_route(seed,difficulty,assists,route_model);
        s.garage=Garage::new_with_economy(Policy{starting_credits:version.starter_remaining(offer)?,job_credits:version.job_pay(FIXTURE.job_credits),..FIXTURE},version).ok()?;
        // Exactly one financed starter. The inaccessible legacy Garage
        // remains only the shared wallet/calendar, not an owned spare car.
        s.fleet=Fleet::starter_with_economy(model,version)?;
        if model==ModelId::CivicLegacy{s.rate();return Some(s)}
        s.workshop_enabled=true;s.garage.enable_workshop_pricing();
        s.platform_shop.register(&s.fleet,1).ok()?;
        s.rate();Some(s)
    }
    // Old direct-fit opcodes still exist for replay. Dollar sessions cannot
    // bypass labor through them, even before workshop mode is enabled.
    fn direct_fit(&mut self,labor:u32,fit:impl FnOnce(&mut Garage)->Result<(),crate::f_garage::Error>)->bool{
        if self.garage.economy()==EconomyVersion::LegacyCredits{return fit(&mut self.garage).is_ok()}
        let mut trial=self.garage.clone();
        if trial.debit(labor).is_err()||fit(&mut trial).is_err(){return false}
        self.garage=trial;true
    }
    fn cash_reward(&self,kind:campaign::CashReward,tier:u32)->u32{kind.amount(self.garage.economy(),tier)}
    fn workshop_fee(&self,fee: economy::ServiceFee)->u32{
        fee.amount(self.garage.economy())
    }
    fn job_fit_quote(&self,legacy:FitQuote,fee:economy::ServiceFee)->FitQuote{
        FitQuote{labor:self.workshop_fee(fee),..legacy}
    }
    fn wheel_pair_quote(&self)->FitQuote{self.job_fit_quote(workshop::wheel_pair_quote(),economy::ServiceFee::WheelPair)}
    fn brake_trio_quote(&self)->FitQuote{self.job_fit_quote(workshop::brake_trio_quote(),economy::ServiceFee::BrakeTrio)}
    fn crank_pair_quote(&self)->FitQuote{self.job_fit_quote(workshop::crank_pair_quote(),economy::ServiceFee::CrankPair)}
    fn differential_quote(&self,weld:bool)->FitQuote{self.job_fit_quote(workshop::differential_quote(weld),if weld{economy::ServiceFee::WeldShop}else{economy::ServiceFee::DifferentialTune})}
    fn manual_build_quote(&self)->FitQuote{self.job_fit_quote(workshop::manual_build_quote(),economy::ServiceFee::ManualBuildLabor)}
    fn suspension_tune_quote(&self)->FitQuote{self.job_fit_quote(workshop::suspension_tune_quote(),economy::ServiceFee::SuspensionTune)}
    fn catalogue_fit_quote(&self,key:u32)->Option<FitQuote>{
        workshop::catalogue_quote(key)?;
        if let Some(&c)=PARTS.get(key as usize){return Some(self.garage.generic_fit_quote(c))}
        if let Some(k)=key.checked_sub(100).and_then(ClutchKind::from_id).filter(|k|k.compatible()){return Some(self.garage.clutch_fit_quote(k))}
        key.checked_sub(200).and_then(RunningPartKind::from_id).filter(|k|k.compatible()).map(|k|self.garage.running_fit_quote(k))
    }
    fn market_price(&self,l:crate::f_market::Listing)->u32{
        if self.garage.economy()==EconomyVersion::DollarV1{
            if l.id==CAR_ID{return 7_400}
            if let Some(k)=RunningPartKind::from_id(l.running_kind.into()){
                return economy::used_material(dollar::running_material(k),l.running_health)
            }
            if l.id==3{
                return ClutchKind::from_id(l.clutch_kind.into()).map_or(0,|k|economy::used_material(dollar::clutch_material(k),l.clutch_health))
            }
            return l.id.checked_sub(1).and_then(|i|PARTS.get(i as usize)).map_or(0,|&c|dollar::generic_material(c)*90/100)
        }
        let price=l.part_price();
        let labor=if let Some(k)=RunningPartKind::from_id(l.running_kind.into()).filter(|k|k.compatible()){
            self.garage.running_fit_quote(k).labor
        }else if l.running_kind!=0{0}
        else if l.id==3{ClutchKind::from_id(l.clutch_kind.into()).filter(|k|k.compatible()).map_or(0,|k|self.garage.clutch_fit_quote(k).labor)}
        else if let Some(c)=l.id.checked_sub(1).and_then(|i|PARTS.get(i as usize)){self.garage.generic_fit_quote(*c).labor}
        else{0};
        let material=self.garage.part_only(price,labor);
        if !self.workshop_enabled{return material}
        // A worn low-cost market offer cannot cost less than its immediate
        // resale quote after splitting off a fixed labor fee.
        let resale=if let Some(k)=RunningPartKind::from_id(l.running_kind.into()){
            self.garage.running_resale_amount(k,l.running_health)
        }else if l.id==3{
            ClutchKind::from_id(l.clutch_kind.into()).map_or(0,|k|self.garage.clutch_resale_amount(k,l.clutch_health))
        }else{0};
        if resale>0{material.max(resale.saturating_add(1))}else{material}
    }
    fn tuning_points(&self)->u16 { self.cards[usize::from(self.modified)] }
    fn build_for_points(&self,points:u16)->crate::race::CarSpec { Self::build_points_on(&self.garage,self.modified,points,self.packages[usize::from(self.modified)]) }
    fn build_points_on(garage:&Garage,modified:bool,points:u16,package:u32)->crate::race::CarSpec {
        let mut car=campaign::apply(package,STOCK);
        if package==0 {car.power+=if modified{0.23}else{0.};car.grip+=if modified{0.024}else{0.};}
        crate::race::CarSpec {
            power: car.power + 0.007 * f32::from(points) ,
            induction_kind:garage.fitted_induction().kind.induction_kind(),
            boost_psi:garage.fitted_induction().kind.boost_psi(),
            fuel_pump:garage.fuel_capacity(3,true), fuel_injectors:garage.fuel_capacity(4,true), cooling:garage.cooling_hardware(true),clutch:garage.clutch_hardware(true),gears:garage.gear_hardware(true),wheels:garage.wheel_hardware(true,false),internals:garage.internal_hardware(true),
            grip: car.grip,
            shift_lag:STOCK.shift_lag+garage.healthy_clutch_lag()+garage.gear_shift_lag(),
            ..car
        }
    }
    fn build_for_perks(&self,p:[u16;3])->crate::race::CarSpec{
        Self::build_perks_on(&self.garage,self.modified,self.tuning_points(),p,self.packages[usize::from(self.modified)])
    }
    fn build_perks_on(garage:&Garage,modified:bool,points:u16,p:[u16;3],package:u32)->crate::race::CarSpec {
        let mut car=Self::build_points_on(garage,modified,points,package);
        match p[0]{
            9=>car.power+=0.14,
            10=>{car.power+=0.06;car.redline+=400.;},
            11=>{car.drive*=1.05;car.spread*=0.93;},
            _=>{},
        }
        car.grip+=match p[1]{12=>0.11,13=>0.065,14=>0.17,_=>0.};
        if p[1]==14{car.drive*=0.99;}
        if p[2]==17{car.drive*=0.98;}
        car
    }
    fn installed(&self)->[u16;3]{self.perks[usize::from(self.modified)]}
    fn platform_drive(&self)->Option<crate::vehicle_platform::PlatformDrive>{self.fleet.active().drivetrain}
    fn equipment(&self)->Equipment{
        if let Some(d)=self.platform_drive(){
            let c=d.race_spec();Equipment{turbo:c.induction_kind==1,supercharger:c.induction_kind==2,..Default::default()}
        }else{Equipment::fitted(&self.garage)}
    }
    fn current_setup(&self,healthy:crate::race::CarSpec)->Option<crate::race::CarSpec>{
        if let Some(d)=self.platform_drive(){d.can_race().then(||self.current_card_effects().apply(d.race_spec()))}
        else{self.garage.current_setup(healthy)}
    }
    fn build(&self)->crate::race::CarSpec {
        if let Some(d)=self.platform_drive(){return self.current_card_effects().apply(d.healthy_spec())}
        if self.reward_model==3{let mut c=self.cumulative.effects(self.equipment()).apply(self.build_for_points(self.tuning_points()));c.wheels.enabled=true;self.garage.ecu_calibration().apply(c)}
        else{self.build_for_perks(self.installed())}
    }
    fn preview_collection(&self,id:u16)->Option<Collection>{
        let mut collection=self.cumulative;
        if id!=0&&id!=REPAIR_KIT&&!collection.obtain(id){return None}
        Some(collection)
    }
    fn current_card_effects(&self)->Effects{
        if self.reward_model==3{self.cumulative.effects(self.equipment())}else{Effects::default()}
    }
    fn open_cumulative_offer(&mut self)->bool{
        self.offers+=1;
        let include_kit=(self.offers+self.seed%3)%3==0;
        let mut weights=self.cumulative.offers(self.kits,include_kit);self.progression.weights(self.cumulative,&mut weights);
        let eligible=weights.iter().map(|&(id,_)|id).collect::<Vec<_>>();
        self.draft.set_weights(&weights);
        match self.draft.open(&eligible){
            Ok(_)=>true,
            Err(crate::f_draft::Error::EmptyPool)=>false,
            Err(e)=>panic!("unexpected cumulative offer: {e:?}"),
        }
    }
    // Mystery nodes use a separate draw: no reroll/ban charge or advance
    // of the regular draft's RNG. The same eligibility rules apply.
    fn mystery_card(&mut self,node:u16)->Option<u16>{
        let mut weights=self.cumulative.offers(self.kits,false);self.progression.weights(self.cumulative,&mut weights);
        weights.retain(|&(id,_)|!self.draft.is_banned(id));
        let eligible=weights.iter().map(|&(id,_)|id).collect::<Vec<_>>();
        let mut draw=crate::f_draft::Draft::new(u64::from(self.seed)^u64::from(self.tier).wrapping_mul(0x9e3779b97f4a7c15)^u64::from(self.tree_number).wrapping_mul(0xd1b54a32d192ed03)^u64::from(node).wrapping_mul(0x94d049bb133111eb),crate::f_draft::Limits{choices:1,bans:0,rerolls:0});
        draw.set_weights(&weights);
        let id=*draw.open(&eligible).ok()?.first()?;
        assert!(self.cumulative.obtain(id));self.rate();Some(id)
    }
    fn projected(&self,id:u16)->Option<([u16;3],crate::race::CarSpec)>{
        if self.reward_model==3{
            let collection=self.preview_collection(id)?;
            if let Some(d)=self.platform_drive(){return Some(([0;3],collection.effects(self.equipment()).apply(d.healthy_spec())))}
            return Some(([0;3],self.garage.ecu_calibration().apply(collection.effects(Equipment::fitted(&self.garage)).apply(self.build_for_points(self.tuning_points())))))
        }
        let mut p=self.installed();
        if id==0 || id==REPAIR_KIT {return Some((p,self.build()));}
        if self.reward_model==1 && (1..=8).contains(&id){
            return Some((p,self.build_for_points(self.tuning_points().saturating_add(id).min(32))));
        }
        if self.reward_model!=2 || !TRADEOFFS.contains(&id){return None;}
        p[usize::from((id-9)/3)]=id;
        Some((p,self.build_for_perks(p)))
    }
    fn preview_launch_slip(&self,c:crate::race::CarSpec)->f32{
        let mut race=Race::new(crate::civic::SEED,c,20.,1.);
        race.configure_launch(true,0);
        if self.reward_model>=2{race.configure_traction_feedback();}
        let mut f=race.step_controlled(Action::Stage,1.);
        while !f.green{f=race.step_controlled(Action::None,1.);}
        let mut peak=race.step_controlled(Action::Launch,1.).slip;
        for _ in 0..120{peak=peak.max(race.step_controlled(Action::None,1.).slip);}
        peak*100.
    }
    fn vehicle_stat(&self,id:u16,key:u32)->f32{
        if id!=0 && !self.draft.visible().is_some_and(|v|v.contains(&id)){return -1.;}
        let Some((p,mut healthy))=self.projected(id) else{return -1.;};healthy.wheels.enabled=self.reward_model==3;
        if id==0 && (30..35).contains(&key){return self.runoff_profile[(key-30) as usize];}
        if let Some(d)=self.platform_drive(){
            let c=d.condition();let effects=self.preview_collection(id).unwrap_or(self.cumulative).effects(self.equipment());
            let current=effects.apply(d.race_spec());
            let mut base=self.garage.service_wear();base[0]+=d.induction_service_surcharge();
            let wear=d.career_service_wear(base,effects.wear_points());
            return match key{
                0=>self.rating_for(healthy).map_or(-1.,|r|r.rank as u32 as f32+1.),
                2=>healthy.redline,
                3=>if d.can_race(){self.preview_launch_slip(current)}else{-1.},
                45=>if d.can_race(){self.platform_reference(healthy,current,d.gears().transmission.forward_gears as u32).and_then(|r|r.current_et_seconds).unwrap_or(-1.)}else{-1.},
                4=>current.wheels.peak_mu,
                9=>wear[3]as f32,10=>wear[2]as f32,13=>wear[0]as f32,14=>wear[1]as f32,20=>wear[4]as f32,
                6..=8=>{let a=d.brake_axles(self.preview_collection(id).unwrap_or(self.cumulative).effects(self.equipment()));
                    match key{6=>0.7*a[0].bite*a[0].clamp+0.3*a[1].bite*a[1].clamp,
                        7=>0.7*a[0].fade+0.3*a[1].fade,_=>0.7*a[0].cooling+0.3*a[1].cooling}},
                11=>c.tire_health*100.,12=>d.service_health(2).unwrap_or(0.)*100.,16=>self.kits.saturating_add(u8::from(id==REPAIR_KIT)).min(2).into(),
                18=>healthy.shift_lag,19=>healthy.launch,22=>current.boost_psi,23=>current.fuel_pump.min(current.fuel_injectors)*100.,
                25=>current.cooling.radiator*100.,26=>current.cooling.oil*100.,27=>current.cooling.charge*100.,
                28=>(0..=40).map(|i|{let(n,r)=crate::race::dyno_third_uncapped(healthy,healthy.redline*i as f32/40.,1.);n/r}).fold(0.,f32::max),
                29=>healthy.clutch.nominal_nm,35=>healthy.clutch.inertia,36=>healthy.gears.gearbox_nm,37=>healthy.gears.axle_nm,38=>healthy.gears.final_scale,
                40..=41=>c.tire_temperature[(key-40)as usize],42=>healthy.wheels.inertia_kgm2,43..=44=>c.tire_temperature[(key-41)as usize],
                _=>-1.
            }
        }
        let current=self.garage.current_setup(healthy);
        let hardware=self.garage.fitted_running(true).kind;
        let (bite,fade,cooling)=hardware.brake_profile();
        let effect=if self.reward_model==3{self.preview_collection(id).expect("validated card").effects(Equipment::fitted(&self.garage))}else{Effects::default()};
        let tuned=if self.reward_model==3{BrakeProfile{bite:(1.+effect.bite).clamp(0.35,1.8),fade:(0.60+effect.fade).clamp(0.,0.96),cooling:(1.+effect.cooling).clamp(0.35,2.5)}}else{brake_profile(p[2])};
        let brake=if self.garage.split_brakes(){
            let a=self.garage.axle_hardware(tuned.bite,tuned.fade,tuned.cooling);
            BrakeProfile{bite:0.7*a[0].bite*a[0].clamp+0.3*a[1].bite*a[1].clamp,fade:0.7*a[0].fade+0.3*a[1].fade,cooling:0.7*a[0].cooling+0.3*a[1].cooling}
        }else{BrakeProfile{bite:bite*tuned.bite,fade:(fade+tuned.fade-0.60).clamp(0.,0.96),cooling:cooling*tuned.cooling}};
        let wear=if self.reward_model==3{effect.wear_points()}else{extra_wear(p).map(i16::from)};
        let adjusted=|base:u8,i:usize|(i16::from(base)+wear[i]).clamp(0,100)as f32;
        let condition=|part|self.garage.condition(part) as f32;
        let grip=0.88+healthy.grip-effect.grip-(if self.packages[usize::from(self.modified)]>0{STOCK.grip}else{self.build_for_points(0).grip}) + (self.garage.fitted_running(false).kind.grip_factor()-1.) - 0.10*(1.-condition(Component::Tires)/100.) - 0.09*(1.-f32::from(self.garage.chassis())/100.);
        let health=if self.garage.split_brakes(){1.}else{0.16+0.84*self.garage.brake_health() as f32/100.};
        let brake_force=8.5*(0.21+0.79*health)*brake.bite;
        match key{
            0=>if id==0{self.rating}else{self.rating_for(healthy)}.map_or(-1.,|r|r.rank as u32 as f32+1.),
            1=>current.map_or(-1.,|c|{let peak=|car:crate::race::CarSpec|(0..=40).map(|i|{let (nm,ratio)=crate::race::dyno_third(car,car.redline*i as f32/40.);nm/ratio}).fold(0.,f32::max);100.*peak(c)/peak(STOCK).max(1.)}),
            2=>healthy.redline,
            3=>current.map_or(-1.,|c|self.preview_launch_slip(c)),
            45=>self.rating_for(healthy).and_then(|r|r.current_et_seconds).unwrap_or(-1.),
            4=>grip,
            5=>brake_force,
            6=>brake.bite,
            7=>brake.fade,
            8=>brake.cooling,
            9=>adjusted(self.garage.fitted_running(false).kind.tire_wear(self.garage.service_wear()[3]),3),
            10=>adjusted(self.garage.clutch_wear(),2),
            11=>condition(Component::Tires),
            12=>condition(Component::Clutch),
            13=>adjusted(self.garage.service_wear()[0].saturating_add(self.garage.fitted_induction().kind.engine_wear() as u8),0),
            14=>adjusted(self.garage.service_wear()[1],1),
            15=>100.*healthy.spread/STOCK.spread,
            16=>self.kits.saturating_add(u8::from(id==REPAIR_KIT)).min(2).into(),
            18=>healthy.shift_lag,
            19=>healthy.launch,
            20=>adjusted(self.garage.service_wear()[4],4),
            21=>effect.grip,
            22=>current.map_or(-1.,|c|c.boost_psi),
            23=>healthy.fuel_pump.min(healthy.fuel_injectors)*100.,
            25=>healthy.cooling.radiator*100.,26=>healthy.cooling.oil*100.,27=>healthy.cooling.charge*100.,
            24=>current.map_or(-1.,|c|{let (_,ratio,_)=crate::race::fuel_delivery(c,1.,crate::race::boost_at(c,c.redline),1.);ratio*100.}),
            28=>(0..=40).map(|i|{let (nm,ratio)=crate::race::dyno_third_uncapped(healthy,healthy.redline*i as f32/40.,1.);nm/ratio}).fold(0.,f32::max),
            29=>healthy.clutch.nominal_nm,
            35=>healthy.clutch.inertia,
            36=>healthy.gears.gearbox_nm,37=>healthy.gears.axle_nm,38=>healthy.gears.final_scale,40=>self.garage.wheel_hardware(false,true).temperatures[0],41=>self.garage.wheel_hardware(false,true).temperatures[1],42=>healthy.wheels.inertia_kgm2,43=>self.garage.tire_temperatures()[2],44=>self.garage.tire_temperatures()[3],39=>{let peak=(0..=40).map(|i|{let (nm,r)=crate::race::dyno_third_uncapped(healthy,healthy.redline*i as f32/40.,1.);nm/r}).fold(0.,f32::max);peak*crate::race::axle_reduction(healthy,1)*healthy.gears.mesh_eff},
            _=>-1.,
        }
    }
    fn platform_reference(&self,healthy:crate::race::CarSpec,current:crate::race::CarSpec,forward_gears:u32)->Option<Rating>{
        // New acquisition journals opt in to model-aware classification.
        // The historical reference remains untouched for older journals,
        // and the Civic's separate reference path is unchanged.
        if self.acquisition_model {
            vehicle_rank::estimate_model_aware(healthy,current,forward_gears,campaign::wheel_thresholds())
        }else{
            vehicle_rank::estimate_for_rules(healthy,current,forward_gears,campaign::wheel_thresholds(),true)
        }
    }
    fn rating_for(&self,healthy:crate::race::CarSpec)->Option<Rating> {
        if let Some(d)=self.platform_drive(){
            let current=self.current_setup(healthy);let mut r=self.platform_reference(healthy,current.unwrap_or(healthy),d.gears().transmission.forward_gears as u32)?;
            if current.is_none(){r.current_et_seconds=None;}Some(r)
        }else{self.rating_on(&self.garage,healthy)}
    }
    fn rating_on(&self,garage:&Garage,healthy:crate::race::CarSpec)->Option<Rating>{
        let mut healthy=healthy;healthy.wheels.enabled=self.reward_model==3;let current=garage.current_setup(healthy);
        let healthy=crate::race::CarSpec{grip:garage.nominal_tire_grip(healthy.grip),..healthy};
        let test=if self.reward_model==3{campaign::wheel_thresholds()}else{campaign::thresholds()};
        let mut rating=vehicle_rank::estimate_for_rules(healthy,current.unwrap_or(healthy),5,test,self.reward_model>=2);
        if current.is_none() {
            if let Some(r)=rating.as_mut() {r.current_et_seconds=None;}
        }
        rating
    }
    /// UI preview only; swaps the parked condition and parts on an owned copy
    /// of the garage. No active car, monetary state, journal or RNG is mutated.
    fn projected_rank(&self,i:usize)->u32{
        if i>1||(i==1&&!self.second){return 0}
        if i==usize::from(self.modified){return self.rating.map_or(0,|r|r.rank as u32+1)}
        let mut garage=self.garage.clone();let mut parked=self.parked_health;
        garage.swap_condition(&mut parked);
        let spec=if self.reward_model==3{self.cumulative.effects(Equipment::fitted(&garage)).apply(Self::build_points_on(&garage,i==1,self.cards[i],self.packages[i]))}else{Self::build_perks_on(&garage,i==1,self.cards[i],self.perks[i],self.packages[i])};
        self.rating_on(&garage,garage.ecu_calibration().apply(spec)).map_or(0,|r|r.rank as u32+1)
    }
    fn rate(&mut self) { self.rating=self.rating_for(self.build()); }
    fn rotate_market(&mut self) {
        let condition=|i:usize| if i==6 {self.garage.brake_health()}else{self.garage.condition(PARTS[i])};
        let weak=[0,1,2,3,4,6].into_iter().min_by_key(|&i|condition(i)).filter(|&i|condition(i)<100);
        self.market.rotate_weighted(weak,self.second,if self.medals!=0{campaign::SECOND_CAR_WEIGHT_AFTER_MEDAL}else{1});
    }
    fn advance_tree(&mut self)->bool {
        if !matches!(self.run.state(),State::Qualified(_)) {return false;}
        // Championship qualification unlocks the rank ceiling, but does not
        // consume/replace an unfinished route. The player may lower the cap
        // before its next generation boundary.
        self.highest_tier=self.highest_tier.max((self.edition+1).min(7));
        self.run.resume_after_qualification().unwrap();
        self.result=0;self.reward=0;self.standings.clear();
        true
    }
    fn set_rank_preference(&mut self,rank:u32)->bool {
        if self.run.state()!=State::Free || (rank!=0 && rank>=self.highest_tier) || rank==self.rank_preference{return false;}
        self.rank_preference=rank;
        true
    }
    fn rank_ceiling(&self)->u32{
        if self.rank_preference==0{self.highest_tier}else{self.rank_preference.min(self.highest_tier)}.max(1)
    }
    fn draw_next_rank(&self,variant:u32)->u32{
        let cap=self.rank_ceiling();
        let mut mixed=variant^0x71e2759b;
        mixed=(mixed^(mixed>>16)).wrapping_mul(0x21f0aaad);
        mixed=(mixed^(mixed>>15)).wrapping_mul(0x735a2d97);mixed^=mixed>>15;
        if cap==1||mixed%100<campaign::AUTO_TOP_PERCENT{cap}else{1+(mixed/100)%(cap-1)}
    }
    /// Only a won rival finishes the current route. Preserve garage, market,
    /// draft, rank unlocks and earned reputation; choose one new seeded tree.
    fn loop_tree(&mut self) {
        let salt=self.run.path_signature(self.garage.time());
        self.tree_number=self.tree_number.saturating_add(1);
        let variant=self.seed ^ salt.wrapping_mul(0x9e3779b9)
            ^ self.tree_number.wrapping_mul(0x85eb_ca6b) ^ self.tier.wrapping_mul(0xc2b2_ae35);
        self.tier=self.draw_next_rank(variant);
        let tree_seed=variant;
        // Node IDs may wrap after thousands of trees; the global generation
        // number disambiguates history. No cap on the number of playable trees.
        let base=100+((self.tree_number-2)%3000) as u16;
        let shortcut=self.reputation.saturating_add(self.pace_tier(self.tier).reputation);
        use RewardKind::{Credits as C,PartCards as P};
        let forks=if tree_seed&4==0 {[C,P]}else{[P,C]};
        let tree=if self.route_model==2 {seeded_tree(tree_seed,base,shortcut)}
            else {expanded_tree(base,forks,[forks[1],forks[0]],shortcut)};
        self.run=FRun::new(tree).expect("valid repeated tree");
    }
    // Stable per-tree labels. Shuffle the ordinary lanes only: a challenge
    // retains its separate reward and 8% pace modifier, not a stacked bonus.
    // One ordinary lane = Normal; two or more guarantee an easy/hard choice
    // across the stage. Extra lanes are Normal.
    fn tree_level(&self,stage:usize,index:usize)->u32 {
        let nodes=self.run.stage(stage);
        let Some(node)=nodes.get(index) else {return 0};
        if node.reward_kind==RewardKind::Challenge{return 4;}
        if node.reward_kind==RewardKind::Mystery{return 0;}
        if self.route_model!=2{return 2;}
        let mut order:Vec<usize>=nodes.iter().enumerate().filter(|(_,n)|matches!(n.reward_kind,RewardKind::Credits|RewardKind::PartCards)).map(|(i,_)|i).collect();
        if order.len()<2{return 2;}
        let mut random=self.seed ^ self.tier.wrapping_mul(0x9e37_79b9)
            ^ self.tree_number.wrapping_mul(0x85eb_ca6b)
            ^ (stage as u32).wrapping_mul(0xc2b2_ae35)
            ^ u32::from(nodes[0].id).wrapping_mul(0x27d4_eb2d);
        for i in (1..order.len()).rev(){
            random=random.wrapping_add(0x9e37_79b9);
            let mut z=random;z=(z^(z>>16)).wrapping_mul(0x21f0_aaad);
            z=(z^(z>>15)).wrapping_mul(0x735a_2d97);z^=z>>15;
            order.swap(i,z as usize%(i+1));
        }
        if order[0]==index{1}else if order[1]==index{3}else{2}
    }
    fn tree_base_et(&self,local:f32)->f32{
        let t=self.pace_tier(self.tier);t.tree_et-local*t.step
    }
    fn tree_target_et(&self,stage:usize,id:u16)->f32 {
        if id==self.run.rival_id(){return self.tree_base_et(8.)*self.tree_rival_scale(self.tier);}
        let local=if self.route_model==2 {[1.,2.5,4.,5.5,7.][stage.min(4)]}
            else if id>=100{match id%10 {1|2=>4.,3=>6.,_=>7.}}
            else{(id%10)as f32};
        let base=self.tree_base_et(local);
        let level=self.run.stage(stage).iter().position(|n|n.id==id)
            .map_or(2,|i|self.tree_level(stage,i));
        let et=if self.route_model!=2 {base}
            else if level==4 {base*CHALLENGE_ET_FACTOR}
            else { (base*TREE_PACE_FACTOR[(level.clamp(1,3)-1) as usize]).max(self.tree_base_et(8.)+TREE_RIVAL_GAP_SECONDS) };
        et*self.tree_rival_scale(self.tier)
    }
    fn pace_tier(&self,n:u32)->campaign::Tier{if self.reward_model==3{campaign::wheel_tier(n)}else{campaign::tier(n)}}
    fn tree_rival_scale(&self,tier:u32)->f32 {campaign::roster_tree_time_multiplier(self.reward_model==3,self.difficulty,tier,self.acquisition_model)*if self.progression.meta{campaign::META_RIVAL_FACTOR}else{1.}}
    fn rival_scale(&self,tier:u32)->f32 { campaign::rival_time_multiplier(self.reward_model==3,self.difficulty,tier) * if self.progression.meta {campaign::META_RIVAL_FACTOR}else{1.} }
    fn prepare(&mut self, a:Active, et:f32) {
        // A map selection must not change the championship's shutdown
        // geometry. Preserve the existing direct-entry F/E fixture track.
        self.final_race=matches!(a,Active::Final);
        self.race_tier=match a{Active::Tree(_)=>self.tier,Active::Heat(_)=>self.edition,Active::Final=>7};
        let healthy=self.build();
        let tuning=self.current_setup(healthy).expect("checked operability");
        let i=match a {Active::Tree(id)=>u32::from(id),Active::Heat(other)=>32+other as u32,Active::Final=>0};
        let stage_seed=if self.final_race{campaign::FINAL_SEED}else{self.seed ^ i.wrapping_mul(6107)};
        self.race=Race::new(stage_seed,tuning,et,1.);
        self.race.configure_launch(self.revised_launch,if self.platform_drive().is_some(){0}else{self.two_step[usize::from(self.modified)]});
        if self.platform_drive().is_some(){self.race.configure_shift_assist(self.assists&2!=0);}
        self.race.configure_strict_launch_motion(self.strict_launch);
        if self.reward_model>=2{self.race.configure_traction_feedback();}
        self.race.set_rival_reaction([0.22,0.13,0.075][self.difficulty as usize]);
        self.green_wait=0;
        self.launch_delay=self.driver.launch_delay(stage_seed);
        self.pass_skills=PassSkills::default();
        self.driver_targets=std::array::from_fn(|gear|self.race.driver_shift_optimum(gear));
        self.active=Some(a);self.result=0;self.reward=0;self.reward_cash=0;
    }
    fn drain_ai(&mut self) {
        while let Some((a,b))=self.run.next_pairing() {
            if a==0 || b==0 { break; }
            self.run.report_next_heat(time(self.driver_times[a]),time(self.driver_times[b])).unwrap();
        }
        self.standings=self.run.standings().unwrap_or_default();
        if state(self.run.state()) != 2 { self.garage.set_in_event(false); }
    }
    fn safety_missing(&self,tier:u32)->u32{if let Some(d)=self.platform_drive(){d.safety_missing(tier)}else{self.garage.safety_missing(tier)}}
    fn busy(&self,car:usize)->bool{self.workshop_jobs[car].is_some()}
    fn active_ready(&self)->bool{self.platform_shop.available_for_race(self.fleet.active().id)&&if let Some(d)=self.platform_drive(){d.can_race()&&!self.workshop_jobs.iter().flatten().any(|j|j.self_install)}else{!self.busy(usize::from(self.modified))&&self.garage.can_start_pass()}}
    fn work_due(&self,car:usize)->u32{
        self.workshop_jobs.get(car).copied().flatten().map_or(0,|j|
            j.ready_at.saturating_sub(self.garage.time()).min(u32::MAX as u64) as u32)
    }
    fn start_work(&mut self,op:u32,arg:u32)->bool{
        if arg>u16::MAX as u32{return false}
        let car=usize::from(self.modified);
        if self.busy(car){return false}
        let self_install=matches!(op,40|42|44|56|91|93);
        let quote:Option<FitQuote>=match op{
            39|40 if arg==0=>Some(self.garage.generic_fit_quote(Component::Tires)),
            39|40=>self.garage.running_spares().iter().find(|p|u32::from(p.id)==arg&&p.kind.compatible()&&p.health>0).map(|p|self.garage.running_fit_quote(p.kind)),
            41|42 if arg==0=>Some(self.garage.generic_fit_quote(Component::Clutch)),
            41|42=>self.garage.clutch_spares().iter().find(|p|u32::from(p.id)==arg&&p.kind.compatible()&&p.health>0).map(|p|self.garage.clutch_fit_quote(p.kind)),
            90|91=>self.garage.pair_for_wheels(arg as u16).map(|_|self.wheel_pair_quote()),
            92|93=>self.garage.trio_for_brakes(arg as u16).map(|_|self.brake_trio_quote()),
            55|56=>self.garage.pair_for_crank(arg as u16).map(|_|self.crank_pair_quote()),
            43|44=>PARTS.get(arg as usize).copied().map(|c|self.garage.generic_fit_quote(c)),
            _=>None,
        };
        let Some(quote)=quote else{return false};
        if self_install&&!quote.self_available(self.mechanic_xp){return false}
        // Transactional reserve+pay: insufficient funds, incompatible parts,
        // stale IDs or full inventory leave the entire career untouched.
        let mut trial=self.garage.clone();
        let reserved=match op{
            39|40=>trial.reserve_running(arg as u16),
            41|42=>trial.reserve_clutch(arg as u16),
            90|91=>trial.reserve_wheel_pair(arg as u16),
            92|93=>trial.reserve_brake_trio(arg as u16),
            55|56=>trial.reserve_crank_pair(arg as u16),
            43|44=>trial.reserve_generic(PARTS[arg as usize]),
            _=>return false
        };
        let Ok(part)=reserved else{return false};
        if !self_install&&trial.debit(quote.labor).is_err(){return false}
        let duration=if self_install{quote.self_ticks}else{quote.professional_ticks};
        let ready_at=trial.time().saturating_add(u64::from(duration));
        self.garage=trial;self.workshop_jobs[car]=Some(WorkshopJob{part:Some(part),tune:None,differential:None,manual_build:false,suspension:None,ready_at,self_install});
        // A DIY job consumes the character's entire time window. There is
        // no opportunity to start races or jobs in the elapsed interval.
        if self_install{self.garage.workshop_elapsed(duration);}
        true
    }
    fn ecu_candidate(&self,t:crate::powertrain_ecu::Tune)->crate::race::CarSpec{
        let c=self.cumulative.effects(self.equipment()).apply(self.build_for_points(self.tuning_points()));
        let c=crate::powertrain_ecu::Calibration{enabled:true,tune:t}.apply(c);
        self.garage.current_setup(c).unwrap_or(c)
    }
    fn start_ecu_work(&mut self,op:u32,arg:u32)->bool{
        use crate::powertrain_ecu as ecu;
        let car=usize::from(self.modified);
        if !self.garage.ecu_enabled()||self.busy(car){return false}
        let self_install=op!=59;
        let tune=if op==61{
            if !self.garage.programmable_ecu(){return false}
            let Some(t)=ecu::Tune::decode(arg)else{return false};
            // Only electronically controlled turbo boost is adjustable.
            if self.garage.fitted_induction().kind.induction_kind()!=1&&t.boost!=100{return false}
            t
        }else{
            if op==60&&self.mechanic_xp<ecu::DIY_XP{return false}
            let Some(t)=ecu::Tune::preset(arg,self.garage.internal_hardware(false))else{return false};t
        };
        if tune==self.garage.ecu_calibration().tune{return false}
        if !self_install&&self.garage.debit(self.workshop_fee(economy::ServiceFee::EcuTune)).is_err(){return false}
        let duration=if op==61{1}else if self_install{ecu::DIY_TICKS}else{ecu::PRESET_TICKS};
        self.workshop_jobs[car]=Some(WorkshopJob{part:None,tune:Some(tune),differential:None,manual_build:false,suspension:None,ready_at:self.garage.time()+u64::from(duration),self_install});
        self.ecu_diagnostic=None;
        if self_install{self.garage.workshop_elapsed(duration);}
        true
    }
    fn start_differential_work(&mut self,op:u32,arg:u32)->bool{
        let car=usize::from(self.modified);
        let weld=matches!(op,74|75);
        let diy=matches!(op,73|75);
        if self.busy(car)||if weld{arg!=0}else{arg>2}{return false}
        let mode=if weld{3}else{arg as u8};
        if !self.garage.can_differential_work(mode){return false}
        let q=self.differential_quote(weld);
        if diy&&!q.self_available(self.mechanic_xp){return false}
        let cost=if diy{if weld{self.workshop_fee(economy::ServiceFee::WeldMaterial)}else{0}}else{q.labor};
        if self.garage.debit(cost).is_err(){return false}
        let duration=if diy{q.self_ticks}else{q.professional_ticks};
        self.workshop_jobs[car]=Some(WorkshopJob{part:None,tune:None,differential:Some(mode),manual_build:false,suspension:None,ready_at:self.garage.time()+u64::from(duration),self_install:diy});
        if diy{self.garage.workshop_elapsed(duration);}
        true
    }
    fn start_manual_build(&mut self,diy:bool,arg:u32)->bool{
        let car=usize::from(self.modified);
        let q=self.manual_build_quote();
        if arg!=0||self.busy(car)||!self.garage.can_manual_build()||diy&&!q.self_available(self.mechanic_xp){return false}
        let cost=self.workshop_fee(economy::ServiceFee::ManualBuildMaterial)+if diy{0}else{q.labor};
        if self.garage.debit(cost).is_err(){return false}
        let duration=if diy{q.self_ticks}else{q.professional_ticks};
        self.workshop_jobs[car]=Some(WorkshopJob{part:None,tune:None,differential:None,manual_build:true,suspension:None,ready_at:self.garage.time()+u64::from(duration),self_install:diy});
        if diy{self.garage.workshop_elapsed(duration);}
        true
    }
    fn start_suspension_work(&mut self,op:u32,arg:u32)->bool{
        let car=usize::from(self.modified);let diy=op==80;
        if self.busy(car)||!self.garage.adjustable_suspension(){return false}
        let Some(t)=crate::chassis_tuning::SuspensionTune::decode(arg)else{return false};
        if self.garage.suspension_custom()==Some(t){return false}
        let q=self.suspension_tune_quote();if diy&&!q.self_available(self.mechanic_xp){return false}
        if !diy&&self.garage.debit(q.labor).is_err(){return false}
        let duration=if diy{q.self_ticks}else{q.professional_ticks};
        self.workshop_jobs[car]=Some(WorkshopJob{part:None,tune:None,differential:None,manual_build:false,suspension:Some(t),ready_at:self.garage.time()+u64::from(duration),self_install:diy});
        if diy{self.garage.workshop_elapsed(duration);}true
    }
    fn finish_due_work(&mut self){
        let original=self.modified;
        let now=self.garage.time();
        let mut changed=false;
        if self.platform_shop.complete_count(now)>0||self.platform_shop.jobs().iter().any(|j|j.ready_at<=now)||self.platform_shop.services().iter().any(|j|j.ready_at<=now){changed=true;}
        self.mechanic_xp=self.mechanic_xp.saturating_add(self.platform_shop.complete_count(now));
        self.platform_shop.settle(&mut self.fleet,now);
        for car in 0..2{
            if !self.workshop_jobs[car].is_some_and(|j|j.ready_at<=now){continue}
            let job=self.workshop_jobs[car].take().unwrap();
            if self.modified!=(car==1){self.garage.swap_condition(&mut self.parked_health);self.modified=car==1;}
            if let Some(part)=job.part{
                let inspected=self.garage.complete_reserved(part);self.service_inspection(inspected);
                if job.self_install{self.mechanic_xp=self.mechanic_xp.saturating_add(1);}
            }
            if let Some(tune)=job.tune{self.garage.set_ecu_tune(tune);self.ecu_diagnostic=None;}if let Some(mode)=job.differential{self.garage.complete_differential_work(mode);}if job.manual_build{self.garage.complete_manual_build();if job.self_install{self.mechanic_xp=self.mechanic_xp.saturating_add(1);}}if let Some(tune)=job.suspension{self.garage.set_suspension_custom(tune);}
            // Repeated calibration changes cannot be used to farm free XP.
            changed=true;
        }
        if self.modified!=original{self.garage.swap_condition(&mut self.parked_health);self.modified=original;}
        if changed{self.rate();}
    }
    fn recovery_job(&self)->bool {
        if let Some(d)=self.platform_drive(){
            if self.active_ready()||!self.platform_shop.available_for_race(self.fleet.active().id){return false}
            if self.fleet.cars().iter().any(|v|v.id!=self.fleet.active().id&&self.platform_shop.available_for_race(v.id)&&v.drivetrain.map_or_else(||!self.busy(usize::from(self.modified))&&self.garage.can_start_pass(),|other|other.can_race())){return false}
            let cost:u32=(0..crate::platform_upgrade::TARGETS).filter(|&i|d.service_health(i)==Some(0.)).filter_map(|i|self.platform_shop.service_quote(&self.fleet,&self.garage,self.fleet.active().id,i)).map(|(m,q)|m+if q.self_available(self.mechanic_xp){0}else{q.labor}).sum();
            return self.garage.credits()<cost+if d.condition().fuel_l<0.25{if self.garage.economy()==EconomyVersion::DollarV1{self.fleet.active_refuel_quote(self.garage.economy()).unwrap_or(0)}else{2}}else{0};
        }
        if self.workshop_jobs.iter().any(Option::is_some)||self.active_ready() || (self.second && self.parked_health.iter().all(|&v|v>0) && self.garage.parked_brake_health()>0 && self.garage.parked_chassis()>0 && self.garage.parked_fuel_operable()) {return false;}
        let brakes=if self.garage.split_brakes(){11..=16}else{1..=1};
        let failed_internals=(19..=23).filter(|&i|self.garage.internal_family_enabled(i)&&self.garage.fitted_family(i).health==0);
        let internal_cost:u32=failed_internals.clone().filter(|&i|!self.garage.has_usable_family(i)).map(|i|self.garage.running_quote(self.garage.fitted_family(i).kind,false).0).sum();
        let internal_labor:u32=failed_internals.map(|i|{let q=self.garage.running_fit_quote(self.garage.fitted_family(i).kind);if q.self_available(self.mechanic_xp){0}else{q.labor}}).sum();
        let shaft_failed=self.garage.shafts_enabled()&&self.garage.fitted_family(38).health==0;
        let shaft_cost=if shaft_failed&&!self.garage.has_usable_family(38){self.garage.running_quote(RunningPartKind::StockHalfshafts,false).0}else{0};
        let shaft_labor=if shaft_failed&&!self.garage.running_fit_quote(RunningPartKind::StockHalfshafts).self_available(self.mechanic_xp){self.garage.running_fit_quote(RunningPartKind::StockHalfshafts).labor}else{0};
        let fuel_cost=if self.garage.chassis_parts_enabled()&&self.garage.fuel_remaining_l()<0.25{self.garage.refuel_quote()}else{0};
        let missing_cost:u32=internal_cost+shaft_cost+fuel_cost+PARTS.into_iter().filter(|&p|
            self.garage.condition(p)==0 && self.garage.stock(p)==0 &&
            !(p==Component::Clutch&&self.garage.has_usable_clutch()) &&
            !(p==Component::Tires&&self.garage.has_usable_running(false)) && !(p==Component::Gearbox&&self.garage.has_usable_family(9)) &&
            !self.garage.orders().iter().any(|o|o.component==p))
            .map(|p|self.garage.quote_order(p,false).0).sum::<u32>()
            + brakes.clone().filter(|&i|self.garage.fitted_family(i).health==0&&!self.garage.has_usable_family(i)).map(|i|self.garage.running_quote(self.garage.fitted_family(i).kind,false).0).sum::<u32>()+if self.garage.chassis()==0{self.garage.chassis_quote()}else{0}
            +(3..=5).chain([8,10]).filter(|&i|self.garage.fitted_family(i).health==0&&!self.garage.has_usable_family(i)).map(|i|self.garage.running_quote(match i{3=>RunningPartKind::StockPump,4=>RunningPartKind::StockInjectors,8=>RunningPartKind::StockFlywheel,10=>RunningPartKind::StockDifferential,_=>RunningPartKind::StockRadiator},false).0).sum::<u32>();
        let labor: u32=internal_labor+shaft_labor+PARTS.into_iter().filter(|&p|self.garage.condition(p)==0).map(|p|{
            let q=self.garage.generic_fit_quote(p);if q.self_available(self.mechanic_xp){0}else{q.labor}
        }).sum::<u32>()+brakes.filter(|&i|self.garage.fitted_family(i).health==0).map(|i|{let q=self.garage.running_fit_quote(self.garage.fitted_family(i).kind);if q.self_available(self.mechanic_xp){0}else{q.labor}}).sum::<u32>()
        +(3..=5).chain([8,10]).filter(|&i|self.garage.fitted_family(i).health==0).map(|i|{let q=self.garage.running_fit_quote(self.garage.fitted_family(i).kind);if q.self_available(self.mechanic_xp){0}else{q.labor}}).sum::<u32>();
        self.garage.credits()<missing_cost.saturating_add(if self.workshop_enabled{labor}else{0})
    }
    fn regular_job_day(&self)->u64{self.garage.time()/u64::from(FIXTURE.ticks_per_day)}
    fn regular_job_available(&self)->bool{
        if self.acquisition_model{self.last_regular_job_day!=Some(self.regular_job_day())}else{self.job_available}
    }
    fn limited_job_available(&self)->bool {
        self.active.is_none()&&self.draft.visible().is_none()&&self.run.state()==State::Free
            &&(self.regular_job_available()||self.recovery_job())
    }
    fn inspection(&self)->Inspection {self.inspection[usize::from(self.modified)]}
    fn inspection_mut(&mut self)->&mut Inspection {&mut self.inspection[usize::from(self.modified)]}
    fn clear_inspection(&mut self){*self.inspection_mut()=Inspection::default();}
    fn service_inspection(&mut self,part:usize) {
        let i=self.inspection_mut();
        i.known|=1<<part;
        for (test,c) in DIAG_COMPONENTS.iter().enumerate(){
            if *c as usize==part {i.results[test]=0;}
        }
    }
    fn inspect(&mut self,test:usize)->bool{
        if test>=DIAG_COMPONENTS.len()||self.inspection().results[test]!=0{return false;}
        if self.garage.inspect(DIAG_TICKS[test]).is_err(){return false;}
        let part=DIAG_COMPONENTS[test];
        let result=if self.garage.condition(part)<=DIAG_LIMITS[test] || part==Component::Clutch&&self.garage.clutch_overload_observed() {2} else {1};
        self.inspection_mut().results[test]=result;
        // A response check is an indication, not a measurement of hidden engine wear.
        if part!=Component::Engine {self.inspection_mut().known|=1<<(part as usize);}
        true
    }
    fn observed_condition(&self)->u32 {
        if !self.active_ready(){return 2;}
        if let Some(d)=self.platform_drive(){return u32::from((0..crate::platform_upgrade::TARGETS).any(|i|d.service_health(i).is_some_and(|h|h<=0.6)));}
        if self.garage.clutch_overload_observed(){return 3;}
        let degraded=DIAG_COMPONENTS.iter().zip(DIAG_LIMITS).any(|(&c,limit)|self.garage.condition(c)<=limit)
            || (self.garage.shafts_enabled()&&self.garage.fitted_family(38).health<=60) || (self.garage.service_enabled()&&(30..35).any(|i|self.garage.fitted_family(i).health<=60)) || (self.garage.airpath_enabled()&&(27..30).any(|i|self.garage.fitted_family(i).health<=60)) || (self.garage.intake_enabled()&&self.garage.fitted_family(26).health<=60) || (self.garage.ignition_enabled()&&self.garage.fitted_family(25).health<=60) || ((19..=23).any(|i|self.garage.internal_family_enabled(i)&&self.garage.fitted_family(i).health<=60)) || self.garage.fitted_family(5).health<=60 || self.garage.fitted_family(6).health<=60 || self.garage.fitted_family(7).health<=60 || self.garage.fitted_family(8).health<=60 || self.garage.fitted_family(10).health<=60 || self.garage.powertrain_heat().coolant>103. || self.garage.powertrain_heat().oil>120. || self.garage.fitted_family(3).health<=60 || self.garage.fitted_family(4).health<=60 || self.garage.fitted_induction().health<=60 || self.garage.brake_health()<=60 || self.garage.chassis()<=65 || self.garage.condition(Component::Fluids)<=60 || self.garage.condition(Component::Gearbox)<=60;
        u32::from(degraded)
    }
    fn vehicle_unlock(&self,model:crate::vehicle_platform::ModelId)->bool{
        if model==crate::vehicle_platform::ModelId::CivicLegacy{return false}
        // The current roster consists of source-backed production trims.
        // Six topology fixtures stay addressable for old journals and tests,
        // but they are not ordinary showroom acquisitions in new careers.
        if self.acquisition_model&&!model.is_daily_roster(){return false}
        if !self.vehicle_progression{return true}
        match model.factory_class(){
            2=>self.medals!=0,
            3=>self.medals&0b1111100!=0&&self.fleet.highest_class()>=2,
            4=>self.medals&0b1110000!=0&&self.fleet.highest_class()>=3,
            _=>false
        }
    }
    fn final_vehicle_ok(&self)->bool{!self.vehicle_progression||self.fleet.active_class()>=3}
    fn prize_slot(edition:u32)->Option<usize>{match edition{2=>Some(0),5=>Some(1),_=>None}}
    fn vehicle_prize_offer(&self,edition:u32)->Option<crate::vehicle_platform::ModelId>{
        use crate::vehicle_platform::ModelId::*;
        if !self.vehicle_progression{return None}
        let slot=Self::prize_slot(edition)?;
        if !self.acquisition_model{return Some(if edition==2{[CvtCompact,RearCoupe,RearAutomatic][(self.seed%3)as usize]}else{[DualClutchHatch,AllWheelSport][(self.seed%2)as usize]})}
        if self.prize_awarded&(1<<slot)!=0||self.edition==edition&&state(self.run.state())==2{return self.locked_prizes[slot]}
        // Stable model pool; skip already-owned vehicle model IDs, including
        // the used starter. Availability can change while the market is open,
        // but the prize is frozen as soon as championship entry is accepted.
        let pool:&[crate::vehicle_platform::ModelId]=if edition==2{
            // Source-backed class-2 models with healthy stock E-or-better
            // reference pace in the measured showroom audit.
            &[Mazda3Gx,Mazda3GsAwd,Mazda3SportGx,ForteLx,CivicTouring,Accord24Ex,Mx5Sport19,Mx5Club19,Mx5RfGt19,ImprezaRs24,Bmw328i11,AltimaS16]
        }else{
            // B is the tier that unlocks the next actual acquisition class.
            // Preserve the entitlement if class-3 ownership is still needed.
            &[GolfR19,MustangGt15,ChallengerRt15,ChallengerScat15]
        };
        let offset=(self.seed.wrapping_mul(0x9e3779b9)^edition.wrapping_mul(0x85ebca6b))as usize%pool.len();
        (0..pool.len()).map(|i|pool[(offset+i)%pool.len()]).find(|m|!self.fleet.cars().iter().any(|c|c.model==*m))
    }
    fn award_vehicle_prize(&mut self,edition:u32,place:u8){
        if !self.vehicle_progression||place!=1{return}
        let Some(slot)=Self::prize_slot(edition)else{return};
        if self.acquisition_model&&self.prize_awarded&(1<<slot)!=0{return;}
        let model=if self.acquisition_model{self.locked_prizes[slot].or_else(||self.vehicle_prize_offer(edition))}else{self.vehicle_prize_offer(edition)};
        if let Some(model)=model{
            if let Some(bit)=model.prize_bit(){self.vehicle_prizes|=bit;}
            if self.acquisition_model{self.locked_prizes[slot]=Some(model);self.prize_awarded|=1<<slot;}
        }
    }
    fn action(&mut self,op:u32,arg:u32)->bool{
        let now=self.garage.time();
        let accepted=self.action_inner(op,arg);
        if accepted{
            let ticks=(self.garage.time()-now)as u32;
            // The new-roster pit action cools before snapshotting the race;
            // do not cool the persisted fleet a second time afterward.
            if op!=96&&!(op==3&&self.acquisition_model){self.fleet.cool_all(self.garage.elapsed_seconds(ticks));}
            self.finish_due_work();
            // Idle/workshop cooling affects the visible current ET even when
            // no new part has arrived; the healthy class stays unchanged.
            if self.acquisition_model&&ticks>0&&self.active.is_none()&&self.platform_drive().is_some(){self.rate();}
        }
        accepted
    }
    fn apply_tcu_preset(&mut self,arg:u32)->bool{
        use crate::powertrain_transmission::{TcuTune,TCU_DIY_XP,TCU_DIY_TICKS,TCU_PRESET_TICKS};
        if !self.acquisition_model||self.run.state()!=State::Free||!self.active_ready()||arg&!0x103!=0{return false}
        let diy=arg&0x100!=0;let Some(tune)=TcuTune::from_id(arg&0xff)else{return false};
        let Some(d)=self.platform_drive()else{return false};
        let current=d.gears().transmission;
        if !current.electronically_controlled()||!current.controller.programmable||current.controller.tune==tune{return false}
        let Some(new)=current.controller.tune(tune)else{return false};
        if diy&&self.mechanic_xp<TCU_DIY_XP{return false}
        if !diy&&self.garage.debit(self.workshop_fee(economy::ServiceFee::TcuTune)).is_err(){return false}
        self.garage.workshop_elapsed(if diy{TCU_DIY_TICKS}else{TCU_PRESET_TICKS});
        // Installed physical controller is still the same component. No
        // repeated tune/untune expertise reward and no race-control assist.
        self.fleet.active_drive_mut().unwrap().gears_mut().transmission.controller=new;
        self.rate();true
    }
    fn advance_pit_before_snapshot(&mut self){
        let ticks=self.pit_ticks;
        let seconds=self.garage.elapsed_seconds(ticks);
        self.garage.idle_pit(ticks);self.pit_ticks=0;
        if self.acquisition_model&&ticks>0{self.fleet.cool_all(seconds);}
    }
    fn action_inner(&mut self, op:u32,arg:u32)->bool {
        if self.active.is_some() { return false; }
        if op==105{return self.apply_tcu_preset(arg)}
        // Explicit journal opt-in for new careers; replayed older saves
        // retain their original eligibility and payouts.
        if op==104{return if arg==0&&self.vehicle_progression&&!self.acquisition_model&&self.garage.time()==0&&self.medals==0&&self.run.stages_done()==0&&self.fleet.cars().len()==1&&(!self.fleet.active().model.is_daily_roster()||crate::vehicle_platform::starter_offers(self.seed).iter().any(|o|o.model==self.fleet.active().model)){self.acquisition_model=true;self.garage.set_roster_service_wear();self.rate();true}else{false}}
        if op==102{return if arg==0&&!self.vehicle_progression&&self.garage.time()==0&&self.medals==0&&self.run.stages_done()==0&&self.fleet.cars().len()==1{self.vehicle_progression=true;true}else{false}}
        if matches!(op,8..=10) {
            if matches!(op,8..=9) && arg>u16::MAX as u32{return false;}
            let id=arg as u16;
            return match op {
                8=>{
                    if self.draft.choose(id).is_err(){return false;}
                    let i=usize::from(self.modified);
                    if self.reward_model==1{self.cards[i]=self.cards[i].saturating_add(id).min(32);}
                    else if id==REPAIR_KIT{self.kits=self.kits.saturating_add(1).min(2);}
                    else if self.reward_model==3{assert!(self.cumulative.obtain(id),"validated cumulative offer");}
                    else{self.perks[i][usize::from((id-9)/3)]=id;}
                    self.rate();true
                },
                9=>self.draft.ban(id).is_ok(),10=>self.draft.reroll().is_ok(),_=>false
            };
        }
        if self.draft.visible().is_some() { return false; }
        if op==16 {return self.advance_tree();}
        if op==33 {return self.set_rank_preference(arg);}
        let free=self.run.state()==State::Free;
        let ready=self.active_ready();
        // The fleet shares the wallet and calendar, but never writes hardware
        // or repairs into the parked legacy Civic by accident.
        if (94..=101).contains(&op)||op==103{
            if !free||!self.workshop_enabled||self.reward_model!=3||arg>65535{return false}
            if matches!(op,98..=101)&&self.workshop_jobs.iter().flatten().any(|j|j.self_install){return false}
            let accepted=match op{
                94 if crate::vehicle_platform::ModelId::from_id(arg as u16).is_some_and(|m|self.vehicle_unlock(m)&&(!self.acquisition_model||m.prize_bit().is_none_or(|bit|self.vehicle_prizes&bit==0)))=>self.fleet.buy(&mut self.garage,arg as u16).is_ok_and(|id|self.platform_shop.register(&self.fleet,id).is_ok()),
                95=>self.fleet.switch(&mut self.garage,arg as u16).is_ok(),
                96 if arg==0=>self.platform_shop.available_for_race(self.fleet.active().id)&&self.fleet.refuel_active(&mut self.garage).is_ok(),
                97=>self.platform_shop.order(&mut self.garage,self.fleet.active().model,(arg&32767)as u16,arg&32768!=0).is_ok(),
                98|99=>self.platform_shop.start_fit(&self.fleet,&mut self.garage,self.fleet.active().id,arg as u16,op==99,self.mechanic_xp).is_ok(),
                103 if self.vehicle_progression=>{
                    let Some(m)=crate::vehicle_platform::ModelId::from_id(arg as u16)else{return false};
                    let Some(bit)=m.prize_bit()else{return false};
                    if self.vehicle_prizes&bit==0||!self.vehicle_unlock(m){return false}
                    if self.acquisition_model&&self.fleet.cars().iter().any(|v|v.model==m){return false}
                    let Ok(id)=self.fleet.claim_prize(m)else{return false};
                    if self.platform_shop.register(&self.fleet,id).is_err(){return false}
                    self.vehicle_prizes&=!bit;true
                },
                100|101=>self.platform_shop.start_service(&self.fleet,&mut self.garage,self.fleet.active().id,arg,op==101,self.mechanic_xp).is_ok(),
                _=>false
            };
            if accepted{self.rate();}return accepted
        }
        if self.platform_drive().is_some(){
            // Named-car parity with existing quick pit maintenance. Portable
            // fluids are prepaid through the shared market; tires retain the
            // exact model-specific inventory identities. No parked Civic
            // condition mutation, extra pit time or free installation.
            if self.acquisition_model&&op==6&&free&&arg&!0x100==4{
                return self.garage.place_order(Component::Fluids,arg&0x100!=0).is_ok()
            }
            if self.acquisition_model&&state(self.run.state())==2&&self.pit_ticks>0&&self.platform_shop.available_for_race(self.fleet.active().id){
                if op==15&&arg==4&&self.platform_drive().is_some_and(|d|d.service_health(4).is_some_and(|h|h<1.)){
                    let q=self.garage.generic_fit_quote(Component::Fluids);
                    let Ok(left)=self.garage.named_pit_paid(true,q.labor,self.pit_ticks)else{return false};
                    self.pit_ticks=left;assert!(self.fleet.active_drive_mut().unwrap().service(4));self.rate();return true
                }
                if op==30&&arg>0&&arg<=u16::MAX as u32{
                    let car=self.fleet.active().id;
                    let Ok(left)=self.platform_shop.pit_fit_tire(&mut self.fleet,&mut self.garage,car,arg as u16,self.pit_ticks)else{return false};
                    self.pit_ticks=left;self.rate();return true
                }
            }
            if op==19&&arg==0&&self.kits>0&&(free||state(self.run.state())==2)&&self.platform_shop.available_for_race(self.fleet.active().id){
                let d=self.fleet.active_drive_mut().unwrap();let before=*d;d.restore();if before==*d{return false}self.kits-=1;self.rate();return true
            }
            if !matches!(op,1|2|3|5|11|12|20|34|36|37|38|50){return false}
            if op==50 {if state(self.run.state())==2&&self.pit_ticks>0{self.garage.workshop_elapsed(self.pit_ticks);self.pit_ticks=0;return true}let Some(t)=self.platform_shop.next_due()else{return false};if !free||t<=self.garage.time(){return false}self.garage.workshop_elapsed((t-self.garage.time())as u32);return true}
        }
        if !self.platform_shop.available_for_race(0)&&matches!(op,39..=44|52..=56|59..=62|72..=75|79..=82|90..=93){return false}
        if self.busy(usize::from(self.modified))&&matches!(op,4|7|17|18|19|21|23|27|31|32|35|39..=44|52..=56|59..=62|72..=75|79..=82|90..=93){return false}
        // Developer rules gate while the cost-aware balance policies and UI
        // are being migrated. The gate and all workshop actions are journaled.
        if self.workshop_enabled&&free&&matches!(op,7|23|27){return false}
        match op {
            79|80 if free&&self.workshop_enabled&&self.reward_model==3=>self.start_suspension_work(op,arg),
            90..=93 if free&&self.workshop_enabled&&self.garage.chassis_parts_enabled()=>self.start_work(op,arg),
            77 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_chassis_parts(){return false}self.rate();true},
            78 if free&&arg==0&&self.workshop_enabled&&self.garage.chassis_parts_enabled()&&!self.busy(usize::from(self.modified))=>{if self.garage.refuel().is_err(){return false}self.rate();true},
            71 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_differential(){return false}self.rate();true},
            81..=82 if free&&self.workshop_enabled&&self.reward_model==3=>self.start_manual_build(op==82,arg),
            72..=75 if free&&self.workshop_enabled&&self.reward_model==3=>self.start_differential_work(op,arg),
            70 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_shafts(){return false}self.rate();true},
            67 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_boost_control(){return false}self.rate();true},
            68 if free&&arg<=1&&!self.workshop_jobs.iter().any(Option::is_some)=>self.garage.set_nitrous_mode(arg==1),
            69 if free&&arg==0&&!self.workshop_jobs.iter().any(Option::is_some)=>self.garage.refill_nitrous().is_ok(),
            66 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_service(){return false}self.rate();true},
            65 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_airpath(){return false}self.rate();true},
            64 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_intake(){return false}self.rate();true},
            63 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_ignition(){return false}self.rate();true},
            58 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_ecu(){return false}self.rate();true},
            59..=61 if free&&self.workshop_enabled&&self.reward_model==3=>self.start_ecu_work(op,arg),
            62 if free&&self.garage.programmable_ecu()&&crate::powertrain_ecu::Tune::decode(arg).is_some()=>{
                if self.ecu_diagnostic==Some((arg,usize::from(self.modified),self.garage.time()))||self.garage.debit(self.workshop_fee(economy::ServiceFee::EcuDiagnostic)).is_err(){return false}
                self.ecu_diagnostic=Some((arg,usize::from(self.modified),self.garage.time()));true
            },
            57 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_valvetrain(){return false}self.rate();true},
            54 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_crank(){return false}self.rate();true},
            53 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&!self.workshop_jobs.iter().any(Option::is_some)=>{if !self.garage.enable_internals(){return false}self.rate();true},
            52 if free&&self.workshop_enabled&&self.reward_model==3&&arg&!7==0=>{
                let diy=arg&4!=0;if diy&&self.mechanic_xp<4{return false}
                if self.garage.set_suspension_setup((arg&3)as u8,diy).is_err(){return false}
                if diy{self.mechanic_xp=self.mechanic_xp.saturating_add(1);}self.rate();true
            },
            51 if free&&arg==0&&self.workshop_enabled&&self.reward_model==3&&self.garage.time()==0&&!self.garage.split_brakes()&&!self.workshop_jobs.iter().any(Option::is_some)=>{self.garage.activate_split_brakes();self.garage.swap_condition(&mut self.parked_health);self.garage.activate_split_brakes();self.garage.swap_condition(&mut self.parked_health);true},
            45 if free&&arg==0&&!self.workshop_enabled=>{self.workshop_enabled=true;self.garage.enable_workshop_pricing();true},
            39..=44|55|56 if free&&self.workshop_enabled=>self.start_work(op,arg),
            46|47 if free&&self.workshop_enabled&&(arg<3||self.reward_model==3)&&(arg!=12||self.garage.crank_enabled())&&(arg<13||self.garage.chassis_parts_enabled())=>workshop::kit_definition(arg).is_some_and(|kit|self.garage.purchase_running_kit(kit,op==47).is_ok()),
            48|49 if free&&self.workshop_enabled=>self.garage.complete_running_kit(arg,op==49).is_ok(),
            50 if free&&self.workshop_enabled&&arg==0=>{
                let legacy=self.work_due(usize::from(self.modified));
                let fleet=self.platform_shop.next_due().map_or(0,|t|t.saturating_sub(self.garage.time())as u32);
                let remaining=match (legacy,fleet){(0,b)=>b,(a,0)=>a,(a,b)=>a.min(b)};
                if remaining==0{return false}
                self.garage.workshop_elapsed(remaining);true
            },


            38 if free && self.reward_model==3 && (arg as usize)<crate::run_progression::COUNT=>{
                if !self.progression.buy(arg as usize){return false}
                self.draft.set_limits(self.progression.draft_limits());true
            },
            21 if free => self.inspect(arg as usize),
            22 if free => {
                let Some(l)=self.market.listing(arg as usize) else{return false;};
                if l.id!=3{return false;}
                let Some(kind)=ClutchKind::from_id(l.clutch_kind.into())else{return false;};
                if self.garage.buy_clutch(kind,l.clutch_health,self.market_price(l)).is_err(){return false;}
                self.market.remove(arg as usize);true
            },
            23 if free && arg<=u16::MAX as u32=>{
                let kind=if arg==0{ClutchKind::Standard}else{let Some(p)=self.garage.clutch_spares().iter().find(|p|p.id==arg as u16)else{return false};p.kind};
                if !self.direct_fit(self.garage.clutch_fit_quote(kind).labor,|g|g.fit_clutch(arg as u16)){return false;}
                self.service_inspection(Component::Clutch as usize);self.rate();true
            },
            24 if free && arg&!0x107==0=>{
                let Some(kind)=ClutchKind::from_id(arg&7)else{return false;};
                if !kind.compatible(){return false;}
                self.garage.order_clutch(kind,arg&0x100!=0).is_ok()
            },
            25 if free && arg>0 && arg<=u16::MAX as u32=>self.garage.sell_clutch(arg as u16).is_ok(),

            26 if free=>{
                let Some(listing)=self.market.listing(arg as usize)else{return false;};
                let Some(kind)=RunningPartKind::from_id(listing.running_kind.into())else{return false;};
                if kind.brake()&&self.garage.split_brakes(){return false;}
                if self.garage.buy_running(kind,listing.running_health,self.market_price(listing)).is_err(){return false;}
                self.market.remove(arg as usize);true
            },
            27 if free && (1..=u16::MAX as u32).contains(&arg)=>{
                let family=self.garage.running_spares().iter().find(|p|p.id==arg as u16).map_or(0,|p|p.kind.family());
                let Some(p)=self.garage.running_spares().iter().find(|p|p.id==arg as u16)else{return false};
                if !self.direct_fit(self.garage.running_fit_quote(p.kind).labor,|g|g.fit_running(arg as u16)){return false;}
                self.service_inspection(match family{10=>15,9=>1,8=>13,7=>12,6=>11,5=>10,4=>9,3=>8,2=>7,1=>6,_=>3});
                self.rate();true
            },
            28 if free && arg&!0x1ff==0=>{
                let Some(kind)=RunningPartKind::from_id(arg&255)else{return false;};
                if !kind.compatible()||kind.built_gearbox()||((kind.chassis_part()||kind.fitment_part())&&!self.garage.chassis_parts_enabled())||(kind.ecu()&&!self.garage.ecu_enabled())||(kind.ignition()&&!self.garage.ignition_enabled())||(kind.intake_manifold()&&!self.garage.intake_enabled())||(kind.airpath()&&!self.garage.airpath_enabled())||(kind.service()&&!self.garage.service_enabled())||(kind.boost_control()&&!self.garage.boost_enabled())||(kind.halfshafts()&&!self.garage.shafts_enabled())||(kind.advanced_differential()&&(!self.garage.differential_enabled()||kind.welded()))||((kind.crank()||kind.long_stroke())&&!self.garage.crank_enabled())||(kind.internals()&&!self.garage.internals_enabled())||(kind.valvetrain()&&!self.garage.valvetrain_enabled())||((kind.axle_brake()||kind.suspension()||kind.rims())&&(!self.workshop_enabled||self.reward_model!=3))||(kind.brake()&&self.garage.split_brakes())||(!kind.fuel()&&!kind.cooling()&&!kind.flywheel()&&!kind.gearbox()&&!kind.differential()&&!kind.internals()&&!kind.ecu()&&!kind.ignition()&&!kind.intake_manifold()&&!kind.airpath()&&!kind.service()&&!kind.boost_control()&&!kind.halfshafts()&&!kind.chassis_part()&&!kind.fitment_part()&&!((kind.axle_brake()||kind.suspension()||kind.rims())&&self.workshop_enabled)&&self.garage.fitted_family(kind.family()).kind!=kind){return false;}
                self.garage.order_running(kind,arg&0x100!=0).is_ok()
            },
            29 if free && (1..=u16::MAX as u32).contains(&arg)=>self.garage.sell_running(arg as u16).is_ok(),
            30 if state(self.run.state())==2 && self.pit_ticks>0 && (1..=u16::MAX as u32).contains(&arg)=>{
                let Ok(left)=self.garage.pit_fit_running(arg as u16,self.pit_ticks)else{return false;};
                self.pit_ticks=left;self.service_inspection(3);self.rate();true
            },
            32 if free && arg==0=>{if self.garage.repair_chassis().is_err(){return false;}self.rate();true},
            31 if free && arg==9 && self.inspection().known&(1<<15)==0=>{if self.garage.inspect(1).is_err(){return false;}self.inspection_mut().known|=1<<15;true},
            31 if free && arg==8 && self.inspection().known&(1<<1)==0=>{if self.garage.inspect(1).is_err(){return false;}self.inspection_mut().known|=1<<1;true},
            31 if free && (2..=7).contains(&arg) && self.inspection().known&(1<<(arg+6))==0=>{if self.garage.inspect(1).is_err(){return false;}self.inspection_mut().known|=1<<(arg+6);true},
            31 if free && arg==1 && self.inspection().known&(1<<7)==0=>{if self.garage.inspect(1).is_err(){return false;}self.inspection_mut().known|=1<<7;true},
            31 if free && arg==0 && self.inspection().known&(1<<6)==0=>{
                if self.garage.inspect(1).is_err(){return false;}
                self.inspection_mut().known|=1<<6;true
            },
            19 if self.kits>0 && (free||state(self.run.state())==2) && arg==0=>{
                if !self.garage.emergency_restore(){return false;}
                *self.inspection_mut()=Inspection{results:[0;3],known:49119};
                self.kits-=1;self.rate();true
            },
            20 if arg==0 && self.limited_job_available()=>{
                let day=self.regular_job_day();
                let regular=self.regular_job_available();
                if self.garage.shop_job().is_err(){return false;}
                if self.acquisition_model&&regular{self.last_regular_job_day=Some(day);}
                self.job_available=false;true
            },
            18 if self.kits>0 && (free||state(self.run.state())==2) && arg<=4=>{
                if !self.garage.emergency_repair(PARTS[arg as usize]){return false;}
                self.service_inspection(arg as usize);
                self.kits-=1;self.rate();true
            },
            17 if free && (arg==0 || (1_500..=self.build().redline as u32-100).contains(&arg))=>{
                self.two_step[usize::from(self.modified)]=arg;true
            },
            34 if free && (1..=u32::from(u16::MAX)).contains(&arg)=>{
                let id=arg as u16;
                if self.run.claim_mystery(id).is_err(){return false;}
                let mut award=mystery_roll(self.seed,self.tier,self.tree_number,id);
                match award {
                    2 if self.reward_model==3=>{
                        if let Some(card)=self.mystery_card(id){award=1000+u32::from(card);}
                        else{self.garage.award(self.cash_reward(campaign::CashReward::MysteryMedium,self.tier));}
                    },
                    1|2=>self.garage.award(self.cash_reward(campaign::CashReward::mystery((award-1)as usize).unwrap(),self.tier)),
                    3 if self.kits<2=>self.kits+=1,
                    3=>{award=4;self.garage.award(self.cash_reward(campaign::CashReward::MysteryOverflow,self.tier));},
                    _=>unreachable!(),
                }
                self.mystery_awards.push((self.tier,self.tree_number,id,award));
                // No race, market rotation, reputation, wear, diagnostic
                // invalidation, or calendar advance.
                self.reward=0;self.result=0;true
            },
            1 if free && ready && (1..=u32::from(u16::MAX)).contains(&arg) => {
                let et=self.tree_target_et(self.run.stages_done(),arg as u16);
                if self.run.begin_tree_pass(arg as u16,self.reputation).is_err() {return false;}
                self.prepare(Active::Tree(arg as u16),et);true
            },
            2 if free && ready => {
                let edition=arg.max(1);
                let Some(rank)=campaign::rank(edition)else{return false};
                if self.medals&(1<<(edition-1))!=0{return false}
                let times=self.pace_tier(edition).opponents;
                let Some(car)=self.rating.map(|r|r.rank) else {return false;};
                let prize=self.vehicle_prize_offer(edition);
                if self.run.start_rank_edition(rank,car,self.safety_missing(edition)==0).is_err() {return false;}
                if self.acquisition_model{if let Some(slot)=Self::prize_slot(edition){self.locked_prizes[slot]=prize;}}
                self.edition=edition;self.driver_times=times.map(|t|t*self.rival_scale(edition));
                if self.acquisition_model&&self.reward_model==3{
                    if let Some(target)=campaign::prize_hard_opponent(edition,self.difficulty){
                        self.driver_times[2]=target*if self.progression.meta{campaign::META_RIVAL_FACTOR}else{1.};
                    }
                }
                self.garage.set_in_event(true); self.result=0; self.reward=0;self.pit_ticks=0;
                self.drain_ai(); true
            },
            35 if free && ready=>{
                let Some(price)=campaign::package_cash(self.garage.economy(),arg)else{return false};
                let i=usize::from(self.modified);
                if arg>self.highest_tier||arg<=self.packages[i]||self.garage.debit(price).is_err(){return false}
                self.garage.inspect(FIXTURE.service_ticks).expect("free workshop");
                self.packages[i]=arg;self.rate();true
            },
            37 if arg==0 && self.run.state()==State::ChampionshipTie=>{self.run.dismiss_tie().unwrap();self.standings.clear();self.result=0;true},
            36 if free && ready && arg==0=>{
                let Some(rank)=self.rating.map(|r|r.rank)else{return false};
                if !self.final_vehicle_ok()||self.safety_missing(7)!=0{return false}if self.run.start_final(self.medals&64!=0,rank).is_err(){return false}
                self.edition=campaign::FINAL_TIER;self.final_score=[0;2];self.standings.clear();
                self.garage.set_in_event(true);self.pit_ticks=0;self.result=0;self.reward=0;true
            },
            3 if matches!(self.run.state(),State::Final{..})=>{
                self.advance_pit_before_snapshot();
                if ready&&self.safety_missing(7)==0{self.prepare(Active::Final,(if self.reward_model==3{campaign::WHEEL_FINAL_ET}else{campaign::FINAL_ET})*campaign::roster_final_time_multiplier(self.reward_model==3,self.difficulty,self.acquisition_model)*if self.progression.meta{campaign::META_RIVAL_FACTOR}else{1.});}
                else{self.result=3;self.finish_final(false);}
                true
            },
            3 => {
                let Some((0,b))=self.run.next_pairing() else {return false;};
                self.advance_pit_before_snapshot();
                if ready&&self.safety_missing(self.edition)==0 {self.prepare(Active::Heat(b),self.driver_times[b]);}
                else {self.run.report_next_heat(PassTime::NoTime,time(self.driver_times[b])).unwrap();
                    self.result=3; self.drain_ai();}
                true
            },
            4 if free && arg<2&&!self.garage.airpath_enabled() => {self.exhaust=arg;true},
            // Kept for event-log replay; new actions are recorded as opcode 20.
            5 if free&&!self.acquisition_model => {
                if self.garage.shop_job().is_err(){return false;}
                self.job_available=false;true
            },
            6 if free && (arg & !0x107)==0 => PARTS.get((arg&7) as usize).is_some_and(|&c|self.garage.place_order(c,arg&0x100!=0).is_ok()),
            7 if free => {
                let Some(&part)=PARTS.get(arg as usize)else{return false};
                if !self.direct_fit(self.garage.generic_fit_quote(part).labor,|g|g.install(part)){return false;}
                self.service_inspection(arg as usize);
                self.rate();true
            },
            11 if free => self.garage.wait_day().is_ok(),
            12 if free => {
                if self.garage.debit(self.workshop_fee(economy::ServiceFee::MarketRefresh)).is_err() {return false;}
                self.rotate_market();true
            },
            13 if free => {
                let Some(l)=self.market.listing(arg as usize) else {return false;};
                if l.id==CAR_ID {
                    if self.second || self.garage.debit(if self.garage.economy()==EconomyVersion::DollarV1{self.market_price(l)}else{l.price}).is_err() {return false;}
                    self.second=true;
                } else {
                    if l.running_kind!=0||self.workshop_enabled&&l.id==3{return false;}
                    let Some(part)=PARTS.get((l.id-1) as usize)else{return false;};
                    if self.garage.buy_stock(*part,if self.workshop_enabled||self.garage.economy()==EconomyVersion::DollarV1{self.market_price(l)}else{l.price}).is_err(){return false;}
                }
                self.market.remove(arg as usize);true
            },
            14 if free && self.second && arg<=1 && self.modified!=(arg==1) => {
                self.garage.swap_condition(&mut self.parked_health);self.modified=arg==1;self.rate();true
            },
            15 if state(self.run.state())==2 && self.pit_ticks>0 => {
                let Some(&part)=PARTS.get(arg as usize) else {return false;};
                let Ok(left)=self.garage.pit_service(part,self.pit_ticks) else {return false;};
                self.pit_ticks=left;self.service_inspection(arg as usize);self.rate();true
            },
            _=>false,
        }
    }
    fn finish_final(&mut self,won:bool){
        self.final_score[usize::from(!won)]+=1;
        let state=self.run.report_final(won).expect("active final");if state==State::Completed&&self.reward_model==3{self.progression_grant=self.progression.award(3);}
        self.pit_ticks=if matches!(state,State::Final{..}){FIXTURE.service_ticks}else{0};
        if self.pit_ticks==0{self.garage.set_in_event(false);}
    }
    fn step(&mut self,cmd:u32,throttle:f32){
        let now=self.garage.time();
        self.step_inner(cmd,throttle);
        if self.garage.time()!=now{let seconds=self.garage.elapsed_seconds((self.garage.time()-now)as u32);self.fleet.cool_parked(seconds);self.finish_due_work();}
    }
    fn step_inner(&mut self, cmd:u32, throttle:f32) {
        let Some(active)=self.active else {return;};
        self.race.set_nitrous_request(cmd&4!=0);let cmd=cmd&3;
        let f=self.race.frame();
        if f.green && f.phase==Phase::Staged { self.green_wait=self.green_wait.saturating_add(1); }
        let input=match f.phase {
            Phase::Ready if cmd==1=>Action::Stage,
            Phase::Staged if self.assists&1!=0 => {
                if f.green && f.gear==0 && self.green_wait>=self.launch_delay && throttle>0. {
                    Action::Launch
                } else {Action::None}
            },
            Phase::Staged if cmd==2=>Action::Launch,
            Phase::Racing if self.platform_drive().is_some() => {if self.assists&2==0&&cmd==2{Action::Shift}else{Action::None}},
            Phase::Racing if self.assists&2!=0 => {
                if f.gear<5 && f.rpm>=self.driver.assisted_shift_target(f.shift_low+(f.shift_high-f.shift_low)*0.65,self.driver_targets[f.gear as usize]) { Action::Shift }
                else {Action::None}
            },
            Phase::Racing if cmd==2 && f.gear<5=>Action::Shift,
            _=>Action::None
        };
        let shift_target=if input==Action::Shift{self.driver_targets.get(f.gear as usize).copied().unwrap_or(0.)}else{0.};
        let after=self.race.step_controlled(input,throttle);
        if input==Action::Launch&&self.assists&1!=0&&f.gear==0&&after.gear==1{self.pass_skills.assisted_launch=true;}
        if input==Action::Shift&&after.gear>f.gear{self.pass_skills.shift(f.rpm,shift_target,self.assists&2!=0);}
        let Some(slip)=after.result else {return;};
        self.driver.finish(self.pass_skills,slip.foul==0,slip.reaction,self.assists);
        let pass=PassTime::from_slip(slip).unwrap_or(PassTime::NoTime);
        let platform_effect=self.current_card_effects();let platform_wear=platform_effect.wear_points();
        if let Some(d)=self.fleet.active_drive_mut(){
            self.runoff=d.complete_pass_with_effects(&self.race,self.race_tier,platform_effect).expect("matching fleet race");
            if slip.foul==0||slip.foul==4{let mut base=self.garage.service_wear();base[0]+=d.induction_service_surcharge();d.apply_career_wear(base,platform_wear,self.race.peak_temperatures(),slip.foul==0);}
            let a=d.brake_axles(platform_effect);self.runoff_profile=[0.88,0.7*a[0].bite*a[0].clamp+0.3*a[1].bite*a[1].clamp,0.7*a[0].fade+0.3*a[1].fade,0.7*a[0].cooling+0.3*a[1].cooling,1.];self.active=None;self.job_available=true;self.garage.no_launch();
        }else{
        let [grip,bite,fade,cooling]=[4,6,7,8].map(|key|self.vehicle_stat(0,key));
        let health=if self.garage.split_brakes(){1.}else{0.16+0.84*self.garage.brake_health() as f32/100.};
        self.runoff_profile=[grip,bite,fade,cooling,health];
        let input=Hardware{grip,health,bite,fade,cooling,wear:self.garage.fitted_running(true).kind.brake_wear(),
            fluid_health:self.garage.condition(Component::Fluids) as f32/100.};
        self.runoff=if self.race.physical_wheels(){
            let t=self.garage.tire_temperatures();
            let split=if self.garage.split_brakes(){
                let effect=self.current_card_effects();
                Some((self.garage.axle_hardware((1.+effect.bite).clamp(0.35,1.8),(0.60+effect.fade).clamp(0.,0.96),(1.+effect.cooling).clamp(0.35,2.5)),self.garage.axle_thermal()))
            }else{None};
            f_shutdown::simulate_axles(slip.trap,self.garage.thermal(),input,f_shutdown::pavement(self.race_tier),
                self.race.wheel_hardware(),self.race.wheel_state(),[t[2],t[3]],self.race.wheel_asymmetry(),self.race.coast_engine(),split)
        }else{f_shutdown::simulate(slip.trap,self.garage.thermal(),input,f_shutdown::pavement(self.race_tier))};
        if self.runoff.physical{self.runoff.tires=self.runoff.tires.saturating_add(self.garage.carry_shutdown_wear(self.runoff.slip_wear_points)).min(100);}
        self.active=None;
        self.job_available=true;
        if slip.foul==0||slip.foul==4 {
            let mut extra=if self.reward_model==3{self.current_card_effects().wear_points()}else if self.reward_model==2{extra_wear(self.installed()).map(i16::from)}else{[0;5]};
            extra[3]=extra[3].saturating_add(i16::from(self.runoff.tires));if self.race.physical_wheels(){extra[3]=extra[3].saturating_add(i16::from(self.race.wheel_wear()));}
            self.garage.record_pass_with_signed_brakes(extra,self.runoff.wear);
            // The race consumed its calendar day; the car is still hot NOW.
            // Parked cars and deliveries did advance, but this stop just ended.
            self.garage.apply_runoff(&self.runoff);
        }else{
            let heat=self.garage.thermal();
            self.garage.no_launch();
            self.runoff.thermal=heat;self.runoff.axle_thermal=None;self.runoff.component_wear=[0.;6];
            self.garage.apply_runoff(&self.runoff);
        }
        self.garage.apply_powertrain_heat(self.race.temperatures(),self.race.peak_temperatures(),self.garage.fitted_induction().kind.boost_psi()>0.,if self.runoff.physical{self.runoff.seconds}else{self.runoff.samples.len()as f32*f_shutdown::SAMPLE_EVERY as f32/120.},slip.foul==0);
        self.garage.apply_clutch_heat(self.race.clutch_state(),if self.runoff.physical{self.runoff.seconds}else{self.runoff.samples.len()as f32*f_shutdown::SAMPLE_EVERY as f32/120.});
        self.garage.apply_internal_wear(self.race.internal_state());
        self.garage.consume_fuel(self.race.fuel_used_l());
        self.garage.apply_gear_wear(self.race.gear_state(),if self.runoff.physical{self.runoff.seconds}else{self.runoff.samples.len()as f32*f_shutdown::SAMPLE_EVERY as f32/120.});
        if self.race.physical_wheels(){self.garage.apply_shutdown_tires(&self.runoff,if slip.foul!=0&&slip.foul!=4{self.race.wheel_wear().saturating_add(self.runoff.tires)}else{0});}
        self.clear_inspection();
        }
        self.rate();
        let won=slip.foul==0 && slip.et<slip.rival_et;
        self.result=if slip.foul!=0 {3} else if won {1} else {2};self.progression_grant=0;
        // Capture the actual completed node before the route advances.
        let hard_ordinary=match active{
            Active::Tree(id)=>{let stage=self.run.stages_done();self.run.stage(stage).iter().position(|n|n.id==id)
                .is_some_and(|i|self.tree_level(stage,i)==3)},
            _=>false,
        };
        match active {
            Active::Tree(id)=>match self.run.report_tree_pass(id,won).unwrap() {
                Outcome::StageWon(kind)=>{
                    self.rotate_market();
                    if self.reward_model==3{self.progression_grant=self.progression.award_race(usize::from(kind==RewardKind::Challenge),hard_ordinary);}
                    self.reward=prize(kind);
                    self.reputation=self.reputation.saturating_add(10);
                    if kind==RewardKind::Credits {let cash=self.cash_reward(campaign::CashReward::Race,self.tier);self.garage.award(cash);self.reward_cash=cash;}
                    else {
                        if kind==RewardKind::Challenge {let cash=self.cash_reward(campaign::CashReward::Challenge,self.tier);self.garage.award(cash);self.reward_cash=cash;}
                        if self.reward_model==1 {self.draft.open(&DECK).expect("legacy pool");}
                        else if self.reward_model==3{
                            if !self.open_cumulative_offer(){
                                let cash=self.cash_reward(campaign::CashReward::CardFallback,self.tier);
                                self.garage.award(cash);self.reward_cash+=cash;self.reward=1;
                            }
                        }
                        else{
                            let equipped=self.installed();
                            let mut pool:Vec<_>=TRADEOFFS.into_iter().filter(|id|!equipped.contains(id)).collect();
                            self.offers+=1;
                            // An occasional seeded rescue option, never required to proceed.
                            if self.kits<2 && (self.offers+self.seed%3)%3==0 {pool.push(REPAIR_KIT);}
                            self.draft.open(&pool).expect("tradeoff pool has enough cards");
                        }
                    }
                },
                Outcome::RivalWon=>{if self.reward_model==3{self.progression_grant=self.progression.award(2);}self.rotate_market();self.result=4;let cash=self.cash_reward(campaign::CashReward::Rival,self.tier);self.garage.award(cash);if self.garage.economy()==EconomyVersion::DollarV1{self.reward_cash=cash;}self.loop_tree();},
                Outcome::RunLost=>{},
            },
            Active::Final=>self.finish_final(won),
            Active::Heat(b)=>{
                self.run.report_next_heat(pass,time(self.driver_times[b])).unwrap();
                self.drain_ai();
                self.pit_ticks=if state(self.run.state())==2 {FIXTURE.service_ticks} else {0};
                if let State::Qualified(rank)=self.run.state() {
                    self.medals |= 1<<(rank as u32);if self.reward_model==3{self.progression_grant=self.progression.award(3);}
                    self.reputation=self.reputation.saturating_add(35);
                    self.rotate_market();
                    if let Some(p)=self.standings.iter().find(|s|s.driver==0) {
                        let place=p.place;self.garage.award(campaign::edition_cash(self.garage.economy(),self.edition,place==1));
                        self.award_vehicle_prize(self.edition,place as u8);
                    }
                }
            }
        }
    }
    fn status(&self,k:u32,i:u32)->u32 {
        let ready=self.active_ready();
        let options=if matches!(k,2..=4) {self.run.tree_options().into_iter()
            .filter(|n|ready||n.reward_kind==RewardKind::Mystery).collect::<Vec<_>>()} else {Vec::new()};let j=i as usize;
        let cards=self.draft.visible().unwrap_or(&[]);
        let standing=self.standings.get(j);
        let part=PARTS.get(j).copied();
        match k {
            400=>self.fleet.active().model as u32,
            401=>self.fleet.active().id.into(),
            402=>self.fleet.cars().len()as u32,
            403=>self.fleet.cars().get(j).map_or(0,|v|v.id.into()),
            404=>self.fleet.cars().get(j).map_or(0,|v|v.model as u32),
            405=>self.platform_drive().map_or(0,|d|(d.condition().fuel_l*1000.)as u32),
            406=>self.platform_shop.spares().len()as u32,
            407=>self.platform_shop.spares().get(j).map_or(0,|p|p.id.into()),
            408=>self.platform_shop.spares().get(j).map_or(0,|p|p.catalog.into()),
            409=>self.platform_shop.spares().get(j).map_or(0,|p|p.fit as u32),
            410=>self.platform_shop.next_due().map_or(0,|t|t.saturating_sub(self.garage.time())as u32),
            411=>self.platform_shop.installed(&self.fleet,self.fleet.active().id).len()as u32,
            412=>self.platform_shop.installed(&self.fleet,self.fleet.active().id).get(j).map_or(0,|p|p.catalog.into()),
            413=>self.platform_shop.installed(&self.fleet,self.fleet.active().id).get(j).map_or(0,|p|(p.payload.condition()*100.)as u32),
            414=>self.platform_shop.spares().get(j).map_or(0,|p|(p.payload.condition()*100.)as u32),
            415=>self.platform_drive().map_or(0,|d|(d.tank_capacity()*1000.)as u32),
            416=>self.platform_drive().is_some_and(|d|d.is_starter()).into(),
            417=>self.platform_drive().and_then(|d|d.service_health(i)).map_or(101,|h|(100.*h).ceil()as u32),
            418..=422=>self.platform_shop.service_quote(&self.fleet,&self.garage,self.fleet.active().id,i).map_or(0,|(material,q)|match k{418=>material,419=>q.labor,420=>q.professional_ticks,421=>q.self_ticks,_=>q.expertise_required}),
            423=>self.platform_shop.available_for_race(self.fleet.active().id).into(),
            424=>self.vehicle_progression.into(),
            425=>crate::vehicle_platform::ModelId::from_id(i as u16).map_or(0,|m|m.factory_class()),
            426=>crate::vehicle_platform::ModelId::from_id(i as u16).is_some_and(|m|self.vehicle_unlock(m)).into(),
            427=>crate::vehicle_platform::ModelId::from_id(i as u16).and_then(|m|m.prize_bit()).is_some_and(|bit|self.vehicle_prizes&bit!=0).into(),
            439=>if self.acquisition_model&&self.platform_drive().is_some(){self.garage.generic_fit_quote(Component::Fluids).labor}else{0},
            440=>if self.acquisition_model&&self.platform_drive().is_some(){
                let model=self.fleet.active().model;
                self.platform_shop.spares().iter().filter(|p|p.fit==model&&p.slot==crate::platform_workshop::Slot::Upgrade(3)&&p.payload.condition()>0.)
                    .max_by_key(|p|((p.payload.condition()*10000.)as u32,std::cmp::Reverse(p.id))).map_or(0,|p|u32::from(p.id))
            }else{0},
            441=>if self.acquisition_model&&self.platform_drive().is_some(){self.platform_shop.spares().iter().find(|p|u32::from(p.id)==i&&p.fit==self.fleet.active().model&&p.slot==crate::platform_workshop::Slot::Upgrade(3)).and_then(|p|crate::platform_workshop::SpecialistWorkshop::quote_for_economy(p.fit,p.catalog,self.garage.economy())).map_or(0,|(_,q)|q.labor)}else{0},
            // Unused status keys: expose quotes to the eventual version-aware UI.
            442=>self.fleet.active_refuel_quote(self.garage.economy()).unwrap_or(0),
            443=>self.workshop_fee(economy::ServiceFee::EcuDiagnostic),
            444=>self.workshop_fee(economy::ServiceFee::SuspensionPreset),
            445=>self.garage.economy() as u32,
            446=>self.cash_reward(campaign::CashReward::Race,self.tier),
            447=>self.cash_reward(campaign::CashReward::Rival,self.tier),
            448|449=>campaign::edition_cash(self.garage.economy(),i,k==448),
            450=>if self.garage.economy()==EconomyVersion::DollarV1{part.map_or(0,|p|if p==Component::Tires{self.garage.running_fit_quote(RunningPartKind::Street).labor}else{self.garage.generic_fit_quote(p).labor})}else{0},
            451=>if self.garage.economy()==EconomyVersion::DollarV1{self.garage.running_spares().iter().find(|p|u32::from(p.id)==i&&p.kind.family()==0).map_or(0,|p|self.garage.running_fit_quote(p.kind).labor)}else{0},
            // Route reward preview. Exact amount awarded by the engine for
            // a won node on this active tree; mystery remains undisclosed.
            453=>match i{0=>self.cash_reward(campaign::CashReward::Rival,self.tier),1=>self.cash_reward(campaign::CashReward::Race,self.tier),2=>0,3=>self.cash_reward(campaign::CashReward::Challenge,self.tier),_=>0},
            428=>self.final_vehicle_ok().into(),
            429=>self.fleet.active_class(),
            430=>self.fleet.highest_class(),
            431=>self.vehicle_prize_offer(i).map_or(0,|m|m as u32),
            432=>u32::from(self.acquisition_model), // daily job schedule indicator
            433=>if !self.acquisition_model{0}else{self.platform_drive().map_or(0,|d|{let t=d.gears().transmission;if !t.electronically_controlled(){0}else if t.controller.programmable{2}else{1}})},
            434=>self.platform_drive().map_or(0,|d|d.gears().transmission.controller.tune.id()),
            435=>self.workshop_fee(economy::ServiceFee::TcuTune),
            436=>crate::powertrain_transmission::TCU_PRESET_TICKS,
            437=>crate::powertrain_transmission::TCU_DIY_XP,
            438=>crate::powertrain_transmission::TCU_DIY_TICKS,
            0=>state(self.run.state()),1=>self.active.is_some().into(),
            2=>if cards.is_empty(){options.len() as u32}else{0},3=>options.get(j).map_or(0,|n|n.id.into()),
            4=>options.get(j).map_or(0,|n|prize(n.reward_kind)),5=>self.run.stages_done() as u32,
            6=>(ready && cards.is_empty() && self.run.rival_available(self.reputation)).into(),7=>self.reward,8=>self.result,
            9=>self.standings.len() as u32,10=>standing.map_or(0,|s|1+s.driver as u32),
            11=>standing.map_or(0,|s|s.place as u32),12=>standing.map_or(0,|s|s.points.into()),
            13=>standing.and_then(|s|s.best_micros).unwrap_or(0),
            14=>standing.and_then(|s|s.qualified).map_or(0,|b|if b {1}else{2}),
            15=>if self.garage.airpath_enabled(){self.garage.airpath_exhaust_variant()}else{self.exhaust},17=>self.reputation,
            18=>self.garage.credits(),19=>self.garage.time().min(u32::MAX as u64) as u32,
            20 if self.platform_drive().is_some()=>self.platform_drive().and_then(|d|d.service_health(i)).map_or(101,|h|(100.*h).ceil()as u32),
            20=>part.map_or(0,|p|self.garage.condition(p).into()),21=>part.map_or(0,|p|self.garage.stock(p).into()),
            22=>part.map_or(0,|p|self.garage.quote_order(p,false).0),23=>cards.len() as u32,
            24=>cards.get(j).copied().unwrap_or(0).into(),25=>self.draft.bans_left().into(),
            26=>self.draft.rerolls_left().into(),27=>ready.into(),28=>part.map_or(0,|p|self.garage.quote_order(p,true).0),
            29=>part.and_then(|p|self.garage.orders().iter().filter(|o|o.component==p).map(|o|o.ready_at).min())
                .map_or(0,|t|t.saturating_sub(self.garage.time()).min(u32::MAX as u64) as u32),
            30=>FIXTURE.ticks_per_day,31=>FIXTURE.job_ticks,32=>self.garage.job_pay(),
            33=>FIXTURE.standard_ticks,34=>FIXTURE.express_ticks,
            35=>self.rating.map_or(0,|r|r.rank as u32+1),
            36=>self.rating.map_or(0,|r|(r.healthy_et_seconds*1000.).round() as u32),
            37=>self.rating.and_then(|r|r.current_et_seconds).map_or(0,|t|(t*1000.).round() as u32),
            38=>self.market.listing(j).map_or(0,|l|u32::from(l.id)),
            39=>self.market.listing(j).map_or(0,|l|if self.workshop_enabled||self.garage.economy()==EconomyVersion::DollarV1{self.market_price(l)}else{l.price}),
            40=>self.second.into(),41=>self.modified.into(),42=>self.workshop_fee(economy::ServiceFee::MarketRefresh),43=>self.pit_ticks,
            44=>self.tier,45=>self.edition,46=>self.medals,47=>self.run.rival_id().into(),
            48=>self.run.stage_count() as u32,
            49=>self.run.stage(j).len() as u32,
            50=>self.run.stage(j/3).get(j%3).map_or(0,|n|n.id.into()),
            51=>self.run.stage(j/3).get(j%3).map_or(0,|n|prize(n.reward_kind)),
            52=>self.difficulty,53=>self.assists,
            54=>self.run.completed_node(j).map_or(0,u32::from),55=>self.run.rival_won().into(),
            56=>self.run.linked(j/9,(j%9)/3,j%3).into(),
            57=>self.two_step[usize::from(self.modified)],58=>self.build().redline as u32,
            60=>self.tuning_points().into(),
            61|62|63=>{
                if !(1..=8).contains(&i) || !cards.contains(&(i as u16)) {return 0;}
                let next=self.tuning_points().saturating_add(i as u16).min(32);
                let r=self.rating_for(self.build_for_points(next));
                match k {
                    61=>r.map_or(0,|v|(v.healthy_et_seconds*1000.).round() as u32),
                    62=>r.map_or(0,|v|v.rank as u32+1),
                    _=>r.and_then(|v|v.current_et_seconds).map_or(0,|v|(v*1000.).round() as u32),
                }
            },
            64=>self.run.stage(j/4).get(j%4).map_or(0,|n|n.id.into()),
            65=>self.run.stage(j/4).get(j%4).map_or(0,|n|prize(n.reward_kind)),
            66=>self.run.linked(j/16,(j%16)/4,j%4).into(),
            67=>self.route_model,
            68=>self.reward_model,69=>self.kits.into(),70=>self.limited_job_available().into(),
            71=>self.observed_condition(),
            72=>self.inspection().results.get(j).copied().unwrap_or(0).into(),
            73=>(self.active.is_none()&&self.draft.visible().is_none()&&self.run.state()==State::Free).into(),
            74=>if j<PARTS.len(){((self.inspection().known>>j)&1).into()}else{0},
            75=>DIAG_TICKS.get(j).copied().unwrap_or(0),
            76=>self.market.listing(j).map_or(0,|l|l.clutch_kind.into()),
            77=>self.market.listing(j).map_or(0,|l|u32::from(l.clutch_health)),
            78=>self.market.listing(j).map_or(0,|l|self.market_price(l)),
            80=>self.garage.clutch_spares().len() as u32,
            81=>self.garage.clutch_spares().get(j).map_or(0,|p|p.id.into()),
            82=>self.garage.clutch_spares().get(j).map_or(0,|p|p.kind as u32),
            83=>self.garage.clutch_spares().get(j).map_or(0,|p|p.health.into()),
            84=>self.garage.fitted_clutch().id.into(),
            85=>self.garage.fitted_clutch().kind as u32,
            86=>self.garage.clutch_orders().len() as u32,
            87=>self.garage.clutch_orders().get(j).map_or(0,|o|o.part.kind as u32),
            88=>self.garage.clutch_orders().get(j).map_or(0,|o|o.ready_at.saturating_sub(self.garage.time()).min(u32::MAX as u64) as u32),
            89=>self.garage.clutch_resale(i as u16).unwrap_or(0),
            90=>ClutchKind::from_id(i).map_or(0,|k|k.capacity_nm()),
            91=>self.garage.clutch_quote(self.garage.fitted_clutch().kind,false).0,
            92=>self.garage.clutch_quote(self.garage.fitted_clutch().kind,true).0,
            93=>self.garage.service_ticks(),
            94=>ClutchKind::from_id(i).filter(|k|k.compatible()).map_or(0,|k|self.garage.service_wear()[2].saturating_sub(k.wear_reduction()).into()),
            95=>ClutchKind::from_id(i).map_or(0,|k|(k.engagement_lag()*1000.).round() as u32),
            96|97=>ClutchKind::from_id(i).filter(|kind|kind.compatible()).map_or(0,|kind|self.garage.clutch_quote(kind,k==97).0),
            98=>ClutchKind::from_id(i).map_or(0,|kind|(kind.profile().assembly_kg*10.).round() as u32),
            99=>ClutchKind::from_id(i).map_or(0,|kind|kind.profile().faces.into()),
            179=>ClutchKind::from_id(i).map_or(0,|kind|kind.profile().clamp_n.round() as u32),
            180=>RunningPartKind::from_id(i).map_or(0,|kind|(kind.flywheel_mass()*10.).round() as u32),
            181=>RunningPartKind::from_id(i).map_or(0,|kind|(kind.flywheel_inertia()*10000.).round() as u32),
            182=>RunningPartKind::from_id(i).map_or(0,|kind|if kind.gearbox(){kind.gearbox_profile().1 as u32}else{kind.differential_profile().1 as u32}),
            183=>RunningPartKind::from_id(i).map_or(0,|kind|((if kind.gearbox(){kind.gearbox_profile().2}else{kind.differential_profile().2})*1000.).round()as u32),
            184=>RunningPartKind::from_id(i).map_or(0,|kind|(kind.differential_profile().0*1000.).round()as u32),
            185=>RunningPartKind::from_id(i).map_or(0,|kind|(kind.differential_coupling(if self.garage.fitted_family(10).kind==kind{self.garage.differential_setup()}else{1}).0*10.).round()as u32),
            186..=190=>RunningPartKind::from_id(i).map_or(0,|kind|(kind.gearbox_profile().0[(k-186)as usize]*1000.).round()as u32),
            191=>RunningPartKind::from_id(i).map_or(0,|kind|((0.17+kind.gearbox_profile().3)*1000.).round()as u32),
            192=>RunningPartKind::from_id(i).map_or(0,|kind|kind.differential_coupling(if self.garage.fitted_family(10).kind==kind{self.garage.differential_setup()}else{1}).1 as u32),
            193=>self.catalogue_fit_quote(i).map_or(0,|q|q.labor),
            194=>self.catalogue_fit_quote(i).map_or(0,|q|q.professional_ticks),
            195=>self.catalogue_fit_quote(i).map_or(0,|q|q.self_ticks),
            196=>self.catalogue_fit_quote(i).map_or(u32::MAX,|q|q.expertise_required),
            197=>self.mechanic_xp,
            198 if i<2=>self.work_due(i as usize),
            199=>self.work_due(usize::from(self.modified)),
            200=>self.workshop_enabled.into(),
            201=>self.garage.remembered_kits().len() as u32,
            202=>self.garage.remembered_kits().get(j).map_or(0,|kit|kit.id),
            203|204=>self.garage.running_kit_plan(i).map_or(0,|plan|plan.iter().map(|line|match line{
                workshop::KitItem::Missing{standard,express,..}=>if k==204{*express}else{*standard},_=>0
            }).sum()),
            205=>self.garage.running_kit_plan(i).map_or(0,|plan|plan.iter().filter(|l|matches!(l,workshop::KitItem::Missing{..})).count() as u32),
            206|207=>workshop::kit_definition(i).map_or(0,|kit|kit.parts.iter().map(|&kind|self.garage.running_quote(kind,k==207).0).sum()),
            // Exact resale quote for a market offer, including condition.
            // Uses the same pricing function as the actual inventory sale.
            208=>self.market.listing(j).map_or(0,|l|{
                if let Some(kind)=RunningPartKind::from_id(l.running_kind.into()){
                    self.garage.running_resale_amount(kind,l.running_health)
                }else if l.id==3{
                    ClutchKind::from_id(l.clutch_kind.into()).map_or(0,|kind|self.garage.clutch_resale_amount(kind,l.clutch_health))
                }else{0}
            }),
            // Current order eligibility, not theoretical catalogue price.
            209=>RunningPartKind::from_id(i).is_some_and(|kind|kind.compatible()&&!kind.built_gearbox()&&(!(kind.chassis_part()||kind.fitment_part())||self.garage.chassis_parts_enabled())&&(!kind.ecu()||self.garage.ecu_enabled())&&(!kind.ignition()||self.garage.ignition_enabled())&&(!kind.intake_manifold()||self.garage.intake_enabled())&&(!kind.airpath()||self.garage.airpath_enabled())&&(!kind.service()||self.garage.service_enabled())&&(!kind.boost_control()||self.garage.boost_enabled())&&(!kind.halfshafts()||self.garage.shafts_enabled())&&(!kind.advanced_differential()||self.garage.differential_enabled()&&!kind.welded())&&(!(kind.crank()||kind.long_stroke())||self.garage.crank_enabled())&&(!kind.internals()||self.garage.internals_enabled())&&(!kind.valvetrain()||self.garage.valvetrain_enabled())&&(!(kind.axle_brake()||kind.suspension()||kind.rims())||self.workshop_enabled&&self.reward_model==3)&&(!kind.brake()||!self.garage.split_brakes())&&(kind.fuel()||kind.cooling()||kind.flywheel()||kind.gearbox()||kind.differential()||kind.internals()||kind.ecu()||kind.ignition()||kind.intake_manifold()||kind.airpath()||kind.service()||kind.boost_control()||kind.halfshafts()||kind.chassis_part()||kind.fitment_part()||(kind.axle_brake()||kind.suspension()||kind.rims())&&self.workshop_enabled||self.garage.fitted_family(kind.family()).kind==kind)).into(),



            100=>self.garage.running_spares().len() as u32,
            101=>self.garage.running_spares().get(j).map_or(0,|p|p.id.into()),
            102=>self.garage.running_spares().get(j).map_or(0,|p|p.kind as u32),
            103=>self.garage.running_spares().get(j).map_or(0,|p|p.health.into()),
            210=>self.garage.split_brakes().into(),
            212=>self.garage.suspension_setup().into(),
            213=>self.garage.internals_enabled().into(),
            258=>self.garage.shafts_enabled().into(),
            300=>(self.garage.can_manual_build()&&self.workshop_enabled&&self.reward_model==3).into(),
            301=>self.workshop_fee(economy::ServiceFee::ManualBuildMaterial)+self.manual_build_quote().labor,
            302=>self.workshop_fee(economy::ServiceFee::ManualBuildMaterial),
            303=>if i==1{self.manual_build_quote().self_ticks}else{self.manual_build_quote().professional_ticks},
            304=>self.manual_build_quote().expertise_required,
            305=>{let car=self.build();let best=[RunningPartKind::StockGearbox,RunningPartKind::ReinforcedGearbox,RunningPartKind::CloseGearbox,RunningPartKind::DragGearbox].into_iter().max_by(|a,b|{
                let score=|k:RunningPartKind|{let (ratios,_,eff,_)=k.gearbox_profile();if i==1{1./(ratios[4]*car.gears.final_scale)}else{(ratios[0]+ratios[1]+ratios[2]+ratios[3])*0.25*eff*car.gears.final_scale}};
                score(*a).total_cmp(&score(*b))});best.map_or(0,|k|k as u32)},
            306=>RunningPartKind::from_id(i).filter(|k|k.gearbox()&&k.compatible()).map_or(0,|k|{
                let mut car=self.build();car.gears.gear_scale=k.gearbox_profile().0;
                (crate::race::gear_limit(car,5)*3.6).round().max(0.)as u32}),
            260=>self.garage.differential_enabled().into(),
            261=>self.garage.differential_setup().into(),
            262=>self.garage.can_differential_work(3).into(),
            263=>RunningPartKind::from_id(i).is_some_and(|k|k.locked()).into(),
            264=>self.differential_quote(i==1).labor,
            265=>self.differential_quote(i==1).professional_ticks,
            266=>self.differential_quote(i==1).self_ticks,
            267=>self.differential_quote(i==1).expertise_required,
            268=>self.workshop_fee(economy::ServiceFee::WeldMaterial),
            259=>RunningPartKind::from_id(i).filter(|k|k.halfshafts()&&k.compatible()).map_or(0,|k|k.shaft_rating()as u32),
            276=>self.garage.chassis_parts_enabled().into(),
            277=>(self.garage.fuel_remaining_l()*1000.).round() as u32,
            278=>(self.garage.tank_capacity_l()*1000.).round() as u32,
            279=>self.garage.refuel_quote(),
            280=>self.safety_missing(i),
            281=>(self.garage.wheel_hardware(false,true).mass_kg*10.).round() as u32,
            282=>(self.garage.wheel_hardware(false,true).front_weight*1000.).round() as u32,
            283=>(self.garage.wheel_hardware(false,true).cg_height_m*1000.).round() as u32,
            284=>RunningPartKind::from_id(i).map_or(0,|kind|((kind.chassis_delta_kg()+100.)*10.).round()as u32),
            285=>RunningPartKind::from_id(i).filter(|kind|kind.family()==46).map_or(0,|kind|kind.tank_spec().0 as u32),
            286=>self.garage.adjustable_suspension().into(),
            287=>self.garage.suspension_custom().map_or(u32::MAX,|t|t.encode()),
            288=>self.suspension_tune_quote().labor,
            289=>self.suspension_tune_quote().professional_ticks,
            290=>self.suspension_tune_quote().self_ticks,
            291=>self.suspension_tune_quote().expertise_required,
            292=>RunningPartKind::from_id(i).map_or(0,|k|if k.rims(){u32::from(k.rim_dimensions().inches)}else{u32::from(k.tire_dimensions().bead_in)}),
            293=>RunningPartKind::from_id(i).map_or(0,|k|if k.rims(){(k.rim_dimensions().width_in*10.)as u32}else{k.tire_dimensions().width_mm as u32}),
            294=>RunningPartKind::from_id(i).map_or(0,|k|if k.rims(){k.rim_dimensions().barrel_mm as u32}else{k.tire_dimensions().aspect as u32}),
            295=>RunningPartKind::from_id(i).map_or(0,|k|k.rotor_diameter()as u32),
            296=>self.garage.pair_for_wheels(i as u16).is_some().into(),
            297=>self.garage.trio_for_brakes(i as u16).is_some().into(),
            298=>self.wheel_pair_quote().labor,
            299=>self.brake_trio_quote().labor,
            320=>self.wheel_pair_quote().professional_ticks,
            321=>self.wheel_pair_quote().self_ticks,
            322=>self.wheel_pair_quote().expertise_required,
            323=>self.brake_trio_quote().professional_ticks,
            324=>self.brake_trio_quote().self_ticks,
            325=>self.brake_trio_quote().expertise_required,
            326=>(self.garage.wheel_hardware(false,true).radius_m*1000.).round()as u32,
            327=>(self.garage.wheel_hardware(false,true).pitch_omega*100.).round()as u32,
            328=>(self.garage.wheel_hardware(false,true).pitch_damping*1000.).round()as u32,
            329=>(self.garage.wheel_hardware(false,true).rebound_damping*1000.).round()as u32,

            104 if (45..=52).contains(&i)&&self.garage.chassis_parts_enabled()=>self.garage.fitted_family(i as usize).id.into(),
            105 if (45..=52).contains(&i)&&self.garage.chassis_parts_enabled()=>self.garage.fitted_family(i as usize).kind as u32,
            106 if (45..=52).contains(&i)&&self.garage.chassis_parts_enabled()=>self.garage.fitted_family(i as usize).health.into(),
            174 if (45..=52).contains(&i)&&self.garage.chassis_parts_enabled()=>1,
            104 if i==38&&self.garage.shafts_enabled()=>self.garage.fitted_family(38).id.into(),
            105 if i==38&&self.garage.shafts_enabled()=>self.garage.fitted_family(38).kind as u32,
            106 if i==38&&self.garage.shafts_enabled()=>self.garage.fitted_family(38).health.into(),
            174 if i==38&&self.garage.shafts_enabled()=>1,
            253=>self.garage.boost_enabled().into(),
            254=>(self.garage.nitrous_remaining()*1000.).round() as u32,
            255=>(self.garage.nitrous_capacity()*1000.).round() as u32,
            256=>self.garage.nitrous_auto().into(),
            257=>self.garage.nitrous_refill_cost(),
            104 if (35..38).contains(&i)&&self.garage.boost_enabled()=>self.garage.fitted_family(i as usize).id.into(),
            105 if (35..38).contains(&i)&&self.garage.boost_enabled()=>self.garage.fitted_family(i as usize).kind as u32,
            106 if (35..38).contains(&i)&&self.garage.boost_enabled()=>self.garage.fitted_family(i as usize).health.into(),
            174 if (35..38).contains(&i)&&self.garage.boost_enabled()=>1,
            252=>self.garage.service_enabled().into(),
            104 if (30..35).contains(&i)&&self.garage.service_enabled()=>self.garage.fitted_family(i as usize).id.into(),
            105 if (30..35).contains(&i)&&self.garage.service_enabled()=>self.garage.fitted_family(i as usize).kind as u32,
            106 if (30..35).contains(&i)&&self.garage.service_enabled()=>self.garage.fitted_family(i as usize).health.into(),
            174 if (30..35).contains(&i)&&self.garage.service_enabled()=>1,
            250=>self.garage.airpath_enabled().into(),
            251=>RunningPartKind::from_id(i).filter(|k|k.airpath()&&k.compatible()).map_or(0,|k|(1000.*crate::powertrain_airpath::Hardware::nominal_flow(k as u8)) as u32),
            104 if (27..30).contains(&i)&&self.garage.airpath_enabled()=>self.garage.fitted_family(i as usize).id.into(),
            105 if (27..30).contains(&i)&&self.garage.airpath_enabled()=>self.garage.fitted_family(i as usize).kind as u32,
            106 if (27..30).contains(&i)&&self.garage.airpath_enabled()=>self.garage.fitted_family(i as usize).health.into(),
            174 if (27..30).contains(&i)&&self.garage.airpath_enabled()=>1,
            244=>self.garage.intake_enabled().into(),
            245..=247=>RunningPartKind::from_id(i).filter(|k|k.intake_manifold()&&k.compatible()).map_or(0,|part|(1000.*part.intake_profile().0[(k-245) as usize]).round() as u32),
            248=>RunningPartKind::from_id(i).filter(|k|k.intake_manifold()&&k.compatible()).map_or(0,|k|(1000.*k.intake_profile().1).round() as u32),
            249=>RunningPartKind::from_id(i).filter(|k|k.intake_manifold()&&k.compatible()).map_or(0,|k|(1000.*k.intake_profile().2).round() as u32),
            104 if i==26&&self.garage.intake_enabled()=>self.garage.fitted_family(26).id.into(),
            105 if i==26&&self.garage.intake_enabled()=>self.garage.fitted_family(26).kind as u32,
            106 if i==26&&self.garage.intake_enabled()=>self.garage.fitted_family(26).health.into(),
            174 if i==26&&self.garage.intake_enabled()=>1,
            241=>self.garage.ignition_enabled().into(),
            242=>RunningPartKind::from_id(i).filter(|k|k.ignition()&&k.compatible()).map_or(0,|k|(1000.*k.ignition_profile().0).round()as u32),
            243=>RunningPartKind::from_id(i).filter(|k|k.ignition()&&k.compatible()).map_or(0,|k|k.ignition_profile().1 as u32),
            104 if i==25&&self.garage.ignition_enabled()=>self.garage.fitted_family(25).id.into(),
            105 if i==25&&self.garage.ignition_enabled()=>self.garage.fitted_family(25).kind as u32,
            106 if i==25&&self.garage.ignition_enabled()=>self.garage.fitted_family(25).health.into(),
            174 if i==25&&self.garage.ignition_enabled()=>1,
            231=>self.garage.ecu_enabled().into(),
            232=>self.garage.ecu_calibration().tune.encode().unwrap(),
            233=>self.garage.programmable_ecu().into(),
            234=>{
                let paid=self.ecu_diagnostic==Some((i,usize::from(self.modified),self.garage.time()));
                if !paid&&self.mechanic_xp<4{0}else{
                    crate::powertrain_ecu::Tune::decode(i).map_or(0,|t|{
                        let c=self.ecu_candidate(t);let bits=c.ecu.warning(c.internals,c);
                        if paid||self.mechanic_xp>=8{bits|16}else{(bits&1)|8}
                    })
                }
            },
            235=>crate::powertrain_ecu::Tune::preset(i,self.garage.internal_hardware(false)).and_then(|t|t.encode()).unwrap_or(0),
            236=>self.workshop_fee(economy::ServiceFee::EcuTune),237=>crate::powertrain_ecu::PRESET_TICKS,238=>crate::powertrain_ecu::DIY_XP,239=>crate::powertrain_ecu::DIY_TICKS,
            240=>if self.mechanic_xp<4{0}else{crate::powertrain_ecu::safe_rpm(self.garage.internal_hardware(false)) as u32},
            104 if i==24&&self.garage.ecu_enabled()=>self.garage.fitted_family(24).id.into(),
            105 if i==24&&self.garage.ecu_enabled()=>self.garage.fitted_family(24).kind as u32,
            106 if i==24&&self.garage.ecu_enabled()=>self.garage.fitted_family(24).health.into(),
            174 if i==24&&self.garage.ecu_enabled()=>1,
            225=>self.garage.valvetrain_enabled().into(),
            226=>RunningPartKind::from_id(i).filter(|k|k.head()&&k.compatible()).map_or(0,|k|(k.head_profile().0*1000.).round()as u32),
            227=>RunningPartKind::from_id(i).filter(|k|k.valvetrain()&&k.compatible()).map_or(0,|k|if k.head(){k.head_profile().1 as u32}else{k.cam_profile().1 as u32}),
            228..=230=>RunningPartKind::from_id(i).filter(|k|k.valvetrain()&&!k.head()&&k.compatible()).map_or(0,|kind|(kind.cam_profile().0[(k-228)as usize]*1000.).round()as u32),
            216=>self.garage.crank_enabled().into(),
            217=>RunningPartKind::from_id(i).filter(|k|k.crank()).map_or(0,|k|(k.crank_profile().1*1000.).round() as u32),
            218=>RunningPartKind::from_id(i).filter(|k|k.crank()).map_or(0,|k|(k.crank_profile().2*10000.).round() as u32),
            219=>self.garage.pair_for_crank(i as u16).map_or(0,|(_,r)|r.id as u32),
            220=>RunningPartKind::from_id(i).is_some_and(|k|self.garage.geometry_fits(k)).into(),
            221=>self.crank_pair_quote().labor,222=>self.crank_pair_quote().professional_ticks,223=>self.crank_pair_quote().self_ticks,224=>self.crank_pair_quote().expertise_required,
            214|215=>RunningPartKind::from_id(i).filter(|kind|kind.internals()&&kind.compatible()).map_or(0,|kind|{let (block,rods,rpm)=kind.internal_profile();if k==214{if kind.crank(){kind.crank_profile().0 as u32}else{block.max(rods)as u32}}else{rpm as u32}}),
            104 if self.garage.internal_family_enabled(i as usize)=>self.garage.fitted_family(i as usize).id.into(),
            105 if self.garage.internal_family_enabled(i as usize)=>self.garage.fitted_family(i as usize).kind as u32,
            106 if self.garage.internal_family_enabled(i as usize)=>self.garage.fitted_family(i as usize).health.into(),
            174 if self.garage.internal_family_enabled(i as usize)=>1,
            104 if (17..=18).contains(&i)&&self.workshop_enabled=>self.garage.fitted_family(i as usize).id.into(),
            105 if (17..=18).contains(&i)&&self.workshop_enabled=>self.garage.fitted_family(i as usize).kind as u32,
            106 if (17..=18).contains(&i)&&self.workshop_enabled=>self.garage.fitted_family(i as usize).health.into(),
            174 if (17..=18).contains(&i)&&self.workshop_enabled=>1,
            211 if i<2=>(self.garage.axle_thermal()[i as usize].rotor*1000.).round()as u32,
            104 if (11..=16).contains(&i)&&self.garage.split_brakes()=>self.garage.fitted_family(i as usize).id.into(),
            105 if (11..=16).contains(&i)&&self.garage.split_brakes()=>self.garage.fitted_family(i as usize).kind as u32,
            106 if (11..=16).contains(&i)&&self.garage.split_brakes()=>if self.status(117,0)!=0{self.garage.fitted_family(i as usize).health.into()}else{101},
            174 if (11..=16).contains(&i)=>self.status(117,0),
            104 if (2..=10).contains(&i)=>self.garage.fitted_family(i as usize).id.into(),
            104 if i<2=>self.garage.fitted_running(i==1).id.into(),
            105 if (2..=10).contains(&i)=>self.garage.fitted_family(i as usize).kind as u32,
            105 if i<2=>self.garage.fitted_running(i==1).kind as u32,
            106 if i==9=>if self.inspection().known&(1<<1)!=0{self.garage.fitted_family(9).health.into()}else{101},
            106 if i==10=>if self.inspection().known&(1<<15)!=0{self.garage.fitted_family(10).health.into()}else{101},
            106 if (2..=8).contains(&i)=>if self.inspection().known&(1<<(i+5))!=0{self.garage.fitted_family(i as usize).health.into()}else{101},
            106 if i<2=>if self.inspection().known & (1 << if i==1{6}else{3})!=0 {
                self.garage.fitted_running(i==1).health.into()
            }else{101},
            107=>self.garage.running_orders().len() as u32,
            108=>self.garage.running_orders().get(j).map_or(0,|o|o.part.kind as u32),
            109=>self.garage.running_orders().get(j).map_or(0,|o|o.ready_at.saturating_sub(self.garage.time()).min(u32::MAX as u64) as u32),
            110 if i<=u16::MAX.into()=>self.garage.running_resale(i as u16).unwrap_or(0),
            111|112=>RunningPartKind::from_id(i).map_or(0,|kind|self.garage.running_quote(kind,k==112).0),
            113=>self.market.listing(j).map_or(0,|l|l.running_kind.into()),
            114=>self.market.listing(j).filter(|l|l.running_kind!=0).map_or(0,|l|self.market_price(l)),
            115=>self.market.listing(j).filter(|l|l.running_kind!=0).map_or(0,|l|l.running_health.into()),
            116=>RunningPartKind::from_id(i).is_some_and(|k|k.compatible()).into(),
            117=>((self.inspection().known>>6)&1).into(),
            118..=123=>RunningPartKind::from_id(i).map_or(0,|kind|{
                let (bite,fade,cooling)=kind.brake_profile();
                match k{118=>(kind.grip_factor()*1000.).round() as u32,119=>kind.tire_wear(self.garage.service_wear()[3]).into(),
                120=>(bite*1000.).round() as u32,121=>(fade*1000.).round() as u32,122=>(cooling*1000.).round() as u32,_=>kind.brake_wear().into()}
            }),
            124=>1,
            125=>self.garage.needs_full_restore().into(),
            126=>u32::from(self.runoff.missed) | (u32::from(self.runoff.hot)<<1) | (u32::from(self.runoff.boil)<<2) | (u32::from(self.runoff.entry>0.)<<3),
            127=>self.runoff.tires.into(),128=>self.runoff.chassis.into(),
            129=>((self.runoff.entry*10.).round()) as u32,
            130=>if self.garage.thermal().fluid>=0.66{2}else{u32::from(self.garage.thermal().rotor>=0.17)},
            131=>self.garage.chassis().into(),132=>self.garage.chassis_quote(),
            133=>self.runoff.samples.len() as u32,134=>f_shutdown::pavement(if self.active.is_some()||self.result!=0{self.race_tier}else{self.tier}) as u32,
            135=>self.tree_number,136=>self.cash_reward(campaign::CashReward::Challenge,self.tier),137=>self.highest_tier,138=>self.rank_preference,
            139=>self.tree_level(j/4,j%4),
            140=>self.run.stage(j/4).get(j%4).filter(|n|n.reward_kind!=RewardKind::Mystery).map_or(0,|n|(self.tree_target_et(j/4,n.id)*1000.).round()as u32),
            141=>self.mystery_awards.iter().find(|&&(tier,number,id,_)|tier==self.tier&&number==self.tree_number&&u32::from(id)==i).map_or(0,|&(_,_,_,award)|award),
            142=>campaign::CashReward::mystery(j).map_or(0,|value|self.cash_reward(value,self.tier)),
            143=>self.projected_rank(j),
            144=>self.packages[usize::from(self.modified)],
            145=>campaign::package_cash(self.garage.economy(),i).unwrap_or(0),
            146=>if campaign::package(i).is_some(){let p=self.installed();let spec=if self.reward_model==3{self.cumulative.effects(self.equipment()).apply(Self::build_points_on(&self.garage,self.modified,self.tuning_points(),i))}else{Self::build_perks_on(&self.garage,self.modified,self.tuning_points(),p,i)};self.rating_for(self.garage.ecu_calibration().apply(spec)).map_or(0,|r|r.rank as u32+1)}else{0},
            147=>self.final_score.get(j).copied().unwrap_or(0),
            148=>u32::from(self.final_race),
            149=>u32::from(self.medals&64!=0),
            150=>if self.reward_model==3{self.reward_cash}else{self.cash_reward(campaign::CashReward::Race,self.race_tier)},
            151=>self.cumulative.owned(i as u16).level.into(),
            152=>card_rewards::definition(i as u16).map_or(0,|d|{let own=self.cumulative.owned(d.id);if own.level==0{d.rarity as u32}else{own.rarity as u32}}),
            153=>card_rewards::definition(i as u16).map_or(0,|d|if d.requirement==card_rewards::Requirement::None{0}else if Equipment::fitted(&self.garage).satisfies(d.requirement){1}else{2}),
            154=>self.cumulative.next(i as u16).map_or(0,|n|n.level.into()),
            155=>self.cumulative.next(i as u16).map_or(0,|n|n.rarity.into()),
            156=>self.cumulative.count(),
            157=>if card_rewards::promotion(i as u16){3}else if self.cumulative.owned(i as u16).level>0{2}else{1},
            // A parked assembly can have a high healthy rank but be
            // immobilized. Expose only readiness, without revealing faults.
            158 if i<=1=>if i==u32::from(self.modified){self.active_ready().into()}else if self.second{
                u32::from(!self.busy(i as usize)&&self.parked_health.iter().all(|&h|h>0)&&self.garage.parked_brake_health()>0&&self.garage.parked_chassis()>0 && self.garage.parked_fuel_operable())
            }else{0},
            159=>self.progression.points,
            160=>self.progression.levels.get(j).copied().unwrap_or(0).into(),
            161=>self.progression.cost(j).unwrap_or(0),
            162=>crate::run_progression::MAX_LEVEL.get(j).copied().unwrap_or(0).into(),
            163=>u32::from(self.progression.meta),
            164=>self.progression_grant,
            165=>self.progression.packed(),
            // Actual award preview, no RNG or hidden forecast. No points
            // from mystery; final rival has its separate guaranteed value.
            166=>self.run.stage(j/4).get(j%4).map_or(0,|n|{
                if self.reward_model!=3||n.reward_kind==RewardKind::Mystery{0}else{
                    self.progression.reward(usize::from(n.reward_kind==RewardKind::Challenge),self.tree_level(j/4,j%4)==3)
                }
            }),
            168=>((self.inspection().known>>7)&1).into(),
            169=>RunningPartKind::from_id(i).map_or(0,|k|(k.boost_psi()*10.) as u32),
            170=>RunningPartKind::from_id(i).map_or(0,|k|k.induction_wear().into()),
            172=>self.garage.fitted_induction().kind.induction_kind().into(),
            173=>RunningPartKind::from_id(i).map_or(0,|k|(k.fuel_capacity()*100.).round() as u32),
            174 if i==9=>((self.inspection().known>>1)&1).into(),
            174 if i==10=>((self.inspection().known>>15)&1).into(),
            174 if (3..=8).contains(&i)=>((self.inspection().known>>(i+5))&1).into(),
            175=>u32::from(self.garage.condition(Component::Engine)>0 && self.garage.fitted_family(3).health>0 && self.garage.fitted_family(4).health>0),
            176=>RunningPartKind::from_id(i).map_or(0,|k|(k.cooling_capacity()*100.).round()as u32),
            177 if i<3=>{let t=self.garage.powertrain_heat();([t.coolant,t.oil,t.intake][i as usize]*10.).round()as u32},
            178 if i<3=>{let t=self.race.peak_temperatures();([t.coolant,t.oil,t.intake][i as usize]*10.).round()as u32},
            171=>RunningPartKind::from_id(i).map_or(0,|k|k.engine_wear() as u32),
            167=>if self.reward_model==3{self.progression.reward(2,false)}else{0},
            _=>0,
        }
    }
}
thread_local! { static HOST:RefCell<Session> = RefCell::new(Session::new(123)); }
#[no_mangle] pub extern "C" fn de_f_new(seed:u32) {HOST.with(|h| *h.borrow_mut()=Session::new(seed));}
#[no_mangle] pub extern "C" fn de_f_configure(seed:u32,difficulty:u32,assists:u32)->u32 {
    if difficulty>2 || assists>3 {return 0;}
    HOST.with(|h| *h.borrow_mut()=Session::configured(seed,difficulty,assists));1
}
#[no_mangle] pub extern "C" fn de_f_configure_route(seed:u32,difficulty:u32,assists:u32,model:u32)->u32 {
    if difficulty>2 || assists>3 || !matches!(model,1|2) {return 0;}
    HOST.with(|h| *h.borrow_mut()=Session::configured_route(seed,difficulty,assists,model));1
}
#[no_mangle] pub extern "C" fn de_f_configure_starter_route(seed:u32,difficulty:u32,assists:u32,route_model:u32,starter_model:u32)->u32{
    if difficulty>2||assists>3||!matches!(route_model,1|2){return 0}
    let Some(model)=u16::try_from(starter_model).ok().and_then(crate::vehicle_platform::ModelId::from_id)else{return 0};
    let Some(s)=Session::configured_starter(seed,difficulty,assists,route_model,model)else{return 0};
    HOST.with(|h|*h.borrow_mut()=s);1
}
/// Explicit currency selection for versioned journals. Unknown versions leave
/// the existing live session untouched. Old ABI entry points remain legacy.
#[no_mangle] pub extern "C" fn de_f_configure_starter_economy(seed:u32,difficulty:u32,assists:u32,route_model:u32,starter_model:u32,economy_id:u32)->u32{
    if difficulty>2||assists>3||!matches!(route_model,1|2){return 0}
    let Some(version)=EconomyVersion::from_id(economy_id)else{return 0};
    let Some(model)=u16::try_from(starter_model).ok().and_then(crate::vehicle_platform::ModelId::from_id)else{return 0};
    let Some(s)=Session::configured_starter_with_economy(seed,difficulty,assists,route_model,model,version)else{return 0};
    HOST.with(|h|*h.borrow_mut()=s);1
}
/// Reference estimates for the actual opening configuration; never changes
/// the active session, the route RNG, or the player's wallet.
#[no_mangle] pub extern "C" fn de_f_starter_preview(model:u32,key:u32)->u32 {
    thread_local!{static PREVIEWS:std::cell::RefCell<[Option<(u32,u32,u32)>;128]>=const{std::cell::RefCell::new([None;128])};}
    let Some(id)=u16::try_from(model).ok().and_then(crate::vehicle_platform::ModelId::from_id)else{return 0};
    if crate::vehicle_platform::StarterOffer::by_model(id).is_none(){return 0}
    PREVIEWS.with(|p|{
        let row={let cached=p.borrow()[model as usize];cached.unwrap_or_else(||{
            let mut s=Session::configured_starter(450,1,0,2,id).expect("validated starter offer");
            s.reward_model=3;s.acquisition_model=id.is_daily_roster();s.rate();let row=(s.status(35,0),s.status(36,0),s.status(37,0));p.borrow_mut()[model as usize]=Some(row);row
        })};
        match key{0=>row.0,1=>row.1,2=>row.2,_=>0}
    })

}
#[no_mangle] pub extern "C" fn de_f_launch_model(version:u32)->u32 {
    if !matches!(version,1..=3) {return 0;}
    HOST.with(|h| {
        let mut h=h.borrow_mut();
        h.revised_launch=version>=2;
        h.strict_launch=version==3;
        let target=h.two_step[usize::from(h.modified)];
        h.race.configure_launch(version>=2,target);
        h.race.configure_strict_launch_motion(version==3);
    });
    1
}
#[no_mangle] pub extern "C" fn de_f_status(k:u32,i:u32)->u32 {HOST.with(|h|h.borrow().status(k,i))}
#[no_mangle] pub extern "C" fn de_f_action(k:u32,i:u32)->u32 {HOST.with(|h|h.borrow_mut().action(k,i).into())}
#[no_mangle] pub extern "C" fn de_f_tick(k:u32,p:f32) {HOST.with(|h|h.borrow_mut().step(k,p));}
#[no_mangle] pub extern "C" fn de_f_frame(k:u32)->f32 {
    HOST.with(|h|{let h=h.borrow(); let f:Frame=h.race.frame();match k {
        0=>f.phase as u32 as f32,1=>u32::from(f.green) as f32,2=>f.rpm,3=>f.load,4=>f.speed,
        5=>f.distance,6=>f.rival_distance,7=>f.elapsed,9=>f.gear as f32,10=>u32::from(f.engine_on) as f32,
        11=>f.shift_low,12=>f.shift_high,13=>f.result.map_or(0.,|s|s.foul as f32),14=>f.result.map_or(0.,|s|s.rival_et),15=>h.race.start_ambers() as f32,16=>h.race.rollout_metres(),17=>f.slip,18=>h.race.clutch_state().excess_rpm,19=>h.race.clutch_state().temperature,20=>h.race.clutch_state().energy_j,21=>h.race.clutch_state().peak_rpm,22=>h.race.clutch_state().overload_seconds,23=>h.race.clutch_state().peak_temperature,24=>h.race.clutch_torque().0,25=>h.race.clutch_torque().1,26=>h.race.gear_state().gearbox_temp,27=>h.race.gear_state().axle_temp,28=>h.race.gear_state().peak_input_nm,29=>h.race.gear_state().peak_axle_nm,30=>h.race.gear_state().gear_overload_s,31=>h.race.gear_state().axle_overload_s,32=>h.race.axle_contact()[0],33=>h.race.axle_contact()[1],34=>h.race.gear_state().gear_damage,35=>h.race.gear_state().axle_damage,36=>u32::from(h.race.physical_wheels())as f32,
            37..=38=>h.race.wheel_state().driven[(k-37)as usize].omega,
            39..=40=>h.race.wheel_state().driven[(k-39)as usize].slip,
            41..=42=>h.race.wheel_state().driven[(k-41)as usize].angle,43=>h.race.wheel_state().rear_angle,
            44..=45=>h.race.wheel_state().driven[(k-44)as usize].force_n,
            46..=47=>h.race.wheel_state().driven[(k-46)as usize].torque_nm,
            48..=49=>h.race.wheel_state().driven[(k-48)as usize].normal_n,
            50..=51=>h.race.wheel_state().driven[(k-50)as usize].temperature,
            52..=53=>h.race.wheel_state().driven[(k-52)as usize].energy_j,
            54=>h.race.wheel_state().peak_transfer_nm,55=>h.race.wheel_state().differential_transfer_nm,
            56=>h.race.wheel_wear()as f32,57=>h.race.coupling_target_rpm(),58..=59=>h.race.wheel_state().driven[(k-58)as usize].peak_slip,60..=61=>h.race.wheel_state().driven[(k-60)as usize].peak_temperature,62..=63=>h.race.internal_state().damage[(k-62)as usize],64..=65=>h.race.internal_state().peak_load[(k-64)as usize],66=>h.race.internal_state().damage[2],67=>h.race.internal_state().peak_load[2],68..=69=>h.race.internal_state().damage[(k-65)as usize],70..=71=>h.race.internal_state().peak_load[(k-67)as usize],72=>h.race.internal_state().ignition_damage,73=>h.race.internal_state().ignition_peak,74=>h.race.internal_state().intake_damage,75=>h.race.internal_state().intake_peak,76=>h.race.internal_state().nitrous_used,77=>h.race.internal_state().nitrous_fraction,78=>h.race.induction_voice_gain(),79=>h.race.gear_state().shaft_damage,80=>h.race.gear_state().shaft_peak_nm[0],81=>h.race.gear_state().shaft_peak_nm[1],82=>h.race.gear_state().shaft_overload_s,
            83=>h.race.gear_state().prop_damage,84=>h.race.gear_state().rear_damage,85=>h.race.gear_state().rear_shaft_damage,86=>h.race.gear_state().center_damage,
            87=>h.race.transmission_state().converter_damage,88=>h.race.transmission_state().internal_damage,
            89..=90=>h.race.transmission_state().dual_damage[(k-89)as usize],91=>h.race.transmission_state().variator_damage,_=>0.
    }})
}

// Initialize the replay baseline before any action. The active session
// always earns subsequent XP from deterministic accepted driving events.
#[no_mangle] pub extern "C" fn de_f_progression_start(meta:u32,points:u32,packed:u32)->u32{
    if meta>1{return 0}
    HOST.with(|h|{let mut s=h.borrow_mut();
        if s.active.is_some()||s.garage.time()!=0||s.run.stages_done()!=0||s.medals!=0{return 0}
        let Some(p)=crate::run_progression::Progression::from_start(meta==1,points,packed)else{return 0};
        s.progression=p;s.draft.set_limits(p.draft_limits());1
    })
}
#[no_mangle] pub extern "C" fn de_f_driver_start(a:u32,b:u32,c:u32,d:u32)->u32{
    HOST.with(|h|{let mut s=h.borrow_mut();
        if s.active.is_some()||s.garage.time()!=0||s.run.stages_done()!=0||s.medals!=0{return 0;}
        let Some(progress)=DriverProgress::with_start([a,b,c,d])else{return 0;};
        s.driver=progress;1
    })
}
#[no_mangle] pub extern "C" fn de_f_driver_xp(i:u32)->u32{HOST.with(|h|h.borrow().driver.xp(i as usize))}
#[no_mangle] pub extern "C" fn de_f_driver_last(i:u32)->u32{HOST.with(|h|h.borrow().driver.last(i as usize))}
#[no_mangle] pub extern "C" fn de_f_driver_level(i:u32)->u32{HOST.with(|h|h.borrow().driver.level(i as usize) as u32)}
/// Read-only fitted instrument interface: bit 0 = boost (psi), bit 1 =
/// fuel (%), bit 2 = coolant (°C). Boost is advertised only with a fitted
/// induction assembly. Never substitute garage estimates or placeholder values.
#[no_mangle] pub extern "C" fn de_f_instrument_mask()->u32 {HOST.with(|h|4|u32::from(h.borrow().build().boost_psi>0.))}
#[no_mangle] pub extern "C" fn de_f_instrument(channel:u32)->f32 {HOST.with(|h|{let s=h.borrow();if channel==0&&s.build().boost_psi>0.{if s.active.is_some(){s.race.live_boost()}else{0.}}else if channel==2{if s.active.is_some(){s.race.temperatures().coolant}else if let Some(d)=s.platform_drive(){d.condition().heat.coolant}else{s.garage.powertrain_heat().coolant}}else{f32::NAN}})}


#[no_mangle] pub extern "C" fn de_f_slip(key:u32,lane:u32)->f32 {
    HOST.with(|h|h.borrow().race.timing_value(key,lane!=0))
}

#[no_mangle] pub extern "C" fn de_f_rival_timing(key:u32)->f32 {
    HOST.with(|h|h.borrow().race.rival_timing_value(key))
}


#[no_mangle] pub extern "C" fn de_f_reward_model(version:u32)->u32 {
    if !matches!(version,1|2|3){return 0;}
    HOST.with(|h|{
        let mut h=h.borrow_mut();
        if h.active.is_some()||h.garage.time()!=0||h.medals!=0||h.draft.visible().is_some(){return 0;}
        h.reward_model=version;
        h.market=Market::with_induction(h.seed,version>=2,version==3);
        h.draft=Draft::new(h.seed.into(),BASE_LIMITS);
        if version==2{h.draft.prefer_families();}
        h.rate();1
    })
}
#[no_mangle] pub extern "C" fn de_f_runoff(tick:u32,key:u32)->f32 {
    HOST.with(|host|{
        let h=host.borrow();let a=h.runoff.at(tick);
        match key{0=>a.x,1=>a.v,2..=5=>a.angles[(key-2)as usize],6..=9=>a.slip[(key-6)as usize],
            10..=13=>a.omega[(key-10)as usize],14=>a.pressure,15=>a.rotor,16=>a.fluid,
            17..=20=>a.smoke[(key-17)as usize],21..=24=>h.runoff.rotor_work[(key-21)as usize],
            25..=28=>h.runoff.lock_seconds[(key-25)as usize],29..=32=>h.runoff.max_brake_slip[(key-29)as usize],
            33=>h.runoff.tire_work_j,34=>h.runoff.peak_rotor,35=>u32::from(h.runoff.physical)as f32,36=>h.runoff.seconds,37=>a.rpm,38=>a.chute,_=>0.}
    })
}
#[no_mangle] pub extern "C" fn de_f_vehicle_stat(card:u32,key:u32)->f32 {
    if card>u16::MAX as u32{return -1.;}
    HOST.with(|h|h.borrow().vehicle_stat(card as u16,key))
}


#[no_mangle] pub extern "C" fn de_f_dyno(key:u32,rpm:f32)->f32 {
    if !rpm.is_finite() {return -1.;}
    HOST.with(|h|{
        let h=h.borrow();let car=h.build();
        if key==0 {return car.redline;}
        let Some(current)=h.current_setup(car) else {return -1.;};
        let (torque,reduction)=crate::race::dyno_third(current,rpm);
        match key{1=>reduction,2=>torque,3=>crate::race::boost_at(current,rpm),4=>crate::race::fuel_delivery(current,rpm/current.redline,crate::race::boost_at(current,rpm),1.).1*100.,5=>crate::race::fuel_delivery(current,rpm/current.redline,crate::race::boost_at(current,rpm),1.).2*100.,6=>current.heat.coolant,7=>current.heat.oil,8=>current.heat.intake,9=>current.cooling.radiator,10=>current.cooling.oil,11=>current.cooling.charge,12=>(current.drive/0.51).sqrt()*current.ecu.fuel_scale()*current.fuel_demand_scale*current.internals.displacement(),13=>current.clutch.capacity(current.clutch.temperature),14=>current.clutch.temperature,15=>current.clutch.nominal_nm,16=>current.clutch.health,17=>current.clutch.inertia,18=>current.clutch.kinetic_ratio,19=>current.clutch.fade_start,20=>current.clutch.fade_end,21=>current.clutch.heat_capacity,22=>if current.wheels.enabled{current.gears.total_efficiency(current.wheels.layout)}else{current.gears.relative_efficiency()},23=>current.gears.gearbox_temp,24=>current.gears.axle_temp,25=>current.gears.gearbox_capacity(),26=>current.gears.axle_capacity(),27=>current.gears.mesh_eff,28=>current.gears.axle_eff,29=>current.gears.gearbox_health,30=>current.gears.axle_health,31=>current.gears.gearbox_nm,32=>current.gears.axle_nm,33=>current.ecu.reference(current.redline),34=>current.gears.shaft_nm,35=>current.gears.shaft_health,_=>-1.}
    })
}

#[no_mangle] pub extern "C" fn de_f_dyno_with_heat(key:u32,rpm:f32,coolant:f32,oil:f32,intake:f32,load:f32)->f32{
    if !rpm.is_finite(){return -1.}
    HOST.with(|h|{let h=h.borrow();let Some(mut car)=h.current_setup(h.build())else{return -1.};
        car.heat=crate::powertrain_thermal::State{coolant,oil,intake}.finite();
        let load=if load.is_finite(){load.clamp(0.,1.)}else{0.};let boost=crate::race::boost_at(car,rpm)*load;let (_,delivery,pressure)=crate::race::fuel_delivery(car,rpm/car.redline,boost,load);
        match key{2=>crate::race::dyno_third_loaded(car,rpm,load).0,4=>delivery*100.,5=>pressure*100.,13=>car.heat.derate(boost)*100.,14=>crate::race::dyno_third_uncapped(car,rpm,load).0,_=>-1.}
    })
}

/// Read-only test bench snapshot; the caller keeps simulated heat and reserve.
pub fn dyno_live_hardware()->(crate::powertrain_service::Hardware,crate::powertrain_boost::Hardware,f32){
    HOST.with(|h|{let h=h.borrow();let Some(car)=h.current_setup(h.build())else{return (crate::powertrain_service::Hardware::LEGACY,crate::powertrain_boost::Hardware::LEGACY,0.);};
      (car.internals.service,car.internals.boost_control,car.internals.airpath.inlet_delta())})
}
/// Identical torque and fuel functions to the road model. Only a local bench
/// reserve can activate the shot; no inventory, fuel, time or wear is committed.
pub fn dyno_live_values(rpm:f32,heat:crate::powertrain_thermal::State,load:f32,nitrous:f32)->[f32;3]{
    if !rpm.is_finite()||!load.is_finite()||!nitrous.is_finite(){return [0.;3];}
    HOST.with(|h|{let h=h.borrow();let Some(mut car)=h.current_setup(h.build())else{return [0.;3];};
      car.heat=heat.finite();let load=load.clamp(0.,1.);let hardware=car.internals.boost_control;
      let max=if hardware.enabled&&hardware.remaining_kg>0.&&hardware.health[2]>0.&&rpm>=3000.&&load>=0.90{hardware.shot*(0.5+0.5*hardware.health[2])}else{0.};
      let shot=nitrous.clamp(0.,max);
      let boost=crate::race::boost_at(car,rpm)*load;
      let (_,delivery,pressure)=crate::race::fuel_delivery_nitrous(car,rpm/car.redline,boost,load,shot);
      [crate::race::dyno_third_uncapped_nitrous(car,rpm,load,shot).0,delivery*100.,pressure*100.]
    })
}

#[cfg(test)]
mod garage_release_tests {
    use super::*;
    #[test]
    fn cooling_parts_orders_measurement_per_car_heat_and_repair(){
        use crate::powertrain_thermal::{State,Hardware};
        let mut s=Session::configured(123,0,3);s.garage.award(250);
        let start=s.garage.credits();let ids=[20,22,24];
        let cost:u32=ids.iter().map(|&id|s.status(111,id)).sum();
        for id in ids{assert!(s.action(28,id));}
        assert_eq!(s.garage.credits(),start-cost);assert_eq!(s.garage.running_orders().len(),3);
        let pending=s.garage.running_orders()[0].part.id;assert!(!s.action(27,pending.into()));
        assert!(s.action(11,0));assert!(s.action(11,0));
        let parts=s.garage.running_spares().to_vec();
        for p in parts{assert!(s.action(27,p.id.into()));}
        assert_eq!(s.garage.cooling_hardware(true),Hardware{radiator:1.75,oil:1.85,charge:1.75});
        assert!(!s.action(28,25));assert!(!s.action(28,26));assert!(!s.action(28,27));
        let hot=State{coolant:128.,oil:145.,intake:86.};
        let engine=s.garage.condition(Component::Engine);
        s.garage.apply_powertrain_heat(hot,hot,true,0.,true);assert!(s.garage.condition(Component::Engine)<engine);
        s.clear_inspection();assert_eq!(s.status(106,5),101);assert!(s.action(31,4));assert_eq!(s.status(106,5),99);
        // Restore heat after the day-scale inspection to isolate per-car cooling.
        s.garage.apply_powertrain_heat(hot,hot,false,0.,false);
        let mut parked=[100;5];s.garage.swap_condition(&mut parked);assert_eq!(s.garage.powertrain_heat(),State::COLD);
        s.garage.swap_condition(&mut parked);assert_eq!(s.garage.powertrain_heat(),hot);
        assert!(s.garage.emergency_restore());assert_eq!(s.garage.powertrain_heat(),State::COLD);assert_eq!(s.garage.fitted_family(5).health,100);
        assert!(s.action(11,0));assert!(s.garage.powertrain_heat().coolant<23.);
    }
    #[test]
    fn fuel_parts_have_independent_identity_paid_delivery_and_diagnostics(){
        let mut s=Session::configured(123,0,3);
        s.garage.award(200);
        let initial=s.garage.credits();let before=s.garage.fitted_family(3);
        assert_eq!(s.status(106,3),101);assert_eq!(s.status(106,4),101);
        assert!(s.action(31,2));assert_eq!(s.status(106,3),100);assert_eq!(s.status(106,4),101);
        let cost=s.status(111,14);assert!(s.action(28,14));assert_eq!(s.garage.credits(),initial-cost);
        assert!(!s.action(28,15));assert!(!s.action(28,18));
        let id=s.garage.running_orders()[0].part.id;
        assert!(!s.action(27,id.into()));
        assert!(s.action(11,0));assert!(s.action(11,0));assert!(s.action(27,id.into()));
        assert_eq!(s.status(105,3),14);assert_eq!(s.status(105,4),16);
        assert!(s.garage.running_spares().contains(&before));
        let pump=s.garage.fitted_family(3);
        let mut other=[100;5];s.garage.swap_condition(&mut other);
        assert_eq!(s.garage.fitted_family(3).kind,RunningPartKind::StockPump);
        assert_ne!(s.garage.fitted_family(3).id,before.id);
        s.garage.swap_condition(&mut other);assert_eq!(s.garage.fitted_family(3),pump);
        s.garage.buy_running(RunningPartKind::StreetTurbo,100,1).unwrap();
        let turbo=s.garage.running_spares().last().unwrap().id;
        assert!(s.action(27,turbo.into()));
        s.garage.record_pass();s.clear_inspection();
        assert_eq!(s.status(106,3),101);assert_eq!(s.status(106,4),101);
        assert!(s.action(31,2));assert!(s.action(31,3));
        assert_eq!(s.status(106,3),99);assert_eq!(s.status(106,4),98);
        assert!(s.garage.emergency_restore());assert_eq!(s.garage.fitted_family(3).health,100);assert_eq!(s.garage.fitted_family(4).health,100);
    }
    #[test]
    fn induction_conditional_cards_rank_wear_and_dyno_share_setup(){
        let mut s=Session::configured_route(123,0,3,2);s.reward_model=3;
        let stock=s.build();let rpm=stock.redline*0.7;
        let base=crate::race::dyno_third(stock,rpm).0;
        assert!(s.cumulative.obtain(19));assert!(s.cumulative.obtain(20));
        assert_eq!(s.build(),stock);
        s.garage.buy_running(RunningPartKind::StreetTurbo,100,1).unwrap();
        let id=s.garage.running_spares()[0].id;
        assert!(s.action(27,id.into()));
        let hot=s.build();assert_eq!(hot.induction_kind,1);
        assert!(hot.boost_psi>7. && hot.boost_psi<8.);
        assert!(crate::race::dyno_third(hot,rpm).0>base);
        assert!(s.cumulative.obtain(card_rewards::promotion_id(19,card_rewards::Rarity::Epic)));
        assert!(s.build().boost_psi>hot.boost_psi);
        let nominal=s.build();let start=s.garage.condition(Component::Engine);
        s.garage.record_pass_with_signed_brakes(s.current_card_effects().wear_points(),0);
        assert!(start-s.garage.condition(Component::Engine)>FIXTURE.wear_per_pass[0]);
        assert_eq!(s.garage.fitted_induction().health,97);
        assert!(s.garage.current_setup(s.build()).unwrap().boost_psi<nominal.boost_psi);
        let stock_id=s.garage.running_spares().iter().find(|p|p.kind==RunningPartKind::NaturallyAspirated).unwrap().id;
        assert!(s.action(27,stock_id.into()));assert_eq!(s.build().boost_psi,0.);
        assert_eq!(s.cumulative.owned(19).rarity,3);
        let old=s.garage.running_spares().iter().find(|p|p.id==id).unwrap();assert_eq!(old.health,97);
        s.garage.buy_running(RunningPartKind::RootsSupercharger,100,1).unwrap();
        let blower=s.garage.running_spares().last().unwrap().id;
        assert!(s.action(27,blower.into()));assert!(s.build().boost_psi>5.&&s.build().boost_psi<6.);
        assert!(Equipment::fitted(&s.garage).supercharger);assert!(!Equipment::fitted(&s.garage).turbo);
        s.garage.buy_running(RunningPartKind::OtherManifold,100,1).unwrap();
        let bad=s.garage.running_spares().last().unwrap().id;let before=s.garage.fitted_induction();
        assert!(!s.action(27,bad.into()));assert_eq!(s.garage.fitted_induction(),before);
        let mut other=[100;5];s.garage.swap_condition(&mut other);
        assert_eq!(s.garage.fitted_induction().kind,RunningPartKind::NaturallyAspirated);
        s.garage.swap_condition(&mut other);assert_eq!(s.garage.fitted_induction(),before);
        assert!(s.garage.emergency_restore());assert_eq!(s.garage.fitted_induction().health,100);
    }
    #[test]
    fn actual_assistance_levels_reduce_launch_delay_without_manual_bonus(){
        let drive=|xp|{let mut s=Session::configured_route(450,0,3,2);s.strict_launch=true;s.reward_model=2;
            s.driver=DriverProgress::with_start(xp).unwrap();
            assert!(s.action(1,1));s.step(1,1.);
            for _ in 0..8000{if s.active.is_none(){break}s.step(0,1.);}
            let result=s.race.frame().result.unwrap();assert_eq!(result.foul,0);
            (result.reaction,s.driver.xp(2),s.driver.xp(3))
        };
        let base=drive([0;4]);let trained=drive([0,0,300,300]);
        assert!(trained.0<base.0);assert_eq!((base.1,base.2),(5,5));assert_eq!((trained.1,trained.2),(305,305));
    }
    #[test]
    fn actual_valid_loss_awards_assist_xp_but_foul_does_not(){
        let mut s=Session::configured_route(450,0,3,2);s.reward_model=2;s.strict_launch=true;
        assert!(s.action(1,1));s.prepare(Active::Tree(1),1.0);
        s.step(1,1.);for _ in 0..8000{if s.active.is_none(){break} s.step(0,1.);}
        let slip=s.race.frame().result.unwrap();assert_eq!(slip.foul,0);assert!(!slip.won);assert_eq!(s.run.state(),State::RunLost);
        assert_eq!((s.driver.xp(0),s.driver.xp(1),s.driver.xp(2),s.driver.xp(3)),(0,0,5,5));
        let mut f=Session::configured_route(6,0,0,2);f.strict_launch=true;
        assert!(f.action(1,1));f.step(1,1.);f.step(2,1.);
        for _ in 0..2000{if f.active.is_none(){break}f.step(0,0.);}
        assert_ne!(f.race.frame().result.unwrap().foul,0);assert_eq!((f.driver.xp(0),f.driver.xp(1)),(0,0));
    }


    #[test]
    fn owned_vehicle_rank_preview_matches_switch_without_mutation(){
        let mut s=Session::new(123);assert_eq!(s.projected_rank(1),0);
        s.second=true;s.cards[1]=8;s.perks[1]=[10,14,0];
        assert!(s.action(14,1));
        s.garage.buy_running(crate::f_garage::RunningPartKind::Drag,87,1).unwrap();
        let tire=s.garage.running_spares()[0].id;
        s.garage.fit_running(tire).unwrap();s.rate();
        assert!(s.action(14,0));
        s.garage.record_pass();s.rate();
        let before=(s.modified,s.garage.credits(),s.garage.time(),s.parked_health,s.garage.fitted_running(false),s.garage.fitted_clutch(),s.status(35,0));
        let other=s.projected_rank(1);assert!(other>0);
        assert_eq!(before,(s.modified,s.garage.credits(),s.garage.time(),s.parked_health,s.garage.fitted_running(false),s.garage.fitted_clutch(),s.status(35,0)));
        assert!(s.action(14,1));assert_eq!(other,s.status(35,0));
        assert_eq!(s.projected_rank(0),before.6);
        assert!(s.action(14,0));assert_eq!(s.status(35,0),before.6);
    }

    #[test]
    fn full_kit_restores_all_without_spending_time_even_in_pits(){
        let mut game=Session::new(2);
        game.garage.record_pass();
        let before=(game.garage.time(),game.garage.credits());
        game.kits=2;
        assert!(game.action(18,0)); // Old replay keeps single-part meaning.
        assert!(game.garage.condition(Component::Tires)<100);
        assert_eq!(game.kits,1);
        assert!(game.action(2,1));
        game.pit_ticks=1;
        assert!(game.action(19,0));
        assert!(PARTS.into_iter().all(|part|game.garage.condition(part)==100));
        assert_eq!((game.garage.time(),game.garage.credits()),before);
        assert_eq!((game.kits,game.pit_ticks),(0,1));
    }

    #[test]
    fn contract_cannot_be_repeated_by_waiting_and_recovery_is_bounded(){
        let mut game=Session::new(2);
        assert!(game.action(20,0));assert!(!game.action(20,0));
        for _ in 0..3 {assert!(game.action(11,0));}
        assert!(!game.action(20,0));
        for _ in 0..9 {game.garage.record_pass();}
        assert!(!game.garage.can_start_pass());
        for _ in 0..20 {if !game.action(20,0){break;}}
        assert_eq!(game.garage.credits(),36); // Can now afford the failing clutch.
        assert!(!game.action(20,0));
        assert!(game.action(6,2));assert!(!game.action(20,0));
        assert!(game.action(11,0));assert!(game.action(11,0));
        assert!(game.action(7,2));assert!(game.garage.can_start_pass());
    }

    #[test]
    fn dyno_reads_current_worn_build_and_actual_racing_torque_band(){
        let mut game=Session::new(2);
        let baseline=game.garage.current_setup(game.build()).unwrap();
        let (peak,ratio)=crate::race::dyno_third(baseline,4500.);
        let (limiter,_)=crate::race::dyno_third(baseline,6800.);
        assert!(peak>limiter&&ratio>3.);
        game.garage.record_pass();
        let worn=game.garage.current_setup(game.build()).unwrap();
        assert!(crate::race::dyno_third(worn,4500.).0<peak);
        game.perks[0][0]=9;
        let tuned=game.garage.current_setup(game.build()).unwrap();
        assert!(crate::race::dyno_third(tuned,4500.).0>peak);
    }
}

#[cfg(test)]
mod diagnosis_tests {
    use super::*;

    #[test]
    fn worn_clutch_is_hidden_until_a_specific_inspection_reveals_it() {
        let mut session=Session::new(7);
        for _ in 0..4{session.garage.record_pass();}
        assert_eq!(session.status(71,0),1);
        assert_eq!(session.status(72,2),0);
        assert_eq!(session.status(74,2),0);
        let start=session.garage.time();
        let credits=session.garage.credits();
        assert!(session.action(21,0));
        assert_eq!(session.status(72,0),1);
        assert_eq!(session.status(74,2),0);
        assert!(session.action(21,1));
        assert_eq!(session.status(74,0),0);
        assert!(session.action(21,2));
        assert_eq!(session.status(72,2),2);
        assert_eq!(session.status(74,2),1);
        assert_eq!(session.garage.time(),start+4);
        assert_eq!(session.garage.credits(),credits);
        assert_eq!(session.garage.condition(Component::Clutch),52);
        assert!(!session.action(21,2));
        assert_eq!(session.garage.time(),start+4);
        session.kits=1;
        assert!(session.action(19,0));
        assert_eq!(session.status(71,0),0);
        assert_eq!(session.status(72,2),0);
        assert_eq!(session.garage.condition(Component::Clutch),100);
    }

    #[test]
    fn diagnostic_results_belong_to_the_checked_car_and_cannot_spend_pit_time() {
        let mut session=Session::new(7);
        assert!(session.action(21,2));
        assert_eq!(session.status(72,2),1);
        session.second=true;
        assert!(session.action(14,1));
        assert_eq!(session.status(72,2),0);
        assert!(session.action(14,0));
        assert_eq!(session.status(72,2),1);
        assert!(session.action(2,1));
        assert!(!session.action(21,0));
        assert_eq!(session.status(72,0),0);
    }
}

#[cfg(test)]
mod running_integration_tests {
    use super::*;
    #[test]
    fn fitted_brakes_change_runoff_not_et_and_tires_change_race() {
        fn pass(brake:RunningPartKind,tire:RunningPartKind)->(f32,f32,f32,u8) {
            let mut s=Session::configured_route(95,0,3,2);
            s.reward_model=2;
            for kind in [brake,tire] {
                s.garage.buy_running(kind,100,0).unwrap();
                let id=s.garage.running_spares().last().unwrap().id;
                assert!(s.action(27,id.into()));
            }
            let before=s.garage.brake_health();
            assert!(s.action(1,u32::from(s.run.tree_options()[0].id)));
            s.step(1,1.);
            for _ in 0..12000 {
                if s.active.is_none(){break;}
                s.step(0,1.);
            }
            let slip=s.race.frame().result.unwrap();
            assert_eq!(slip.foul,0);assert!(before>s.garage.brake_health());
            (slip.et,slip.trap,s.vehicle_stat(0,31),s.garage.brake_health())
        }
        let std=pass(RunningPartKind::StandardBrake,RunningPartKind::Street);
        let sprint=pass(RunningPartKind::SprintBrake,RunningPartKind::Street);
        let drag=pass(RunningPartKind::StandardBrake,RunningPartKind::Drag);
        assert_eq!((std.0,std.1),(sprint.0,sprint.1));
        assert!(sprint.2>std.2 && sprint.3<std.3);
        assert!(drag.0<std.0);
    }

    #[test]
    fn physical_brakes_affect_shutdown_without_changing_the_timed_pass(){
        let run=|kind|{
            let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;
            s.garage.buy_running(kind,100,0).unwrap();let id=s.garage.running_spares().last().unwrap().id;
            assert!(s.action(27,id.into()));assert!(s.action(1,1));s.step(1,1.);
            for _ in 0..12000{if s.active.is_none(){break;}s.step(0,1.);}
            let slip=s.race.frame().result.unwrap();assert!(s.runoff.physical);assert_eq!(s.runoff.samples.last().unwrap().v,0.);
            assert_eq!(s.garage.tire_temperatures(),s.runoff.tire_temperatures);
            (slip.et,slip.trap,s.runoff.peak_rotor,s.garage.brake_health())
        };
        let a=run(RunningPartKind::StandardBrake);let b=run(RunningPartKind::EnduranceBrake);
        assert_eq!((a.0,a.1),(b.0,b.1));assert!(b.2<a.2);assert!(b.3>=a.3);
    }

    #[test]
    fn seeded_running_offer_consumed_and_immune_to_legacy_purchase() {
        let mut s=Session::configured_route(95,0,3,2);
        s.market=Market::for_model(95,true);
        let offer=s.market.listing(0).unwrap();
        assert!(offer.running_kind>=5 && offer.running_health<100);
        let before=s.garage.credits();
        assert!(!s.action(13,0));
        assert!(s.action(26,0));
        assert!(!s.action(26,0));
        assert_eq!(s.garage.credits(),before-offer.part_price());
        assert_eq!(s.garage.running_spares()[0].health,offer.running_health);
        assert_eq!(s.status(106,1),101);
    }
}

#[cfg(test)]
mod shutdown_session_tests {
    use super::*;
    #[test]
    fn no_launch_never_wears_parts_and_close_heats_accumulate() {
        let mut foul=Session::configured_route(6,0,0,2);
        foul.reward_model=2;
        assert!(foul.action(1,1));
        foul.step(1,1.);foul.step(2,1.);
        for _ in 0..2000 {if foul.active.is_none(){break;}foul.step(0,0.);}
        assert_ne!(foul.race.frame().result.unwrap().foul,0);
        assert_eq!(foul.garage.brake_health(),100);
        assert!(PARTS.into_iter().all(|c|foul.garage.condition(c)==100));
        assert_eq!(foul.runoff.entry,0.);
        let mut event=Session::configured_route(6,0,3,2);
        event.reward_model=2;
        assert!(event.action(2,1));
        let heat=|s:&mut Session| {
            assert!(s.action(3,0));s.step(1,1.);
            for _ in 0..12000{if s.active.is_none(){break;}s.step(0,1.);}
            assert_eq!(s.race.frame().result.unwrap().foul,0);
            s.garage.thermal().rotor
        };
        let first=heat(&mut event);
        let second=heat(&mut event);
        assert!(first>0.16&&second>first);
    }
}

#[cfg(test)]
mod tree_loop_tests {
    use super::*;
    fn drive(s:&mut Session,id:u16) {
        assert!(s.action(1,id.into()));
        s.step(1,1.);
        for _ in 0..12000 {
            if s.active.is_none(){break;}
            s.step(0,1.);
        }
        assert!(s.active.is_none());
    }

    #[test]
    fn dollar_race_pay_matches_quote_and_legacy_outcome(){
        let mut old=Session::configured_route(6,0,3,2);
        let mut new=Session::configured_route(6,0,3,2);
        new.garage=Garage::new_with_economy(Policy{starting_credits:5200,job_credits:240,..FIXTURE},EconomyVersion::DollarV1).unwrap();
        let before=(old.status(18,0),new.status(18,0));
        let (legacy,dollars)=(old.status(446,0),new.status(446,0));
        assert_eq!((legacy,dollars),(40,900));
        drive(&mut old,1);drive(&mut new,1);
        assert_eq!(old.result,new.result);assert_eq!(old.race.frame().result,new.race.frame().result);
        assert_eq!(old.status(18,0),before.0+legacy);
        assert_eq!(new.status(18,0),before.1+dollars);
    }

    #[test]
    fn dollar_rival_receipt_uses_won_tier_not_next_tree(){
        let mut s=Session::configured_route(6,0,3,2);
        s.reward_model=3;
        s.garage=Garage::new_with_economy(Policy{starting_credits:5200,job_credits:240,..FIXTURE},EconomyVersion::DollarV1).unwrap();
        s.reputation=65;s.highest_tier=2;
        let rival=s.run.rival_id();
        let cash=s.status(18,0);let expected=s.status(453,0);
        assert_eq!(expected,1200);
        drive(&mut s,rival);
        assert_eq!(s.result,4);
        assert_eq!(s.status(18,0),cash+expected);
        assert_eq!(s.status(150,0),expected);
        assert_eq!(s.tree_number,2);
    }


    #[test]
    fn hard_route_point_preview_matches_real_win_and_foul(){
        for meta in [false,true]{
            for foul in [false,true]{
                let mut s=Session::configured_route(6,0,3,2);s.reward_model=3;
                s.progression=crate::run_progression::Progression{meta,..Default::default()};
                drive(&mut s,1);
                if let Some(id)=s.draft.visible().and_then(|offer|offer.first()).copied(){assert!(s.action(8,id.into()));}
                let stage=s.run.stages_done();
                let (i,id)=s.run.tree_options().into_iter().find_map(|n|{
                    let i=s.run.stage(stage).iter().position(|m|m.id==n.id)?;
                    (s.tree_level(stage,i)==3).then_some((i,n.id))
                }).expect("seed 6 has reachable hard ordinary race");
                let expected=s.status(166,(stage*4+i)as u32);
                assert_eq!(expected,s.progression.reward(0,false)+1);
                let before=s.progression.points;
                if foul{
                    s.assists=0;assert!(s.action(1,id.into()));s.step(1,1.);s.step(2,1.);
                    for _ in 0..12000{if s.active.is_none(){break;}s.step(0,1.);}
                    assert_eq!(s.result,3);assert_eq!(s.progression.points,before);assert_eq!(s.progression_grant,0);
                }else{
                    drive(&mut s,id);assert_eq!(s.result,1);assert_eq!(s.progression.points,before+expected);
                    assert_eq!(s.progression_grant,expected);
                }
            }
        }
    }

    #[test]
    fn seeded_route_levels_have_real_distinct_pace_without_changing_opener_or_rival(){
        let mut saw_easy=false;let mut saw_hard=false;
        for seed in 0..512 {
            for tier in [1,2]{
                let mut s=Session::configured_route(seed,1,3,2);
                s.tier=tier;
                let rival=s.tree_target_et(0,s.run.rival_id());
                assert_eq!(s.tree_level(0,0),2);
                assert_eq!(s.tree_target_et(0,s.run.stage(0)[0].id),s.tree_base_et(1.)*campaign::RIVAL_TIME_MULTIPLIER[1]);
                for stage in 0..5{
                    let nodes=s.run.stage(stage);
                    let normal:Vec<_>=nodes.iter().enumerate().filter(|(_,n)|matches!(n.reward_kind,RewardKind::Credits|RewardKind::PartCards)).collect();
                    let levels:Vec<_>=normal.iter().map(|(index,_)|s.tree_level(stage,*index)).collect();
                    if normal.len()>=2 {
                        assert!(levels.contains(&1)&&levels.contains(&3));saw_easy=true;saw_hard=true;
                        let easy=normal.iter().find(|(i,_)|s.tree_level(stage,*i)==1).unwrap().1;
                        let hard=normal.iter().find(|(i,_)|s.tree_level(stage,*i)==3).unwrap().1;
                        assert!(s.tree_target_et(stage,easy.id)>s.tree_target_et(stage,hard.id));
                    }
                    for (i,node) in nodes.iter().enumerate(){
                        assert_eq!(s.status(139,(stage*4+i)as u32),s.tree_level(stage,i));
                        let target=s.tree_target_et(stage,node.id);
                        let local=[1.,2.5,4.,5.5,7.][stage];
                        if node.reward_kind==RewardKind::Mystery {assert_eq!(s.tree_level(stage,i),0);assert_eq!(s.status(140,(stage*4+i)as u32),0);}
                        else if node.reward_kind==RewardKind::Challenge {
                            assert_eq!(s.tree_level(stage,i),4);assert!((target-s.tree_base_et(local)*CHALLENGE_ET_FACTOR*campaign::RIVAL_TIME_MULTIPLIER[1]).abs()<0.001);
                        }else{assert!(target>rival);}
                    }
                }
            }
        }
        assert!(saw_easy&&saw_hard);
        let mut s=Session::configured_route(6,1,3,2);s.reward_model=2;s.difficulty=0;
        drive(&mut s,1);
        let stage=s.run.stages_done();
        let node=s.run.tree_options().into_iter().find(|n|s.run.stage(stage).iter().position(|m|m.id==n.id).is_some_and(|i|s.tree_level(stage,i)==3)).unwrap();
        let expected=s.tree_target_et(stage,node.id);
        assert!(s.action(1,node.id.into()));
        // Actual rival timing slip comes from the same target selected above.
        s.step(1,1.);for _ in 0..12000{if s.active.is_none(){break;}s.step(0,1.);}
        let slip=s.race.frame().result.unwrap();assert!((slip.rival_et-expected).abs()<0.001);
    }

    #[test]
    fn persistent_mode_pace_handicap_is_fixed_not_an_adaptive_outcome(){
        for difficulty in 0..3{
            let mut s=Session::configured_route(450,difficulty,3,2);s.reward_model=3;
            let id=s.run.stage(0)[0].id;
            let standard=s.tree_target_et(0,id);
            s.progression=crate::run_progression::Progression::from_start(true,50,0).unwrap();
            let fresh_meta=s.tree_target_et(0,id);
            assert!((fresh_meta/standard-campaign::META_RIVAL_FACTOR).abs()<0.00001);
            assert!(s.action(38,0));
            assert_eq!(s.tree_target_et(0,id),fresh_meta);
        }
        assert!(campaign::RIVAL_TIME_MULTIPLIER.windows(2).all(|v|v[0]>v[1]));
        assert!(campaign::FINAL_TIME_MULTIPLIER.windows(2).all(|v|v[0]>v[1]));
    }

    #[test]
    fn paid_choice_upgrade_only_changes_future_offers(){
        let mut s=Session::configured_route(450,0,3,2);s.reward_model=3;
        s.progression=crate::run_progression::Progression::from_start(true,50,0).unwrap();
        assert!(s.action(38,0));assert_eq!(s.status(160,0),1);
        assert_eq!(s.status(159,0),38);assert_eq!(s.draft.limits().choices,4);
        assert!(s.open_cumulative_offer());assert_eq!(s.status(23,0),4);
        let points=s.status(159,0);assert!(!s.action(38,0));assert_eq!(s.status(159,0),points);
        let card=s.status(24,0);assert!(s.action(8,card));assert!(s.action(38,0));
        assert_eq!(s.draft.limits().choices,5);assert!(s.open_cumulative_offer());assert_eq!(s.status(23,0),5);
        assert!(!s.action(38,0));
    }
    #[test]
    fn cumulative_mystery_respects_owned_cards_rarity_and_bans(){
        use crate::card_rewards::{Rarity,base_id,promotion_id};
        for seed in 0..100{
            let fresh=||{let mut s=Session::configured_route(seed,0,3,2);s.reward_model=3;
                assert!(s.cumulative.obtain(1));assert!(s.cumulative.obtain(promotion_id(1,Rarity::Epic)));s};
            let mut s=fresh();let mut t=fresh();let before=s.cumulative;
            let id=s.mystery_card(204).unwrap();
            assert_eq!(Some(id),t.mystery_card(204));assert_eq!(s.cumulative,t.cumulative);
            assert!(before.next(id).is_some());assert_ne!(id,201);
            assert_eq!((s.draft.bans_left(),s.draft.rerolls_left()),(3,1));
            assert!(s.draft.visible().is_none());
            let weights=[(1,1),(2,1),(3,1)];t.draft.set_weights(&weights);
            t.draft.open(&[1,2,3]).unwrap();t.draft.ban(1).unwrap();t.draft.choose(2).unwrap();
            assert_ne!(base_id(t.mystery_card(204).unwrap()),1);
        }
    }

    #[test]
    fn cumulative_mystery_claim_is_atomic_and_records_actual_card(){
        for seed in 0..1000{
            let mut s=Session::configured_route(seed,0,3,2);s.reward_model=3;
            let Some((stage,id))=(1..5).find_map(|i|s.run.stage(i).iter().find(|n|n.reward_kind==RewardKind::Mystery).map(|n|(i,n.id)))else{continue};
            if mystery_roll(seed,1,1,id)!=2{continue}
            let mut path=vec![id];
            for i in (0..stage).rev(){
                let to=s.run.stage(i+1).iter().position(|n|n.id==*path.last().unwrap()).unwrap();
                let from=s.run.stage(i).iter().enumerate().find(|(j,_)|s.run.linked(i,*j,to)).unwrap().1;path.push(from.id);
            }
            path.reverse();
            for &prior in &path[..stage]{s.run.begin_tree_pass(prior,0).unwrap();s.run.report_tree_pass(prior,true).unwrap();}
            assert!(s.cumulative.obtain(1));let old=s.cumulative;
            let before=(s.garage.time(),s.garage.credits(),s.draft.bans_left(),s.draft.rerolls_left());
            assert!(s.action(34,id.into()));let award=s.status(141,id.into());assert!(award>1000);
            let card=(award-1000)as u16;assert_eq!(s.cumulative.owned(card),old.next(card).unwrap());
            assert_eq!((s.garage.time(),s.garage.credits(),s.draft.bans_left(),s.draft.rerolls_left()),before);
            let after=s.cumulative;assert!(!s.action(34,id.into()));assert_eq!(s.cumulative,after);
            return
        }
        panic!("no mystery card fixture");
    }

    #[test]
    fn mystery_reward_is_seeded_atomic_and_free(){
        let mut counts=[0;3];
        for seed in 0..10000{counts[(mystery_roll(seed,1,1,210)-1)as usize]+=1;}
        assert!((4700..5300).contains(&counts[0])&&(3200..3800).contains(&counts[1])&&(1300..1700).contains(&counts[2]),"{counts:?}");
        for version in [EconomyVersion::LegacyCredits,EconomyVersion::DollarV1]{
        let mut seen=[false;4];
        for seed in 0..1000{
            let mut s=Session::configured_starter_with_economy(seed,0,3,2,crate::vehicle_platform::ModelId::CivicLegacy,version).unwrap();
            let Some((stage,id))=(1..5).find_map(|i|s.run.stage(i).iter().find(|n|n.reward_kind==RewardKind::Mystery).map(|n|(i,n.id)))else{continue;};
            // Find an actual connected prefix, complete it directly in the
            // FRun fixture (the claim itself goes through the real API).
            let mut path=vec![id];
            for i in (0..stage).rev(){
                let to=s.run.stage(i+1).iter().position(|n|n.id==*path.last().unwrap()).unwrap();
                let from=s.run.stage(i).iter().enumerate().find(|(j,_)|s.run.linked(i,*j,to)).unwrap().1;
                path.push(from.id);
            }
            path.reverse();
            assert_eq!(s.status(141,id.into()),0);assert!(!s.action(34,id.into()));
            for &prior in &path[..stage]{s.run.begin_tree_pass(prior,0).unwrap();s.run.report_tree_pass(prior,true).unwrap();}
            assert!(!s.action(1,id.into()));
            let roll=mystery_roll(seed,1,1,id);
            if roll==3 && seen[2]{s.kits=2;}
            let before=(s.garage.time(),s.garage.condition(Component::Tires),s.reputation,s.garage.credits(),s.kits,s.draft.bans_left(),s.draft.rerolls_left());
            assert!(s.action(34,id.into()));let award=s.status(141,id.into());seen[(award-1)as usize]=true;
            assert_eq!(s.run.stages_done(),stage+1);
            assert_eq!((s.garage.time(),s.garage.condition(Component::Tires),s.reputation,s.draft.bans_left(),s.draft.rerolls_left()),(before.0,before.1,before.2,before.5,before.6));
            assert_eq!(s.garage.credits()-before.3,match award{1=>s.status(142,0),2=>s.status(142,1),3=>0,4=>s.status(142,2),_=>panic!()});
            assert_eq!(s.kits-before.4,u8::from(award==3));
            assert!(!s.action(34,id.into()));assert!(s.active.is_none());assert!(s.draft.visible().is_none());
            if seen.iter().all(|&v|v){break;}
        }
        assert!(seen.iter().all(|&v|v),"all reward paths exercised: {seen:?}");
        }
    }

    #[test]
    fn challenge_loss_does_not_award_either_reward() {
        let mut game=Session::configured_route(6,0,3,2);
        game.reward_model=2;
        drive(&mut game,1);
        let node=game.run.tree_options().into_iter().find(|n|n.reward_kind==RewardKind::Challenge).unwrap();
        let cash=game.garage.credits();
        assert!(game.action(1,node.id.into()));
        game.step(1,0.);
        for _ in 0..12000 {if game.active.is_none(){break;}game.step(0,0.);}
        assert_eq!(game.run.state(),State::RunLost);
        assert_eq!(game.garage.credits(),cash);
        assert!(game.draft.visible().is_none());
        assert_eq!(game.tree_number,1);
    }

    #[test]
    fn e_rival_renews_same_rank_and_keeps_medal() {
        let mut game=Session::configured_route(6,0,3,2);
        game.reward_model=2;
        game.tier=2;game.highest_tier=2;
        game.medals=1;
        game.reputation=65;
        let rival=game.run.rival_id();
        drive(&mut game,rival);
        assert_eq!(game.result,4);
        assert_eq!((game.medals,game.tree_number),(1,2));assert!(game.tier<=2);
        assert_eq!(game.run.stages_done(),0);
        assert!(!game.run.rival_available(65));
        assert!(game.run.rival_available(130));
    }

    #[test]
    fn auto_and_manual_weighted_ceiling_never_replace_current_route(){
        let mut highest_hits=0;let mut lower_hits=0;
        for seed in 0..100{
            let mut s=Session::configured_route(seed,0,3,2);s.reward_model=3;s.highest_tier=4;
            assert_eq!(s.rating.unwrap().rank as u32+1,1,"Auto uses unlocks, not car rating");
            let graph=s.run.stage(1).to_vec();let rival=s.run.rival_id();
            assert!(!s.action(33,4));assert!(s.action(33,3));
            assert_eq!((s.tier,s.tree_number),(1,1));assert_eq!(s.run.stage(1),graph);
            assert_eq!(s.run.rival_id(),rival);assert_eq!(s.rank_ceiling(),3);
            s.reputation=50;drive(&mut s,rival);assert_eq!(s.result,4);
            assert_eq!(s.status(134,0),400);assert_eq!(s.tree_number,2);assert!((1..=3).contains(&s.tier));
            highest_hits+=u32::from(s.tier==3);lower_hits+=u32::from(s.tier<3);
            let frozen=s.run.stage(1).to_vec();let tier=s.tier;
            assert!(s.action(33,0));assert_eq!(s.rank_ceiling(),4);assert_eq!(s.tier,tier);
            assert_eq!(s.run.stage(1),frozen);
        }
        assert!((55..=85).contains(&highest_hits));assert!(lower_hits>0);
    }
    #[test]
    fn auto_uses_highest_unlocked_and_regenerates_across_many_cycles(){
        let scenario=|seed|{let mut s=Session::configured_route(seed,0,3,2);s.reward_model=3;s.highest_tier=7;
            assert_eq!(s.rating.unwrap().rank as u32+1,1);
            let mut seq=vec![];
            for i in 0..10000{
                s.loop_tree();assert_eq!(s.tree_number,i+2);assert!((1..=7).contains(&s.tier));
                seq.push((s.tier,s.run.rival_id(),s.run.stage(1).to_vec()));
            }seq};
        let a=scenario(45);assert_eq!(a,scenario(45));assert_ne!(a,scenario(46));
        assert!((6500..7500).contains(&a.iter().filter(|x|x.0==7).count()));
        assert!((1..7).all(|tier|a.iter().any(|x|x.0==tier)));
    }
    #[test]
    fn repeated_tree_win_preserves_run_and_opens_fresh_frozen_route() {
        fn scenario(seed:u32)->Vec<(u16,Vec<Vec<RaceNode>>)>{
            let mut s=Session::configured_route(seed,0,3,2);
            s.reward_model=2;
            let mut graphs=Vec::new();
            for number in 1..=3 {
                // Prime the shortcut using fixture reputation; the passes
                // themselves use the real race and automatic outcome handling.
                s.reputation=50*number;
                let rival=s.run.rival_id();
                let before=(s.garage.credits(),s.garage.time(),s.garage.condition(Component::Clutch),
                    s.draft.bans_left(),s.draft.rerolls_left(),s.medals,s.reputation);
                assert!(s.run.rival_available(s.reputation));
                drive(&mut s,rival);
                assert_eq!(s.result,4);
                assert_eq!(s.tree_number,number+1);
                assert_eq!(s.tier,1);
                assert_eq!(s.run.stages_done(),0);
                assert_eq!(s.run.tree_options().len(),1);
                assert!(!s.run.rival_available(s.reputation));
                assert_ne!(s.run.rival_id(),rival);
                assert_eq!(s.garage.credits(),before.0+campaign::tree_credits(1,campaign::RIVAL_CREDIT_BASE));
                assert!(s.garage.time()>before.1);
                assert!(s.garage.condition(Component::Clutch)<before.2);
                assert_eq!((s.draft.bans_left(),s.draft.rerolls_left(),s.medals,s.reputation),(before.3,before.4,before.5,before.6));
                let graph=(s.run.rival_id(),(0..s.run.stage_count()).map(|i|s.run.stage(i).to_vec()).collect());
                assert!(s.action(11,0));
                assert_eq!(graph.0,s.run.rival_id());
                assert_eq!(graph.1,(0..s.run.stage_count()).map(|i|s.run.stage(i).to_vec()).collect::<Vec<_>>());
                assert!(!s.action(1,rival.into()));
                graphs.push(graph);
            }
            // A loss on the next tree is still terminal.
            let id=s.run.tree_options()[0].id;
            assert!(s.action(1,id.into()));
            for _ in 0..12000{if s.active.is_none(){break;}s.step(if s.race.frame().phase==Phase::Ready{1}else{0},0.);}
            assert_eq!(s.run.state(),State::RunLost);
            assert_eq!(s.tree_number,4);
            graphs
        }
        assert_eq!(scenario(6),scenario(6));
        assert_ne!(scenario(6),scenario(95));
    }
}

#[cfg(test)]
mod phase_one_campaign_tests{
    use super::*;
    #[test]
    fn actual_rank_skip_unlocks_every_lower_tree_and_final_uses_fixed_seed(){
        let mut s=Session::configured_route(17,0,3,2);s.reward_model=2;
        // Synthetic mounted S-spec fixture to test the skip eligibility
        // independent of the economy and package availability.
        s.packages[0]=7;s.garage.buy_clutch(ClutchKind::Drag,100,0).unwrap();let id=s.garage.clutch_spares().last().unwrap().id;s.garage.fit_clutch(id).unwrap();for kind in [RunningPartKind::DragGearbox,RunningPartKind::PlatedDifferential]{s.garage.buy_running(kind,100,0).unwrap();let id=s.garage.running_spares().last().unwrap().id;s.garage.fit_running(id).unwrap();}s.rate();assert_eq!(s.status(35,0),7);
        assert!(!s.action(36,0));assert!(!s.action(2,6));
        assert!(s.action(2,7));
        for _ in 0..3{assert!(s.action(3,0));s.step(1,1.);for _ in 0..12000{if s.active.is_none(){break}s.step(0,1.);}}
        assert_eq!(state(s.run.state()),4);assert_eq!(s.medals,64);
        assert!(s.action(16,0));assert_eq!(s.highest_tier,7);assert_eq!(s.tier,1);
        assert!(!s.action(33,7));for tier in 1..7{assert!(s.action(33,tier));assert_eq!(s.rank_ceiling(),tier);assert_eq!(s.tier,1);}
        assert!(s.action(36,0));assert!(s.action(3,0));assert_eq!(s.race_tier,7);
        let mut t=Session::configured_route(9876,0,3,2);t.reward_model=2;t.packages[0]=7;t.garage.buy_clutch(ClutchKind::Drag,100,0).unwrap();let id=t.garage.clutch_spares().last().unwrap().id;t.garage.fit_clutch(id).unwrap();for kind in [RunningPartKind::DragGearbox,RunningPartKind::PlatedDifferential]{t.garage.buy_running(kind,100,0).unwrap();let id=t.garage.running_spares().last().unwrap().id;t.garage.fit_running(id).unwrap();}t.rate();t.medals=64;
        assert!(t.action(36,0));assert!(t.action(3,0));
        s.step(1,1.);t.step(1,1.);
        for _ in 0..600{assert_eq!(s.race.frame().green,t.race.frame().green);if s.race.frame().green{break}s.step(0,1.);t.step(0,1.);}
        assert!(s.race.frame().green);assert!(t.race.frame().green);
    }
}

#[cfg(test)]
mod exhaustive_tree_balance{
    use super::*;
    #[derive(Clone,Default)]
    struct OutcomeRow{
        races:u32,credit:u32,cards:u32,challenge:u32,mystery:u32,repair:u32,kits_used:u32,loss_at:u32,
    }
    fn fresh(seed:u32,tier:u32,difficulty:u32)->Session{
        let mut s=Session::configured_route(seed,difficulty,3,2);
        s.reward_model=3;s.revised_launch=true;s.strict_launch=true;
        let xp=std::env::var("BALANCE_DRIVER_XP").ok().and_then(|v|v.parse().ok()).unwrap_or(0);
        s.driver=crate::driver_progress::DriverProgress::with_start([0,0,xp,xp]).expect("valid skill fixture");
        s.market=Market::for_model(seed,true);
        if tier==2{s.modified=true;s.second=true}
        if tier>=3{s.packages[0]=tier;}
        if tier>1{
            // Synthetic isolated tree fixture, same real generator and
            // rank-specific starting assembly, no injected card/XP rewards.
            s.tier=tier;s.highest_tier=tier;
            s.run=FRun::new(seeded_tree(seed^tier.wrapping_mul(0x85eb_ca6b),60+(tier as u16-2)*8,s.pace_tier(tier).reputation)).unwrap();
        }
        s.rate();s
    }
    fn paths(s:&Session,stage:usize,prev:Option<usize>,prefix:&mut Vec<u16>,out:&mut Vec<Vec<u16>>){
        if stage==s.run.stage_count(){out.push(prefix.clone());return}
        for (i,n) in s.run.stage(stage).iter().enumerate(){
            if prev.is_none_or(|p|s.run.linked(stage-1,p,i)){prefix.push(n.id);paths(s,stage+1,Some(i),prefix,out);prefix.pop();}
        }
    }
    fn drive(s:&mut Session,id:u16)->bool{
        if !s.action(1,id.into()){return false}
        s.step(1,1.);
        for _ in 0..12000{if s.active.is_none(){break}s.step(0,1.)}
        assert!(s.active.is_none());s.result==1||s.result==4
    }
    fn service(s:&mut Session,m:&mut OutcomeRow,policy:u32){
        if policy==0{return}
        let min=PARTS.iter().map(|&p|s.garage.condition(p)).min().unwrap_or(0);
        if s.kits>0 && (min<65||s.garage.brake_health()<40){
            if s.action(19,0){m.kits_used+=1;}
        }
        for i in 0..5u32{
            let p=PARTS[i as usize];if s.garage.condition(p)>=40{continue}
            let before=s.garage.credits();
            if s.garage.stock(p)==0&&s.garage.credits()>=s.garage.quote_order(p,false).0{
                if s.action(6,i){for _ in 0..2{s.action(11,0);}}
            }
            if s.garage.stock(p)>0{s.action(7,i);}
            m.repair+=before.saturating_sub(s.garage.credits());
        }
        if s.garage.brake_health()<30{
            let kind=s.garage.fitted_running(true).kind as u32;let before=s.garage.credits();
            if s.action(28,kind){s.action(11,0);s.action(11,0);if let Some(id)=s.garage.running_spares().iter().find(|p|p.kind as u32==kind&&p.health>=80).map(|p|p.id){s.action(27,id.into());}}
            m.repair+=before.saturating_sub(s.garage.credits());
        }
    }
    enum Eval{Branch(Vec<u16>),Complete}
    fn evaluate(tag:&str,seed:u32,tier:u32,difficulty:u32,policy:u32,path_id:usize,path:&[u16],choices:&[u16])->Eval{
        let mut s=fresh(seed,tier,difficulty);
        let start=s.garage.credits();let base=s.rating.unwrap().healthy_et_seconds;
        let mut m=OutcomeRow::default();let mut ci=0;let mut won=true;
        for (i,&id) in path.iter().enumerate(){
            service(&mut s,&mut m,policy);
            let node=s.run.stage(i).iter().find(|n|n.id==id).unwrap();
            match node.reward_kind{
                RewardKind::Credits=>m.credit+=1,
                RewardKind::PartCards=>m.cards+=1,
                RewardKind::Challenge=>{m.challenge+=1;m.cards+=1},
                RewardKind::Mystery=>{m.mystery+=1;if !s.action(34,id.into()){won=false;m.loss_at=i as u32+1;break}continue},
            }
            m.races+=1;
            if !drive(&mut s,id){won=false;m.loss_at=i as u32+1;break}
            if let Some(offer)=s.draft.visible(){
                if ci==choices.len(){return Eval::Branch(offer.to_vec())}
                assert!(offer.contains(&choices[ci]));assert!(s.action(8,choices[ci].into()));ci+=1;
            }
        }
        if won{
            service(&mut s,&mut m,policy);
            let rival=s.run.rival_id();m.races+=1;
            if !drive(&mut s,rival){won=false;m.loss_at=6;}
        }
        assert_eq!(ci,choices.len());
        let rank=s.rating.unwrap();let min=PARTS.iter().map(|&p|s.garage.condition(p)).min().unwrap();
        let path_str=path.iter().map(|x|x.to_string()).collect::<Vec<_>>().join("-");
        let card_str=choices.iter().map(|x|x.to_string()).collect::<Vec<_>>().join("-");
        println!("{tag},{seed},{tier},{difficulty},{policy},{path_id},{path_str},{card_str},{won},{},{},{},{},{},{},{},{},{},{},{},{:.4},{:.4},{:.4},{},{},{},{}",
            m.loss_at,m.races,m.credit,m.cards,m.challenge,m.mystery,s.garage.credits()as i64-start as i64,s.garage.time(),m.repair,m.kits_used,s.kits,base,rank.healthy_et_seconds,rank.current_et_seconds.unwrap_or(99.),rank.rank as u32+1,min,s.garage.brake_health(),s.garage.chassis());
        Eval::Complete
    }
    #[test]
    #[ignore = "offline exhaustive balance evidence"]
    fn exhaustive_route_roster(){
        println!("seed,tier,path_id,path,planned_credit,planned_card,planned_challenge,planned_mystery,levels");
        let seeds=std::env::var("TREE_SEEDS").ok().and_then(|v|v.parse().ok()).unwrap_or(6u32);
        let tiers=std::env::var("TREE_TIERS").unwrap_or("1,3,5,7".into()).split(',').map(|v|v.parse::<u32>().unwrap()).collect::<Vec<_>>();
        for tier in tiers {for seed in 0..seeds {
            let s=fresh(seed,tier,1);let mut routes=vec![];
            paths(&s,0,None,&mut vec![],&mut routes);
            for (path_id,path) in routes.iter().enumerate(){
                let mut counts=[0u32;4];let mut levels=vec![];
                for (stage,id) in path.iter().enumerate(){
                    let (index,n)=s.run.stage(stage).iter().enumerate().find(|(_,n)|n.id==*id).unwrap();
                    counts[match n.reward_kind{RewardKind::Credits=>0,RewardKind::PartCards=>1,RewardKind::Challenge=>2,RewardKind::Mystery=>3}]+=1;
                    levels.push(s.tree_level(stage,index).to_string());
                }
                println!("{seed},{tier},{path_id},{},{},{},{},{},{}",path.iter().map(|x|x.to_string()).collect::<Vec<_>>().join("-"),counts[0],counts[1],counts[2],counts[3],levels.join("-"));
            }
        }}
    }
    #[test]
    #[ignore = "offline strategy balance evidence"]
    fn speculative_equipment_builds(){
        use crate::card_rewards::{base_id,Requirement,definition};
        println!("strategy,seed,tier,difficulty,won,card_owned,part_fitted,activated,net_cash,healthy_et,min_condition");
        let seeds=std::env::var("STRATEGY_SEEDS").ok().and_then(|v|v.parse().ok()).unwrap_or(128u32);
        let tiers=std::env::var("TREE_TIERS").unwrap_or("1,3,5,7".into()).split(',').map(|v|v.parse::<u32>().unwrap()).collect::<Vec<_>>();
        let difficulties=std::env::var("TREE_DIFFICULTIES").unwrap_or("1,2".into()).split(',').map(|v|v.parse::<u32>().unwrap()).collect::<Vec<_>>();
        for tier in tiers{for &difficulty in &difficulties{for seed in 0..seeds{for strategy in 0..3{
            let mut s=fresh(seed,tier,difficulty);let start=s.garage.credits();
            let mut won=true;
            let focus=if strategy==2{12}else{11};
            for _ in 0..s.run.stage_count(){
                let mut row=OutcomeRow::default();service(&mut s,&mut row,1);
                if strategy!=0 && s.cumulative.owned(focus).level>0&&!Equipment::fitted(&s.garage).satisfies(definition(focus).unwrap().requirement){
                    // Save credits for the required part, but never force
                    // a listing or inject money when the seeded shelf misses.
                    for slot in 0..12{
                        let Some(l)=s.market.listing(slot)else{continue};
                        if strategy==1&&l.id==3&&l.clutch_kind==ClutchKind::Reinforced as u8{
                            if s.action(22,slot as u32){if let Some(p)=s.garage.clutch_spares().iter().find(|p|p.kind==ClutchKind::Reinforced){s.action(23,p.id.into());}break}
                        }
                        if strategy==2&&l.running_kind==RunningPartKind::Drag as u8{
                            if s.action(26,slot as u32){if let Some(p)=s.garage.running_spares().iter().find(|p|p.kind==RunningPartKind::Drag){s.action(27,p.id.into());}break}
                        }
                    }
                }
                let n=s.status(2,0);
                let mut nodes=(0..n).map(|i|(s.status(3,i),s.status(4,i))).collect::<Vec<_>>();
                let needs_part=strategy!=0&&s.cumulative.owned(focus).level>0&&!Equipment::fitted(&s.garage).satisfies(definition(focus).unwrap().requirement);
                // Same connected map: specialize for cards until a dormant
                // perk is acquired, then seek cash for actual hardware.
                nodes.sort_by_key(|&(_,kind)|match (needs_part,kind){(true,1)=>0,(false,2)=>0,(_,4)=>1,(_,1|2)=>2,_=>3});
                let Some((id,kind))=nodes.first().copied()else{won=false;break};
                if kind==4{if !s.action(34,id){won=false;break}continue}
                if !drive(&mut s,id as u16){won=false;break}
                if let Some(offer)=s.draft.visible(){
                    let equip=Equipment::fitted(&s.garage);
                    let picked=offer.iter().copied().max_by_key(|&id|{
                        let base=base_id(id);let def=definition(id).unwrap();
                        if strategy!=0&&base==focus{return 100}
                        if base==18&&s.kits==0{return 75}
                        if equip.satisfies(def.requirement){if matches!(base,1|9|10|14){55}else{40}}
                        else if def.requirement!=Requirement::None{5}else{20}
                    }).unwrap();
                    assert!(s.action(8,picked.into()));
                }
            }
            if won{let mut row=OutcomeRow::default();service(&mut s,&mut row,1);let rival=s.run.rival_id();won=drive(&mut s,rival);}
            let owned=s.cumulative.owned(focus).level>0;let fitted=Equipment::fitted(&s.garage).satisfies(definition(focus).unwrap().requirement);
            println!("{strategy},{seed},{tier},{difficulty},{won},{owned},{fitted},{},{},{:.3},{}",owned&&fitted,s.garage.credits()as i64-start as i64,s.rating.unwrap().healthy_et_seconds,PARTS.iter().map(|&p|s.garage.condition(p)).min().unwrap());
        }}}}
    }

    #[test]
    #[ignore = "offline exhaustive balance evidence"]
    fn enumerate_all_routes_and_cards(){
        let tag=std::env::var("TREE_BALANCE_TAG").unwrap_or("baseline".into());
        let seed_count=std::env::var("TREE_SEEDS").ok().and_then(|v|v.parse().ok()).unwrap_or(6u32);
        let tier_filter=std::env::var("TREE_TIERS").unwrap_or("1,3,5,7".into()).split(',').map(|v|v.parse::<u32>().unwrap()).collect::<Vec<_>>();
        println!("tag,seed,tier,difficulty,service,path_id,path,card_choices,won,loss_at,races,credit_nodes,card_nodes,challenge_nodes,mystery_nodes,net_cash,calendar_ticks,repair_spend,kits_used,kits_left,base_healthy_et,final_healthy_et,final_current_et,final_rank,min_condition,brake_condition,chassis");
        let difficulties=std::env::var("TREE_DIFFICULTIES").unwrap_or("1,2".into()).split(',').map(|v|v.parse::<u32>().unwrap()).collect::<Vec<_>>();
        for tier in tier_filter{for seed in 0..seed_count{for &difficulty in &difficulties{for policy in [0,1]{
            let s=fresh(seed,tier,difficulty);let mut routes=vec![];
            paths(&s,0,None,&mut vec![],&mut routes);
            assert!(!routes.is_empty());
            for (path_id,path)in routes.iter().enumerate(){
                let mut queue=vec![vec![]];while let Some(choices)=queue.pop(){
                    if let Eval::Branch(offers)=evaluate(&tag,seed,tier,difficulty,policy,path_id,path,&choices){
                        for id in offers.into_iter().rev(){let mut next=choices.clone();next.push(id);queue.push(next);}
                    }
                }
            }
        }}}}
    }
}

#[cfg(test)]
mod workshop_tests{
    use super::*;
    fn game()->Session{
        let mut s=Session::configured_route(901,0,3,2);
        s.reward_model=3;s.garage.award(400);
        assert!(s.action(45,0));s
    }
    #[test]
    fn professional_reserves_part_charges_once_and_other_car_can_race(){
        let mut s=game();s.second=true;
        let kind=RunningPartKind::LargeRadiator;
        s.garage.buy_running(kind,82,9).unwrap();
        let id=s.garage.running_spares().last().unwrap().id as u32;
        let before=s.garage.fitted_family(5);let cash=s.garage.credits();let now=s.garage.time();
        assert!(!s.action(40,id)); // not enough experience
        assert_eq!(s.garage.credits(),cash);assert_eq!(s.garage.time(),now);
        assert!(s.action(39,id));assert_eq!(s.garage.credits(),cash-workshop::running_quote(kind).labor);
        assert_eq!(s.garage.time(),now);assert_eq!(s.garage.fitted_family(5),before);
        assert_eq!(s.status(199,0),2);assert_eq!(s.status(27,0),0);
        assert!(!s.action(1,1));assert!(!s.action(29,id));assert!(!s.action(39,id));assert!(!s.action(27,id));
        assert!(!s.garage.running_spares().iter().any(|p|u32::from(p.id)==id));
        assert!(s.action(14,1));assert_eq!(s.status(199,0),0);assert_eq!(s.status(27,0),1);
        assert_eq!(s.garage.fitted_family(5).kind,RunningPartKind::StockRadiator);
        let node=u32::from(s.run.tree_options()[0].id);
        assert!(s.action(1,node));s.step(1,1.);
        for _ in 0..12000{if s.active.is_none(){break}s.step(0,1.);}
        assert!(s.active.is_none());assert_eq!(s.status(198,0),0);
        if let Some(offer)=s.draft.visible(){let id=offer[0];assert!(s.action(8,id as u32));}
        assert_eq!(s.garage.fitted_family(5).kind,RunningPartKind::StockRadiator);
        assert!(s.action(14,0));assert_eq!(s.garage.fitted_family(5).id as u32,id);
        assert_eq!(s.garage.fitted_family(5).health,82);
        assert!(s.garage.running_spares().contains(&before));
        assert!(s.garage.credits()>=cash-workshop::running_quote(kind).labor);
    }
    #[test]
    fn diy_advances_time_without_money_and_unlocks_next_expertise(){
        let mut s=game();let cash=s.garage.credits();let now=s.garage.time();
        s.garage.buy_running(RunningPartKind::Drag,95,0).unwrap();
        let id=s.garage.running_spares().last().unwrap().id as u32;
        assert!(!s.action(27,id)); // no free legacy bypass in workshop rules
        assert!(s.action(40,id));assert_eq!(s.garage.time(),now+2);
        assert_eq!(s.garage.credits(),cash);assert_eq!(s.mechanic_xp,1);
        assert_eq!(s.status(199,0),0);assert_eq!(s.garage.fitted_family(0).id as u32,id);
        s.garage.buy_running(RunningPartKind::EnduranceBrake,80,0).unwrap();
        let id=s.garage.running_spares().last().unwrap().id as u32;
        assert!(s.action(40,id));assert_eq!(s.garage.time(),now+5);
        assert_eq!(s.mechanic_xp,2);assert_eq!(s.garage.fitted_family(1).health,80);
        assert_eq!(s.garage.credits(),cash);
    }
    #[test]
    fn two_jobs_complete_on_the_correct_car_and_incompatible_or_unaffordable_is_atomic(){
        let mut s=game();s.second=true;
        s.garage.buy_running(RunningPartKind::OtherMount,100,1).unwrap();
        let bad=s.garage.running_spares().last().unwrap().id as u32;
        let cash=s.garage.credits();let spares=s.garage.running_spares().to_vec();
        assert!(!s.action(39,bad));assert_eq!(s.garage.running_spares(),spares);assert_eq!(s.garage.credits(),cash);
        s.garage.buy_clutch(ClutchKind::Reinforced,100,0).unwrap();let c=s.garage.clutch_spares().last().unwrap().id as u32;
        s.garage.debit(s.garage.credits()).unwrap();assert!(!s.action(41,c));assert_eq!(s.garage.clutch_spares().last().unwrap().id as u32,c);assert_eq!(s.status(199,0),0);
        s.garage.award(100);assert!(s.action(41,c));
        assert!(s.action(14,1));s.garage.buy_running(RunningPartKind::HighFlowPump,100,0).unwrap();let p=s.garage.running_spares().last().unwrap().id as u32;
        assert!(s.action(39,p));assert_eq!(s.status(158,0),0);assert_eq!(s.status(158,1),0);
        assert!(s.action(11,0));assert_eq!(s.garage.fitted_family(3).id as u32,p);
        assert!(s.action(14,0));assert_eq!(s.garage.fitted_clutch().id as u32,c);assert_eq!(s.garage.fitted_family(3).kind,RunningPartKind::StockPump);
    }
}

#[cfg(test)]
mod workshop_economy_tests{
    use super::*;
    #[test]fn split_catalogue_quotes_preserve_professional_total_and_delivery_surcharge(){
        let mut s=Session::configured_route(123,0,3,2);s.reward_model=3;
        let keys=(0..=4).chain(101..=105).chain(201..=351).filter(|&k|workshop::catalogue_quote(k).is_some()).collect::<Vec<_>>();
        let quote=|s:&Session,key|match key{
            0..=4=>(s.status(22,key),s.status(28,key)),
            101..=105=>(s.status(96,key-100),s.status(97,key-100)),
            _=>(s.status(111,key-200),s.status(112,key-200)),
        };
        let legacy=keys.iter().map(|&k|quote(&s,k)).collect::<Vec<_>>();
        assert!(s.action(45,0));
        for (i,&k) in keys.iter().enumerate(){
            let (base,express)=quote(&s,k);let labor=s.status(193,k);
            assert_eq!(base+labor,legacy[i].0,"catalogue {k}");
            assert_eq!(express+labor,legacy[i].1,"express {k}");
        }
    }
    #[test]fn seeded_discounted_market_has_no_instant_resale_profit_and_actual_charge_matches(){
        for seed in 24100..24356{
            let mut s=Session::configured_route(seed,0,3,2);
            s.reward_model=3;s.market=Market::with_induction(seed,true,true);
            assert!(s.action(45,0));
            for _ in 0..5{
                for slot in 0..4{
                    let Some(l)=s.market.listing(slot)else{continue};
                    if l.running_kind==0&&l.id!=3{continue}
                    let price=s.market_price(l);
                    let resale=s.status(208,slot as u32);
                    assert!(price>resale,"seed {seed}, slot {slot}");
                }
                s.market.rotate(None,false);
            }
        }
        let mut s=Session::configured_route(123,0,3,2);
        s.reward_model=3;s.market=Market::with_induction(123,true,true);assert!(s.action(45,0));
        assert!(s.action(20,0));
        {let slot=(0..4).find(|&j|s.status(113,j)>0&&s.status(114,j)<=s.garage.credits()).expect("seeded affordable detailed listing");
            let price=s.status(114,slot);let before=s.garage.credits();
            assert!(s.action(26,slot));assert_eq!(s.garage.credits(),before-price);
            let id=s.garage.running_spares().last().unwrap().id as u32;
            let resale=s.status(110,id);assert!(resale<price);assert!(s.action(29,id));assert_eq!(s.garage.credits(),before-price+resale);
        }
    }
}

#[cfg(test)]
mod axle_brake_tests{
    use super::*;
    #[test]fn brake_kit_is_six_independent_parts_and_only_missing_piece_is_reordered(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(150);
        assert!(s.action(45,0));assert!(s.action(51,0));
        let kit=11;let quote=s.status(206,kit);let cash=s.status(18,0);
        assert!(s.action(46,kit));assert_eq!(s.status(18,0),cash-quote);
        assert_eq!(s.status(107,0),6);assert!(s.action(11,0));assert!(s.action(11,0));
        assert_eq!(s.status(100,0),6);let id=s.garage.running_spares()[0].id;
        assert!(s.action(29,id.into()));assert_eq!(s.status(205,kit),1);
        let missing=s.status(203,kit);let cash=s.status(18,0);
        assert!(s.action(48,kit));assert_eq!(s.status(18,0),cash-missing);
        assert!(!s.action(48,kit));
    }
    #[test]fn actual_market_fit_keeps_other_axle_and_component_identity(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(100);
        assert!(s.action(45,0));assert!(s.action(51,0));assert!(s.status(210,0)>0);
        let previous=(11..=16).map(|f|s.garage.fitted_family(f)).collect::<Vec<_>>();
        let price=s.status(111,45);let cash=s.status(18,0);
        assert!(s.action(28,45));assert_eq!(s.status(18,0),cash-price);
        assert!(s.action(11,0));assert!(s.action(11,0));
        let id=s.garage.running_spares().iter().find(|p|p.kind==RunningPartKind::FrontPadsEndurance).unwrap().id;
        let cash=s.status(18,0);assert!(s.action(39,id.into()));assert_eq!(s.status(18,0),cash-workshop::running_quote(RunningPartKind::FrontPadsEndurance).labor);
        assert!(s.action(50,0));assert_eq!(s.garage.fitted_family(11).id,id);
        for i in 1..6{assert_eq!(s.garage.fitted_family(11+i),previous[i]);}
        assert!(s.garage.running_spares().contains(&previous[0]));
        assert!(!s.action(28,5));
        assert!(s.action(1,1));s.step(1,1.);
        for _ in 0..12000{if s.active.is_none(){break;}s.step(0,1.);}
        assert!(s.runoff.axle_thermal.is_some());
        assert!(s.runoff.component_wear[0]>0.&&s.runoff.component_wear[3]>0.);
        let before=s.garage.fitted_family(11);
        s.garage.emergency_restore();
        assert_eq!(s.garage.fitted_family(11).id,before.id);
        assert_eq!(s.garage.axle_thermal(),[f_shutdown::Thermal::default();2]);
        assert_eq!(s.garage.brake_health(),100);
    }
}

#[cfg(test)]
mod chassis_upgrade_tests {
    use super::*;
    #[test]
    fn paid_suspension_and_rims_preserve_other_parts_and_setup_per_vehicle(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(250);
        assert!(!s.action(28,65));assert!(s.action(45,0));assert!(!s.action(28,67));
        let original=s.garage.wheel_hardware(true,true);let tire=s.garage.fitted_family(0);
        let initial=s.build();
        for id in [62,65] {
            let cost=s.status(111,id);let cash=s.status(18,0);
            assert!(s.action(28,id));assert_eq!(s.status(18,0),cash-cost);
            assert!(s.action(11,0));assert!(s.action(11,0));
            let part=s.garage.running_spares().iter().find(|p|p.kind as u32==id).unwrap().id as u32;
            let cash=s.status(18,0);assert!(s.action(39,part));assert_eq!(s.status(18,0),cash-s.status(193,200+id));
            assert!(s.action(50,0));
        }
        let installed=s.garage.wheel_hardware(true,true);
        assert!(installed.mass_kg<original.mass_kg&&installed.inertia_kgm2<original.inertia_kgm2);
        assert_eq!(installed.radius_m,original.radius_m);
        assert_eq!(s.garage.fitted_family(0),tire);
        assert!(!s.garage.split_brakes());
        assert_eq!(initial.power,s.build().power);
        assert_eq!(s.status(105,17),62);assert_eq!(s.status(105,18),65);
        assert!(!s.action(52,5));let cash=s.status(18,0);let time=s.garage.time();
        assert!(s.action(52,1));assert_eq!(s.status(18,0),cash-3);assert_eq!(s.garage.time(),time+2);
        let tuned=s.garage.wheel_hardware(true,true);assert!(tuned.camber_deg<installed.camber_deg);assert_ne!(tuned.pitch_omega,installed.pitch_omega);
        assert!(!s.action(52,1));
        let mut other=[100;5];s.garage.swap_condition(&mut other);
        assert_eq!(s.garage.suspension_setup(),0);assert_eq!(s.garage.fitted_family(18).kind,RunningPartKind::StockRims);
        s.garage.swap_condition(&mut other);assert_eq!(s.garage.suspension_setup(),1);
        assert_eq!(s.garage.wheel_hardware(true,true),tuned);
    }
}

#[cfg(test)]
mod internal_upgrade_tests {
    use super::*;
    #[test]
    fn paid_bottom_end_compatibility_wear_and_per_vehicle_state(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(350);
        assert!(!s.action(28,69));assert!(s.action(45,0));
        assert!(s.action(53,0));assert!(!s.action(53,0));
        assert!(!s.action(28,71));assert!(!s.action(28,75));
        let base=s.build().power;
        for target in [69,73] {
            let cost=s.status(111,target);let cash=s.status(18,0);
            assert!(s.action(28,target));assert_eq!(s.status(18,0),cash-cost);
            assert!(s.action(11,0));assert!(s.action(11,0));
            let id=s.garage.running_spares().iter().find(|p|p.kind as u32==target).unwrap().id as u32;
            let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,200+target));
            assert!(s.action(50,0));
        }
        assert_eq!(s.build().power,base);
        assert_eq!((s.status(105,19),s.status(105,20)),(69,73));
        let h=s.garage.internal_hardware(true);assert!(h.block_nm>340.&&h.rods_nm>300.);
        let d=crate::powertrain_internals::State{damage:[20.4,100.,0.,0.,0.],..Default::default()};
        s.garage.apply_internal_wear(d);
        assert_eq!(s.status(106,19),80);assert_eq!(s.status(106,20),0);assert!(!s.garage.can_start_pass());
        let mut other=[100;5];s.garage.swap_condition(&mut other);
        assert_eq!((s.status(105,19),s.status(105,20)),(68,72));
        assert!(s.garage.can_start_pass());s.garage.swap_condition(&mut other);
        assert!(!s.garage.can_start_pass());s.garage.emergency_restore();
        assert_eq!((s.status(105,19),s.status(105,20)),(69,73));
        assert_eq!((s.status(106,19),s.status(106,20)),(100,100));assert!(s.garage.can_start_pass());
    }
}

#[cfg(test)]
mod crank_kit_tests {
    use super::*;
    #[test]
    fn matched_stroker_is_atomic_paid_and_reversible_per_vehicle() {
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(850);
        assert!(s.action(45,0));assert!(s.action(53,0));
        assert!(!s.action(28,79));assert!(!s.action(46,12));assert!(s.action(54,0));
        assert!(!s.action(54,0));assert!(!s.action(28,81));
        let base=s.build();let cash=s.status(18,0);let cost=s.status(206,12);
        assert!(s.action(46,12));assert_eq!(s.status(18,0),cash-cost);
        assert!(s.action(11,0));assert!(s.action(11,0));
        let id=s.garage.running_spares().iter().find(|p|p.kind==RunningPartKind::StrokerCrank).unwrap().id as u32;
        let rod=s.status(219,id);assert_ne!(rod,0);
        let before=s.status(18,0);let time=s.garage.time();
        assert!(!s.action(39,id));assert!(!s.action(39,rod));assert!(!s.action(56,id));assert_eq!(s.status(18,0),before);assert_eq!(s.garage.time(),time);
        assert!(s.action(55,id));assert_eq!(s.status(18,0),before-s.status(221,0));assert_eq!(s.status(105,21),76);assert_eq!(s.status(105,20),72);
        assert_eq!(s.status(205,12),0);
        assert!(s.action(50,0));assert_eq!(s.garage.time(),time+u64::from(s.status(222,0)));
        assert_eq!((s.status(105,21),s.status(105,20)),(79,80));assert!(s.garage.can_start_pass());
        let modified=s.build();assert!(modified.internals.displacement()>1.);assert!(modified.clutch.inertia>base.clutch.inertia);
        let torque=crate::race::dyno_third(base,4000.).0;let upgraded=crate::race::dyno_third(modified,4000.).0;assert!(upgraded>torque);
        let d=crate::powertrain_internals::State{damage:[0.,0.,100.,0.,0.],..Default::default()};s.garage.apply_internal_wear(d);assert!(!s.garage.can_start_pass());
        let mut other=[100;5];s.garage.swap_condition(&mut other);assert_eq!(s.status(105,21),76);assert!(s.garage.can_start_pass());s.garage.swap_condition(&mut other);
        s.garage.emergency_restore();assert!(s.garage.can_start_pass());assert_eq!(s.status(105,21),79);
        let old=s.garage.running_spares().iter().find(|p|p.kind==RunningPartKind::StockCrank).unwrap().id as u32;
        assert!(s.action(55,old));assert!(s.action(50,0));assert_eq!((s.status(105,21),s.status(105,20)),(76,72));assert_eq!(s.build().internals.displacement(),1.);
    }
}

#[cfg(test)]
mod valvetrain_workshop_tests {
    use super::*;
    #[test]
    fn valvetrain_paid_independent_install_and_restore(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(350);
        assert!(!s.action(28,83));assert!(s.action(45,0));assert!(!s.action(57,0));assert!(s.action(53,0));assert!(s.action(57,0));
        assert!(!s.action(57,0));assert!(!s.action(28,85));assert!(!s.action(28,90));
        let base=s.build();
        for target in [83,88]{
            let cost=s.status(111,target);let cash=s.status(18,0);
            assert!(s.action(28,target));assert_eq!(s.status(18,0),cash-cost);
            assert!(s.action(11,0));assert!(s.action(11,0));
            let id=s.garage.running_spares().iter().find(|p|p.kind as u32==target).unwrap().id as u32;
            let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,200+target));
            assert!(s.action(50,0));
        }
        assert_eq!(s.build().redline,base.redline);
        assert_eq!((s.status(105,22),s.status(105,23)),(83,88));
        assert!(s.build().internals.breathing(base.redline)>base.internals.breathing(base.redline));
        s.garage.apply_internal_wear(crate::powertrain_internals::State{damage:[0.,0.,0.,15.5,100.],..Default::default()});
        assert_eq!((s.status(106,22),s.status(106,23)),(85,0));assert!(!s.garage.can_start_pass());
        let mut other=[100;5];s.garage.swap_condition(&mut other);
        assert_eq!((s.status(105,22),s.status(105,23)),(82,86));assert!(s.garage.can_start_pass());
        s.garage.swap_condition(&mut other);assert!(!s.garage.can_start_pass());
        assert!(s.garage.emergency_restore());assert!(s.garage.can_start_pass());
        assert_eq!((s.status(105,22),s.status(105,23)),(83,88));
    }
}

#[cfg(test)]
mod ecu_workshop_tests {
    use super::*;
    use crate::powertrain_ecu::Tune;
    #[test]
    fn ecu_prices_expertise_diagnostics_and_vehicle_state(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(800);
        assert!(!s.action(58,0));assert!(!s.action(28,92));
        for op in [45,53,57,58]{assert!(s.action(op,0));}
        assert_eq!(s.build().redline,6900.);
        let risk=Tune{rpm:9000,spark:3,fuel:-3,..Tune::STOCK}.encode().unwrap();
        assert!(!s.action(61,risk));assert!(!s.action(28,93));assert!(!s.action(60,1));
        let cash=s.status(18,0);let time=s.status(19,0);
        assert!(s.action(59,1));assert_eq!(s.status(18,0),cash-12);assert_eq!(s.status(232,0),Tune::STOCK.encode().unwrap());
        assert!(s.action(50,0));assert_eq!(s.status(19,0),time+2);assert_eq!(s.status(232,0),s.status(235,1));
        s.mechanic_xp=8;let cash=s.status(18,0);let time=s.status(19,0);
        assert!(s.action(60,0));assert_eq!(s.status(18,0),cash);assert_eq!(s.status(19,0),time+3);assert_eq!(s.mechanic_xp,8);
        assert!(s.action(28,92));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=s.garage.running_spares().iter().find(|p|p.kind as u32==92).unwrap().id as u32;
        let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,292));assert!(s.action(50,0));assert_eq!(s.status(233,0),1);
        s.mechanic_xp=0;assert_eq!(s.status(234,risk),0);
        let cash=s.status(18,0);assert!(s.action(62,risk));assert_eq!(s.status(18,0),cash-5);assert!(!s.action(62,risk));assert_eq!(s.status(234,risk)&19,19);
        let na_boost=Tune{boost:120,..Tune::STOCK}.encode().unwrap();assert!(!s.action(61,na_boost));
        let time=s.status(19,0);assert!(s.action(61,risk));assert_eq!(s.status(19,0),time+1);assert_eq!(s.build().redline,9000.);assert_eq!(s.mechanic_xp,0);
        let mut other=[100;5];s.garage.swap_condition(&mut other);assert_eq!(s.status(233,0),0);assert_eq!(s.status(232,0),Tune::STOCK.encode().unwrap());
        s.garage.swap_condition(&mut other);assert_eq!(s.status(232,0),risk);
        s.garage.apply_internal_wear(crate::powertrain_internals::State{damage:[20.,0.,0.,0.,0.],..Default::default()});assert!(s.garage.emergency_restore());assert_eq!(s.status(232,0),risk);
    }
}

#[cfg(test)]
mod ignition_workshop_tests{
    use super::*;
    #[test] fn ignition_orders_cost_time_and_wear_are_per_vehicle(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(350);
        assert!(!s.action(63,0));assert!(!s.action(28,95));
        for op in [45,53,57,58,63]{assert!(s.action(op,0));}
        assert!(!s.action(63,0));assert!(!s.action(28,97));assert_eq!(s.status(209,97),0);
        assert_eq!(s.status(105,25),94);
        let cash=s.status(18,0);let cost=s.status(111,95);
        assert!(s.action(28,95));assert_eq!(s.status(18,0),cash-cost);
        assert!(s.action(11,0));assert!(s.action(11,0));
        let id=s.garage.running_spares().iter().find(|p|p.kind as u32==95).unwrap().id as u32;
        let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,295));
        assert!(s.action(50,0));assert_eq!(s.status(105,25),95);
        s.garage.apply_internal_wear(crate::powertrain_internals::State{ignition_damage:100.,..Default::default()});
        assert_eq!(s.status(106,25),0);assert!(!s.garage.can_start_pass());
        let mut other=[100;5];s.garage.swap_condition(&mut other);assert_eq!(s.status(105,25),94);assert!(s.garage.can_start_pass());
        s.garage.swap_condition(&mut other);assert!(s.garage.emergency_restore());assert_eq!(s.status(105,25),95);assert_eq!(s.status(106,25),100);
        assert!(s.garage.can_start_pass());
    }
}

#[cfg(test)]
mod intake_workshop_tests{
    use super::*;
    #[test] fn intake_orders_cost_time_and_wear_are_per_vehicle(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(350);
        assert!(!s.action(64,0));assert!(!s.action(28,100));
        for op in [45,53,57,58,63,64]{assert!(s.action(op,0));}
        assert!(!s.action(64,0));assert!(!s.action(28,102));assert_eq!(s.status(209,102),0);
        assert_eq!(s.status(105,26),98);
        let cash=s.status(18,0);let cost=s.status(111,100);
        assert!(s.action(28,100));assert_eq!(s.status(18,0),cash-cost);
        assert!(s.action(11,0));assert!(s.action(11,0));
        let id=s.garage.running_spares().iter().find(|p|p.kind as u32==100).unwrap().id as u32;
        let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,300));
        assert!(s.action(50,0));assert_eq!(s.status(105,26),100);
        s.garage.apply_internal_wear(crate::powertrain_internals::State{intake_damage:100.,..Default::default()});
        assert_eq!(s.status(106,26),0);assert!(!s.garage.can_start_pass());
        let mut other=[100;5];s.garage.swap_condition(&mut other);assert_eq!(s.status(105,26),98);assert!(s.garage.can_start_pass());
        s.garage.swap_condition(&mut other);assert!(s.garage.emergency_restore());assert_eq!(s.status(105,26),100);assert_eq!(s.status(106,26),100);
        assert!(s.garage.can_start_pass());
    }
}

#[cfg(test)]
mod airpath_workshop_tests{
    use super::*;
    #[test] fn airpath_orders_cost_time_and_wear_are_per_vehicle(){
        let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(500);
        assert!(!s.action(65,0));assert!(!s.action(28,104));
        for op in [45,53,57,58,63,64,65]{assert!(s.action(op,0));}
        assert!(!s.action(65,0));assert!(!s.action(28,106));assert_eq!(s.status(209,114),0);
        for (family,kind) in [(27,104),(28,108),(29,112)]{
            let cash=s.status(18,0);let cost=s.status(111,kind);
            assert!(s.action(28,kind));assert_eq!(s.status(18,0),cash-cost);
            assert!(s.action(11,0));assert!(s.action(11,0));
            let id=s.garage.running_spares().iter().find(|p|p.kind as u32==kind).unwrap().id as u32;
            let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,200+kind));
            assert!(s.action(50,0));assert_eq!(s.status(105,family),kind);
        }
        assert_eq!(s.status(15,0),1);assert!(!s.action(4,0));
        s.garage.apply_internal_wear(crate::powertrain_internals::State{airpath_damage:[10.,12.,100.],..Default::default()});
        assert_eq!(s.status(106,29),0);assert!(!s.garage.can_start_pass());
        let mut other=[100;5];s.garage.swap_condition(&mut other);assert_eq!(s.status(105,29),111);assert!(s.garage.can_start_pass());
        s.garage.swap_condition(&mut other);assert!(s.garage.emergency_restore());assert_eq!(s.status(105,29),112);assert_eq!(s.status(106,29),100);
    }
}

#[cfg(test)]mod service_parts_tests{
 use super::*;
 #[test]fn service_parts_are_costed_per_vehicle_and_restore(){
  let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(800);
  assert!(!s.action(66,0));assert!(!s.action(28,116));
  for op in [45,53,57,58,63,64,65,66]{assert!(s.action(op,0));}
  assert!(!s.action(66,0));assert!(!s.action(28,118));assert!(!s.action(28,134));assert_eq!(s.status(209,134),0);
  for (family,kind) in [(30,116),(31,120),(32,124),(33,128),(34,132)]{
   let cash=s.status(18,0);let cost=s.status(111,kind);
   assert!(s.action(28,kind));assert_eq!(s.status(18,0),cash-cost);
   assert!(s.action(11,0));assert!(s.action(11,0));
   let id=s.garage.running_spares().iter().find(|p|p.kind as u32==kind).unwrap().id as u32;
   let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,200+kind));
   assert!(s.action(50,0));assert_eq!(s.status(105,family),kind);
  }
  s.garage.apply_internal_wear(crate::powertrain_internals::State{service_damage:[10.,12.,8.,5.,100.],..Default::default()});
  assert_eq!(s.status(106,34),0);assert!(!s.garage.can_start_pass());
  let mut other=[100;5];s.garage.swap_condition(&mut other);assert_eq!(s.status(105,34),131);assert!(s.garage.can_start_pass());
  s.garage.swap_condition(&mut other);assert!(s.garage.emergency_restore());assert_eq!(s.status(105,34),132);assert_eq!(s.status(106,34),100);
 }
}

#[cfg(test)]mod boost_control_tests{
 use super::*;
 #[test]fn boost_kit_is_paid_consumable_and_per_vehicle(){
  let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(900);
  assert!(!s.action(67,0));assert!(!s.action(28,144));
  for op in [45,53,57,58,63,64,65,66,67]{assert!(s.action(op,0));}
  assert!(!s.garage.geometry_fits(RunningPartKind::from_id(136).unwrap()));
  let cash=s.status(18,0);let price=s.status(111,144);
  assert!(s.action(28,144));assert_eq!(s.status(18,0),cash-price);
  assert!(s.action(11,0));assert!(s.action(11,0));
  let id=s.garage.running_spares().iter().find(|p|p.kind as u32==144).unwrap().id as u32;
  assert!(s.action(39,id));assert!(s.action(50,0));assert_eq!(s.status(255,0),1800);assert_eq!(s.status(254,0),0);
  let cash=s.status(18,0);let cost=s.status(257,0);assert!(s.action(69,0));assert_eq!(s.status(18,0),cash-cost);assert_eq!(s.status(254,0),1800);
  assert!(s.action(68,0));assert_eq!(s.status(256,0),0);
  s.garage.apply_internal_wear(crate::powertrain_internals::State{nitrous_used:0.2,boost_damage:[0.,0.,10.,0.],..Default::default()});assert_eq!(s.status(254,0),1600);
  let mut other=[100;5];s.garage.swap_condition(&mut other);assert_eq!(s.status(254,0),0);assert_eq!(s.status(255,0),0);
  s.garage.swap_condition(&mut other);assert!(s.garage.emergency_restore());assert_eq!(s.status(254,0),1600);assert_eq!(s.status(256,0),0);
 }
}

#[cfg(test)]mod shaft_upgrade_tests {
 use super::*;
 #[test]fn pair_has_paid_order_install_and_independent_condition(){
  let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(900);
  assert!(!s.action(70,0));assert!(!s.action(28,150));
  assert!(s.action(45,0));assert!(s.action(70,0));assert_eq!(s.status(258,0),1);
  assert!(!s.action(70,0));assert!(!s.action(28,151));
  assert_eq!(s.status(105,38),147);assert_eq!(s.status(259,150),5200);
  let cash=s.status(18,0);let price=s.status(111,150);
  assert!(s.action(28,150));assert_eq!(s.status(18,0),cash-price);
  assert!(s.action(11,0));assert!(s.action(11,0));
  let id=s.garage.running_spares().iter().find(|p|p.kind as u32==150).unwrap().id as u32;
  let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,350));
  assert!(s.action(50,0));assert_eq!(s.status(105,38),150);assert_eq!(s.status(104,38),id);
  assert_eq!(s.garage.gear_hardware(false).shaft_nm,5200.);
  let mut damage=crate::powertrain_gears::State::new(s.garage.gear_hardware(false));damage.shaft_damage=100.;
  s.garage.apply_gear_wear(damage,0.);
  assert_eq!(s.status(106,38),0);assert_eq!(s.garage.fitted_family(10).health,100);assert!(!s.garage.can_start_pass());
  let mut other=[100;5];s.garage.swap_condition(&mut other);assert_eq!(s.status(105,38),147);assert!(s.garage.can_start_pass());
  s.garage.swap_condition(&mut other);assert!(s.garage.emergency_restore());assert_eq!(s.status(104,38),id);assert_eq!(s.status(106,38),100);
 }
}

#[cfg(test)]mod differential_upgrade_tests{
 use super::*;
 #[test]fn differential_conversion_preserves_rating_ratio_condition_and_identity(){
  let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(900);
  assert!(!s.action(71,0));assert!(!s.action(74,0));assert!(!s.action(28,152));
  for op in [45,70,71]{assert!(s.action(op,0));}
  assert!(!s.action(28,154));assert!(!s.action(28,155));assert!(!s.action(75,0));
  let original=s.garage.fitted_family(10);let h=s.garage.gear_hardware(false);
  let mut wear=crate::powertrain_gears::State::new(h);wear.axle_damage=12.;s.garage.apply_gear_wear(wear,0.);
  let cash=s.status(18,0);let time=s.garage.time();
  assert!(s.action(74,0));assert_eq!(s.status(18,0),cash-12);assert_eq!(s.garage.time(),time);assert_eq!(s.status(199,0),6);
  assert_eq!(s.status(105,10),37);assert!(!s.action(74,0));assert!(s.action(50,0));
  let new=s.garage.fitted_family(10);let locked=s.garage.gear_hardware(false);
  assert_eq!((new.kind as u32,new.id,new.health),(154,original.id,88));
  assert!(locked.locked);assert_eq!(locked.axle_nm,h.axle_nm);assert_eq!(locked.final_scale,h.final_scale);assert_eq!(locked.axle_health,0.88);
  assert!(!s.action(74,0));assert!(!s.action(72,0));
  let mut other=[100;5];s.garage.swap_condition(&mut other);assert!(!s.garage.gear_hardware(false).locked);
  s.garage.swap_condition(&mut other);assert!(s.garage.gear_hardware(false).locked);
 }
 #[test]fn adjustable_lsd_is_purchased_and_tuned_via_workshop(){
  let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(900);
  for op in [45,70,71]{assert!(s.action(op,0));}
  assert!(s.action(28,152));assert!(s.action(11,0));assert!(s.action(11,0));
  let id=s.garage.running_spares().iter().find(|p|p.kind as u32==152).unwrap().id as u32;
  assert!(s.action(39,id));assert!(s.action(50,0));
  assert_eq!(s.status(105,10),152);assert_eq!(s.status(185,152),25);assert_eq!(s.status(192,152),70);
  let cash=s.status(18,0);assert!(s.action(72,2));assert_eq!(s.status(18,0),cash-4);
  assert_eq!(s.status(261,0),1);assert!(s.action(50,0));assert_eq!(s.status(261,0),2);assert_eq!(s.status(185,152),60);assert_eq!(s.status(192,152),240);
  assert_eq!(s.garage.gear_hardware(false).axle_nm,10000.);assert!(!s.garage.gear_hardware(false).locked);
  assert!(!s.action(74,0));assert!(!s.action(72,2));assert!(!s.action(72,3));assert!(!s.action(73,0));
 }
}

#[cfg(test)]mod chassis_safety_tests{
 use super::*;
 #[test]fn paid_chassis_mass_fuel_and_tech_are_per_vehicle(){
  let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(1200);
  assert!(!s.action(77,0));assert!(!s.action(28,181));assert!(s.action(45,0));assert!(s.action(77,0));
  assert_eq!(s.status(281,0),10400);assert_eq!(s.status(277,0),30000);assert_eq!(s.status(280,4),0);assert_eq!(s.status(280,7),31);
  let fit=|s:&mut Session,family,kind|{let cash=s.status(18,0);let cost=s.status(111,kind);assert!(s.action(28,kind));assert_eq!(s.status(18,0),cash-cost);
   assert!(s.action(11,0));assert!(s.action(11,0));let id=s.garage.running_spares().iter().find(|p|p.kind as u32==kind).unwrap().id as u32;
   let cash=s.status(18,0);assert!(s.action(39,id));assert_eq!(s.status(18,0),cash-s.status(193,200+kind));assert!(s.action(50,0));assert_eq!(s.status(105,family),kind);};
  fit(&mut s,45,181);assert_eq!(s.status(281,0),9920);assert!(s.status(282,0)>620);
  fit(&mut s,46,185);assert_eq!(s.status(277,0),12000);assert_eq!(s.status(278,0),12000);assert!(!s.action(78,0));
  for (family,kind) in [(47,188),(48,190),(49,192),(51,196)]{fit(&mut s,family,kind);}
  assert_eq!(s.status(280,7),0);assert!(s.garage.wheel_hardware(false,true).parachute_cda>0.);
  s.garage.consume_fuel(2.);let cash=s.status(18,0);assert_eq!(s.status(277,0),10000);assert!(s.action(78,0));assert_eq!(s.status(18,0),cash-1);assert_eq!(s.status(277,0),12000);
  let mut parked=[100;5];s.garage.swap_condition(&mut parked);
  assert_eq!(s.status(280,7),31);assert_eq!(s.status(277,0),30000);assert_eq!(s.status(105,45),180);
  s.garage.swap_condition(&mut parked);assert_eq!(s.status(280,7),0);assert_eq!(s.status(277,0),12000);
 }
}

#[cfg(test)]mod suspension_fitment_tests{
 use super::*;
 fn setup()->Session{let mut s=Session::configured_route(95,0,3,2);s.reward_model=3;s.garage.award(1500);assert!(s.action(45,0));assert!(s.action(77,0));s}
 fn delivered(s:&mut Session,kind:u32)->u32{assert!(s.action(28,kind));assert!(s.action(11,0));assert!(s.action(11,0));s.garage.running_spares().iter().find(|p|p.kind as u32==kind).unwrap().id as u32}
 fn fit(s:&mut Session,kind:u32,family:u32){let id=delivered(s,kind);assert!(s.action(39,id));assert!(s.action(50,0));assert_eq!(s.status(105,family),kind);}
 #[test]fn granular_tune_is_paid_bounded_and_independent(){
   let mut s=setup();let tune=crate::chassis_tuning::SuspensionTune([0,2,0,2,0,1]);assert!(!s.action(79,tune.encode()));fit(&mut s,62,17);
   assert_eq!(s.status(286,0),1);assert!(!s.action(79,3));assert!(!s.action(80,tune.encode()));
   let before=s.garage.wheel_hardware(false,true);let cash=s.status(18,0);assert!(s.action(79,tune.encode()));assert_eq!(s.status(18,0),cash-4);assert_eq!(s.status(287,0),u32::MAX);assert!(s.action(50,0));
   let after=s.garage.wheel_hardware(false,true);assert_eq!(s.status(287,0),tune.encode());assert!(after.pitch_omega>before.pitch_omega&&after.pitch_damping>after.rebound_damping&&after.cg_height_m<before.cg_height_m&&after.camber_deg<before.camber_deg);
   assert!(!s.action(79,tune.encode()));let mut p=[100;5];s.garage.swap_condition(&mut p);assert_eq!(s.status(287,0),u32::MAX);s.garage.swap_condition(&mut p);assert_eq!(s.status(287,0),tune.encode());
   assert!(s.action(52,0));assert_eq!(s.status(287,0),u32::MAX);
 }
 #[test]fn dimensional_wheel_pair_and_big_brake_trio_fit_atomically(){
   let mut s=setup();
   let rim=delivered(&mut s,201);assert_eq!(s.status(220,201),0);let cash=s.status(18,0);assert!(!s.action(39,rim));assert!(!s.action(90,rim));assert_eq!(s.status(18,0),cash);
   let tire=delivered(&mut s,199);assert_eq!(s.status(296,tire),1);assert!(s.action(90,tire));assert_eq!(s.status(105,18),64);assert_eq!(s.status(105,0),1);assert!(s.action(50,0));assert_eq!((s.status(105,0),s.status(105,18)),(199,201));assert_eq!(s.status(326,0),292);
   let rotor=delivered(&mut s,204);assert_eq!(s.status(220,204),0);assert!(!s.action(39,rotor));assert!(!s.action(92,rotor));
   delivered(&mut s,203);delivered(&mut s,205);assert_eq!(s.status(297,rotor),1);
   assert!(s.action(92,rotor));assert!(s.action(50,0));assert_eq!((s.status(105,11),s.status(105,12),s.status(105,13)),(203,204,205));
   // A physically incompatible 15-inch barrel cannot clear the 300mm assembly.
   let stock_rim=s.garage.running_spares().iter().find(|p|p.kind as u32==64).unwrap().id as u32;
   assert_eq!(s.status(220,64),0);assert_eq!(s.status(296,stock_rim),0);assert!(!s.action(90,stock_rim));
   let mut p=[100;5];s.garage.swap_condition(&mut p);assert_eq!((s.status(105,0),s.status(105,18)),(1,64));s.garage.swap_condition(&mut p);assert_eq!(s.status(105,12),204);
 }
}

#[cfg(test)]
mod combined_parts_tests {
 use super::*;
 #[test]fn merged_workshop_keeps_built_gearbox_and_fuel_recovery_independent(){
  let mut s=Session::configured_route(119,0,3,2);s.reward_model=3;s.garage.award(500);
  for op in [45,70,71,77]{assert!(s.action(op,0));}
  let old=s.garage.fitted_family(9);let id=old.id;
  let ratios=s.garage.gear_hardware(false).gear_scale;
  let cash=s.garage.credits();assert!(s.action(81,0));assert!(s.action(50,0));
  assert_eq!(s.garage.credits(),cash-s.status(301,0));
  assert_eq!(s.garage.fitted_family(9).id,id);
  assert_eq!(s.status(105,9),210);assert_eq!(s.garage.gear_hardware(false).gear_scale,ratios);
  assert!(!s.action(28,210));assert_eq!(s.status(209,210),0);
  assert_eq!(s.status(105,45),180);
  s.garage.consume_fuel(100.);
  let cash=s.garage.credits();assert!(s.garage.debit(cash).is_ok());
  s.job_available=false;
  assert!(!s.garage.can_start_pass()&&s.recovery_job());
  assert!(s.action(20,0));assert!(s.action(78,0));assert!(s.garage.can_start_pass());
  assert_eq!(s.status(105,9),210);
 }
}

#[cfg(test)]
mod dollar_session_tests {
    use super::*;
    use crate::vehicle_platform::{ModelId,STARTERS,USED_STARTERS};

    #[test]
    fn dollar_starter_conserves_budget_without_changing_physics_or_legacy(){
        for offer in STARTERS.into_iter().chain(USED_STARTERS){
            let old=Session::configured_starter(450,0,3,2,offer.model).unwrap();
            let new=Session::configured_starter_with_economy(450,0,3,2,offer.model,EconomyVersion::DollarV1).unwrap();
            assert_eq!(old.status(445,0),0);
            assert_eq!(new.status(445,0),1);
            assert_eq!(new.garage.credits()+new.fleet.active().paid_price,10_000);
            assert_eq!(new.fleet.cars().len(),1);
            assert_eq!(old.status(36,0),new.status(36,0));
            assert_eq!(old.status(37,0),new.status(37,0));
            assert_eq!(old.fleet.active().drivetrain,new.fleet.active().drivetrain);
        }
    }

    #[test]
    fn dollar_job_and_campaign_quotes_select_the_wallet_version(){
        use campaign::CashReward::*;
        let mut s=Session::configured_starter_with_economy(901,0,3,2,ModelId::CivicLegacy,EconomyVersion::DollarV1).unwrap();
        let cash=s.status(18,0);let time=s.status(19,0);
        assert_eq!(s.status(32,0),240);assert!(s.action(20,0));
        assert_eq!(s.status(18,0),cash+240);assert_eq!(s.status(19,0),time+FIXTURE.job_ticks);
        assert!(!s.action(20,0));assert_eq!(s.status(18,0),cash+240);
        for rank in 1..=7{
            s.tier=rank;
            assert_eq!(s.status(446,0),Race.amount(EconomyVersion::DollarV1,rank));
            assert_eq!(s.status(447,0),Rival.amount(EconomyVersion::DollarV1,rank));
            assert_eq!(s.status(136,0),Challenge.amount(EconomyVersion::DollarV1,rank));
            assert_eq!(s.status(142,1),MysteryMedium.amount(EconomyVersion::DollarV1,rank));
            assert_eq!(s.status(448,rank),campaign::edition_cash(EconomyVersion::DollarV1,rank,true));
        }
        let mut legacy=Session::configured_route(901,0,3,2);
        assert_eq!(legacy.status(32,0),FIXTURE.job_credits);
        assert!(legacy.action(20,0));assert_eq!(legacy.status(18,0),FIXTURE.starting_credits+FIXTURE.job_credits);
    }

    #[test]
    fn dollar_session_material_market_and_fitting_share_cash_quotes(){
        let mut s=Session::configured_starter_with_economy(901,0,3,2,ModelId::CivicLegacy,EconomyVersion::DollarV1).unwrap();
        s.reward_model=3;assert!(s.action(45,0));
        let kind=RunningPartKind::LargeRadiator;
        let material=s.garage.running_quote(kind,false).0;
        assert_eq!(material,460);
        s.garage.buy_running(kind,82,material).unwrap();
        let id=u32::from(s.garage.running_spares().last().unwrap().id);
        let labor=s.status(193,200+kind as u32);
        assert_eq!(labor,185);
        let cash=s.garage.credits();
        assert!(!s.action(40,id));assert_eq!(s.garage.credits(),cash);
        assert!(s.action(39,id));assert_eq!(s.garage.credits(),cash-labor);
        assert!(s.action(50,0));assert_eq!(s.garage.credits(),cash-labor);
        assert_eq!(s.garage.fitted_family(5).kind,kind);
        let refresh=s.status(42,0);let cash=s.garage.credits();
        assert_eq!(refresh,80);assert!(s.action(12,0));assert_eq!(s.garage.credits(),cash-refresh);
        let l=crate::f_market::Listing{id:3,price:23,clutch_kind:2,clutch_health:65,running_kind:0,running_health:100};
        let price=s.market_price(l);
        assert_eq!(price,economy::used_material(650,65));
        assert!(price>s.garage.clutch_resale_amount(ClutchKind::Reinforced,65));
    }
}

#[cfg(test)]
mod platform_session_tests {
    use super::*;
    #[test]
    fn starter_roster_owns_exactly_one_real_car_and_part_conditions() {
        use crate::vehicle_platform::{STARTERS,STARTER_BUDGET,ModelId};
        for o in STARTERS {
            let mut s=Session::configured_starter(450,0,3,2,o.model).unwrap();
            s.reward_model=3;s.rate();
            assert_eq!(s.status(18,0)+o.price,STARTER_BUDGET);
            assert_eq!(s.status(402,0),1);assert_eq!(s.status(400,0),o.model as u32);
            assert_eq!(s.status(40,0),0);
            assert!(!s.action(95,2));assert!(!s.action(94,1));
            assert_eq!(s.status(35,0),1,"{:?}: {:?}",o.model,s.rating);
            assert!(s.status(37,0)>0);
            eprintln!("STARTER {:?} cash={} healthy={} current={}",o.model,s.status(18,0),s.status(36,0),s.status(37,0));
            if o.model!=ModelId::CivicLegacy {
                let d=s.platform_drive().unwrap();assert!(d.is_starter());
                assert_eq!(d.condition().tire_health,o.tire_health);
                assert_eq!(d.condition().engine_health,o.engine_health);
                assert_eq!(d.condition().gearbox_service_health,o.gearbox_health);
                assert_eq!(d.gears().gearbox_health,o.gearbox_health);
                assert_eq!(d.condition().fluids_health,o.fluids_health);
                assert_eq!([d.condition().brake_health[0],d.condition().brake_health[3]],o.pad_health);
                if o.used_part!=0{
                    let i=s.platform_shop.installed(&s.fleet,1).into_iter().find(|p|p.catalog==o.used_part).expect("actual fitted catalog");
                    assert!((i.payload.condition()-o.part_health).abs()<0.0001);
                }
                assert_eq!(s.status(406,0),0);
            }
        }
        assert!(Session::configured_starter(450,0,3,2,ModelId::SequentialCoupe).is_none());
    }
    #[test]
    fn starter_budget_leftover_can_buy_an_actual_upgrade_before_racing(){
        use crate::{vehicle_platform::{STARTER_BUDGET,StarterOffer,ModelId},platform_workshop::SpecialistWorkshop};
        let model=ModelId::CvtCompact;let offer=StarterOffer::by_model(model).unwrap();
        let mut s=Session::configured_starter(450,0,3,2,model).unwrap();s.reward_model=3;
        let cash=STARTER_BUDGET-offer.price;assert_eq!(s.status(18,0),cash);
        let (price,q)=SpecialistWorkshop::quote(model,181).unwrap();
        assert!(cash>=price+q.labor);
        let before=s.build().wheels.mass_kg;
        assert!(s.action(97,181));assert!(s.action(50,0));
        let id=(0..s.status(406,0)).find(|&i|s.status(408,i)==181).map(|i|s.status(407,i)).unwrap();
        assert!(s.action(98,id));assert!(s.action(50,0));
        assert_eq!(s.status(18,0),cash-price-q.labor);
        assert!(s.build().wheels.mass_kg<before);
        assert_eq!(s.status(402,0),1);

        // A different player can spend the cheap starter's entire reserve on
        // sport tires; initial engine/fluids wear remains and upkeep still costs.
        let mut tires=Session::configured_starter(450,0,3,2,model).unwrap();tires.reward_model=3;
        let (price,q)=SpecialistWorkshop::quote(model,310).unwrap();
        assert_eq!(cash,price+q.labor);
        let grip=tires.build().wheels.peak_mu;
        assert!(tires.action(97,310));assert!(tires.action(50,0));
        let id=(0..tires.status(406,0)).find(|&i|tires.status(408,i)==310).map(|i|tires.status(407,i)).unwrap();
        assert!(tires.action(98,id));assert!(tires.action(50,0));
        assert_eq!(tires.status(18,0),0);
        assert!(tires.build().wheels.peak_mu>grip);
        assert_eq!(tires.platform_drive().unwrap().condition().engine_health,offer.engine_health);
        assert_eq!(tires.platform_drive().unwrap().condition().fluids_health,offer.fluids_health);
        assert!(!tires.action(97,181));
    }
    #[test]
    fn worn_budget_starter_can_choose_paid_reconditioning_instead_of_tires() {
        use crate::vehicle_platform::ModelId;
        let mut s=Session::configured_starter(450,0,3,2,ModelId::CvtCompact).unwrap();
        s.reward_model=3;
        let initial=s.status(18,0);
        let engine_cost=s.status(418,0)+s.status(419,0);
        let fluids_cost=s.status(418,4)+s.status(419,4);
        assert!(engine_cost>0&&fluids_cost>0&&engine_cost+fluids_cost<initial);
        assert!(s.action(100,0));assert!(s.action(50,0));
        assert!(s.action(100,4));assert!(s.action(50,0));
        let d=s.platform_drive().unwrap().condition();
        assert_eq!(d.engine_health,1.);assert_eq!(d.fluids_health,1.);
        assert!(d.tire_health<1.);
        assert_eq!(s.status(18,0),initial-engine_cost-fluids_cost);
        assert_eq!(s.status(418,0),0);assert!(!s.action(100,0));
    }
    #[test]
    fn every_new_model_in_real_career_session() {
        for model in crate::vehicle_platform::ModelId::ALL.into_iter().skip(1).map(|id|id as u32) {
            let mut s=Session::configured_route(450,0,3,2);
            s.reward_model=3;s.workshop_enabled=true;
            s.garage.award(1000);
            let prior=s.garage.credits();
            assert!(s.action(94,model));
            assert_eq!(s.garage.credits(),prior-crate::vehicle_platform::ModelId::from_id(model as u16).unwrap().model().base_price);
            assert!(s.action(95,2));assert_eq!(s.status(400,0),model);
            assert!(!s.action(7,0));assert!(!s.action(35,1));
            let parked=s.garage.condition(Component::Engine);
            let fuel=s.status(405,0);
            let node=s.status(3,0);assert_ne!(node,0);
            assert!(s.action(1,node));assert_eq!(s.race.car_id(),s.fleet.active().model.model().key);
            s.step(1,1.0);
            for _ in 0..4500 {
                if s.active.is_none(){break}
                s.step(0,1.0);
            }
            assert!(s.active.is_none(),"model {model}");
            assert!(s.status(405,0)<fuel,"model {model}");
            assert_eq!(s.garage.condition(Component::Engine),parked);
            assert_eq!(s.safety_missing(7),31);
            assert!(s.action(95,1));assert_eq!(s.status(400,0),1);
        }
    }
}

#[cfg(test)]
mod staged_vehicle_progression_tests {
    use super::*;
    use crate::vehicle_platform::{ModelId,Fleet,STARTERS};
    #[test]
    fn named_factory_turbo_upgrade_requires_actual_paid_order_and_fit(){
        let mut s=Session::configured_starter(450,0,3,2,ModelId::FocusTitanium16).unwrap();
        s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));s.garage.award(3000);s.medals=7;
        assert!(s.action(94,ModelId::ForteLx as u32));assert!(s.action(94,ModelId::Mazda3GtTurbo as u32));
        let owned=s.fleet.cars().last().unwrap().id as u32;assert!(s.action(95,owned));
        let stock=s.platform_drive().unwrap().race_spec();assert_eq!(stock.boost_psi,14.);
        for (catalog,extra) in [(358,2.),(359,5.)]{
            let before=s.garage.credits();
            let (material,q)=crate::platform_workshop::SpecialistWorkshop::quote(ModelId::Mazda3GtTurbo,catalog).unwrap();
            assert!(s.action(97,u32::from(catalog)));assert_eq!(s.garage.credits(),before-material);
            // An ordered but uninstalled part cannot change the engine.
            assert_eq!(s.platform_drive().unwrap().race_spec().boost_psi,if catalog==358{14.}else{16.});
            assert!(s.action(11,0));assert!(s.action(11,0));
            let spare=s.platform_shop.spares().iter().find(|p|p.catalog==catalog&&p.fit==ModelId::Mazda3GtTurbo).unwrap().id;
            assert!(s.action(98,u32::from(spare)));assert_eq!(s.garage.credits(),before-material-q.labor);
            assert!(s.action(50,0));let spec=s.platform_drive().unwrap().race_spec();
            assert!((spec.boost_psi-stock.boost_psi-extra).abs()<1e-5);assert_eq!(spec.fuel_pump,stock.fuel_pump);assert_eq!(spec.cooling,stock.cooling);
        }
    }
    #[test]
    fn paid_tcu_presets_change_actual_converter_dct_and_cvt_passes_and_reject_race_tuning(){
        use crate::powertrain_transmission::{TcuTune,TCU_PRESET_FEE,TCU_PRESET_TICKS,TCU_DIY_XP,TCU_DIY_TICKS};
        for (seed,model) in [(450,ModelId::FocusTitanium16),(451,ModelId::SentraSv),(450,ModelId::Mazda3Gx)]{
            let mut s=Session::configured_starter(seed,0,3,2,model).unwrap();
            s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));
            s.garage.award(500); // isolated hardware fixture, no outcomes granted
            let initial=s.garage.credits();assert_eq!(s.status(433,0),1);
            assert!(!s.action(105,2));assert_eq!(initial,s.garage.credits());
            assert!(s.action(97,162));assert!(s.action(11,0));assert!(s.action(11,0));
            let spare=s.platform_shop.spares().iter().find(|p|p.catalog==162&&p.fit==model).unwrap().id;
            assert!(s.action(98,u32::from(spare)));assert!(s.action(50,0));
            assert_eq!(s.status(433,0),2);assert_eq!(s.status(434,0),0);
            let baseline=s.build();let g=s.platform_drive().unwrap().gears().transmission.forward_gears as u32;
            let stock=crate::civic::reference_result_model_shift(crate::civic::SEED,baseline,g,true).unwrap();
            let before=s.garage.credits();let time=s.garage.time();
            assert!(s.action(105,1));assert_eq!(s.garage.credits(),before-TCU_PRESET_FEE);assert_eq!(s.garage.time(),time+u64::from(TCU_PRESET_TICKS));
            assert_eq!(s.status(434,0),1);let street=s.build();
            assert_eq!(street.gears.transmission.controller.tune,TcuTune::Street);
            let sr=crate::civic::reference_result_model_shift(crate::civic::SEED,street,g,true).unwrap();
            let before=s.garage.credits();let time=s.garage.time();
            assert!(s.action(105,2));assert_eq!(s.garage.credits(),before-TCU_PRESET_FEE);assert_eq!(s.garage.time(),time+u64::from(TCU_PRESET_TICKS));
            let drag=s.build();assert_eq!(drag.gears.transmission.controller.tune,TcuTune::Drag);
            let dr=crate::civic::reference_result_model_shift(crate::civic::SEED,drag,g,true).unwrap();
            eprintln!("{model:?} TCU actual ET: stock {:.3} street {:.3} drag {:.3}",stock.et,sr.et,dr.et);
            assert!((sr.et-dr.et).abs()>0.005);assert_ne!(stock.et,dr.et);
            assert_eq!(stock.foul,0);assert_eq!(sr.foul,0);assert_eq!(dr.foul,0);
            let rpm=baseline.redline*0.8;
            let peak=|c|{let(n,r)=crate::race::dyno_third_uncapped(c,rpm,1.);n/r};
            assert!((peak(street)-peak(drag)).abs()<0.001,"TCU must not create engine torque");
            let before=s.garage.credits();let time=s.garage.time();
            assert!(!s.action(105,2));assert!(!s.action(105,0x100));assert_eq!(s.garage.credits(),before);assert_eq!(s.garage.time(),time);
            s.mechanic_xp=TCU_DIY_XP;assert!(s.action(105,0x100));assert_eq!(s.garage.credits(),before);assert_eq!(s.garage.time(),time+u64::from(TCU_DIY_TICKS));assert_eq!(s.mechanic_xp,TCU_DIY_XP);
            assert!(s.action(1,s.status(3,0)));assert!(!s.action(105,1));assert_eq!(s.status(434,0),0);
        }
    }
    #[test]
    fn first_place_prize_bracket_can_be_won_in_an_actual_eligible_race(){
        // Focused championship fixture: starting cash and previous medals
        // isolate E/B entry; no result/standing/prize is injected. Actual
        // purchases, installations, race ticks, qualification and claim.
        use crate::vehicle_platform::ModelId::*;
        for (model,edition) in [(Accord24Ex,2),(WrxPremium21,5)]{
            let mut s=Session::configured_starter(450,0,2,2,CivicLegacy).unwrap();
            s.reward_model=3;assert!(s.action(45,0));assert!(s.action(77,0));assert!(s.action(102,0));assert!(s.action(104,0));
            s.garage.award(5000);s.medals=if edition==2{1}else{7};
            if edition==5{assert!(s.action(94,ForteLx as u32));}
            assert!(s.action(94,model as u32));let owned=s.fleet.cars().last().unwrap().id as u32;
            assert!(s.action(95,owned));
            if edition==5{
                for part in [188,190,192,307,310]{
                    assert!(s.action(97,part));assert!(s.action(11,0));assert!(s.action(11,0));
                    let spare=s.platform_shop.spares().iter().find(|p|p.catalog==part as u16&&p.fit==model).unwrap().id;
                    assert!(s.action(98,u32::from(spare)));assert!(s.action(50,0));
                }
            }
            assert_eq!(s.status(35,0),edition);assert!(s.action(2,edition));
            let prize=s.locked_prizes[if edition==2{0}else{1}].unwrap();
            assert!(prize.is_daily_roster());assert_eq!(s.driver_times[2],campaign::prize_hard_opponent(edition,0).unwrap());
            for _ in 0..3{
                assert!(s.action(3,0));s.step(1,1.);
                let mut green_wait=0;
                for _ in 0..12000{
                    if s.active.is_none(){break}
                    let f=s.race.frame();let cmd=if f.green&&f.gear==0 {green_wait+=1;if green_wait==8{2}else{0}}else{0};
                    s.step(cmd,1.);
                }
                assert!(s.active.is_none());eprintln!("edition={edition} actual slip={:?}",s.race.frame().result);
            }
            let place=s.standings.iter().find(|x|x.driver==0).unwrap().place;
            eprintln!("edition={edition} place={place} prize={prize:?}");
            assert_eq!(place,1);assert_eq!(s.status(427,prize as u32),1);
            assert!(s.action(16,0));let before=s.garage.credits();assert!(s.action(103,prize as u32));
            assert_eq!(before,s.garage.credits());assert_eq!(s.fleet.cars().last().unwrap().model,prize);
            assert_eq!(s.fleet.cars().last().unwrap().paid_price,0);
        }
    }
    #[test]
    fn prize_pace_is_fixed_and_achievable_relative_to_eligibility(){
        for tier in 1..=7{
            let targets=(0..3).map(|d|campaign::prize_hard_opponent(tier,d)).collect::<Vec<_>>();
            if matches!(tier,2|5){
                let t=targets.into_iter().map(Option::unwrap).collect::<Vec<_>>();
                assert!(t[0]>t[1]&&t[1]>t[2]);
                let fastest=campaign::WHEEL_THRESHOLDS[tier as usize-1];
                assert!(t[2]*campaign::META_RIVAL_FACTOR>fastest+0.12);
                for d in 0..3{
                    let normal=campaign::wheel_tier(tier).opponents[1]*campaign::rival_time_multiplier(true,d,tier);
                    assert!(t[d as usize]<normal);
                }
            }else{assert!(targets.iter().all(Option::is_none));}
        }
    }
    #[test]
    fn current_showroom_excludes_six_legacy_fixtures_without_removing_owned_models(){
        use crate::driveline::{DriveLayout,GearboxFamily};
        let mut s=Session::configured_starter(450,0,3,2,ModelId::FocusTitanium16).unwrap();
        s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));
        s.garage.award(4000);s.medals=127;
        // All six IDs remain defined, but never purchasable in current careers.
        for model in &ModelId::ALL[1..7]{assert!(!s.vehicle_unlock(*model));assert!(!s.action(94,*model as u32));}
        assert_eq!(s.fleet.cars().len(),1);
        let class2=ModelId::ALL.into_iter().filter(|m|s.vehicle_unlock(*m)).collect::<Vec<_>>();
        assert_eq!(class2.len(),41);assert!(class2.iter().all(|m|m.is_daily_roster()&&m.factory_class()==2));
        for layout in [DriveLayout::Front,DriveLayout::Rear,DriveLayout::AllWheel]{assert!(class2.iter().any(|m|m.model().drive==layout));}
        for family in [GearboxFamily::Manual,GearboxFamily::ConverterAutomatic,GearboxFamily::DualClutch,GearboxFamily::Cvt]{assert!(class2.iter().any(|m|m.model().gearbox==family));}
        // Actually buy a named class-2 model and verify the 19 named class-3 options.
        assert!(s.action(94,ModelId::Mazda3Gx as u32));
        assert_eq!(ModelId::ALL.into_iter().filter(|m|s.vehicle_unlock(*m)&&m.factory_class()==3).count(),19);
        assert!(s.action(94,ModelId::WrxBase21 as u32));
        assert_eq!(ModelId::ALL.into_iter().filter(|m|s.vehicle_unlock(*m)&&m.factory_class()==4).count(),4);
        assert!(s.action(94,ModelId::MustangGt15 as u32));
        // Old mode still buys and switches the same stable fixture IDs; gate
        // only applies upon new acquisition opt-in, never to ownership.
        let mut old=Session::configured_starter(450,0,3,2,ModelId::RearCoupe).unwrap();
        old.reward_model=3;assert!(old.action(102,0));old.garage.award(1000);old.medals=127;
        assert!(old.action(94,ModelId::CvtCompact as u32));
        let id=old.fleet.cars().last().unwrap().id as u32;
        assert!(old.action(95,id));assert_eq!(old.fleet.active().model,ModelId::CvtCompact);
        assert!(!old.action(104,0));assert_eq!(old.fleet.cars().len(),2);
    }
    #[test]
    fn roster_regular_jobs_replenish_each_calendar_day_without_same_day_repeat(){
        let mut s=Session::configured_starter(450,0,3,2,ModelId::FocusTitanium16).unwrap();
        s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));
        let initial=s.garage.credits();
        assert!(s.status(70,0)>0);assert!(s.action(20,0));
        assert_eq!(s.garage.credits(),initial+FIXTURE.job_credits);
        assert_eq!(s.garage.time(),u64::from(FIXTURE.job_ticks));
        assert!(!s.action(20,0));assert!(!s.action(5,0));
        s.job_available=true;assert!(!s.action(20,0)); // race cannot double a regular day's pay
        assert!(s.action(11,0));assert!(s.status(70,0)>0);
        let time=s.garage.time();assert!(s.action(20,0));
        assert_eq!(s.garage.credits(),initial+2*FIXTURE.job_credits);
        assert_eq!(s.garage.time(),time+u64::from(FIXTURE.job_ticks));
        assert!(!s.action(20,0));
        // Emergency recovery remains possible even if the normal daily job
        // is already consumed and all owned cars are immobilized.
        let cash=s.garage.credits();s.garage.debit(cash).unwrap();
        let cold=crate::powertrain_thermal::State{coolant:22.,oil:22.,intake:22.};
        s.fleet.active_drive_mut().unwrap().apply_career_wear([100;5],[0;5],cold,true);
        assert!(s.recovery_job());assert!(s.action(20,0));
        assert_eq!(s.garage.credits(),FIXTURE.job_credits);
        let mut old=Session::configured_starter(450,0,3,2,ModelId::CivicLegacy).unwrap();
        old.reward_model=3;assert!(old.action(102,0));assert!(old.action(20,0));assert!(old.action(11,0));
        assert!(!old.action(20,0)); // old unopted journal retains prior rule
    }
    #[test]
    fn card_preview_has_consistent_et_slip_and_exact_architecture_wear(){
        use crate::vehicle_platform::{ModelId,starter_offers};
        for model in [ModelId::CivicLegacy,ModelId::LancerEsMt17,ModelId::Mazda3Gx,ModelId::SentraSv,ModelId::FocusTitanium16]{
            let seed=(450..900).find(|&seed|starter_offers(seed).iter().any(|o|o.model==model)).unwrap();
            let mut s=Session::configured_starter(seed,0,3,2,model).unwrap();
            s.reward_model=3;
            if model==ModelId::CivicLegacy{assert!(s.action(45,0));assert!(s.action(77,0));}
            assert!(s.action(102,0));assert!(s.action(104,0));
            s.draft.open(&[1,6,9]).unwrap();
            let id=s.draft.visible().unwrap()[0];
            let before=(s.garage.credits(),s.garage.time(),s.cumulative);
            let et=s.vehicle_stat(id,45);let slip=s.vehicle_stat(id,3);
            assert!(et>9.&&et<30.&&slip>=0.,"{:?} ET={et} slip={slip}",model);
            let wear=[13,14,10,9,20].map(|k|s.vehicle_stat(id,k));
            assert!(wear.iter().all(|x|*x>=0.));
            assert_eq!(before,(s.garage.credits(),s.garage.time(),s.cumulative));
            assert!(s.action(8,id.into()));
            assert!((et-s.status(37,0)as f32/1000.).abs()<0.002,"{:?}: {et} / {}",model,s.status(37,0));
            assert_eq!(slip,s.vehicle_stat(0,3));
            assert_eq!(wear,[13,14,10,9,20].map(|k|s.vehicle_stat(0,k)));
            assert_eq!((before.0,before.1),(s.garage.credits(),s.garage.time()));
            if let Some(mut d)=s.platform_drive(){
                d.restore();let mut base=s.garage.service_wear();base[0]+=d.induction_service_surcharge();
                d.apply_career_wear(base,s.current_card_effects().wear_points(),crate::powertrain_thermal::State::COLD,true);
                for t in 0..5{let h=d.service_health(t).unwrap();assert!(((1.-h)*100.-wear[t as usize]).abs()<0.001,"{:?} target {t}",model);}
            }
        }
    }
    #[test]
    fn named_pit_uses_paid_owned_tires_and_fluids_without_touching_parked_civic(){
        use crate::vehicle_platform::ModelId;
        let mut s=Session::configured_starter(450,0,3,2,ModelId::FocusTitanium16).unwrap();
        s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));
        while s.garage.credits()<180{assert!(s.action(20,0));assert!(s.action(11,0));}
        assert!(s.action(97,309));assert!(s.action(97,310));assert!(s.action(97,303));
        assert!(s.action(6,4));assert!(s.action(11,0));assert!(s.action(11,0));
        let car=s.fleet.active().id;
        let original=s.platform_shop.installed(&s.fleet,car).into_iter().find(|p|p.slot==crate::platform_workshop::Slot::Upgrade(3)).unwrap();
        let spare=s.platform_shop.spares().iter().find(|p|p.catalog==310).unwrap().id;
        let wrong=s.platform_shop.spares().iter().find(|p|p.catalog==303).unwrap().id;
        let tier=s.status(35,0);assert!(s.action(2,tier));assert!(!s.action(30,u32::from(spare)));assert!(s.action(3,0));
        s.step(1,1.);for _ in 0..12000{if s.active.is_none(){break}s.step(0,1.);}
        assert!(s.active.is_none());assert_eq!(s.pit_ticks,1);
        let health=s.platform_drive().unwrap().service_health(3).unwrap();
        let parked=s.garage.condition(Component::Tires);let cash=s.garage.credits();let clock=s.garage.time();
        assert!(!s.action(30,u32::from(wrong)));assert_eq!(s.garage.credits(),cash);assert_eq!(s.garage.time(),clock);
        let labor=s.status(441,u32::from(spare));assert!(labor>0);
        assert!(s.action(30,u32::from(spare)));assert_eq!(s.garage.credits(),cash-labor);assert_eq!(s.garage.time(),clock+1);
        assert_eq!(s.pit_ticks,0);assert_eq!(s.platform_drive().unwrap().service_health(3),Some(1.));
        assert_eq!(s.garage.condition(Component::Tires),parked);
        assert_eq!(s.platform_shop.spares().iter().find(|p|p.id==original.id).unwrap().payload.condition(),health);
        assert!(!s.action(30,u32::from(spare)));assert!(!s.action(15,4));assert!(s.action(3,0));
        s.step(1,1.);for _ in 0..12000{if s.active.is_none(){break}s.step(0,1.);}
        assert_eq!(s.pit_ticks,1);let cash=s.garage.credits();let time=s.garage.time();
        let stock=s.garage.stock(Component::Fluids);let parked=s.garage.condition(Component::Fluids);let labor=s.status(439,0);
        assert!(s.action(15,4));assert_eq!(s.garage.credits(),cash-labor);assert_eq!(s.garage.time(),time+1);
        assert_eq!(s.garage.stock(Component::Fluids),stock-1);assert_eq!(s.platform_drive().unwrap().service_health(4),Some(1.));
        assert_eq!(s.garage.condition(Component::Fluids),parked);assert!(!s.action(15,4));
    }
    #[test]
    fn roster_pit_cools_before_race_snapshot_and_wait_refreshes_et(){
        let mut s=Session::configured_starter(450,0,3,2,ModelId::FocusTitanium16).unwrap();
        s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));
        // A hot transmission after a pass must actually receive the credited
        // pit cooldown before Race::new clones the hardware.
        let tier=s.status(35,0);assert!(s.action(2,tier));
        s.fleet.active_drive_mut().unwrap().gears_mut().gearbox_temp=180.;
        s.pit_ticks=4;
        assert!(s.action(3,0));assert!(s.active.is_some());
        let expected=crate::powertrain_gears::cool(180.,160.);
        assert!((s.race.gear_state().gearbox_temp-expected).abs()<0.01);
        assert!((s.platform_drive().unwrap().gears().gearbox_temp-expected).abs()<0.01);
        // A second independent fixture checks the displayed current reference
        // is recomputed after waiting, not before cooling the active car.
        let mut s=Session::configured_starter(450,0,3,2,ModelId::FocusTitanium16).unwrap();
        s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));
        s.fleet.active_drive_mut().unwrap().gears_mut().transmission.dual.temperature=[230.;2];
        s.rate();let healthy=s.status(36,0);
        assert!(s.action(11,0));let observed=s.status(37,0);
        s.rate();assert_eq!(observed,s.status(37,0));assert_eq!(healthy,s.status(36,0));
        assert!(s.platform_drive().unwrap().gears().transmission.dual.temperature.iter().all(|&t|t<23.));
    }
    #[test]
    fn roster_service_cadence_is_consistent_and_old_unopted_rule_kept(){
        let mut s=Session::configured_starter(450,0,3,2,ModelId::CivicLegacy).unwrap();
        assert_eq!(s.garage.service_wear(),FIXTURE.wear_per_pass);
        assert!(s.action(102,0));
        assert_eq!(s.garage.service_wear(),FIXTURE.wear_per_pass);
        assert!(s.action(104,0));
        assert_eq!(s.garage.service_wear(),crate::campaign::ROSTER_SERVICE_WEAR);
        assert_eq!(s.garage.clutch_wear(),crate::campaign::ROSTER_SERVICE_WEAR[2]);
        assert!(s.garage.service_wear().into_iter().zip(FIXTURE.wear_per_pass).all(|(a,b)|a>0&&a<b));
        // Physical fatigue remains in addition to the new routine floor.
        let mut d=crate::vehicle_platform::PlatformDrive::new(ModelId::ForteEx).unwrap();
        let before=d.condition().engine_health;
        let hot=crate::powertrain_thermal::State{coolant:140.,oil:148.,intake:110.};
        d.apply_career_wear(crate::campaign::ROSTER_SERVICE_WEAR,[0;5],hot,true);
        assert!(before-d.condition().engine_health>f32::from(crate::campaign::ROSTER_SERVICE_WEAR[0])/100.);
    }
    #[test]
    fn model_aware_acquisition_rank_keeps_legacy_rule_and_uses_real_s_entry(){
        use crate::card_rewards::{promotion_id,Rarity,KIT};
        fn ready(new_rule:bool)->Session{
            let mut s=Session::configured_starter(450,0,3,2,ModelId::CivicLegacy).unwrap();
            s.reward_model=3;assert!(s.action(45,0));assert!(s.action(77,0));assert!(s.action(102,0));
            if new_rule{assert!(s.action(104,0));}
            // Seed the earned medals, budget and exact trace's card set for a
            // focused eligibility fixture. Actual purchases/switch/fits and
            // championship actions use the unmodified game entry points.
            s.garage.award(5000);s.medals=31;
            for id in 1..=20{if id==KIT{continue}for _ in 0..3{assert!(s.cumulative.obtain(id));}assert!(s.cumulative.obtain(promotion_id(id,Rarity::Legendary)));}
            for id in [ModelId::ForteLx,ModelId::AltimaSlV616,ModelId::MustangGt15]{
                assert!(s.action(94,id as u32));let car=s.fleet.cars().last().unwrap().id;assert!(s.action(95,car as u32));
            }
            s
        }
        let mut old=ready(false);let mut new=ready(true);
        assert_eq!(old.status(35,0),1);assert_eq!(new.status(35,0),7);
        assert!(old.status(36,0)>19000);assert!(new.status(36,0)<12450);
        assert_eq!(old.garage.credits(),new.garage.credits());
        assert_eq!(old.fleet.active(),new.fleet.active());
        assert!(!old.action(2,7));assert!(!new.action(2,7)); // tech safety remains binding
        for id in [188,190,192,185,196]{
            assert!(new.action(97,id));assert!(new.action(50,0));
            let part=new.platform_shop.spares().iter().find(|p|p.catalog==id as u16).unwrap().id;
            assert!(new.action(98,part as u32));assert!(new.action(50,0));
        }
        eprintln!("S eligibility after safety fit: rank={} healthy={} current={} mask={}",new.status(35,0),new.status(36,0),new.status(37,0),new.status(280,7));
        assert_eq!(new.status(280,7),0);
        assert_eq!(new.status(35,0),7);assert!(new.action(2,7));
    }
    #[test]
    fn named_seeded_starters_are_actual_used_class1_cars(){
        use crate::vehicle_platform::{starter_offers,USED_STARTERS,STARTER_BUDGET};
        let mut seen=std::collections::HashSet::new();
        for seed in 0..128{
            let offers=starter_offers(seed);
            assert_eq!(offers.map(|o|o.model),starter_offers(seed).map(|o|o.model));
            assert_eq!(offers.iter().map(|o|o.model).collect::<std::collections::HashSet<_>>().len(),6);
            assert_eq!(offers.iter().filter(|o|o.model.is_daily_roster()).count(),5);
            assert!(offers.iter().all(|o|o.model.factory_class()<=2));
            assert!(offers.iter().all(|o|o.price<STARTER_BUDGET));
            seen.extend(offers.into_iter().map(|o|o.model));
        }
        for offer in USED_STARTERS{
            let seed=(0..128).find(|&s|starter_offers(s).iter().any(|o|o.model==offer.model)).unwrap();
            let mut s=Session::configured_starter(seed,0,3,2,offer.model).unwrap();s.reward_model=3;
            assert_eq!(s.status(18,0),offer.remaining_credits());
            assert_eq!(s.fleet.cars().len(),1);assert_eq!(s.status(400,0),offer.model as u32);
            assert!(s.action(102,0));assert!(s.action(104,0));assert!(!s.action(104,0));
            assert_eq!(s.status(429,0),1);assert_eq!(s.status(428,0),0);
            let d=s.platform_drive().unwrap();assert_eq!(d.condition().engine_health,offer.engine_health);assert_eq!(d.condition().tire_health,offer.tire_health);
            assert_eq!(d.condition().fluids_health,offer.fluids_health);assert_eq!(d.condition().gearbox_service_health,offer.gearbox_health);
            if offer.used_part!=0{let p=s.platform_shop.installed(&s.fleet,1).into_iter().find(|p|p.catalog==offer.used_part).unwrap();assert!((p.payload.condition()-offer.part_health).abs()<1e-5);}
            assert_eq!(s.status(406,0),0);
            let rank=s.status(35,0);let et=s.status(37,0);assert!(et>0);
            eprintln!("named starter {:?}: rank={rank} healthy={}ms current={et}ms cash={}",offer.model,s.status(36,0),s.status(18,0));
            assert_eq!(Fleet::vehicle_class(s.fleet.active()),1,"starter must remain acquisition class 1");
            assert!((1..=2).contains(&rank),"starter exceeded E reference pace: {:?}",offer.model);
            assert!(s.action(1,s.status(3,0)));s.step(1,1.);for _ in 0..8000{if s.active.is_none(){break;}s.step(0,1.);}
            assert!(s.active.is_none());assert_eq!(s.fleet.cars().len(),1);
        }
        assert!(USED_STARTERS.iter().all(|o|seen.contains(&o.model)));
    }
    #[test]
    fn new_prize_pools_are_deterministic_varied_and_rank_scaled(){
        let mut e=std::collections::HashSet::new();let mut b=std::collections::HashSet::new();
        for seed in 0..128{
            let mut s=Session::configured_starter(seed,0,3,2,ModelId::CivicLegacy).unwrap();
            s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));
            let x=s.vehicle_prize_offer(2).unwrap();let y=s.vehicle_prize_offer(5).unwrap();
            assert_eq!(s.vehicle_prize_offer(2),Some(x));assert_eq!(s.vehicle_prize_offer(5),Some(y));
            assert_eq!(x.factory_class(),2);assert_eq!(y.factory_class(),4);
            assert!(x.is_daily_roster()&&y.is_daily_roster());e.insert(x);b.insert(y);
        }
        assert_eq!(e.len(),12);assert_eq!(b.len(),4);
    }
    #[test]
    fn named_prizes_keep_old_policy_and_no_repeated_or_owned_model(){
        let mut s=Session::configured_starter(450,0,3,2,ModelId::RearCoupe).unwrap();
        s.reward_model=3;assert!(s.action(102,0));
        let old=s.status(431,2);assert_eq!(old,[6,2,3][450%3]);assert!(s.action(104,0));
        let e=ModelId::from_id(s.status(431,2)as u16).unwrap();assert!(e.is_daily_roster()&&e.factory_class()==2);
        let b=ModelId::from_id(s.status(431,5)as u16).unwrap();assert!(b.is_daily_roster()&&b.factory_class()==4);
        s.garage.award(1000);s.medals=1;assert!(s.action(94,e as u32));let chosen=s.status(431,2);assert_ne!(chosen,e as u32);
        s.award_vehicle_prize(2,2);assert_eq!(s.status(427,chosen),0);
        s.medals|=2;s.award_vehicle_prize(2,1);assert_eq!(s.status(427,chosen),1);
        let cash=s.garage.credits();let count=s.fleet.cars().len();assert!(s.action(103,chosen));assert_eq!(cash,s.garage.credits());assert_eq!(s.fleet.cars().len(),count+1);assert_eq!(s.fleet.cars().last().unwrap().paid_price,0);
        assert!(!s.action(103,chosen));s.award_vehicle_prize(2,1);assert_eq!(s.status(427,chosen),0);
        s.medals|=16;let b=s.status(431,5);s.award_vehicle_prize(5,1);assert_eq!(s.status(427,b),1);
        // B first place is owned entitlement, not a class prerequisite bypass.
        assert!(!s.action(103,b));assert_eq!(s.status(427,b),1);
        assert!(s.action(94,ModelId::WrxBase21 as u32));assert_eq!(s.fleet.highest_class(),3);
        let before=s.garage.credits();assert!(!s.action(94,b));assert_eq!(s.garage.credits(),before);assert_eq!(s.status(427,b),1);assert!(s.action(103,b));assert_eq!(s.garage.credits(),before);
        assert_eq!(s.fleet.highest_class(),4);assert!(!s.action(103,b));
        s.award_vehicle_prize(5,1);assert_eq!(s.status(427,b),0);
        assert!(s.action(95,s.fleet.cars().last().unwrap().id as u32));assert_eq!(s.status(428,0),1);
        assert!(!s.action(104,0));
        // A pre-M95 journal without op104 still gets exactly the former prize IDs.
        let mut old=Session::configured_starter(450,0,3,2,ModelId::RearCoupe).unwrap();old.reward_model=3;assert!(old.action(102,0));
        assert_eq!(old.status(431,2),[6,2,3][450%3]);assert_eq!(old.status(431,5),[5,4][450%2]);
    }
    #[test]
    fn real_e_championship_grants_the_frozen_named_prize(){
        let mut s=Session::configured_starter(450,0,3,2,ModelId::RearCoupe).unwrap();
        s.reward_model=3;assert!(s.action(102,0));assert!(s.action(104,0));
        // Test fixture seeds a previously earned F medal and enough cash to
        // purchase the healthy E-rated car. The E championship is then played
        // through the actual race/pass/standings and claim entry points.
        s.medals=1;s.garage.award(1000);assert!(s.action(94,ModelId::ForteLx as u32));assert!(s.action(95,2));
        assert_eq!(s.status(35,0),2);
        let announced=s.status(431,2);assert!(announced>=8);
        assert!(s.action(2,2));assert_eq!(s.status(431,2),announced);
        // Slower deterministic opponents isolate payout/claim semantics from
        // the independent balance calibration. No synthetic winning times
        // are inserted for the player's actual passes.
        s.driver_times=[0.,45.,45.,45.];
        for _ in 0..3{
            assert!(s.action(3,0));s.step(1,1.);
            for _ in 0..8000{if s.active.is_none(){break;}s.step(0,1.);}
            assert!(s.active.is_none());
        }
        assert_eq!(s.status(0,0),4);assert_eq!(s.status(427,announced),1);
        assert!(s.action(16,0));let cash=s.garage.credits();
        assert!(s.action(103,announced));assert_eq!(s.garage.credits(),cash);assert!(!s.action(103,announced));
        assert_eq!(s.fleet.cars().last().unwrap().model as u32,announced);
    }
    #[test]
    fn staged_market_and_final_vehicle_gate_are_independent_of_race_rating(){
        for offer in STARTERS {
            let mut s=Session::configured_starter(450,0,3,2,offer.model).unwrap();
            s.reward_model=3;s.workshop_enabled=true;
            assert!(s.action(102,0));assert!(!s.action(102,0));
            assert_eq!(s.status(429,0),1);assert_eq!(s.status(428,0),0);
            assert!(!s.action(36,0));
            s.garage.award(1000);
            let cash=s.garage.credits();
            assert!(!s.action(94,2));assert!(!s.action(94,7));
            assert_eq!(cash,s.garage.credits());
            s.medals=1;assert!(s.action(94,2));assert_eq!(s.garage.credits(),cash-ModelId::RearCoupe.model().base_price);
            assert_eq!(s.status(430,0),2);assert!(!s.action(94,4));assert!(!s.action(94,7));
            assert!(s.action(95,2));assert_eq!(s.status(429,0),2);assert_eq!(s.status(428,0),0);
            s.medals|=4;assert!(s.action(94,4));assert_eq!(s.status(430,0),3);
            assert!(!s.action(94,7));assert!(s.action(95,3));assert_eq!(s.status(428,0),1);
            s.medals|=16;assert!(s.action(94,7));assert_eq!(s.status(430,0),4);
            assert!(s.action(95,1));assert_eq!(s.status(428,0),0);
            assert_eq!(Fleet::vehicle_class(s.fleet.active()),1);
        }
    }
    #[test]
    fn earned_car_prize_has_no_cash_charge_and_cannot_be_claimed_twice(){
        let mut s=Session::configured_starter(451,0,3,2,ModelId::RearCoupe).unwrap();
        s.reward_model=3;assert!(s.action(102,0));s.medals=2;
        let model=s.status(431,2);assert!(model>1);let cash=s.garage.credits();
        s.award_vehicle_prize(2,2);assert_eq!(s.status(427,model),0);
        assert!(!s.action(103,model));
        s.award_vehicle_prize(2,1);assert_eq!(s.status(427,model),1);
        assert!(s.action(103,model));assert_eq!(s.garage.credits(),cash);
        assert_eq!(s.fleet.cars().len(),2);assert_eq!(s.fleet.cars()[1].paid_price,0);
        assert!(s.platform_shop.installed(&s.fleet,2).len()>0);
        assert_eq!(s.status(427,model),0);assert!(!s.action(103,model));
        s.medals|=16;let model=s.status(431,5);s.award_vehicle_prize(5,1);
        assert!(s.action(103,model));assert_eq!(s.status(430,0),3);
        assert!(s.action(95,3));assert_eq!(s.status(428,0),1);
    }
    #[test]
    fn daily_roster_acquires_real_trims_and_rejects_cross_model_parts(){
        let mut s=Session::configured_starter(450,0,3,2,ModelId::RearCoupe).unwrap();
        s.reward_model=3;assert!(s.action(102,0));s.garage.award(2000);
        let cash=s.garage.credits();
        assert!(!s.action(94,8));assert!(!s.action(103,16));assert_eq!(cash,s.garage.credits());
        s.medals=1;assert!(s.action(94,8));assert!(s.action(95,2));
        assert_eq!(s.status(429,0),2);assert_eq!(s.status(400,0),8);
        assert_eq!(s.garage.credits(),cash-ModelId::Mazda3Gx.model().base_price);
        assert!(!s.action(94,10));assert!(!s.action(97,166));assert!(s.action(97,157));assert!(s.action(50,0));
        let spare=(0..s.status(406,0)).find(|&i|s.status(408,i)==157).map(|i|s.status(407,i)).unwrap();
        assert!(s.action(94,9));assert!(s.action(95,3));let cash=s.garage.credits();
        assert!(!s.action(98,spare));assert_eq!(s.garage.credits(),cash);
        assert!(s.action(95,2));assert!(s.action(98,spare));assert!(s.action(50,0));
        assert!(!s.action(103,14));assert_eq!(s.status(427,14),0);
        s.medals|=4;assert!(s.action(94,10));assert_eq!(s.status(430,0),3);
        assert!(s.action(95,4));assert_eq!(s.status(400,0),10);
        assert!(s.action(94,14));assert!(s.action(95,5));assert!(!s.action(97,157));assert!(s.action(97,166));
    }
    #[test]
    fn old_journals_keep_their_legacy_market_and_final_eligibility(){
        let mut s=Session::configured_starter(450,0,3,2,ModelId::RearCoupe).unwrap();
        s.reward_model=3;s.garage.award(1000);
        assert_eq!(s.status(424,0),0);assert_eq!(s.status(428,0),1);
        assert!(s.action(94,7));s.award_vehicle_prize(2,1);assert_eq!(s.vehicle_prizes,0);
    }
}
