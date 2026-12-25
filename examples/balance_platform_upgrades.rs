//! Full-career platform comparison. Actual paid orders, fits, service,
//! natural cards, ranking and races. Analysis caps are not game losses.
use drag_engine::{session::*,vehicle_platform::{STARTERS,StarterOffer,ModelId},platform_workshop::SpecialistWorkshop};
fn st(k:u32)->u32{de_f_status(k,0)}
fn act(k:u32,i:u32)->bool{de_f_action(k,i)!=0}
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
fn run(o:StarterOffer,seed:u32,d:u32,a:u32,meta:bool,prepared:bool){
    assert_eq!(de_f_configure_starter_route(seed,d,a,2,o.model as u32),1);
    assert_eq!(de_f_reward_model(3),1);assert_eq!(de_f_launch_model(3),1);
    assert_eq!(de_f_progression_start(meta as u32,0,0),1);
    let initial_et=st(37);let initial_cash=st(18);
    let mut races=0;let mut jobs=0;let mut purchases=0;let mut tries=0;let mut last_attempt=0;let mut wins=0;
    let mut result="censored";let mut last_tier=0;let mut services=0;
    for _ in 0..2500{
        if st(0)==6 {result="won";break}
        if st(0)==5 {result="lost";break}
        if races>=180 {break}
        if st(23)>0 {
            let ids=(0..st(23)).map(|i|de_f_status(24,i)).collect::<Vec<_>>();
            let id=if prepared{*ids.iter().max_by_key(|&&id|if id==18&&st(69)==0{1000}else{de_f_vehicle_stat(id,0).max(0.)as u32}).unwrap()}else{ids[0]};
            assert!(act(8,id));continue
        }
        if matches!(st(0),2|7){
            if st(69)>0&&de_f_status(20,3)<70{act(19,0);}
            if !act(3,0){result="blocked_heat";break}
            if st(1)>0{races+=1;pass(seed,races,a,o.model);wins+=u32::from(matches!(st(8),1|4));}
            continue
        }
        if st(0)==3{if !act(37,0){result="blocked_tie";break}continue}
        if st(0)==4{if !act(16,0){result="blocked_tree";break}continue}
        if st(0)!=0 {result="unexpected_state";break}
        if prepared{
            let mut serviced=false;
            for target in 0..if o.model==ModelId::CivicLegacy{5}else{24}{
                let h=de_f_status(if o.model==ModelId::CivicLegacy{20}else{417},target);
                if h>45{continue}
                if o.model==ModelId::CivicLegacy{
                    if de_f_status(21,target)>0&&act(7,target){services+=1;serviced=true;break}
                    if de_f_status(29,target)>0&&act(11,0){serviced=true;break}
                    if st(18)>=de_f_status(22,target)&&act(6,target){serviced=true;break}
                }else{
                    let cost=de_f_status(418,target)+de_f_status(419,target);
                    if st(18)>=cost&&act(100,target){services+=1;serviced=true;break}
                }
            }
            if serviced{continue}
            if st(69)>0&&de_f_status(20,3)<75{act(19,0);}
            if st(410)>0{if !act(50,0){result="blocked_order";break}continue}
            if o.model!=ModelId::CivicLegacy {
                let installed=(0..st(411)).map(|j|de_f_status(412,j)).collect::<Vec<_>>();
                let mut choices=vec![310,361,364,367,370];
                match o.model{ModelId::RearAutomatic=>choices.extend([158,161]),ModelId::DualClutchHatch=>choices.push(165),ModelId::CvtCompact=>choices.push(168),_=>choices.push(307)}
                choices.extend([304,356,362,365,368,371,359]);
                if st(137)>=4{choices.extend([188,190,192]);}if st(137)>=5{choices.push(185);}if st(137)>=6{choices.push(196);}
                if st(137)>=3{choices.extend([305,311,338,341]);}
                let installed_at_least=|id:u16|installed.contains(&u32::from(id))||(id>=300&&installed.iter().any(|&v|v>=300&&(v-300)/3==u32::from(id-300)/3&&v>=u32::from(id)));
                if let Some((candidate,price,q))=choices.into_iter().filter(|&id|!installed_at_least(id)).filter_map(|id|SpecialistWorkshop::quote(o.model,id).map(|(x,q)|(id,x,q))).find(|(_,p,q)|st(18)>=p+q.labor+24){
                    if let Some(id)=(0..st(406)).find(|&i|de_f_status(408,i)==u32::from(candidate)&&de_f_status(409,i)==o.model as u32).map(|i|de_f_status(407,i)){
                        if act(98,id){purchases+=1;continue}
                    }else if act(97,u32::from(candidate)){continue}
                    let _=(price,q);
                }
            }
            if st(70)>0&&st(18)<38&&act(20,0){jobs+=1;continue}
            if st(159)>0{act(38,1);}
        }
        if st(405)>0&&st(405)<5000{act(96,0);}
        if st(27)==0 {if prepared&&st(70)>0&&act(20,0){jobs+=1;continue}result="immobilized";break}
        // The rushed profile enters as soon as the rank allows. Preparation
        // takes at least four ordinary passes, then uses the same eligibility.
        if st(46)&64!=0&&act(36,0){continue}
        let tier=st(137).min(7);
        if tier!=last_tier||races>=last_attempt+if prepared{6}else{2}{
            if act(2,tier){tries+=1;last_attempt=races;last_tier=tier;continue}
        }
        if prepared&&tier>1&&st(35)<tier{act(33,tier-1);}else{act(33,0);}
        let options=(0..st(2)).map(|i|(de_f_status(3,i),de_f_status(4,i))).collect::<Vec<_>>();
        if let Some(&(node,reward))=if prepared{options.iter().min_by_key(|(_,r)|match r{4=>0,2=>1,1=>2,_=>3})}else{options.first()}{
            if reward==4{if act(34,node){continue}}
            else if act(1,node){races+=1;pass(seed,races,a,o.model);wins+=u32::from(matches!(st(8),1|4));continue}
        }
        if st(6)>0&&act(1,st(47)){races+=1;pass(seed,races,a,o.model);wins+=u32::from(matches!(st(8),1|4));continue}
        if act(16,0){continue}
        if st(70)>0&&act(20,0){jobs+=1;continue}
        result="blocked_route";break
    }
    println!("{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",o.model as u32,seed,d,a,meta,prepared,result,initial_et,initial_cash,races,wins,tries,jobs,purchases,st(18),st(19),st(46),st(35),services);
}
fn main(){
    println!("model,seed,difficulty,assists,meta,prepared,outcome,start_et_ms,start_cash,races,race_wins,champ_attempts,jobs,part_fits,final_cash,elapsed_ticks,medals,final_rank,services");
    let n=std::env::args().nth(1).and_then(|s|s.parse::<u32>().ok()).unwrap_or(1);
    for o in STARTERS.into_iter().skip(1){for seed in 450..450+n{for d in 0..=2{for a in [3]{for meta in [false,true]{for prepared in [false,true]{run(o,seed,d,a,meta,prepared)}}}}}}
}
