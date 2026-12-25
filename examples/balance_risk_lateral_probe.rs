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
//! 13 adaptive budget/condition (real showroom affordable choice), 14 same
//! with earned prize preference. These two require BALANCE_CURRENT=1.
//! Rank ledger stderr for policies 13/14 records by (before-action rank,
//! active vehicle class): gross earned, spent, service spend, direct service
//! clock ticks, parts spend, all workshop/order wait ticks, and race passes.
//! Service-related pending job time may be included in all-workshop waits.
//! Args: seed count, model ID (0 all new starters), optional difficulty,
//! optional policy, optional opening decision (0 reserve, 1 service, 2 part).
//! Set BALANCE_OPENINGS=1 to include both extra opening choices with policy 1.
//! BALANCE_CURRENT=1 uses the actual seed-specific used starter market and
//! action 104, with model-aware acquisition/upgrade decisions. Without it
//! the exact historical benchmark (including policies 11/12) is unchanged.
//! No injected parts, credits, progression or outcomes.
use drag_engine::{session::*,vehicle_platform::{STARTERS,StarterOffer,ModelId},platform_workshop::SpecialistWorkshop};
fn current_policy()->bool{std::env::var_os("BALANCE_CURRENT").is_some()}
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
        let score= -et-x.base_price as f32*0.0025;
        cache.borrow_mut().insert(m,score);score
    })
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
            match op{24|28|35|41|42|97|98|99=>a[2]+=n,6|39|43|32|100|101=>a[3]+=n,78|96=>a[4]+=n,94=>a[5]+=n,_=>{}}
        }
        cell.set(a);
    });
}
thread_local!{static RANK_LEDGER:std::cell::RefCell<std::collections::BTreeMap<(u32,u32),[u64;7]>>=Default::default();}
fn rank_ledger(rank:u32,class:u32,before:u32,after:u32,op:u32,ticks:u32){
    RANK_LEDGER.with(|c|{let mut c=c.borrow_mut();let a=c.entry((rank,class)).or_default();
        a[0]+=u64::from(after.saturating_sub(before));a[1]+=u64::from(before.saturating_sub(after));
        if matches!(op,6|39|43|32|100|101){a[2]+=u64::from(before.saturating_sub(after));a[3]+=u64::from(ticks);}
        if matches!(op,24|28|35|41|42|97|98|99){a[4]+=u64::from(before.saturating_sub(after));}
        if op==50{a[5]+=u64::from(ticks);}
        if op==0{a[6]+=1;}
    });
}
fn act(k:u32,i:u32)->bool{let before=st(18);let rank=st(35);let class=st(429);let time=st(19);let ok=de_f_action(k,i)!=0;ledger(before,st(18),k);rank_ledger(rank,class,before,st(18),k,st(19)-time);ok}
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
            let Some((material,q))=SpecialistWorkshop::quote(o.model,catalog)else{continue};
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
    let prepared=policy!=0;let risk_aware=matches!(policy,15|16);let adaptive_economy=matches!(policy,13|14|15|16);assert!(!adaptive_economy||current_policy(),"adaptive probe requires BALANCE_CURRENT=1");
    let rushed=policy==9;let staged=matches!(policy,11|12|13|14|15|16)||(current_policy()&&policy==9);let adaptive=policy==10;
    let cautious=matches!(policy,1|4|5|6|7|8|10|11|12|13|14|15|16);let reserve_first=policy>=4;
    let preventive=matches!(policy,7|8|10|11|12);let fleet_policy=matches!(policy,5|8|11|12|13|14|15|16)||(current_policy()&&policy==9);
    let race_cap=if adaptive||staged{600}else if policy>=5{300}else{180};
    let random=policy==2;
    let mut rng=seed^0x992381;
    assert_eq!(de_f_configure_starter_route(seed,d,a,2,o.model as u32),1);
    assert_eq!(de_f_reward_model(3),1);assert_eq!(de_f_launch_model(3),1);
    assert_eq!(de_f_progression_start(meta as u32,0,0),1);
    if o.model==ModelId::CivicLegacy {assert!(act(45,0));assert!(act(77,0));}
    if staged{assert!(act(102,0));if current_policy(){assert!(act(104,0));}}
    let initial_et=st(37);let initial_cash=st(18);LEDGER.with(|cell|cell.set([0;7]));RANK_LEDGER.with(|c|c.borrow_mut().clear());
    let (opening_spent,opening_service,opening_part)=opening(o,opening_mode);
    let opening_et=st(37);let opening_ticks=st(19);
    let mut races=0;let mut jobs=0;let mut purchases=u32::from(opening_part!=0);let mut tries=0;let mut last_attempt=0;let mut wins=0;
    let mut result="censored";let mut last_tier=0;let mut services=u32::from(opening_service!=0);let mut perk_buys=0;
    let mut last_node=0;let mut last_reward=0;let mut last_tree_rank=0;
    let mut before_et=0;let mut before_health=String::new();let mut damages=String::new();
    let mut last_race_kind=0;let mut last_et=0.;let mut last_rival=0.;let mut last_foul=0.;
    let mut model:ModelId;
    let mut fleet_buys=0u32;let mut prize_claims=0u32;let mut acquisition_races=[0u32;3];let mut acquisition_ticks=[0u32;3];let mut last_recovery_race=u32::MAX;
    let fleet_goal=ModelId::SequentialCoupe;
    let mut history=std::collections::HashMap::<u32,[f32;5]>::new();
    let mut last_wear=std::collections::HashMap::<u32,[f32;5]>::new();
    let mut lateral_buys=0;let mut focus_checks=0;let mut last_focus_race=u32::MAX;let mut fleet_checks=0;let mut fleet_switches=0;let mut risk_repairs=0;let mut reinforcement_fits=0;let mut marginal_starts=0;
    let mut last_fleet_check=u32::MAX;let mut repair_race=u32::MAX;let mut risk_repairs_this_race=0;
    let fit_specialist=|candidate:u16,model:ModelId,reserve:u32|->bool{
        let Some((price,q))=SpecialistWorkshop::quote(model,candidate)else{return false};
        if st(18)<price+q.labor+reserve{return false}
        if let Some(id)=(0..st(406)).find(|&i|de_f_status(408,i)==u32::from(candidate)&&de_f_status(409,i)==model as u32).map(|i|de_f_status(407,i)){
            if act(98,id){assert!(act(50,0));return true}
        }else if act(97,u32::from(candidate)){
            assert!(act(50,0));let id=(0..st(406)).find(|&i|de_f_status(408,i)==u32::from(candidate)&&de_f_status(409,i)==model as u32).map(|i|de_f_status(407,i)).expect("delivered compatible reinforcement");
            assert!(act(98,id));assert!(act(50,0));return true
        }
        false
    };
    let pace_guard=|target:f32|st(37)>0&&st(37)as f32/1000.+0.65<target;

    macro_rules! race {($kind:expr,$node:expr,$reward:expr)=>{{
        last_race_kind=$kind;last_node=$node;last_reward=$reward;last_tree_rank=st(44);
        let car_id=st(401);let health_before=[0,1,2,3,4].map(|t|health(model,t)as f32);
        before_et=st(37);
        before_health=(0..drag_engine::platform_upgrade::TARGETS).map(|t|health(model,t).to_string()).collect::<Vec<_>>().join("/");
        races+=1;let balance=st(18);let rank=st(35);let class=st(429);let time=st(19);pass(seed,races,a,model);ledger(balance,st(18),0);rank_ledger(rank,class,balance,st(18),0,st(19)-time);wins+=u32::from(matches!(st(8),1|4));
        last_et=de_f_slip(8,0);last_rival=de_f_frame(14);last_foul=de_f_frame(13);
        let after=[0,1,2,3,4].map(|t|health(model,t)as f32);
        let observed=std::array::from_fn(|i|(health_before[i]-after[i]).max(0.));
        last_wear.insert(car_id,observed);
        history.entry(car_id).and_modify(|h|for i in 0..5{h[i]=0.5*h[i]+0.5*observed[i]}).or_insert(observed);
        damages=[34,35,79,83,84,85,86,87,88,89,90,91,62,63,66].into_iter().map(|k|format!("{:.1}",de_f_frame(k))).collect::<Vec<_>>().join("/");
        if std::env::var_os("BALANCE_TRACE").is_some(){eprintln!("m={} seed={} race={} tree={} rank={} type={} node={} ref={} total={:.3} rival={:.3} foul={} cash={} health={} damage={}",model as u32,seed,races,last_tree_rank,st(35),last_race_kind,last_node,before_et,last_et,last_rival,last_foul,st(18),before_health,damages);}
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
                let et=de_f_vehicle_stat(id,3);if et>0.{(et*1000.)as u32}else{u32::MAX}
            }).unwrap()}else{ids[0]};
            assert!(act(8,id));continue
        }
        if matches!(st(0),2|7){
            if st(69)>0&&(health(model,3)<70||(risk_aware&&(0..5).any(|t|health(model,t)<55))){act(19,0);}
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
            let observed=history.get(&st(401)).copied().unwrap_or([0.;5]);
            let recent=last_wear.get(&st(401)).copied().unwrap_or([0.;5]);
            if risk_aware&&model!=ModelId::CivicLegacy&&observed[2].max(recent[2])>=7. {
                use drag_engine::driveline::GearboxFamily::*;
                let grade_ids=match model.model().gearbox{Manual|Sequential=>[307,308],ConverterAutomatic=>[160,161],DualClutch=>[164,165],Cvt=>[167,168]};
                let installed=(0..st(411)).map(|i|de_f_status(412,i)).collect::<Vec<_>>();
                let choice=if installed.contains(&u32::from(grade_ids[1])){None}else if installed.contains(&u32::from(grade_ids[0])){Some(grade_ids[1])}else if observed[2]>=10. {Some(grade_ids[1])}else{Some(grade_ids[0])};
                if let Some(id)=choice{if fit_specialist(id,model,24){purchases+=1;reinforcement_fits+=1;history.remove(&st(401));last_wear.remove(&st(401));continue}}
            }
            let mut serviced=false;
            // An available job is a real time-for-money tradeoff. Do not
            // synthesize credit, reset its availability or bypass workshop.
            if policy>=5&&!rushed&&(!current_policy()||st(18)<45||(adaptive_economy&&st(430)<3))&&st(70)>0&&act(20,0){jobs+=1;continue}
            let mut reserve=if reserve_first{
                if model==ModelId::CivicLegacy{(0..5).filter(|&t|health(model,t)<80).map(|t|de_f_status(22,t)+de_f_status(193,t)).max().unwrap_or(24)}
                else{(0..5).filter(|&t|health(model,t)<80).map(|t|de_f_status(418,t)+de_f_status(419,t)).max().unwrap_or(24)}
            }else{24};
            let health_key=if model==ModelId::CivicLegacy{20}else{417};
            let mut targets=(0..if model==ModelId::CivicLegacy{5}else{drag_engine::platform_upgrade::TARGETS}).collect::<Vec<_>>();
            if cautious{targets.sort_by_key(|&t|de_f_status(health_key,t).saturating_sub(if t==2{15}else{0}));}
            for target in targets{
                let h=de_f_status(health_key,target);
                let tier=st(35).clamp(1,7);
                let event_margin=drag_engine::campaign::rival_time_multiplier(true,d,tier)*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
                let near_edition=st(46)&(1<<(tier-1))==0&&drag_engine::campaign::wheel_tier(tier).opponents[1..].iter().filter(|&&et|st(36)as f32/1000.+0.35<et*event_margin).count()>=2;
                let limit=if adaptive_economy{if near_edition{let baseline=match target{0|2=>70,1|3|4=>55,_=>35};
                    if risk_aware&&target<5{baseline.max((30.+3.*observed[target as usize].max(recent[target as usize])).ceil().min(95.)as u32)}else{baseline}
                }else{match target{0|2=>48,1|3|4=>32,_=>25}}}
                else if current_policy()&&!rushed{match target{0|2=>80,1|3|4=>70,5..=18=>45,_=>60}}
                else if adaptive {
                    match target{0|2=>62,1|3|4=>50,5..=18=>32,_=>40}
                }else if rushed{match target{0|2=>48,1|3|4=>40,_=>25}}else if preventive {
                    match target{0|2=>75,1|3|4=>65,5..=18=>40,_=>50}
                }else if cautious{if target==2{55}else{40}}else if random{30}else{40};
                if h>limit{continue}
                if model==ModelId::CivicLegacy{
                    if policy>=5&&target==2 {
                        let current=st(85);
                        let desired=if current<2{2}else if current<5&&st(137)>=4{5}else{current};
                        if desired!=current {
                            let quote=de_f_status(96,desired)+de_f_status(193,100+desired);
                            if st(18)>=quote+24 && act(24,desired) {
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
                            if let Some((price,q))=SpecialistWorkshop::quote(model,id as u16){
                                if st(18)>=price+q.labor+24{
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
                            if let Some((price,q))=SpecialistWorkshop::quote(model,307){
                                if st(18)>=price+q.labor+12 {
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
            if risk_aware&&st(430)>=3&&last_focus_race!=races {
                // Once a higher platform is owned, don't spend forever on an
                // old recovery car if a healthier, faster class3/4 car is
                // already in the fleet. Inspect actual live rank and ET.
                last_focus_race=races;focus_checks+=1;
                let original=st(401);let original_rank=st(35);let original_et=st(37);
                let mut best=(original,original_rank,original_et);
                let ids=(0..st(402)).map(|i|de_f_status(403,i)).filter(|&id|id!=original).collect::<Vec<_>>();
                for id in ids {
                    if !act(95,id)||st(429)<3||st(27)==0||st(37)==0{continue}
                    if st(35)>best.1&&st(37)<best.2.saturating_add(100) || (st(35)>=best.1&&st(37)+200<best.2){best=(id,st(35),st(37));}
                }
                if st(401)!=best.0{assert!(act(95,best.0));}
                if best.0!=original{fleet_switches+=1;continue}
            }
            if risk_aware&&st(430)==4&&st(429)>=3&&st(35)<7&&st(36)>12450&&st(18)>120 {
                // Class4 isn't a one-car terminal bucket. If the present
                // upgraded car is still short of S, a player can buy another
                // compatible class4 platform. Compare published factory
                // showroom performance and price, never predicted future RNG.
                // A fixed margin excludes cosmetic/no-benefit duplicate cars.
                let owned=(0..st(402)).map(|i|de_f_status(404,i)).collect::<Vec<_>>();
                let current_best=owned.iter().filter_map(|&n|ModelId::from_id(n as u16)).filter(|m|m.factory_class()==4).map(value_score).fold(f32::NEG_INFINITY,f32::max);
                let next=ModelId::ALL.into_iter().filter(|m|m.factory_class()==4&&!owned.contains(&(*m as u32))&&de_f_status(426,*m as u32)!=0&&st(18)>=m.model().base_price+65&&value_score(*m)>current_best+0.20)
                    .max_by(|a,b|value_score(*a).total_cmp(&value_score(*b)));
                if let Some(next)=next{
                    if act(94,next as u32){let id=de_f_status(403,st(402)-1);assert!(act(95,id));fleet_buys+=1;lateral_buys+=1;continue}
                }
            }
            if staged {
                let class=st(430);
                let want=class+1;
                if matches!(policy,12|14|16) {
                    let prize=ModelId::ALL.into_iter().find(|&m|m.factory_class()>class&&de_f_status(427,m as u32)!=0&&de_f_status(426,m as u32)!=0);
                    if let Some(m)=prize{if act(103,m as u32){let id=de_f_status(403,st(402)-1);assert!(act(95,id));prize_claims+=1;let i=(st(430)-2)as usize;acquisition_races[i]=races;acquisition_ticks[i]=st(19);continue}}
                }
                let mut options=ModelId::ALL.into_iter().filter(|m|m.factory_class()==want&&de_f_status(426,*m as u32)!=0).collect::<Vec<_>>();
                // Matched seeds intentionally choose different platforms,
                // not one omniscient best-car policy.
                if !options.is_empty(){
                    let index=(seed as usize+o.model as usize)%options.len();
                    options.rotate_left(index);
                    let next=options[0];
                    let next=if current_policy(){
                        // A prepared player can save for better advertised
                        // pace; the rushed player chooses affordable value.
                        let affordable=options.iter().copied().filter(|m|st(18)>=m.model().base_price+reserve.max(45));
                        let best=options.iter().copied().max_by(|a,b|value_score(*a).total_cmp(&value_score(*b))).unwrap();
                        if rushed||adaptive_economy{affordable.max_by(|a,b|value_score(*a).total_cmp(&value_score(*b))).unwrap_or(best)}else{best}
                    }else{next};
                    let price=next.model().base_price;
                    let await_prize=matches!(policy,12|14|16)&&class==1&&st(46)&2==0&&st(35)<=2;
                    // A stronger car is not automatically a viable bracket
                    // entry. Preserve sufficient reserve for actual repairs.
                    if !await_prize&&(class<3||st(37)>12450)&&st(18)>=price+reserve.max(45)&&act(94,next as u32){
                        let id=de_f_status(403,st(402)-1);assert!(act(95,id));fleet_buys+=1;let i=(st(430)-2)as usize;acquisition_races[i]=races;acquisition_ticks[i]=st(19);continue
                    }
                    if !await_prize&&(class<3||st(37)>12450){reserve=reserve.max(price+35);}
                }
            }else if fleet_policy&&fleet_buys==0&&st(46)!=0{
                // Buy one factory-track platform only if the shared wallet
                // can cover its list price plus a service reserve. Reassess
                // the live reference ET after the actual purchase/switch.
                let price=fleet_goal.model().base_price;
                if st(18)>=price+reserve.max(65)&&act(94,fleet_goal as u32){
                    let id=de_f_status(403,st(402)-1);
                    assert_eq!(de_f_status(404,st(402)-1),fleet_goal as u32);
                    assert!(act(95,id));fleet_buys+=1;continue
                }
                reserve=reserve.max(price+35);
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
                if let Some((candidate,price,q))=choices.into_iter().filter(|&id|!installed_at_least(id)).filter_map(|id|SpecialistWorkshop::quote(model,id).map(|(x,q)|(id,x,q))).find(|(_,p,q)|st(18)>=p+q.labor+reserve){
                    if let Some(id)=(0..st(406)).find(|&i|de_f_status(408,i)==u32::from(candidate)&&de_f_status(409,i)==model as u32).map(|i|de_f_status(407,i)){
                        if act(98,id){purchases+=1;continue}
                    }else if act(97,u32::from(candidate)){continue}
                    let _=(price,q);
                }
            }
            if st(70)>0&&st(18)<if reserve_first{reserve+24}else{38}&&act(20,0){jobs+=1;continue}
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
        let final_et=drag_engine::campaign::WHEEL_FINAL_ET*drag_engine::campaign::final_time_multiplier(true,d)*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
        let final_heat_ready=!risk_aware||(0..5).all(|t|health(model,t)as f32 >= (30.+3.*history.get(&st(401)).copied().unwrap_or([0.;5])[t as usize]).min(95.));
        if final_heat_ready&&st(428)!=0&&st(46)&64!=0&&(policy<5||rushed||(0..5).all(|t|health(model,t)>=if adaptive{48}else{65}))
            &&(!preventive||(st(37)>0&&st(37)as f32/1000.+margin<final_et))&&act(36,0){continue}
        let tier=st(35).clamp(1,7);
        // A prepared driver need not enter a three-heat event with a
        // nearly worn-out clutch, even if the car meets the entry rank.
        let recent=history.get(&st(401)).copied().unwrap_or([0.;5]);
        let heat_ready=!risk_aware||(0..5).all(|t|health(model,t)as f32>= (30.+3.*recent[t as usize]).min(95.));
        let champ_health=heat_ready&&(!cautious||(0..5).all(|t|health(model,t)>=if adaptive_economy{if t==0||t==2{70}else{55}}else if current_policy(){if t==2{85}else{75}}else if t==2{65}else{45}));
        let champ_pace=if reserve_first&&!rushed{
            let pace=drag_engine::campaign::wheel_tier(tier);
            let scale=drag_engine::campaign::rival_time_multiplier(true,d,tier)*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
            let et=st(37)as f32/1000.;
            et>0.&&pace.opponents[1..].iter().filter(|&&op|et+(if adaptive{0.20}else if staged{0.45}else if preventive{0.70}else{0.35})<op*scale).count()>=2
        }else{true};
        let champ_ready=champ_health&&champ_pace;
        if champ_ready&&(tier!=last_tier||races>=last_attempt+if cautious{6}else{2}){
            if act(2,tier){tries+=1;last_attempt=races;last_tier=tier;continue}
        }
        // Use the current reference ET and the published rival pace to
        // choose a maximum rank for the *next* tree. Never rewrite this tree.
        if cautious{
            let high=st(137).clamp(1,7);let et=st(37)as f32/1000.;
            let safe=(1..=high).rev().find(|&r|{
                let t=drag_engine::campaign::wheel_tier(r);
                let scale=drag_engine::campaign::rival_time_multiplier(true,d,r)*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.};
                et>0.&&et+margin<(t.tree_et-8.*t.step)*scale
            }).unwrap_or(1);
            act(33,if safe==high{0}else{safe});
        }else{act(33,0);}
        let options=(0..st(2)).map(|i|(de_f_status(3,i),de_f_status(4,i))).collect::<Vec<_>>();
        if risk_aware {
            // Use only the posted next-node timing and observed current ET.
            // If no ordinary option remains, inspect actual rival pace.
            let stage=st(5);
            let target=options.iter().filter(|(_,reward)|*reward!=4).filter_map(|&(id,_)|(0..4).find(|&i|de_f_status(64,stage*4+i)==id).map(|i|de_f_status(140,stage*4+i)as f32/1000.)).fold(0.,f32::max);
            let target=if target>0.||!options.is_empty(){target}else if st(6)>0{let t=drag_engine::campaign::wheel_tier(st(44));(t.tree_et-8.*t.step)*drag_engine::campaign::rival_time_multiplier(true,d,st(44))*if meta{drag_engine::campaign::META_RIVAL_FACTOR}else{1.}}else{0.};
            if target>0.&&!options.iter().any(|(_,r)|*r==4)&&!pace_guard(target){
                if last_fleet_check!=races {
                    last_fleet_check=races;fleet_checks+=1;
                    let original=st(401);let mut best=original;let mut best_et=if st(37)>0{st(37)}else{u32::MAX};
                    let ids=(0..st(402)).map(|i|de_f_status(403,i)).filter(|&id|id!=original).collect::<Vec<_>>();
                    for id in ids{if act(95,id)&&st(27)!=0&&st(37)>0&&st(37)+100<best_et{best=id;best_et=st(37);}}
                    if st(401)!=best{assert!(act(95,best));}
                    if best!=original{fleet_switches+=1;continue}
                }
                if repair_race!=races{repair_race=races;risk_repairs_this_race=0;}
                if risk_repairs_this_race<3 {
                    if st(69)>0&&(0..5).any(|t|health(model,t)<85){if act(19,0){risk_repairs+=1;risk_repairs_this_race+=1;continue}}
                    let health_key=if model==ModelId::CivicLegacy{20}else{417};
                    let mut targets=(0..5).collect::<Vec<_>>();
                    targets.sort_by_key(|&t|de_f_status(health_key,t));
                    let mut repaired=false;
                    for t in targets {
                        if de_f_status(health_key,t)>=85{continue}
                        if model==ModelId::CivicLegacy {
                            if de_f_status(21,t)>0&&act(43,t){assert!(act(50,0));repaired=true;break}
                            if st(18)>=de_f_status(22,t)+de_f_status(193,t)&&act(6,t){
                                if de_f_status(29,t)>0{assert!(act(11,0));}
                                repaired=true;break
                            }
                        }else{
                            let diy=st(197)>=de_f_status(422,t);let cost=de_f_status(418,t)+if diy{0}else{de_f_status(419,t)};
                            if cost>0&&st(18)>=cost&&act(if diy{101}else{100},t){assert!(act(50,0));repaired=true;break}
                        }
                    }
                    if repaired{risk_repairs+=1;services+=1;risk_repairs_this_race+=1;continue}
                }
                if st(70)>0&&act(20,0){jobs+=1;continue}
                // No safe legal alternative found; accepting the remaining
                // race is a deliberate risk, not an invented success.
                marginal_starts+=1;
            }
        }
        if let Some(&(node,reward))=if random&&!options.is_empty(){options.get(pick(&mut rng,options.len()))}else if cautious{
            let stage=st(5);let et=st(37);
            options.iter().min_by_key(|&&(id,reward)|{
                if reward==4{return (0,0,0)}
                let idx=(0..4).find(|&i|de_f_status(64,stage*4+i)==id).unwrap_or(0);
                let target=de_f_status(140,stage*4+idx);
                let risky=et==0||target<et.saturating_add((margin*1000.)as u32);
                (1+u32::from(risky),if risky{u32::MAX-target}else{if fleet_policy&&(if staged{st(430)<3}else{fleet_buys==0})&&st(46)!=0{match reward{1=>0,2=>1,_=>2}}else{match reward{2=>0,1=>1,_=>2}}},u32::MAX-target)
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
    if risk_aware{eprintln!("risk decisions seed={seed} d={d} meta={meta} policy={policy} lateral_buys={lateral_buys} focus_checks={focus_checks} fleet_checks={fleet_checks} fleet_switches={fleet_switches} repairs={risk_repairs} reinforcements={reinforcement_fits} marginal_starts={marginal_starts}");}
    if adaptive_economy{eprintln!("rank-ledger model={} seed={seed} d={d} meta={meta} policy={policy} {:?}",o.model as u32,RANK_LEDGER.with(|c|c.borrow().clone()));}
    let [earned,spent,part_spend,service_spend,fuel_spend,vehicle_spend,job_earned]=LEDGER.with(|cell|cell.get());
    assert_eq!(u64::from(initial_cash)+earned,u64::from(st(18))+spent,"cash ledger");
    println!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",o.model as u32,seed,d,a,meta,policy,result,initial_et,initial_cash,races,wins,tries,jobs,purchases,st(18),st(19),st(46),st(35),services,perk_buys,last_race_kind,last_node,last_reward,last_tree_rank,last_et,last_rival,last_foul,before_et,before_health,damages,opening_mode,opening_spent,opening_service,opening_part,opening_et,opening_ticks,earned,spent,part_spend,service_spend,fuel_spend,vehicle_spend,job_earned,st(400),fleet_buys,prize_claims,st(430),acquisition_races[0],acquisition_races[1],acquisition_races[2],acquisition_ticks[0],acquisition_ticks[1],acquisition_ticks[2]);
}
fn main(){
    println!("model,seed,difficulty,assists,meta,policy,outcome,start_et_ms,start_cash,races,race_wins,champ_attempts,jobs,part_fits,final_cash,elapsed_ticks,medals,final_rank,services,perk_buys,last_race_kind,last_node,last_reward,last_tree_rank,last_total_et,last_rival_et,last_foul,last_ref_et_ms,prepass_health_0_to_26,damage_gear_diff_shafts_prop_rear_rearshafts_center_converter_auto_dct0_dct1_cvt_block_rods_crank,opening_mode,opening_spent,opening_service_plus_one,opening_part,opening_et_ms,opening_ticks,cash_earned,cash_spent,parts_spent,service_spent,fuel_spent,vehicles_spent,jobs_earned,final_model,fleet_buys,prize_claims,highest_vehicle_class,class2_race,class3_race,class4_race,class2_ticks,class3_ticks,class4_ticks");
    let n=std::env::args().nth(1).and_then(|s|s.parse::<u32>().ok()).unwrap_or(1);
    let model=std::env::args().nth(2).and_then(|s|s.parse::<u32>().ok()).unwrap_or(0);
    let difficulty=std::env::args().nth(3).and_then(|s|s.parse::<u32>().ok());
    let policy=std::env::args().nth(4).and_then(|s|s.parse::<u32>().ok());
    let opening_mode=std::env::args().nth(5).and_then(|s|s.parse::<u32>().ok());
    let extra=std::env::var_os("BALANCE_OPENINGS").is_some();
    let first_seed=std::env::var("BALANCE_FIRST_SEED").ok().and_then(|v|v.parse().ok()).unwrap_or(450);
    let pairs=if current_policy(){(first_seed..first_seed+n).flat_map(|seed|drag_engine::vehicle_platform::starter_offers(seed).into_iter().map(move|o|(o,seed))).collect::<Vec<_>>()}
        else{STARTERS.into_iter().flat_map(|o|(first_seed..first_seed+n).map(move|seed|(o,seed))).collect()};
    for (o,seed) in pairs.into_iter().filter(|(o,_)|model==0||o.model as u32==model){for d in 0..=2{if difficulty.is_some_and(|v|v!=d){continue}for a in [3]{for meta in [false,true]{for p in [0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16]{if policy.map_or(p<4,|v|v==p){
        let modes=if extra&&matches!(p,1|4|5|6|7|8|9|10|11|12){&[0,1,2][..]}else{&[0][..]};
        if let Some(m)=opening_mode {run(o,seed,d,a,meta,p,m)}else{for &m in modes{run(o,seed,d,a,meta,p,m)}}
    }}}}}}
}
