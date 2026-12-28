//! Full-career platform comparison. Actual paid orders, fits, service,
//! natural cards, ranking and races. Analysis caps are not game losses.
//! Policies: 0 blind rush (no maintenance); 1 considered preparation;
//! 2 randomized route/cards/upgrade priority with minimal maintenance;
//! 3 competent rush with basic maintenance but no deliberate farming;
//! 4 reserve-first preparation (paid service and lower-rank farming);
//! 5 active job/repair and fleet acquisition; 6 matched single-car preparation.
//! 7 preventive single-car preparation; 8 same preparation with fleet recovery.
//! 9 competent rushed upkeep and purchases, entering championships immediately;
//! 10 adaptive single-car preparation with modest pace margins and longer observation.
//! 11 staged purchases only; 12 staged purchases plus earned prize cars.
//! 13 budget-aware staged preparation: farm lower eligible ranks, service only
//! materially worn parts while saving for the next class, and accept earned prizes.
//! 14 competent fast progression, no deliberate rank farming: chooses safe
//! available nodes and prepares critical components but enters eligible events.
//! 15 budget-aware staged plus explicit job/wait saving: at most four days
//! between passes, a voluntary benchmark policy, not an in-game time limit.
//! 16 adaptive job-funded prepared strategy: compare actual engine torque
//! to installed clutch capacity, buy compatible stronger components first.
//! 17 competent fast plus the same hardware-capacity knowledge; immediate
//! eligible events, automatic tree, no intentional farming or waiting days.
//! 18 prepared prize-targeting: pursue a first-place E/B finish if eligible
//! and claim a real award before paying for a replacement.
//! 19 responsible fast: actual car-rank ceiling and earlier repair service.
//! 20 value-aware fast: also save for a better advertised replacement.
//! 21 emergency fast: at most two urgent work days for a visibly collapsing
//! clutch and known affordable stronger part; no intentional route farming.
//! 22 competent fleet-first rush: acquire the next eligible actual vehicle
//! before discretionary repair of the outgoing car, and prefer cash while
//! saving for a genuine class upgrade. Does not farm or delay championships.
//! BALANCE_CLASS3_PREFERENCE and BALANCE_CLASS4_PREFERENCE set actual named showroom target IDs;
//! BALANCE_KEEP_CLASS3=1 attempts the final with an upgraded class-3 car.
//! BALANCE_PRACTICAL_RANK=1 selects the highest currently measured
//! car-capable rank for rushed ordinary trees, never deliberately farms
//! below that rank and never delays eligible championships.
//! BALANCE_RETRY_PACE=1 prevents the fast benchmark from immediately repeating
//! an unsuccessful edition with unchanged insufficient pace. The first attempt
//! at each rank remains immediate. A retry requires a fresh ordinary pass and
//! measured capability to beat at least two published opponents, or a new car.
//! No game rules, rewards, opponent times or guard bounds are modified.
//! BALANCE_LATERAL_UPGRADE=1 lets the prepared driver replace the final-class
//! platform once if the actual measured pace is inadequate for the final,
//! the new factory platform has demonstrably faster healthy pace than both
//! the current measured pace and factory platform, and reserve is affordable.
//! All purchases remain legal showroom actions, not a victory shortcut.
//! BALANCE_WEAR=1 scores actual ET plus cumulative routine wear tradeoffs;
//! BALANCE_HISTORICAL_CARD_SCORE=1 reproduces the old Civic slip-selection
//! mistake only for matched control experiments.
//! BALANCE_PIT=1 allows real paid, pre-stocked named-car pit maintenance.
//! The policy may spend on reserves; it never synthesizes stock or heat time.
//! Args: seed count, model ID (0 all new starters), optional difficulty,
//! optional policy, optional opening decision (0 reserve, 1 service, 2 part).
//! Set BALANCE_OPENINGS=1 to include both extra opening choices with policy 1.
//! BALANCE_CURRENT=1 uses the actual seed-specific used starter market and
//! action 104, with model-aware acquisition/upgrade decisions. Without it
//! the exact historical benchmark (including policies 11/12) is unchanged.
//! BALANCE_DOLLARS=1 opts into the exact versioned DollarV1 gameplay with
//! BALANCE_CURRENT=1. Dollar cash reserves are explicit player-budget
//! preferences; no prices or rewards are invented by this harness.
//! BALANCE_RACE_FIRST=1 caps discretionary workshop work at two jobs per
//! race interval, chooses affordable higher-class cars, uses actual safe eligible rank instead of
//! deliberately farming E, and retains paid recovery and actual damage upkeep.
//! Use only with BALANCE_CURRENT. It does not change the game or default policy.
//! BALANCE_PRIOR_META=points,packed,xp0,xp1,xp2,xp3 accepts the exact earned
//! terminal state emitted to stderr by BALANCE_META_STATE=1. BALANCE_META_ONLY=1
//! runs meta only. No injected parts, credits, or outcomes in default mode.
use drag_engine::{economy::EconomyVersion,session::*,vehicle_platform::{STARTERS,StarterOffer,ModelId},platform_workshop::SpecialistWorkshop};
fn current_policy()->bool{std::env::var_os("BALANCE_CURRENT").is_some()}
fn race_first()->bool{std::env::var_os("BALANCE_RACE_FIRST").is_some()}
// Optional calibration policy: a prudent purchaser does not enter an
// already-generated route in a freshly bought car that is too slow.
fn careful_purchase()->bool{std::env::var_os("BALANCE_CAREFUL_PURCHASE").is_some()}
fn currency()->EconomyVersion{
    if std::env::var_os("BALANCE_DOLLARS").is_some(){EconomyVersion::DollarV1}else{EconomyVersion::LegacyCredits}
}
// Explicit decision reserves, not conversion of game prices. Keep the
// historical model's behavior exactly when comparing old journals.
fn budget(legacy:u32)->u32{
    if currency()==EconomyVersion::LegacyCredits{return legacy}
    match legacy{12=>250,24=>750,30=>900,35=>1200,38=>1000,45=>1500,55=>1800,65=>2200,90=>3000,_=>panic!("unspecified reserve {legacy}")}
}
fn price(m:ModelId)->u32{currency().factory_price(m)}
fn quote(m:ModelId,id:u16)->Option<(u32,drag_engine::workshop::FitQuote)>{SpecialistWorkshop::quote_for_economy(m,id,currency())}
/// Compare healthy showroom estimates (not future race RNG/outcomes).
/// The fixed reference test is public and uses the factory hardware.
/// A small price penalty preserves a cost/performance trade-off.
fn value_score(m:ModelId)->f32{
    thread_local!{static CACHE:std::cell::RefCell<std::collections::HashMap<ModelId,f32>>=Default::default();}
    CACHE.with(|cache|{
        if let Some(&v)=cache.borrow().get(&m){return v}
        let x=m.model();let spec=x.factory_spec();
        let et=drag_engine::vehicle_rank::estimate_model_aware(spec,spec,spec.gears.transmission.forward_gears as u32,drag_engine::campaign::wheel_thresholds())
            .map_or(30.,|r|r.healthy_et_seconds);
        let score= -et-price(m) as f32*if currency()==EconomyVersion::DollarV1{0.000025}else{0.0025};
        cache.borrow_mut().insert(m,score);score
    })
}
fn healthy_pace(m:ModelId)->f32 {
    -value_score(m)-price(m) as f32*if currency()==EconomyVersion::DollarV1{0.000025}else{0.0025}
}
fn route_pace(d:u32,tier:u32,meta:bool)->f32 {
    let t=drag_engine::campaign::wheel_tier(tier.clamp(1,7));
    (t.tree_et-8.*t.step)*drag_engine::campaign::roster_tree_time_multiplier(true,d,tier.clamp(1,7),current_policy())*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.}
}
fn careful_candidate(m:ModelId,d:u32,meta:bool,rushed:bool)->bool{
    !careful_purchase()||rushed||healthy_pace(m)+0.65<route_pace(d,st(44),meta)
}
fn compatible_choices(model:ModelId,installed:&[u32],rush:bool,rank:u32)->Vec<u16>{
    use drag_engine::driveline::{GearboxFamily::*,DriveLayout::*};
    let m=model.model();
    let grade=|target:u16|installed.iter().filter(|&&id|id>=300&&(id-300)/3==u32::from(target)).map(|&id|(id-300)%3).max().unwrap_or(0);
    let mut v=vec![];
    // Grip, supporting fuel delivery and cooling, then power. Reinforce
    // the actual gearbox/clutch/axles before stronger induction.
    let mut targets=vec![3,20,21,22,2,1,13,12];
    if m.drive==AllWheel{targets.extend([14,15]);}
    targets.extend([19,23,24,25,26]);
    if rush {targets=vec![3,19,20,21,2,1,22,13,12,23,24,25,26];}
    let transmission=match m.gearbox{
        Manual|Sequential=>vec![],ConverterAutomatic=>vec![157,160,162,158,161],
        DualClutch=>vec![164,162,165],Cvt=>vec![167,162,168],
    };
    v.extend(transmission.iter().copied().filter(|&id|id<=167&&id!=158&&id!=161&&id!=165));
    for &t in &targets{if grade(t)==0{v.push(301+3*t);}}
    if rank>=3{
        v.extend(transmission);
        for &t in &targets{if grade(t)==1{v.push(302+3*t);}}
    }
    if m.drive!=Front{v.push(178);}
    if m.drive==AllWheel{v.extend([174,175]);}
    v
}
fn st(k:u32)->u32{de_f_status(k,0)}
// Observed wallet deltas, not synthetic payouts or upgrade prices.
thread_local!{static LEDGER:std::cell::Cell<[u64;7]>=const{std::cell::Cell::new([0;7])};}
fn ledger(before:u32,after:u32,op:u32){
    LEDGER.with(|cell|{
        let mut a=cell.get();
        if after>=before{
            let n=u64::from(after-before);a[0]+=n;if op==20{a[6]+=n;}
        }else{
            let n=u64::from(before-after);a[1]+=n;
            match op{24|28|35|41|42|97|98|99=>a[2]+=n,6|15|30|39|43|32|100|101|105=>a[3]+=n,78|96=>a[4]+=n,94=>a[5]+=n,_=>{}}
        }
        cell.set(a);
    });
}
fn act(k:u32,i:u32)->bool{let before=st(18);let ok=de_f_action(k,i)!=0;ledger(before,st(18),k);ok}
fn pass(seed:u32,n:u32,assists:u32,model:ModelId){
    de_f_tick(1,1.);let mut green=0;
    for _ in 0..12000{
        if st(1)==0{return}
        let phase=de_f_frame(0) as u32;let gear=de_f_frame(9)as u32;
        let cmd=if phase==1&&gear==0&&de_f_frame(1)>0.&&assists&1==0{
            green+=1;if green>=16+(seed.wrapping_mul(31).wrapping_add(n*17)%9){2}else{0}
        }else if phase==2&&gear<if model==ModelId::CivicLegacy{5}else{u32::from(model.model().forward_gears)}&&assists&2==0{
            let lo=de_f_frame(11);let hi=de_f_frame(12);
            if de_f_frame(2)>=lo+(hi-lo)*0.7{2}else{0}
        }else{0};
        de_f_tick(cmd,1.);
    }
    panic!("race did not terminate");
}
fn health(model:ModelId,target:u32)->u32 {
    if model==ModelId::CivicLegacy {
        if target<5 {de_f_status(20,target)} else {101}
    } else {de_f_status(417,target)}
}
fn legacy_running_purchase(catalog:u32,reserve:u32,replacement:bool)->bool{
    use drag_engine::f_garage::RunningPartKind;
    let Some(kind)=RunningPartKind::from_id(catalog)else{return false};
    if de_f_status(209,catalog)==0||(!replacement&&de_f_status(105,kind.family() as u32)==catalog){return false}
    let cost=de_f_status(111,catalog)+de_f_status(193,200+catalog);
    if st(18)<cost+reserve{return false}
    let before=st(18);
    if !act(28,catalog){return false}
    for _ in 0..3 {
        if let Some(id)=(0..st(100)).find(|&i|de_f_status(102,i)==catalog&&de_f_status(103,i)==100).map(|i|de_f_status(101,i)){
            assert!(act(39,id));assert!(act(50,0));
            assert_eq!(st(18),before-cost);
            return true
        }
        assert!(act(11,0));
    }
    panic!("legacy delivery did not arrive")
}
fn opening(o:StarterOffer,mode:u32)->(u32,u32,u32) {
    let initial=st(18);
    let mut service=0;let mut part=0;
    if o.model==ModelId::CivicLegacy {
        if mode==2 && legacy_running_purchase(181,0,false){return (initial-st(18),0,181)}
        return (0,0,0)
    }
    if mode==1 {
        let mut choices=(0..drag_engine::platform_upgrade::TARGETS).filter(|&t|health(o.model,t)<100).collect::<Vec<_>>();
        choices.sort_by_key(|&t|health(o.model,t));
        for t in choices {
            let cost=de_f_status(418,t)+de_f_status(419,t);
            if cost>0&&cost<=initial&&act(100,t) {
                assert!(act(50,0));assert_eq!(health(o.model,t),100);
                assert_eq!(st(18),initial-cost);service=t+1;break
            }
        }
    } else if mode==2 {
        let installed=(0..st(411)).map(|j|de_f_status(412,j)).collect::<Vec<_>>();
        for catalog in [310u16,181,304,358,307] {
            if installed.contains(&u32::from(catalog)){continue}
            let Some((material,q))=quote(o.model,catalog)else{continue};
            if material+q.labor>initial{continue}
            if act(97,catalog.into()){
                assert!(act(50,0));
                let id=(0..st(406)).find(|&i|de_f_status(408,i)==u32::from(catalog)&&de_f_status(409,i)==o.model as u32).map(|i|de_f_status(407,i)).expect("delivered opening part");
                assert!(act(98,id));assert!(act(50,0));
                assert_eq!(st(18),initial-material-q.labor);
                assert!((0..st(411)).any(|i|de_f_status(412,i)==u32::from(catalog)));
                part=catalog.into();break
            }
        }
    }
    (initial-st(18),service,part)
}
fn run(o:StarterOffer,seed:u32,d:u32,a:u32,meta:bool,policy:u32,opening_mode:u32){
    let prepared=policy!=0;let wear_policy=std::env::var_os("BALANCE_WEAR").is_some();let pit_policy=std::env::var_os("BALANCE_PIT").is_some();
    let fleet_first=policy==22;let prize_target=policy==18;let torque_aware=matches!(policy,16|17|18|19|20|21|22);let guided_jobs=matches!(policy,15|16|18);let budget_aware=matches!(policy,13|15|16|18);let emergency_fast=matches!(policy,21|22);let value_fast=matches!(policy,20|21|22);let responsible_fast=matches!(policy,19|20|21|22);let competent_fast=matches!(policy,14|17|19|20|21|22);let rushed=matches!(policy,9|14|17|19|20|21|22);let staged=matches!(policy,11|12|13|15|16|18)||(current_policy()&&rushed);let adaptive=policy==10;
    let cautious=matches!(policy,1|4|5|6|7|8|10|11|12|13|15|16|18);let reserve_first=policy>=4;
    let preventive=matches!(policy,7|8|10|11|12|13|15|16|18);let fleet_policy=matches!(policy,5|8|11|12|13|15|16|18)||(current_policy()&&rushed);
    let race_cap=if adaptive||staged{600}else if policy>=5{300}else{180};
    let random=policy==2;
    let mut rng=seed^0x992381;
    assert_eq!(de_f_configure_starter_economy(seed,d,a,2,o.model as u32,currency() as u32),1);
    assert_eq!(de_f_reward_model(3),1);assert_eq!(de_f_launch_model(3),1);
    let prior=if meta{std::env::var("BALANCE_PRIOR_META").ok().map(|v|v.split(',').map(|x|x.trim().parse::<u32>().expect("earned meta state")).collect::<Vec<_>>())}else{None};
    if let Some(p)=prior {assert_eq!(p.len(),6);assert_eq!(de_f_progression_start(1,p[0],p[1]),1);assert_eq!(de_f_driver_start(p[2],p[3],p[4],p[5]),1);}
    else{assert_eq!(de_f_progression_start(meta as u32,0,0),1);}
    if o.model==ModelId::CivicLegacy {assert!(act(45,0));assert!(act(77,0));}
    if staged||currency()==EconomyVersion::DollarV1{assert!(act(102,0));if current_policy(){assert!(act(104,0));}}
    let initial_et=st(37);let initial_cash=st(18);LEDGER.with(|cell|cell.set([0;7]));
    let (opening_spent,opening_service,opening_part)=opening(o,opening_mode);
    let opening_et=st(37);let opening_ticks=st(19);
    let mut races=0;let mut jobs=0;let mut purchases=u32::from(opening_part!=0);let mut tries=0;let mut last_attempt=0;let mut wins=0;
    let mut result="censored";let mut last_tier=0;let mut services=u32::from(opening_service!=0);let mut perk_buys=0;
    let mut last_node=0;let mut last_reward=0;let mut last_tree_rank=0;
    let mut before_et=0;let mut before_health=String::new();let mut damages=String::new();
    let mut last_race_kind=0;let mut last_et=0.;let mut last_rival=0.;let mut last_foul=0.;
    let mut model:ModelId;
    let mut ordinary_passes=0u32;let mut attempt_ordinary=0u32;let mut attempt_model=0u32;let mut lateral_buys=0u32;let mut saving_days=0u32;let mut jobs_at_last_race=0u32;let mut fleet_buys=0u32;let mut prize_claims=0u32;let mut acquisition_races=[0u32;3];let mut acquisition_ticks=[0u32;3];let mut last_recovery_race=u32::MAX;
    let fleet_goal=ModelId::SequentialCoupe;
    macro_rules! race {($kind:expr,$node:expr,$reward:expr)=>{{
        last_race_kind=$kind;last_node=$node;last_reward=$reward;last_tree_rank=st(44);
        before_et=st(37);
        let lane=if $kind==1 {let stage=st(5);(0..4).find(|&i|de_f_status(64,stage*4+i)==$node).map_or(0,|i|de_f_status(139,stage*4+i))}else{0};
        let trace_torque=if std::env::var_os("BALANCE_TRACE").is_some(){(de_f_vehicle_stat(0,28),de_f_vehicle_stat(0,29))}else{(0.,0.)};
        before_health=(0..drag_engine::platform_upgrade::TARGETS).map(|t|health(model,t).to_string()).collect::<Vec<_>>().join("/");
        races+=1;if $kind==1||$kind==3{ordinary_passes+=1;}saving_days=0;jobs_at_last_race=jobs;let balance=st(18);pass(seed,races,a,model);ledger(balance,st(18),0);wins+=u32::from(matches!(st(8),1|4));
        last_et=de_f_slip(8,0);last_rival=de_f_frame(14);last_foul=de_f_frame(13);
        damages=[34,35,79,83,84,85,86,87,88,89,90,91,62,63,66].into_iter().map(|k|format!("{:.1}",de_f_frame(k))).collect::<Vec<_>>().join("/");
        if std::env::var_os("BALANCE_TRACE").is_some(){eprintln!("m={} seed={} race={} tree={} rank={} type={} node={} ref={} total={:.3} rival={:.3} foul={} cash={} lane={} torque={:.1} clutch_rated={:.1} health={} damage={}",model as u32,seed,races,last_tree_rank,st(35),last_race_kind,last_node,before_et,last_et,last_rival,last_foul,st(18),lane,trace_torque.0,trace_torque.1,before_health,damages);}
    }}}
    let pick=|r:&mut u32,n:usize|{*r=r.wrapping_mul(1664525).wrapping_add(1013904223);(*r as usize)%n};
    for _ in 0..if adaptive||staged{8000}else if policy>=5{4000}else{2500}{
        model=ModelId::from_id(st(400) as u16).expect("active model");
        if st(0)==6 {result="won";break}
        if st(0)==5 {result="lost";break}
        if races>=race_cap {break}
        if st(23)>0 {
            let ids=(0..st(23)).map(|i|de_f_status(24,i)).collect::<Vec<_>>();
            let id=if random{ids[pick(&mut rng,ids.len())]}else if prepared{*ids.iter().min_by_key(|&&id|{
                if id==18&&st(69)==0&&(0..drag_engine::platform_upgrade::TARGETS).any(|t|health(model,t)<65){return 0}
                let historical=std::env::var_os("BALANCE_HISTORICAL_CARD_SCORE").is_some();
                let et=de_f_vehicle_stat(id,if historical&&model==ModelId::CivicLegacy{3}else{45});
                if et<0.{return u32::MAX}
                if wear_policy{
                    let wear=[13,14,10,9,20].into_iter().zip([0.055,0.025,0.045,0.035,0.020]).map(|(k,w)|de_f_vehicle_stat(id,k).max(0.)*w).sum::<f32>();
                    let insurance=if id==18&&st(69)==0&&st(35)>=4{if rushed{0.12}else{0.30}}else{0.};
                    return ((et+wear*if rushed{0.65}else{1.30}-insurance)*1000.).max(0.)as u32
                }
                (et*1000.)as u32
            }).unwrap()}else{ids[0]};
            assert!(act(8,id));continue
        }
        if matches!(st(0),2|7){
            if st(69)>0&&health(model,3)<70{act(19,0);}
            if pit_policy&&model!=ModelId::CivicLegacy&&st(43)>0{
                let id=st(440);let spare_health=(0..st(406)).find(|&i|de_f_status(407,i)==id).map_or(0,|i|de_f_status(414,i));
                let tires=health(model,3);let fluids=health(model,4);
                let threshold=if rushed{75}else{90};
                if id!=0&&spare_health>tires+4&&tires<threshold&&(tires<=fluids||fluids>=threshold||de_f_status(21,4)==0){
                    if act(30,id){services+=1;if std::env::var_os("BALANCE_TRACE").is_some(){eprintln!("NAMED_PIT_TIRE seed={seed} race={races} model={} id={id}",model as u32);}continue}
                }
                if fluids<threshold&&de_f_status(21,4)>0&&act(15,4){services+=1;if std::env::var_os("BALANCE_TRACE").is_some(){eprintln!("NAMED_PIT_FLUID seed={seed} race={races} model={}",model as u32);}continue}
            }
            if !act(3,0){result="blocked_heat";break}
            if st(1)>0{race!(2,0,0);}
            continue
        }
        if st(0)==3{if !act(37,0){result="blocked_tie";break}continue}
        if st(0)==4{if !act(16,0){result="blocked_tree";break}continue}
        if st(0)!=0 {result="unexpected_state";break}
        if prepared{
            if st(410)>0{if !act(50,0){result="blocked_order";break}continue}
            if st(69)>0&&(0..drag_engine::platform_upgrade::TARGETS).any(|t|health(model,t)<55){if act(19,0){continue}}
            let mut saving_for_upgrade=false;
            if fleet_first&&current_policy()&&st(430)<4{
                let class=st(430);
                if let Some(prize)=ModelId::ALL.into_iter().find(|m|m.factory_class()>class&&de_f_status(427,*m as u32)!=0&&de_f_status(426,*m as u32)!=0){
                    if act(103,prize as u32){let id=de_f_status(403,st(402)-1);assert!(act(95,id));prize_claims+=1;let i=(st(430)-2)as usize;acquisition_races[i]=races;acquisition_ticks[i]=st(19);continue}
                }
                let mut options=ModelId::ALL.into_iter().filter(|m|m.factory_class()==class+1&&de_f_status(426,*m as u32)!=0).collect::<Vec<_>>();
                options.sort_by(|&m,&n|value_score(n).total_cmp(&value_score(m)));
                saving_for_upgrade=!options.is_empty();
                if let Some(m)=options.into_iter().find(|m|st(18)>=price(*m)+budget(24)){
                    if act(94,m as u32){let id=de_f_status(403,st(402)-1);assert!(act(95,id));fleet_buys+=1;let i=(st(430)-2)as usize;acquisition_races[i]=races;acquisition_ticks[i]=st(19);continue}
                }
            }
            let mut serviced=false;
            // Use the already-installed programmable controller's actual
            // paid drag preset, not a synthesized shift/torque buff.
            if torque_aware&&st(433)==2&&st(434)!=2&&st(18)>=st(435)+budget(12)&&act(105,2){services+=1;continue}
            // An available job is a real time-for-money tradeoff. Do not
            // synthesize credit, reset its availability or bypass workshop.
            if (!race_first()||jobs-jobs_at_last_race<2)&&policy>=5&&!rushed&&(!current_policy()||st(18)<budget(45))&&st(70)>0&&act(20,0){jobs+=1;continue}
            // A player may devote days to real jobs instead of being
            // forced to race a financially stranded, but operable, car.
            // Four days is this profile's preference, not a game limit.
            let torque_priority=if torque_aware&&model!=ModelId::CivicLegacy&&matches!(model.model().gearbox,drag_engine::driveline::GearboxFamily::Manual|drag_engine::driveline::GearboxFamily::Sequential){
                let torque=de_f_vehicle_stat(0,28);
                let clutch=de_f_vehicle_stat(0,29);
                torque>0.&&clutch>0.&&torque>0.84*clutch
            }else{false};
            let installed=(0..st(411)).map(|j|de_f_status(412,j)).collect::<Vec<_>>();
            let next_clutch=if torque_priority&&!installed.contains(&308){Some(if installed.contains(&307){308}else{307})}else{None};
            let cash_goal=if torque_aware {
                let clutch_goal=next_clutch.and_then(|id|quote(model,id)).map_or(0,|(price,q)|price+q.labor+budget(30));
                let class=st(430);
                let fleet_goal=if class<4{ModelId::ALL.into_iter().filter(|m|m.factory_class()==class+1&&de_f_status(426,*m as u32)!=0).map(|m|price(m)+budget(55)).min().unwrap_or(0)}else{0};
                budget(90).max(clutch_goal).max(fleet_goal)
            }else{budget(90)};
            if guided_jobs&&(!race_first()||jobs-jobs_at_last_race<2)&&st(18)<cash_goal&&saving_days<if race_first(){1}else if torque_aware{12}else{4} {
                if st(70)>0&&act(20,0){jobs+=1;continue}
                if act(11,0){saving_days+=1;continue}
            }
            // A torque-optimized driver buys a stronger model-sized clutch
            // before replacing a merely worn stock part or adding boost.
            if let Some(id)=next_clutch {
                if let Some((price,q))=quote(model,id) {
                    // A visibly collapsing current ET and a known affordable
                    // stronger clutch warrant a brief urgent work stop,
                    // not an intentional lower-rank farming strategy.
                    let emergency=emergency_fast&&st(37)>st(36).saturating_add(1200);
                    let needed=price+q.labor+if emergency{0}else{budget(12)};
                    if emergency&&st(18)<needed&&saving_days<2{
                        if st(70)>0&&act(20,0){jobs+=1;continue}
                        if act(11,0){saving_days+=1;continue}
                    }
                    if st(18)>=needed {
                        if let Some(spare)=(0..st(406)).find(|&i|de_f_status(408,i)==u32::from(id)&&de_f_status(409,i)==model as u32).map(|i|de_f_status(407,i)){
                           if act(98,spare){purchases+=1;continue}
                        }else if act(97,u32::from(id)){continue}
                    }
                }
            }
            let mut reserve=if reserve_first{
                if model==ModelId::CivicLegacy{(0..5).filter(|&t|health(model,t)<80).map(|t|de_f_status(22,t)+de_f_status(193,t)).max().unwrap_or(budget(24))}
                else{(0..5).filter(|&t|health(model,t)<80).map(|t|de_f_status(418,t)+de_f_status(419,t)).max().unwrap_or(budget(24))}
            }else{budget(24)};
            let health_key=if model==ModelId::CivicLegacy{20}else{417};
            let mut targets=(0..if model==ModelId::CivicLegacy{5}else{drag_engine::platform_upgrade::TARGETS}).collect::<Vec<_>>();
            if cautious{targets.sort_by_key(|&t|de_f_status(health_key,t).saturating_sub(if t==2{15}else{0}));}
            for target in targets{
                let h=de_f_status(health_key,target);
                let limit=if responsible_fast{match target{0|2=>72,1|3|4=>60,5..=18=>35,_=>45}}else if (budget_aware&&st(430)<4)||competent_fast{match target{0|2=>55,1|3|4=>45,5..=18=>30,_=>40}}else if current_policy()&&!rushed{match target{0|2=>80,1|3|4=>70,5..=18=>45,_=>60}}
                else if adaptive {
                    match target{0|2=>62,1|3|4=>50,5..=18=>32,_=>40}
                }else if rushed{match target{0|2=>48,1|3|4=>40,_=>25}}else if preventive {
                    match target{0|2=>75,1|3|4=>65,5..=18=>40,_=>50}
                }else if cautious{if target==2{55}else{40}}else if random{30}else{40};
                let limit=if fleet_first&&saving_for_upgrade&&st(27)!=0&&st(37)<=st(36).saturating_add(800){limit.min(if target<=4{45}else{30})}else{limit};
                // Budget-aware preparation normally waits to 45–55% on
                // class 1–3 cars. If the published rival pace is now close,
                // preventive care is a rational choice before risking the run.
                // Optional experiment only; exact quoted repairs still apply.
                let limit=if !rushed&&race_first()&&std::env::var_os("BALANCE_RISK_SERVICE").is_some(){
                    let t=drag_engine::campaign::wheel_tier(st(44).clamp(1,7));
                    let target_et=(t.tree_et-8.*t.step)*drag_engine::campaign::roster_tree_time_multiplier(true,d,st(44).clamp(1,7),current_policy())*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
                    if st(37)==0||st(37)as f32/1000.+0.75>=target_et{
                        limit.max(match target{0|2=>86,1|3|4=>80,_=>limit})
                    }else{limit}
                }else{limit};
                if h>limit{continue}
                if model==ModelId::CivicLegacy{
                    if policy>=5&&target==2 {
                        let current=st(85);
                        let desired=if current<2{2}else if current<5&&st(137)>=4{5}else{current};
                        if desired!=current {
                            let quote=de_f_status(96,desired)+de_f_status(193,100+desired);
                            if st(18)>=quote+budget(24) && act(24,desired) {
                                for _ in 0..3 {
                                    if let Some(id)=(0..st(80)).find(|&i|de_f_status(82,i)==desired&&de_f_status(83,i)==100).map(|i|de_f_status(81,i)){
                                        assert!(act(41,id));assert!(act(50,0));purchases+=1;serviced=true;break
                                    }
                                    assert!(act(11,0));
                                }
                                assert!(serviced);break
                            }
                        }
                    }
                    if de_f_status(21,target)>0&&act(43,target){assert!(act(50,0));services+=1;serviced=true;break}
                    if de_f_status(29,target)>0&&act(11,0){serviced=true;break}
                    if st(18)>=de_f_status(22,target)+de_f_status(193,target)&&act(6,target){serviced=true;break}
                }else{
                    let diy=st(197)>=de_f_status(422,target);
                    let cost=de_f_status(418,target)+if diy{0}else{de_f_status(419,target)};
                    // If a clutch already needs service, compare an actual
                    // affordable Sport replacement before spending on stock.
                    if reserve_first&&target==2&&matches!(model,ModelId::RearAutomatic|ModelId::DualClutchHatch|ModelId::CvtCompact){
                        let installed=(0..st(411)).map(|i|de_f_status(412,i)).collect::<Vec<_>>();
                        let want=match model{ModelId::RearAutomatic=>[160,161],ModelId::DualClutchHatch=>[164,165],_=>[167,168]};
                        let candidate=if installed.contains(&want[1]){None}else if installed.contains(&want[0]){Some(want[1])}else{Some(want[0])};
                        if let Some(id)=candidate{
                            if let Some((price,q))=quote(model,id as u16){
                                if st(18)>=price+q.labor+budget(24){
                                    if let Some(spare)=(0..st(406)).find(|&i|de_f_status(408,i)==id&&de_f_status(409,i)==model as u32).map(|i|de_f_status(407,i)){
                                        if act(98,spare){purchases+=1;serviced=true;break}
                                    }else if act(97,id){serviced=true;break}
                                }
                            }
                        }
                    }
                    if cautious&&target==2&&matches!(model,ModelId::RearCoupe|ModelId::AllWheelSport){
                        let ids=(0..st(411)).map(|i|de_f_status(412,i)).collect::<Vec<_>>();
                        if !ids.contains(&307)&&!ids.contains(&308){
                            if let Some((price,q))=quote(model,307){
                                if st(18)>=price+q.labor+budget(12) {
                                    if let Some(id)=(0..st(406)).find(|&i|de_f_status(408,i)==307&&de_f_status(409,i)==model as u32).map(|i|de_f_status(407,i)){
                                        if act(98,id){purchases+=1;serviced=true;break}
                                    }else if act(97,307){serviced=true;break}
                                }
                            }
                        }
                    }
                    if st(18)>=cost&&act(if diy{101}else{100},target){services+=1;serviced=true;break}
                }
            }
            if serviced{continue}
            if pit_policy&&current_policy()&&model!=ModelId::CivicLegacy&&st(430)>=3&&st(35)>=5{
                let tire=(0..st(411)).map(|i|de_f_status(412,i)).find(|id|drag_engine::platform_upgrade::Upgrade::from_id(*id as u16).is_some_and(|p|p.target==3));
                if let Some(tire)=tire{
                    let held=(0..st(406)).any(|i|de_f_status(409,i)==model as u32&&de_f_status(408,i)==tire&&de_f_status(414,i)>=85);
                    if !held{
                        if let Some((price,q))=quote(model,tire as u16){
                            if st(18)>=price+q.labor+if rushed{budget(55)}else{budget(35)}&&act(97,tire){continue}
                        }
                    }
                }
                if de_f_status(21,4)==0&&de_f_status(29,4)==0&&st(18)>=de_f_status(22,4)+st(439)+if rushed{budget(55)}else{budget(35)}{
                    if act(6,4){if !rushed{act(11,0);act(11,0);}continue}
                }
            }
            if staged {
                let class=st(430);
                let want=class+1;
                if !rushed&&race_first()&&std::env::var_os("BALANCE_LATERAL_UPGRADE").is_some()&&class>=4&&st(429)>=4&&lateral_buys==0{
                    let measured=st(37)as f32/1000.;
                    let final_target=drag_engine::campaign::WHEEL_FINAL_ET*drag_engine::campaign::roster_final_time_multiplier(true,d,current_policy())*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
                    if measured>0.&&measured+0.55>=final_target {
                        if let Some(next)=ModelId::ALL.into_iter().filter(|&m|{
                            m!=model&&m.factory_class()==4&&de_f_status(426,m as u32)!=0
                                &&healthy_pace(m)+0.35<measured&&healthy_pace(m)+0.35<healthy_pace(model)
                                &&careful_candidate(m,d,meta,rushed)&&st(18)>=price(m)+reserve.max(budget(65))
                        }).max_by(|&a,&b|value_score(a).total_cmp(&value_score(b))){
                            if act(94,next as u32){
                                let id=de_f_status(403,st(402)-1);assert!(act(95,id));fleet_buys+=1;lateral_buys+=1;
                                if std::env::var_os("BALANCE_TRACE").is_some(){eprintln!("LATERAL_BUY seed={seed} race={races} old={} new={} cash={} measured={measured:.3}",model as u32,next as u32,st(18));}
                                continue
                            }
                        }
                    }
                }
                if prize_target{
                    if let Some(m)=ModelId::ALL.into_iter().find(|&m|(!std::env::var_os("BALANCE_KEEP_CLASS3").is_some()||m.factory_class()<=3)&&de_f_status(427,m as u32)!=0&&de_f_status(426,m as u32)!=0&&careful_candidate(m,d,meta,rushed)){
                        let cash=st(18);
                        if act(103,m as u32){
                            let id=de_f_status(403,st(402)-1);prize_claims+=1;
                            if m.factory_class()>=class{assert!(act(95,id));}
                            if std::env::var_os("BALANCE_TRACE").is_some(){eprintln!("PRIZE_CLAIM seed={} race={} difficulty={} meta={} model={} class={} active_now={} cash_before={} cash_after={}",seed,races,d,meta,m as u32,m.factory_class(),st(400),cash,st(18));}
                            if st(430)>class{let i=(st(430)-2)as usize;acquisition_races[i]=races;acquisition_ticks[i]=st(19);}
                            continue
                        }
                    }
                }
                if matches!(policy,12|13|14|15|16|17|18|19|20|21|22) {
                    let prize=ModelId::ALL.into_iter().find(|&m|m.factory_class()>class&&(!std::env::var_os("BALANCE_KEEP_CLASS3").is_some()||m.factory_class()<=3)&&de_f_status(427,m as u32)!=0&&de_f_status(426,m as u32)!=0&&careful_candidate(m,d,meta,rushed));
                    if let Some(m)=prize{if act(103,m as u32){let id=de_f_status(403,st(402)-1);assert!(act(95,id));prize_claims+=1;let i=(st(430)-2)as usize;acquisition_races[i]=races;acquisition_ticks[i]=st(19);continue}}
                }
                let mut options=ModelId::ALL.into_iter().filter(|m|m.factory_class()==want&&de_f_status(426,*m as u32)!=0).collect::<Vec<_>>();
                if want==3{
                    if let Some(id)=std::env::var("BALANCE_CLASS3_PREFERENCE").ok().and_then(|x|x.parse::<u16>().ok()){
                        options.retain(|m|*m as u16==id);
                    }
                }
                if want==4{
                    if std::env::var_os("BALANCE_KEEP_CLASS3").is_some(){options.clear();}
                    if let Some(id)=std::env::var("BALANCE_CLASS4_PREFERENCE").ok().and_then(|x|x.parse::<u16>().ok()){
                        options.retain(|m|*m as u16==id);
                    }
                }
                // Matched seeds intentionally choose different platforms,
                // not one omniscient best-car policy.
                if !options.is_empty(){
                    let index=(seed as usize+o.model as usize)%options.len();
                    options.rotate_left(index);
                    let next=options[0];
                    let next=if current_policy(){
                        // A prepared player can save for better advertised
                        // pace; the rushed player chooses affordable value.
                        let affordable=options.iter().copied().filter(|m|st(18)>=price(*m)+reserve.max(budget(45)));
                        let best=options.iter().copied().max_by(|a,b|value_score(*a).total_cmp(&value_score(*b))).unwrap();
                        if race_first()||rushed&&!value_fast{affordable.max_by(|a,b|value_score(*a).total_cmp(&value_score(*b))).unwrap_or(best)}else{best}
                    }else{next};
                    let price=price(next);
                    let await_prize=!race_first()&&matches!(policy,12|13|15|16|18)&&class==1&&st(46)&2==0&&st(35)<=2;
                    // A stronger car is not automatically a viable bracket
                    // entry. Preserve sufficient reserve for actual repairs.
                    if !await_prize&&(class<3||st(37)>12450)&&st(18)>=price+reserve.max(budget(45))&&careful_candidate(next,d,meta,rushed)&&act(94,next as u32){
                        let id=de_f_status(403,st(402)-1);assert!(act(95,id));fleet_buys+=1;let i=(st(430)-2)as usize;acquisition_races[i]=races;acquisition_ticks[i]=st(19);continue
                    }
                    if !await_prize&&(class<3||st(37)>12450){
                        // If the next route is unsafe now, preserve the
                        // service reserve but don't hoard a whole car price
                        // at the expense of legal upgrades and repairs.
                        let urgent=careful_purchase()&&!rushed&&std::env::var_os("BALANCE_CAREFUL_RESERVE").is_some()
                            && (st(37)==0||st(37)as f32/1000.+0.65>=route_pace(d,st(44),meta));
                        if !urgent{reserve=reserve.max(price+budget(35));}
                    }
                }
            }else if fleet_policy&&fleet_buys==0&&st(46)!=0{
                // Buy one factory-track platform only if the shared wallet
                // can cover its list price plus a service reserve. Reassess
                // the live reference ET after the actual purchase/switch.
                let price=price(fleet_goal);
                if st(18)>=price+reserve.max(budget(65))&&act(94,fleet_goal as u32){
                    let id=de_f_status(403,st(402)-1);
                    assert_eq!(de_f_status(404,st(402)-1),fleet_goal as u32);
                    assert!(act(95,id));fleet_buys+=1;continue
                }
                reserve=reserve.max(price+budget(35));
            }
            // A medal is a real acquisition gate, and championships require
            // the car's exact healthy rank. Enter a viable missing edition
            // before optional performance upgrades move it into a harder
            // class. Second place qualifies; a first-place prize is optional.
            // Only consider observable pace, actual tech/health and legal
            // session actions. No modifications to racing or rewards.
            if !rushed&&race_first()&&std::env::var_os("BALANCE_MEDAL_FIRST").is_some(){
                let tier=st(35).clamp(1,7);
                let et=st(37)as f32/1000.;
                let class=st(430);
                let missing=st(46)&(1<<(tier-1))==0;
                let needed=match class{1=>st(46)==0,2=>tier>=3&&st(46)&0b1111100==0,3=>tier>=5&&st(46)&0b1110000==0,_=>tier==7};
                let scale=drag_engine::campaign::rival_time_multiplier(true,d,tier);
                let meta_scale=if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
                let mut times=drag_engine::campaign::wheel_tier(tier).opponents.map(|x|x*scale*meta_scale);
                if let Some(prize)=drag_engine::campaign::prize_hard_opponent(tier,d){times[2]=prize*meta_scale;}
                let qualify=et>0.&&times[1..].iter().filter(|&&op|et+0.20<op).count()>=2;
                let healthy=(0..5).all(|t|health(model,t)>=if t==0||t==2{75}else{65});
                let fuel=if model==ModelId::CivicLegacy{st(277)}else{st(405)};
                if missing&&needed&&qualify&&healthy&&fuel>=5000&&de_f_status(280,tier)==0
                    &&(tier!=last_tier||races>=last_attempt+6)&&act(2,tier){
                    tries+=1;last_attempt=races;last_tier=tier;continue
                }
            }
            // The Civic has an actual, documented rank-unlocked preparation
            // menu and separately fitted clutch. Include these legal choices.
            if policy>=5&&model==ModelId::CivicLegacy {
                if st(137)>=3&&(st(35)<st(137)||preventive){
                    let desired=if preventive{(st(144)+1).max(3).min(st(137))}else{(st(35)+1).max(3).min(st(137))};
                    let price=de_f_status(145,desired);
                    if desired>st(144)&&price>0&&st(18)>=price+reserve&&act(35,desired){purchases+=1;continue}
                }
            }
            if st(69)>0&&health(model,3)<75{act(19,0);}
            if model==ModelId::CivicLegacy {
                if preventive {
                    // Pay real inspection time before relying on hidden legacy part condition.
                    for i in 0..10{act(31,i);}
                    let mut worn=(0..39).map(|f|(de_f_status(106,f),de_f_status(105,f))).filter(|&(h,id)|h<=55&&id!=0).collect::<Vec<_>>();
                    worn.sort_unstable();
                    if worn.into_iter().any(|(_,id)|legacy_running_purchase(id,0,true)){services+=1;continue}
                }
                if st(131)<40&&st(18)>=st(132)&&act(32,0){services+=1;continue}
                // Inspect and replace worn brakes. The baseline must not
                // merely stop at a serviceable non-core component.
                if races%4==0||st(27)==0||st(126)&3!=0 {
                    act(31,0);
                    let brake_health=de_f_status(106,1);
                    if brake_health<=if cautious{45}else{25} {
                        let selected=de_f_status(105,1);
                        if legacy_running_purchase(selected,0,true){services+=1;continue}
                    }
                }
                let safety=de_f_status(280,st(35));
                let mut choices=Vec::new();
                for (mask,id) in [(1,188),(2,190),(4,192),(8,185),(16,196)]{if safety&mask!=0{choices.push(id);}}
                if choices.is_empty(){
                    if preventive{choices.extend([181,20,22,14,17,38,33,29,2,194]);}
                    else{choices.extend([181,2,20,22,6,29,33,38]);}
                }
                if random&&!choices.is_empty(){let k=pick(&mut rng,choices.len());choices.rotate_left(k);}
                if choices.into_iter().any(|id|legacy_running_purchase(id,reserve,false)){purchases+=1;continue}
            }else{
                let installed=(0..st(411)).map(|j|de_f_status(412,j)).collect::<Vec<_>>();
                let mut choices=Vec::new();
                let rank=st(35);let safety=de_f_status(280,rank);
                for (mask,id) in [(1,188),(2,190),(4,192),(8,185),(16,196)]{if safety&mask!=0{choices.push(id);}}
                let safety_pending=!choices.is_empty();
                if !safety_pending{
                if current_policy(){choices=compatible_choices(model,&installed,rushed,rank);}else{
                match model{
                    ModelId::RearAutomatic=>if reserve_first&&!installed.contains(&158)&&!installed.contains(&157){choices.extend([157,160])}else{choices.extend([158,161])},
                    ModelId::DualClutchHatch=>choices.push(if reserve_first&&!installed.contains(&164)&&!installed.contains(&165){164}else{165}),
                    ModelId::CvtCompact=>choices.push(if reserve_first&&!installed.contains(&167)&&!installed.contains(&168){167}else{168}),
                    _=>choices.push(307)
                }
                choices.extend([310,361,364,367,370,358]);
                choices.extend([304,362,365,368,371,359]);
                if st(137)>=3{choices.extend([305,311,338,341]);}
                if preventive||rushed{
                    match model{
                        ModelId::RearAutomatic=>choices.extend([158,161,162]),
                        ModelId::DualClutchHatch=>choices.extend([165,162]),
                        ModelId::CvtCompact=>choices.extend([168,162]),
                        _=>choices.push(308)
                    }
                    choices.extend([305,311,338,341,362,365,368,371,359,373,376,379,374,377,380]);
                }
                if matches!(model,ModelId::RearCoupe|ModelId::RearAutomatic|ModelId::AllWheelSport){choices.push(178);}
                if model==ModelId::AllWheelSport{choices.extend([174,175,344,347]);}
                if random&&!choices.is_empty(){let k=pick(&mut rng,choices.len());choices.rotate_left(k);}
                } }
                let installed_at_least=|id:u16|installed.contains(&u32::from(id))||(current_policy()&&[(156,158),(159,161),(163,165),(166,168),(172,175),(176,179)].into_iter().any(|(lo,hi)|(lo..=hi).contains(&id)&&installed.iter().any(|&v|v>=u32::from(id)&&v<=u32::from(hi))))||(id>=300&&installed.iter().any(|&v|v>=300&&(v-300)/3==u32::from(id-300)/3&&v>=u32::from(id)));
                if let Some((candidate,price,q))=choices.into_iter().filter(|&id|!installed_at_least(id)).filter_map(|id|quote(model,id).map(|(x,q)|(id,x,q))).find(|(_,p,q)|st(18)>=p+q.labor+reserve){
                    if let Some(id)=(0..st(406)).find(|&i|de_f_status(408,i)==u32::from(candidate)&&de_f_status(409,i)==model as u32).map(|i|de_f_status(407,i)){
                        if act(98,id){purchases+=1;continue}
                    }else if act(97,u32::from(candidate)){continue}
                    let _=(price,q);
                }
            }
            if (!race_first()||jobs-jobs_at_last_race<2)&&st(70)>0&&st(18)<if reserve_first{reserve+budget(24)}else{budget(38)}&&act(20,0){jobs+=1;continue}
            if st(159)>0{
                let order=if random{[1,2,3,4,5,0]}else{[0,5,4,3,2,1]};
                if order.into_iter().any(|i|act(38,i)){perk_buys+=1;}
            }
        }
        let fuel=if model==ModelId::CivicLegacy{st(277)}else{st(405)};
        if fuel<5000 {
            if model==ModelId::CivicLegacy{act(78,0);}else{act(96,0);}
        }
        if st(27)==0 {
            if (policy==8||staged)&&last_recovery_race!=races{
                let active=st(401);
                let alternatives=(0..st(402)).map(|i|de_f_status(403,i)).filter(|&id|id!=active).collect::<Vec<_>>();
                for id in alternatives{
                    if act(95,id)&&st(27)!=0{break}
                }
                last_recovery_race=races;
                if st(27)!=0{continue}
                if st(401)!=active{assert!(act(95,active));}
            }
            if prepared&&st(70)>0&&act(20,0){jobs+=1;continue}result="immobilized";break
        }
        // The rushed profile enters as soon as the rank allows. Preparation
        // takes at least four ordinary passes, then uses the same eligibility.
        let margin=if adaptive{0.20}else if staged{0.55}else if preventive{0.85}else{0.45};
        let final_et=drag_engine::campaign::WHEEL_FINAL_ET*drag_engine::campaign::roster_final_time_multiplier(true,d,current_policy())*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
        if st(428)!=0&&st(46)&64!=0&&(policy<5||rushed||(0..5).all(|t|health(model,t)>=if adaptive{48}else{65}))
            &&(!preventive||(st(37)>0&&st(37)as f32/1000.+margin<final_et))&&act(36,0){continue}
        let tier=st(35).clamp(1,7);
        // A prepared driver need not enter a three-heat event with a
        // nearly worn-out clutch, even if the car meets the entry rank.
        let champ_health=!cautious||(0..5).all(|t|health(model,t)>=if budget_aware&&st(430)<4{if t==2{60}else{55}}else if current_policy(){if t==2{85}else{75}}else if t==2{65}else{45});
        let champ_pace=if reserve_first&&!rushed{
            let pace=drag_engine::campaign::wheel_tier(tier);
            let scale=drag_engine::campaign::rival_time_multiplier(true,d,tier)*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
            let et=st(37)as f32/1000.;
            let qualify=et>0.&&pace.opponents[1..].iter().filter(|&&op|et+(if adaptive{0.20}else if staged{0.45}else if preventive{0.70}else{0.35})<op*scale).count()>=2;
            if prize_target{
                if let Some(hard)=drag_engine::campaign::prize_hard_opponent(tier,d){
                    // Aim for first, rather than enter just because rank
                    // is eligible to finish second. Actual difficulty/skill
                    // and heat results remain in control.
                    qualify&&et+0.20<hard*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.}
                }else{qualify}
            }else{qualify}
        }else{true};
        let champ_ready=champ_health&&champ_pace;
        // A "two races since last attempt" threshold is already satisfied
        // by an edition's own three heats. For a fast driver who just lost,
        // retrying unchanged pace indefinitely is not competent progression.
        let retry_ready=if rushed&&std::env::var_os("BALANCE_RETRY_PACE").is_some()&&tier==last_tier&&attempt_model==model as u32{
            let scale=drag_engine::campaign::rival_time_multiplier(true,d,tier)*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
            let mut opponents=drag_engine::campaign::wheel_tier(tier).opponents.map(|t|t*scale);
            if let Some(target)=drag_engine::campaign::prize_hard_opponent(tier,d){opponents[2]=target*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};}
            let et=st(37)as f32/1000.;
            ordinary_passes>attempt_ordinary&&et>0.&&opponents[1..].iter().filter(|&&op|et<op).count()>=2
        }else{true};
        if champ_ready&&retry_ready&&(tier!=last_tier||races>=last_attempt+if cautious{6}else{2}){
            if act(2,tier){tries+=1;last_attempt=races;last_tier=tier;attempt_ordinary=ordinary_passes;attempt_model=model as u32;continue}
        }
        // Use the current reference ET and the published rival pace to
        // choose a maximum rank for the *next* tree. Never rewrite this tree.
        if cautious{
            let high=st(137).clamp(1,7);let mut et=st(37)as f32/1000.;
            if careful_purchase()&&st(430)<4 {
                // Only use public showroom price, pace and eligibility.
                // Lower the next tree ceiling if needed to buy and
                // prepare the next class without entering a mismatch.
                let class=st(430);
                let affordable=ModelId::ALL.into_iter().filter(|m|m.factory_class()==class+1&&de_f_status(426,*m as u32)!=0&&(de_f_status(427,*m as u32)!=0||st(18)>=price(*m)+budget(45)));
                if let Some(next)=affordable.max_by(|a,b|value_score(*a).total_cmp(&value_score(*b))){
                    if class<3||et>12.45 {et=et.max(healthy_pace(next)+0.1);}
                }
            }
            let safe=(1..=high).rev().find(|&r|{
                let t=drag_engine::campaign::wheel_tier(r);
                let scale=drag_engine::campaign::roster_tree_time_multiplier(true,d,r,current_policy())*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
                et>0.&&et+margin<(t.tree_et-8.*t.step)*scale
            }).unwrap_or(1);
            // Lower-rank farming remains available; the budget-aware driver keeps
            // a safe E ceiling while awaiting an affordable purchase.
            let selected=if !race_first()&&budget_aware&&st(430)<4&&st(46)!=0{safe.min(2)}else{safe};
            act(33,if selected==high{0}else{selected});
        }else if responsible_fast{
            // Advance at the highest rank the car itself has earned;
            // never intentionally farm below it, even if an earlier car
            // unlocked a higher tree. Enter every available championship.
            let high=st(137).clamp(1,7);let mut current=st(35).clamp(1,high);
            if std::env::var_os("BALANCE_PRACTICAL_RANK").is_some(){
                let measured=st(37)as f32/1000.;
                let practical=if measured>0.{1+drag_engine::campaign::WHEEL_THRESHOLDS.iter().filter(|&&threshold|measured<=threshold).count()as u32}else{1};
                current=current.min(practical);
            }
            act(33,if current==high{0}else{current});
        }else{act(33,0);}
        let options=(0..st(2)).map(|i|(de_f_status(3,i),de_f_status(4,i))).collect::<Vec<_>>();
        if let Some(&(node,reward))=if random&&!options.is_empty(){options.get(pick(&mut rng,options.len()))}else if cautious||competent_fast{
            let stage=st(5);let et=st(37);
            options.iter().min_by_key(|&&(id,reward)|{
                if reward==4{return (0,0,0)}
                let idx=(0..4).find(|&i|de_f_status(64,stage*4+i)==id).unwrap_or(0);
                let target=de_f_status(140,stage*4+idx);
                let risky=et==0||target<et.saturating_add((margin*1000.)as u32);
                (1+u32::from(risky),if risky{u32::MAX-target}else{if fleet_policy&&(if staged{st(430)<3||fleet_first&&st(430)<4&&ModelId::ALL.into_iter().any(|m|m.factory_class()==st(430)+1&&de_f_status(426,m as u32)!=0)}else{fleet_buys==0})&&st(46)!=0{match reward{1=>0,2=>1,_=>2}}else{match reward{2=>0,1=>1,_=>2}}},u32::MAX-target)
            })
        }else{options.first()}{
            if reward==4{if act(34,node){continue}}
            else if act(1,node){race!(1,node,reward);continue}
        }
        if st(6)>0{let rival=st(47);if act(1,rival){race!(3,rival,0);continue}}
        if act(16,0){continue}
        if st(70)>0&&act(20,0){jobs+=1;continue}
        result="blocked_route";break
    }
    if meta&&std::env::var_os("BALANCE_META_STATE").is_some(){eprintln!("META_STATE model={} seed={} difficulty={} policy={} outcome={} earned={}, {},{},{},{},{}",o.model as u32,seed,d,policy,result,st(159),st(165),de_f_driver_xp(0),de_f_driver_xp(1),de_f_driver_xp(2),de_f_driver_xp(3));}
    let [earned,spent,part_spend,service_spend,fuel_spend,vehicle_spend,job_earned]=LEDGER.with(|cell|cell.get());
    assert_eq!(u64::from(initial_cash)+earned,u64::from(st(18))+spent,"cash ledger");
    println!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",o.model as u32,seed,d,a,meta,policy,result,initial_et,initial_cash,races,wins,tries,jobs,purchases,st(18),st(19),st(46),st(35),services,perk_buys,last_race_kind,last_node,last_reward,last_tree_rank,last_et,last_rival,last_foul,before_et,before_health,damages,opening_mode,opening_spent,opening_service,opening_part,opening_et,opening_ticks,earned,spent,part_spend,service_spend,fuel_spend,vehicle_spend,job_earned,st(400),fleet_buys,prize_claims,st(430),acquisition_races[0],acquisition_races[1],acquisition_races[2],acquisition_ticks[0],acquisition_ticks[1],acquisition_ticks[2]);
}
fn main(){
    assert!(currency()==EconomyVersion::LegacyCredits||current_policy(),"DollarV1 requires the current career acquisition policy");
    assert!(!race_first()||current_policy(),"Race-first witness requires current acquisition");
    assert!(!careful_purchase()||race_first(),"Careful purchase needs race-first policy");
    println!("model,seed,difficulty,assists,meta,policy,outcome,start_et_ms,start_cash,races,race_wins,champ_attempts,jobs,part_fits,final_cash,elapsed_ticks,medals,final_rank,services,perk_buys,last_race_kind,last_node,last_reward,last_tree_rank,last_total_et,last_rival_et,last_foul,last_ref_et_ms,prepass_health_0_to_26,damage_gear_diff_shafts_prop_rear_rearshafts_center_converter_auto_dct0_dct1_cvt_block_rods_crank,opening_mode,opening_spent,opening_service_plus_one,opening_part,opening_et_ms,opening_ticks,cash_earned,cash_spent,parts_spent,service_spent,fuel_spent,vehicles_spent,jobs_earned,final_model,fleet_buys,prize_claims,highest_vehicle_class,class2_race,class3_race,class4_race,class2_ticks,class3_ticks,class4_ticks");
    if currency()==EconomyVersion::DollarV1{eprintln!("Cash units: DollarV1 (whole dollars)");}
    let n=std::env::args().nth(1).and_then(|s|s.parse::<u32>().ok()).unwrap_or(1);
    let model=std::env::args().nth(2).and_then(|s|s.parse::<u32>().ok()).unwrap_or(0);
    let difficulty=std::env::args().nth(3).and_then(|s|s.parse::<u32>().ok());
    let policy=std::env::args().nth(4).and_then(|s|s.parse::<u32>().ok());
    let opening_mode=std::env::args().nth(5).and_then(|s|s.parse::<u32>().ok());
    let extra=std::env::var_os("BALANCE_OPENINGS").is_some();
    let first_seed=std::env::var("BALANCE_FIRST_SEED").ok().and_then(|v|v.parse().ok()).unwrap_or(450);
    let pairs=if current_policy(){(first_seed..first_seed+n).flat_map(|seed|drag_engine::vehicle_platform::starter_offers(seed).into_iter().map(move|o|(o,seed))).collect::<Vec<_>>()}
        else{STARTERS.into_iter().flat_map(|o|(first_seed..first_seed+n).map(move|seed|(o,seed))).collect()};
    for (o,seed) in pairs.into_iter().filter(|(o,_)|model==0||o.model as u32==model){for d in 0..=2{if difficulty.is_some_and(|v|v!=d){continue}for a in [3]{for meta in [false,true]{if !meta&&std::env::var_os("BALANCE_META_ONLY").is_some(){continue}for p in [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22]{if policy.map_or(p<4,|v|v==p){
        let modes=if extra&&matches!(p,1|4|5|6|7|8|9|10|11|12){&[0,1,2][..]}else{&[0][..]};
        if let Some(m)=opening_mode {run(o,seed,d,a,meta,p,m)}else{for &m in modes{run(o,seed,d,a,meta,p,m)}}
    }}}}}}
}
