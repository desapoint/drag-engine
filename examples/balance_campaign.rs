// Headless balance probe: public gameplay API only, no seeded cash/medals,
// inventory injection, forced wins or alternate race solver.
use drag_engine::{session::*,campaign,card_rewards::base_id,f_garage::RunningPartKind};
thread_local!{
    static CAREER_ATTEMPT:std::cell::Cell<u32>=const{std::cell::Cell::new(1)};
    // Only the explicitly requested workshop matrix changes the rules.
    static WORKSHOP_MODE:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
    static ACTIVE_POLICY:std::cell::Cell<u32>=const{std::cell::Cell::new(0)};
}
fn shop_mode()->u32{WORKSHOP_MODE.with(|m|m.get())}
// No hidden game bonus: these are decision rules of the headless driver.
// Legacy and deliberately reckless profiles keep the original choice.
fn spare_floor(mode:u32,policy:u32,threshold:u32,min:u32)->u32{
    if mode>0&&policy!=22{threshold.max(min)}else{1}
}
fn service_spare_floor(threshold:u32,min:u32)->u32{
    spare_floor(shop_mode(),ACTIVE_POLICY.with(|p|p.get()),threshold,min)
}
fn picked_spare(health:u32,legacy_order:u32)->u32 {
    if shop_mode()>0&&ACTIVE_POLICY.with(|p|p.get())!=22{health}else{u32::MAX-legacy_order}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn competent_fitter_does_not_pay_to_install_a_nearly_dead_spare(){
        assert_eq!(spare_floor(1,14,30,40),40);
        assert_eq!(spare_floor(2,15,68,40),68);
        assert_eq!(spare_floor(0,14,30,40),1);
        assert_eq!(spare_floor(1,22,30,40),1);
    }
    #[test]fn stranded_diy_seed_can_sell_spares_and_work_for_recovery(){
        WORKSHOP_MODE.with(|m|m.set(2));
        let e=campaign_run(25111,0,3,14);
        assert!(e.m.resale_income>0&&e.m.job>0);
        assert!(e.m.races>33,"recoverable car was incorrectly abandoned");
        assert_eq!(u64::from(e.start_cash)+e.m.all_income,e.m.all_spend+u64::from(e.cash));
        WORKSHOP_MODE.with(|m|m.set(0));
    }
    #[test]fn workshop_regression_seed_17111_uses_paid_replacements(){
        WORKSHOP_MODE.with(|m|m.set(1));
        let e=campaign_run(17111,0,3,14);
        assert_eq!(e.result,"win");
        assert!(e.m.paid_fits>0&&e.m.labor_spend>0&&e.m.service_wait_ticks>0);
        assert_eq!(u64::from(e.start_cash)+e.m.all_income,e.m.all_spend+u64::from(e.cash));
        WORKSHOP_MODE.with(|m|m.set(0));
    }
}
fn fit_key(op:u32,arg:u32)->Option<u32>{
    match op{
        7 if arg<5=>Some(arg),
        23=>if arg==0{Some(2)}else{(0..st(80)).find(|&i|si(81,i)==arg).map(|i|100+si(82,i))},
        27=>if arg==0{Some(3)}else{(0..st(100)).find(|&i|si(101,i)==arg).map(|i|200+si(102,i))},
        _=>None
    }
}
fn purchase_quote(op:u32,arg:u32)->Option<(u32,u32)>{
    match op{
        6 if (arg&255)<5=>Some((arg&255,raw_si(if arg>=256{28}else{22},arg&255))),
        24=>Some((100+(arg&7),raw_si(if arg>=256{97}else{96},arg&7))),
        28=>Some((200+(arg&255),raw_si(if arg>=256{112}else{111},arg&255))),
        22=>Some((100+raw_si(76,arg),raw_si(78,arg))),
        26=>Some((200+raw_si(113,arg),raw_si(114,arg))),
        13 if (1..=5).contains(&raw_si(38,arg))=>Some((raw_si(38,arg)-1,raw_si(39,arg))),
        _=>None
    }
}
fn redundant_order(op:u32,arg:u32)->bool{
    if op==24{
        let kind=arg&7;
        (0..st(80)).any(|i|si(82,i)==kind&&si(83,i)>=80)||(0..st(86)).any(|i|si(87,i)==kind)
    }else if op==28{
        let kind=arg&255;
        (0..st(100)).any(|i|si(102,i)==kind&&si(103,i)>=80)||(0..st(107)).any(|i|si(108,i)==kind)
    }else{false}
}
fn family_for_kind(kind:u32)->Option<usize>{
    RunningPartKind::from_id(kind).map(|k|if k.chassis_part(){44+k.family()-45}else if k.halfshafts(){35}else if k.boost_control(){32+k.family()-35}else if k.service(){27+k.family()-30}else if k.airpath(){24+k.family()-27}else if k.intake_manifold(){23}else if k.ignition(){22}else if k.ecu(){21}else if k.internals(){match k.family(){19=>16,20=>17,21=>18,22=>19,_=>20}}else if k.axle_brake(){5}else if k.suspension(){14}else if k.rims(){15}else{[3,5,6,7,8,9,10,11,12,1,13][k.family()]})
}
fn part_family(op:u32,arg:u32)->Option<usize>{
    match op{
        6 if (arg&255)<5=>Some((arg&255)as usize),
        24|22=>Some(2),
        28=>family_for_kind(arg&255),
        26=>family_for_kind(si(113,arg)),
        13 if (1..=5).contains(&si(38,arg))=>Some((si(38,arg)-1)as usize),
        _=>None
    }
}
fn st(k:u32)->u32{de_f_status(k,0)}
fn raw_si(k:u32,i:u32)->u32{de_f_status(k,i)}
fn si(k:u32,i:u32)->u32{
    let part=raw_si(k,i);
    let mode=shop_mode();
    if mode==0{return part}
    // A strategy that keeps a reserve must reserve the entire displayed
    // installation quote, not merely the material price.
    let key=match k{
        22|28 if i<5=>Some(i),
        96|97=>Some(100+i),
        111|112=>Some(200+i),
        78|114|39=>{
            let listing=raw_si(38,i);let kind=raw_si(113,i);
            if kind>0{Some(200+kind)}
            else if listing==3{Some(100+raw_si(76,i))}
            else if (1..=5).contains(&listing){Some(listing-1)}
            else{None}
        },
        _=>None
    };
    if let Some(key)=key{
        if part>0&&raw_si(194,key)>0&&!(mode==2&&st(197)>=raw_si(196,key)){
            return part.saturating_add(raw_si(193,key))
        }
    }
    part
}
fn act(op:u32,arg:u32)->bool{de_f_action(op,arg)==1}
// Controlled route-economy cohorts: keep the adaptive preparation policy
// identical, changing only the decision under study (no future RNG access).
fn preparation(policy:u32)->u32{if policy==70{14}else if (24..=69).contains(&policy){23}else{policy}}
fn initial_xp(a:u32)->[u32;4]{
    let xp=std::env::var("BALANCE_DRIVER_XP").ok().and_then(|v|v.parse().ok()).unwrap_or(0);
    [if a&1==0{xp}else{0},if a&2==0{xp}else{0},if a&1!=0{xp}else{0},if a&2!=0{xp}else{0}]
}
fn init_with_progression(seed:u32,d:u32,a:u32,xp:[u32;4],meta:bool,points:u32,levels:u32){
    assert_eq!(de_f_configure_route(seed,d,a,2),1);assert_eq!(de_f_reward_model(3),1);assert_eq!(de_f_launch_model(3),1);
    assert_eq!(de_f_driver_start(xp[0],xp[1],xp[2],xp[3]),1);assert_eq!(de_f_progression_start(meta as u32,points,levels),1);
    if shop_mode()>0{assert!(act(45,0));if axle_grade().is_some(){assert!(act(51,0));}if std::env::var_os("BALANCE_INTERNALS").is_some_and(|v|v!="legacy"){assert!(act(53,0));}if std::env::var_os("BALANCE_CRANK").is_some(){assert!(act(54,0));}if std::env::var_os("BALANCE_VALVETRAIN").is_some(){assert!(act(57,0));}if std::env::var_os("BALANCE_ECU").is_some(){assert!(act(58,0));}if std::env::var_os("BALANCE_IGNITION").is_some(){assert!(act(63,0));}if std::env::var_os("BALANCE_INTAKE").is_some(){assert!(act(64,0));}if std::env::var_os("BALANCE_AIRPATH").is_some(){assert!(act(65,0));}if std::env::var_os("BALANCE_SERVICE").is_some(){assert!(act(66,0));}if std::env::var_os("BALANCE_BOOST_CONTROL").is_some(){assert!(act(67,0));}if std::env::var_os("BALANCE_SHAFTS").is_some()||std::env::var_os("BALANCE_DIFFERENTIAL").is_some(){assert!(act(70,0));}if std::env::var_os("BALANCE_DIFFERENTIAL").is_some(){assert!(act(71,0));}if std::env::var_os("BALANCE_SAFETY").is_some()||std::env::var_os("BALANCE_FITMENT").is_some(){assert!(act(77,0));}}
}
fn init(seed:u32,d:u32,a:u32){init_with_progression(seed,d,a,initial_xp(a),false,0,0)}
#[derive(Default)]
struct Pass{won:bool,et:f32,rival:f32,foul:u32,ticks:u32}
fn drive(seed:u32,assists:u32,pass:u32)->Pass{
    let mut green=0;
    let mut profile=std::env::var("BALANCE_DRIVER_PROFILE").unwrap_or("reference".into());
    // Optional disclosed player-learning scenario: only input timing changes.
    // Both modes receive the same human-skill schedule; no free in-game XP.
    if profile=="learning"{profile=CAREER_ATTEMPT.with(|a|match a.get(){1=>"novice",2|3=>"average",_=>"reference"}).into();}
    let variation=seed.wrapping_mul(31).wrapping_add(pass*17);
    let delay=match profile.as_str(){"average"=>28+variation%13,"novice"=>42+variation%31,_=>16+variation%9};
    de_f_tick(1,1.);let mut ticks=1;
    for _ in 0..12000{
        if st(1)==0{break;}
        let phase=de_f_frame(0) as u32;let gear=de_f_frame(9) as u32;
        let cmd=if phase==1&&gear==0&&de_f_frame(1)>0.&&assists&1==0{
            green+=1;if green>=delay{2}else{0}
        }else if phase==2&&gear<5&&assists&2==0{
            let low=de_f_frame(11);let high=de_f_frame(12);
            let target=match profile.as_str(){"average"=>0.30+(variation.wrapping_add(gear*7)%50)as f32/100.,"novice"=>-0.35+(variation.wrapping_add(gear*11)%110)as f32/100.,_=>0.70};
            if de_f_frame(2)>=low+(high-low)*target{2}else{0}
        }else{0};
        de_f_tick(cmd,1.);ticks+=1;
    }
    assert_eq!(st(1),0,"pass did not finish");
    Pass{won:matches!(st(8),1|4),et:de_f_slip(8,0),rival:de_f_slip(8,1),foul:de_f_frame(13)as u32,ticks}
}
#[derive(Debug)]
struct FamilyMetrics([u32;52]);
impl Default for FamilyMetrics{fn default()->Self{Self([0;52])}}
impl std::ops::Deref for FamilyMetrics{type Target=[u32;52];fn deref(&self)->&Self::Target{&self.0}}
impl std::ops::DerefMut for FamilyMetrics{fn deref_mut(&mut self)->&mut Self::Target{&mut self.0}}
#[derive(Default,Debug)]
struct Metrics{races:u32,race_ticks:u64,actions:u32,tree:u32,champ:u32,final_pass:u32,losses:u32,fouls:u32,repair:u32,part_spend:u32,part_fits:u32,part_sales:u32,perk_spend:u32,perk_purchases:u32,package:u32,vehicle:u32,job:u32,reward:u32,refresh:u32,kits:u32,orders:u32,waits:u32,mystery:u32,editions:u32,failed_editions:u32,repairs:u32,runoff:u32,bans:u32,rerolls:u32,champ_fail:[u32;7],rank_at_pass:[u32;8],route_rank:[u32;7],route_choices:[u32;4],route_wins:[u32;3],lower_rank_passes:u32,hard_ordinary_selected:u32,hard_ordinary_wins:u32,hard_ordinary_points:u32,induction_buys:u32,induction_spend:u32,induction_passes:u32,active_boost_passes:u32,fuel_buys:u32,fuel_spend:u32,fuel_supported_passes:u32,fuel_limited_passes:u32,cooling_buys:u32,cooling_spend:u32,cooling_all_passes:u32,thermal_hot_passes:u32,hot_charge_passes:u32,peak_coolant:u32,peak_oil:u32,peak_intake:u32,clutch_buys:u32,clutch_spend:u32,clutch_overloaded_passes:u32,clutch_energy_kj:u64,clutch_peak_rpm:u32,clutch_peak_temp:u32,flywheel_buys:u32,flywheel_spend:u32,light_flywheel_passes:u32,heavy_flywheel_passes:u32,gearbox_buys:u32,gearbox_spend:u32,differential_buys:u32,differential_spend:u32,gear_overloaded_passes:u32,axle_overloaded_passes:u32,lsd_passes:u32,gear_wear_points:u32,axle_wear_points:u32,mechanical_dnfs:u32,wheel_energy_kj:u64,peak_tire_temp:u32,peak_wheel_slip_pct:u32,peak_diff_transfer_nm:u32,tire_slip_wear:u32,wheelspin_passes:u32,brake_buys:u32,brake_spend:u32,rotor_work_kj:u64,shutdown_tire_kj:u64,brake_lock_ms:u64,peak_brake_slip_pct:u32,shutdown_overshoots:u32,shutdown_hot:u32,shutdown_boil:u32,
    // Independent accounting: all transactions, part families, labor, and
    // opportunity cost. No inferred/proxy spend is counted.
    all_spend:u64,all_income:u64,purchase_spend:u32,resale_income:u32,labor_spend:u32,
    paid_fits:u32,diy_fits:u32,fit_denied:u32,service_ticks:u32,service_wait_ticks:u32,
    crank_pair_fits:u32,stroker_passes:u32,crank_wear_milli:u64,peak_crank_load_milli:u32, fleet_switches:u32,budget_declined:u32,duplicate_declined:u32,buy_family:FamilyMetrics,spend_family:FamilyMetrics,labor_family:FamilyMetrics,ecu_tunes:u32,diff_welds:u32,diff_tunes:u32,diff_service_spend:u32,advanced_diff_passes:u32,ecu_tuned_passes:u32,ecu_tune_spend:u32,manual_builds:u32,manual_build_spend:u32,manual_build_passes:u32
}
impl Metrics{
    fn action(&mut self,op:u32,arg:u32)->bool{
        let mode=shop_mode();
        if mode==0{return self.raw_action(op,arg);}
        // In fleet mode, finish or change vehicle before planning further
        // maintenance on an immobilized car. No buying parts by accident.
        if st(199)>0&&!matches!(op,14|50){return false}
        if !matches!(op,7|23|27){
            // Competent profiles can see the new quote before buying. Do
            // not turn a failed fitting into repeated orders of the same
            // good spare. The random profile intentionally ignores advice.
            if ACTIVE_POLICY.with(|p|p.get())!=22{
                if redundant_order(op,arg){self.duplicate_declined+=1;return false}
                if let Some((key,price))=purchase_quote(op,arg){
                    if si(194,key)>0{
                        let diy=mode==2&&st(197)>=si(196,key);
                        let labor=if diy{0}else{si(193,key)};
                        if st(18)<price.saturating_add(labor){self.budget_declined+=1;return false}
                    }
                }
            }
            return self.raw_action(op,arg);
        }
        let Some(key)=fit_key(op,arg)else{self.fit_denied+=1;return false};
        let diy=mode!=1&&mode!=3&&st(197)>=si(196,key);
        let new_op=match (op,diy){(27,false)=>39,(27,true)=>40,(23,false)=>41,(23,true)=>42,(7,false)=>43,(7,true)=>44,_=>unreachable!()};
        let family=if key<5{Some(key as usize)}else if key<200{Some(2)}else{family_for_kind(key-200)};
        let time=si(if diy{195}else{194},key);
        let labor=if diy{0}else{si(193,key)};
        if !self.raw_action(new_op,arg){self.fit_denied+=1;return false}
        self.service_ticks+=time;
        if diy{self.diy_fits+=1;}else{self.paid_fits+=1;self.labor_spend+=labor;self.repair+=labor;if let Some(i)=family{self.labor_family[i]+=labor;}}
        // Paid/adaptive policies let the current car finish before driving;
        // the fleet policy can instead use the second car.
        if !diy&&mode!=3{
            let before=st(19);assert!(self.raw_action(50,0));
            self.service_wait_ticks+=st(19)-before;
        }
        true
    }
    fn raw_action(&mut self,op:u32,arg:u32)->bool{
        let trace=std::env::var_os("BALANCE_TRACE").is_some();
        let t0=st(19);let car0=st(41);
        let family=part_family(op,arg);
        let before=st(18);let before_points=st(159);let brake_buy=op==28&&((5..=7).contains(&(arg&255))||(43..=60).contains(&(arg&255)))||op==26&&(5..=7).contains(&si(113,arg));let gearbox_buy=op==28&&(32..=35).contains(&(arg&255))||op==6&&(arg&255)==1||op==13&&si(38,arg)==2;let diff_buy=op==28&&((37..=41).contains(&(arg&255))||(152..=153).contains(&(arg&255)));let flywheel_buy=op==28&&(28..=30).contains(&(arg&255));let clutch_buy=op==24||(op==22&&si(38,arg)==3);let induction_buy=(op==26&&(9..=12).contains(&si(113,arg)))||(op==28&&(9..=12).contains(&(arg&255)));let fuel_buy=op==28&&(13..=18).contains(&(arg&255));let cooling_buy=op==28&&(19..=27).contains(&(arg&255));if !act(op,arg){return false}
        self.actions+=1;let after=st(18);
        let spend=before.saturating_sub(after);
        self.all_spend+=u64::from(spend);self.all_income+=u64::from(after.saturating_sub(before));
        if let Some(f)=family{
            self.purchase_spend+=spend;self.buy_family[f]+=1;self.spend_family[f]+=spend;
        }
        if matches!(op,25|29){self.resale_income+=after.saturating_sub(before);}
        if brake_buy{self.brake_buys+=1;self.brake_spend+=spend;}if gearbox_buy{self.gearbox_buys+=1;self.gearbox_spend+=spend;}if diff_buy{self.differential_buys+=1;self.differential_spend+=spend;}if flywheel_buy{self.flywheel_buys+=1;self.flywheel_spend+=spend;}if clutch_buy{self.clutch_buys+=1;self.clutch_spend+=spend;}if induction_buy{self.induction_buys+=1;self.induction_spend+=spend;}if fuel_buy{self.fuel_buys+=1;self.fuel_spend+=spend;}if cooling_buy{self.cooling_buys+=1;self.cooling_spend+=spend;}
        match op{
            9=>self.bans+=1,10=>self.rerolls+=1,38=>{self.perk_spend+=before_points.saturating_sub(st(159));self.perk_purchases+=1;},
            6|24|28=>{self.repair+=spend;self.orders+=1;}
            22|26=>{self.part_spend+=spend;self.orders+=1;}
            32|69=>{self.repair+=spend;self.repairs+=1;}
            7|15=>self.repairs+=1,23|27|30|39..=44=>{self.repairs+=1;self.part_fits+=1;},25|29=>self.part_sales+=1,
            19=>self.kits+=1,
            20=>self.job+=after.saturating_sub(before),
            35=>self.package+=spend,13=>{self.vehicle+=spend;},
            12=>self.refresh+=spend,
            11=>self.waits+=1,
            34=>{self.mystery+=1;self.reward+=after.saturating_sub(before);}
            _=>()
        }
        if trace { eprintln!("ACTION race={} op={} arg={} cash={}=>{} time={}=>{} car={}=>{} rank={} torque_nm={:?} condition={:?}",self.races,op,arg,before,after,t0,st(19),car0,st(41),st(35),de_f_vehicle_stat(0,28),(0..5).map(|i|si(20,i)).collect::<Vec<_>>()); }
        true
    }
    fn pass(&mut self,seed:u32,assists:u32,kind:u32)->Pass{
        let before=st(18);let tier=st(35);self.races+=1;self.manual_build_passes+=u32::from(matches!(si(105,9),210..=212));self.stroker_passes+=u32::from(si(105,21)==79);self.ecu_tuned_passes+=u32::from(st(231)>0&&st(232)!=drag_engine::powertrain_ecu::Tune::STOCK.encode().unwrap());
        if matches!(si(105,2),10|11){self.induction_passes+=1;if si(105,3)==14&&si(105,4)==17{self.fuel_supported_passes+=1;}if de_f_vehicle_stat(0,24)<99.9{self.fuel_limited_passes+=1;}if si(153,19)==1&&si(151,19)>0||si(153,20)==1&&si(151,20)>0{self.active_boost_passes+=1;}}
        self.rank_at_pass[tier.min(7)as usize]+=1;self.lsd_passes+=u32::from(matches!(si(105,10),38..=40|152));self.advanced_diff_passes+=u32::from(si(105,10)>=152);self.light_flywheel_passes+=u32::from(si(105,8)==29);self.heavy_flywheel_passes+=u32::from(si(105,8)==30);
        match kind{0=>{self.tree+=1;self.route_rank[(st(44).clamp(1,7)-1) as usize]+=1;self.lower_rank_passes+=u32::from(st(44)<st(137));},1=>self.champ+=1,_=>self.final_pass+=1}
        let bracket=if kind==0{st(44)}else{st(45)};
        let estimate=st(37) as f32/1000.;
        let health=healthy_min();
        let p=drive(seed,assists,self.races);
        if std::env::var_os("BALANCE_RANK_TRACE").is_some(){
            eprintln!("RANK_PASS,{},{},{},{},{},{:.3},{:.3},{:.3},{},{},{},{}",self.races,tier,bracket,kind,u8::from(p.won),p.et,p.rival,estimate,p.foul,health,before,st(18));
        }
        if std::env::var_os("BALANCE_TRACE").is_some(){ eprintln!("PASS race={} kind={} win={} et={:.3} rival={:.3} cash={} rank={} car={} condition={:?}", self.races,kind,p.won,p.et,p.rival,st(18),st(35),st(41),(0..5).map(|i|si(20,i)).collect::<Vec<_>>()); }
        self.race_ticks+=u64::from(p.ticks);self.crank_wear_milli+=(de_f_frame(66)*1000.).round()as u64;self.peak_crank_load_milli=self.peak_crank_load_milli.max((de_f_frame(67)*1000.).round()as u32);
        let peak=de_f_frame(58).max(de_f_frame(59));self.peak_wheel_slip_pct=self.peak_wheel_slip_pct.max((peak*100.).round()as u32);
        self.peak_tire_temp=self.peak_tire_temp.max((de_f_frame(60).max(de_f_frame(61))*10.).round()as u32);
        self.wheel_energy_kj+=((de_f_frame(52)+de_f_frame(53))/1000.).round()as u64;
        self.peak_diff_transfer_nm=self.peak_diff_transfer_nm.max(de_f_frame(54).round()as u32);self.tire_slip_wear+=de_f_frame(56)as u32;self.wheelspin_passes+=u32::from(peak>0.25);
        self.gear_overloaded_passes+=u32::from(de_f_frame(30)>0.2);self.axle_overloaded_passes+=u32::from(de_f_frame(31)>0.2);self.gear_wear_points+=de_f_frame(34).floor().clamp(0.,100.)as u32;self.axle_wear_points+=de_f_frame(35).floor().clamp(0.,100.)as u32;
        self.clutch_overloaded_passes+=u32::from(de_f_frame(22)>0.2);self.clutch_energy_kj+=(de_f_frame(20)/1000.).max(0.).round()as u64;self.clutch_peak_rpm=self.clutch_peak_rpm.max(de_f_frame(21).max(0.).round()as u32);self.clutch_peak_temp=self.clutch_peak_temp.max((de_f_frame(23)*10.).max(0.).round()as u32);
        let (water,oil,air)=(si(178,0),si(178,1),si(178,2));self.peak_coolant=self.peak_coolant.max(water);self.peak_oil=self.peak_oil.max(oil);self.peak_intake=self.peak_intake.max(air);
        self.thermal_hot_passes+=u32::from(water>1030||oil>1200);self.hot_charge_passes+=u32::from(st(172)>0&&air>450);
        self.cooling_all_passes+=u32::from(si(105,5)==20&&si(105,6)==22&&si(105,7)==24);
        self.losses+=u32::from(!p.won);self.fouls+=u32::from(p.foul!=0&&p.foul!=4);self.mechanical_dnfs+=u32::from(p.foul==4);self.runoff+=u32::from(st(126)&8!=0);
        if de_f_runoff(0,35)>0.{
            self.rotor_work_kj+=((21..=24).map(|k|de_f_runoff(0,k)).sum::<f32>()/1000.).round()as u64;
            self.shutdown_tire_kj+=(de_f_runoff(0,33)/1000.).round()as u64;
            self.brake_lock_ms+=((25..=28).map(|k|de_f_runoff(0,k)).sum::<f32>()*1000.).round()as u64;
            self.peak_brake_slip_pct=self.peak_brake_slip_pct.max(((29..=32).map(|k|de_f_runoff(0,k)).fold(0.,f32::max)*100.).round()as u32);
            self.shutdown_overshoots+=u32::from(st(126)&1!=0);self.shutdown_hot+=u32::from(st(126)&2!=0);self.shutdown_boil+=u32::from(st(126)&4!=0);
        }
        self.reward+=st(18).saturating_sub(before);self.all_income+=u64::from(st(18).saturating_sub(before));self.all_spend+=u64::from(before.saturating_sub(st(18)));p
    }
}
// A blocked driver can liquidate unusable inventory before giving up.
// Only actual resale transactions and recovery jobs are used. Never credit
// a hypothetical part sale or turn a technical stop into a defeat.
fn recover_budget(m:&mut Metrics,policy:u32)->bool{
    if shop_mode()==0||policy==22{return false}
    let clutch=(0..st(80)).filter(|&i|si(83,i)<40).map(|i|(25,si(81,i),si(83,i))).collect::<Vec<_>>();
    let running=(0..st(100)).filter(|&i|si(103,i)<30).map(|i|(29,si(101,i),si(103,i)));
    let mut candidates=clutch.into_iter().chain(running).collect::<Vec<_>>();
    candidates.sort_by_key(|&(_,_,health)|health);
    candidates.into_iter().any(|(op,id,_)|m.action(op,id))
}
fn healthy_min()->u32{(0..5).map(|i|si(20,i)).min().unwrap()}
fn axle_grade()->Option<u32>{
    if shop_mode()==0{return None}
    std::env::var("BALANCE_AXLE_BRAKES").ok().and_then(|s|s.parse::<u32>().ok()).filter(|&v|v<3)
}
fn repair_axles(m:&mut Metrics,threshold:u32){
    let grade=axle_grade();
    let split=st(210)!=0;
    if grade.is_none()&&!split{return}
    if !split&&si(106,1)>=45{return}
    for family in 11..=16{
        if !split&&family!=11{break}

        let health=if split{si(106,family)}else{si(106,1)};
        if health>=threshold.max(40){continue}
        let installed=si(105,family);
        let target=if matches!(installed,203..=205)||grade.is_none(){installed}else{43+3*(family-11)+grade.unwrap()};
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==target&&si(103,i)>=service_spare_floor(threshold,45)).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,target)&&m.action(28,target){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==target&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}}
    }
}
fn prepare_chassis_parts(m:&mut Metrics){
    if shop_mode()==0{return}
    let Ok(profile)=std::env::var("BALANCE_CHASSIS_PARTS")else{return};
    let targets=match profile.as_str(){"sport"=>[62,65],"drag"=>[63,65],"budget"=>[61,66],_=>return};
    if st(137)<2{return}
    for (family,target) in (17..=18).zip(targets){
        if family==18&&std::env::var("BALANCE_FITMENT").is_ok_and(|v|matches!(v.as_str(),"sport"|"drag"|"big")){continue}
        if si(105,family)==target{continue}
        if let Some(id)=(0..st(100)).find(|&i|si(102,i)==target&&si(103,i)>=80).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,target)+45&&m.action(28,target){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==target).map(|i|si(101,i)){m.action(27,id);}}
    }
    let desired=if profile=="drag"{1}else if profile=="sport"{2}else{0};
    if desired!=0&&si(105,17)==targets[0]&&st(212)!=desired&&st(287)==u32::MAX&&st(18)>30{
        let diy=shop_mode()==2&&st(197)>=4;
        if m.action(52,desired+if diy{4}else{0}){
            m.service_ticks+=if diy{3}else{2};
            if !diy{m.labor_spend+=3;m.labor_family[14]+=3;}
        }
    }
}
fn prepare_safety(m:&mut Metrics){
    if st(276)==0||st(199)>0{return}
    let mode=std::env::var("BALANCE_SAFETY").unwrap_or_default();
    if st(277)<1500&&st(18)>=st(279){m.action(78,0);}
    let rank=st(35);
    let mut targets=Vec::new();
    if mode=="light"&&st(137)>=2{targets.extend([(45,181),(50,194)]);}
    if rank>=5{targets.extend([(47,188),(48,190),(49,192)]);}
    if rank>=6{targets.push((46,185));}
    if rank>=7{targets.push((51,196));}
    for (family,target) in targets{
        if si(105,family)==target{continue}
        if let Some(id)=(0..st(100)).find(|&i|si(102,i)==target&&si(103,i)>=80).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,target)+35&&m.action(28,target){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==target).map(|i|si(101,i)){m.action(27,id);}}
    }
}
fn prepare_fitment(m:&mut Metrics){
    if st(276)==0||st(199)>0||st(137)<2{return}
    let mode=std::env::var("BALANCE_FITMENT").unwrap_or_default();
    let (t,r)=match mode.as_str(){"sport"|"big"=>(199,201),"drag"=>(200,202),_=>return};
    // Save budget and avoid duplicate orders; all parts are actual delivered
    // inventory items, not free setup state injected into the scenario.
    let ready=|m:&mut Metrics,kind|->Option<u32>{
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==kind&&si(103,i)>=75).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){return Some(id)}
        if st(18)>=si(111,kind)+40&&m.action(28,kind){for _ in 0..2{m.action(11,0);}}
        (0..st(100)).find(|&i|si(102,i)==kind&&si(103,i)>=75).map(|i|si(101,i))
    };
    let paid_group=|m:&mut Metrics,op,arg,labor,prof,diy_ticks,xp,family|{
        let diy=shop_mode()==2&&st(197)>=xp;let fee=if diy{0}else{labor};
        if st(18)>=fee&&m.action(op+u32::from(diy),arg){
            m.part_fits+=1;m.service_ticks+=if diy{diy_ticks}else{prof};
            if diy{m.diy_fits+=1;}else{m.paid_fits+=1;m.labor_spend+=fee;m.labor_family[family]+=fee;m.repair+=fee;let before=st(19);assert!(m.raw_action(50,0));m.service_wait_ticks+=st(19)-before;}
        }
    };
    if si(105,0)!=t||si(105,18)!=r{
        let ti=if si(105,0)!=t{ready(m,t)}else{None};
        let ri=if si(105,18)!=r{ready(m,r)}else{None};
        if let Some(id)=ti.filter(|id|si(296,*id)>0).or_else(||ri.filter(|id|si(296,*id)>0)){
            paid_group(m,90,id,st(298),st(320),st(321),st(322),15);
        }else if let Some(id)=ti.filter(|_|si(220,t)>0).or_else(||ri.filter(|_|si(220,r)>0)){m.action(27,id);}
    }else if si(106,0)<45{if let Some(id)=ready(m,t){m.action(27,id);}}
    if mode=="big"&&si(105,18)==201&&st(137)>=3{
        let targets=[203,204,205];let mut selected=None;
        for (family,k) in (11..=13).zip(targets){
            if si(105,family)!=k||si(106,family)<45{if let Some(id)=ready(m,k){if si(220,k)>0{m.action(27,id);}else{selected=Some(id);}}}
        }
        if let Some(id)=selected.filter(|id|si(297,*id)>0){paid_group(m,92,id,st(299),st(323),st(324),st(325),5);}
    }
    if mode!="stock"&&st(286)>0&&st(287)==u32::MAX&&st(18)>=st(288)+30{
        let tune=drag_engine::chassis_tuning::SuspensionTune([0,1,0,1,2,1]).encode();
        let diy=shop_mode()==2&&st(197)>=st(291);let fee=if diy{0}else{st(288)};
        if m.action(if diy{80}else{79},tune){m.service_ticks+=st(if diy{290}else{289});m.labor_spend+=fee;m.labor_family[14]+=fee;m.repair+=fee;if !diy{let before=st(19);assert!(m.raw_action(50,0));m.service_wait_ticks+=st(19)-before;}}
    }
}
fn prepare_internals(m:&mut Metrics){
    if st(213)==0{return}
    let profile=std::env::var("BALANCE_INTERNALS").unwrap_or_default();
    let rank=st(137);
    for family in 19..=20{
        let current=si(105,family);let health=si(106,family);
        let desired=match (profile.as_str(),rank){("forged",3..)=>if family==19{69}else{73},("drag",5..)=>if family==19{70}else{74},("drag",3..)=>if family==19{69}else{73},_=>current};
        let desired=if family==20&&current==80{80}else{desired};
        if (current==desired||stroker_farming())&&health>=55{continue}
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==desired&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,desired)+if health==0{0}else{40}&&m.action(28,desired){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==desired&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}}
    }
}
// Opt-in benchmark-only saving policies. No game rules or currency changed.
fn stroker_saving()->bool { std::env::var_os("BALANCE_STROKER_SAVER").is_some() && std::env::var("BALANCE_CRANK").is_ok_and(|v|v=="stroker") && st(216)!=0 && si(105,21)!=79 }
fn stroker_farming()->bool { stroker_saving() && st(137)>=4 }
fn prepare_crank(m:&mut Metrics){
    if st(216)==0{return}
    let profile=std::env::var("BALANCE_CRANK").unwrap_or_default();
    let current=si(105,21);let health=si(106,21);
    let rank=st(137);
    let desired=if current==79{79}else{match (profile.as_str(),rank){("stroker",4..)=>79,("forged",3..)=>77,("light",4..)=>78,_=>current}};
    if current==desired&&health>=55{return}
    let spare=|kind| (0..st(100)).filter(|&i|si(102,i)==kind&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i));
    if desired==79&&current!=79 {
        let missing=[79,80].into_iter().filter(|&kind|spare(kind).is_none()&&!(0..st(107)).any(|j|si(108,j)==kind)).collect::<Vec<_>>();
        let costs=missing.iter().map(|&k|raw_si(111,k)).sum::<u32>();
        let labor=if shop_mode()==2&&st(197)>=st(224){0}else{st(221)};
        if st(18)<costs+labor+35{
            if health<35 {if let Some(id)=spare(current){m.action(27,id);}else if st(18)>=si(111,current)&&m.action(28,current){for _ in 0..2{m.action(11,0);}if let Some(id)=spare(current){m.action(27,id);}}}
            return
        }
        for kind in missing{m.raw_action(28,kind);}
        for _ in 0..2{m.action(11,0);}
        if let Some(id)=spare(79){if si(219,id)!=0{
            let diy=shop_mode()==2&&st(197)>=st(224);
            let labor=if diy{0}else{st(221)};
            let duration=st(if diy{223}else{222});
            if m.raw_action(if diy{56}else{55},id){
                m.service_ticks+=duration;m.part_fits+=2;m.crank_pair_fits+=1;
                if diy{m.diy_fits+=1;}else{m.paid_fits+=1;m.labor_spend+=labor;m.labor_family[18]+=labor;m.repair+=labor;let before=st(19);assert!(m.raw_action(50,0));m.service_wait_ticks+=st(19)-before;}
            }
        }}
    }else if let Some(id)=spare(desired){m.action(27,id);}else if st(18)>=si(111,desired)+if health==0{0}else{40}&&m.action(28,desired){for _ in 0..2{m.action(11,0);}if let Some(id)=spare(desired){m.action(27,id);}}
}
fn prepare_valvetrain(m:&mut Metrics){
    if st(225)==0{return}
    let profile=std::env::var("BALANCE_VALVETRAIN").unwrap_or_default();
    let rank=st(137);
    for family in 22..=23{
        let current=si(105,family);let health=si(106,family);
        let desired=if rank>=3{match (profile.as_str(),family){("torque",23)=>87,("street",22)=>83,("street",23)=>88,("high",22)=>84,("high",23)=>89,("cam-only",23)=>89,_=>current}}else{current};
        if current==desired&&health>=55{continue}
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==desired&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,desired)+if health==0{0}else{40}&&m.action(28,desired){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==desired&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}}
    }
}
fn prepare_ecu(m:&mut Metrics){
    use drag_engine::powertrain_ecu::Tune;
    if st(231)==0||st(137)<3{return}
    let profile=std::env::var("BALANCE_ECU").unwrap_or_default();
    if profile=="stock"{return}
    if matches!(profile.as_str(),"programmable"|"risky")&&st(233)==0{
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==92&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);}
        else if st(18)>=si(111,92)+40&&m.action(28,92){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==92&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}}
    }
    if st(199)>0{return}
    let preset=si(235,2);
    let (op,arg,duration,fee)=if st(233)>0&&profile=="programmable"{
        let mut t=Tune::decode(preset).unwrap();t.spark=1;(61,t.encode().unwrap(),1,0)
    }else if st(233)>0&&profile=="risky"{
        let t=Tune{rpm:9500,spark:3,fuel:-3,boost:if st(172)==1{120}else{100}};(61,t.encode().unwrap(),1,0)
    }else if profile=="preset"{
        if shop_mode()==2&&st(197)>=st(238){(60,2,st(239),0)}else{(59,2,st(237),st(236))}
    }else{return};
    let goal=if op==61{arg}else{preset};
    if st(232)==goal||st(18)<fee+35{return}
    if m.action(op,arg){
        m.ecu_tunes+=1;m.ecu_tune_spend+=fee;m.service_ticks+=duration;m.labor_spend+=fee;m.labor_family[21]+=fee;m.repair+=fee;
        if op==59{let before=st(19);assert!(m.raw_action(50,0));m.service_wait_ticks+=st(19)-before;}
    }
}
fn prepare_ignition(m:&mut Metrics){
    if st(241)==0{return}
    let profile=std::env::var("BALANCE_IGNITION").unwrap_or_default();
    let current=si(105,25);let health=si(106,25);
    // Load-matched upgrades rather than force a purchase on an NA car.
    let desired=if profile=="drag"&&st(137)>=4{96}else if profile=="matched"&&matches!(si(105,2),10|11){95}else{current};
    if current==desired&&health>=55{return}
    if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==desired&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);return}
    if st(18)>=si(111,desired)+if health==0{0}else{35}&&m.action(28,desired){
        for _ in 0..2{m.action(11,0);}
        if let Some(id)=(0..st(100)).find(|&i|si(102,i)==desired&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}
    }
}
fn prepare_intake(m:&mut Metrics){
    if st(244)==0{return}
    let profile=std::env::var("BALANCE_INTAKE").unwrap_or_default();
    let current=si(105,26);let health=si(106,26);
    let desired=match profile.as_str(){"torque" if st(137)>=2=>99,"street" if st(137)>=3=>100,"drag" if st(137)>=4=>101,_=>current};
    if current==desired&&health>=55{return}
    if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==desired&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);return}
    if st(18)>=si(111,desired)+if health==0{0}else{35}&&m.action(28,desired){
        for _ in 0..2{m.action(11,0);}
        if let Some(id)=(0..st(100)).find(|&i|si(102,i)==desired&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}
    }
}
fn prepare_airpath(m:&mut Metrics){
    if st(250)==0{return}
    let mode=std::env::var("BALANCE_AIRPATH").unwrap_or_default();
    for (family,stock,street,drag) in [(27,103,104,105),(28,107,108,109),(29,111,112,113)]{
        let current=si(105,family);let health=si(106,family);
        let desired=match mode.as_str(){"street" if st(137)>=3=>street,"drag" if st(137)>=4=>drag,_=>if current==0{stock}else{current}};
        if current==desired&&health>=55{continue}
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==desired&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,desired)+si(193,200+desired)+35&&m.action(28,desired){
            for _ in 0..2{m.action(11,0);}
            if let Some(id)=(0..st(100)).find(|&i|si(102,i)==desired&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}
        }
    }
}
fn prepare_service(m:&mut Metrics){
    if st(252)==0{return}
    let mode=std::env::var("BALANCE_SERVICE").unwrap_or_default();
    for (family,stock,sport,drag) in [(30,115,116,117),(31,119,120,121),(32,123,124,125),(33,127,128,129),(34,131,132,133)]{
        let current=si(105,family);let health=si(106,family);
        let desired=match mode.as_str(){"sport" if st(137)>=3=>sport,"drag" if st(137)>=4=>drag,_=>if current==0{stock}else{current}};
        if current==desired&&health>=55{continue}
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==desired&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,desired)+si(193,200+desired)+35&&m.action(28,desired){
            for _ in 0..2{m.action(11,0);}
            if let Some(id)=(0..st(100)).find(|&i|si(102,i)==desired&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}
        }
    }
}
fn prepare_boost_control(m:&mut Metrics){
    if st(253)==0{return}
    let mode=std::env::var("BALANCE_BOOST_CONTROL").unwrap_or_default();
    for (family,stock,sport,drag) in [(35,135,136,137),(36,139,140,141),(37,143,144,145)]{
        if family<37&&si(105,2)!=10{continue}
        let current=si(105,family);let health=si(106,family);
        let desired=match mode.as_str(){"sport" if st(137)>=3=>sport,"drag" if st(137)>=4=>drag,_=>if current==0{stock}else{current}};
        if current==desired&&health>=55{continue}
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==desired&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,desired)+si(193,200+desired)+35&&m.action(28,desired){
            for _ in 0..2{m.action(11,0);}
            if let Some(id)=(0..st(100)).find(|&i|si(102,i)==desired&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}
        }
    }
    if st(255)>0&&st(254)<st(255)/4&&st(18)>st(257)+35{m.action(69,0);}
}
fn differential_policy_active()->bool{st(260)>0&&match std::env::var("BALANCE_DIFFERENTIAL").unwrap_or_default().as_str(){"weld"=>st(137)>=2,"adjustable"=>st(137)>=3,"spool"=>st(137)>=4,_=>false}}
fn prepare_differential(m:&mut Metrics){
    if !differential_policy_active()||st(199)>0{return}
    let mode=std::env::var("BALANCE_DIFFERENTIAL").unwrap_or_default();let current=si(105,10);
    // The known condition/readiness and fitted model are the only inputs.
    let health=si(106,10);let weld=mode=="weld";
    let target=if weld{37}else if mode=="adjustable"{152}else{153};
    let service=if weld&&st(262)>0&&health>=55{Some((74,0,1))}else if current==152&&mode=="adjustable"&&st(261)!=2{Some((72,2,0))}else{None};
    if let Some((op,arg,key))=service{
        let diy=shop_mode()==2&&st(197)>=si(267,key);
        let op=op+u32::from(diy);
        let fee=if diy{if weld{st(268)}else{0}}else{si(264,key)};
        let duration=si(if diy{266}else{265},key);
        if st(18)>=fee+35&&m.action(op,arg){
            m.diff_service_spend+=fee;m.diff_welds+=u32::from(weld);m.diff_tunes+=u32::from(!weld);
            m.service_ticks+=duration;m.labor_spend+=fee;m.labor_family[13]+=fee;m.repair+=fee;
            if !diy{let before=st(19);assert!(m.raw_action(50,0));m.service_wait_ticks+=st(19)-before;}
        }
        return
    }
    if health>=55&&(current==target||weld&&matches!(current,154|155)){return}
    if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==target&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);return}
    if st(18)>=si(111,target)+35&&m.action(28,target){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==target&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}}
}
fn prepare_shafts(m:&mut Metrics){
    if st(258)==0{return}
    let mode=std::env::var("BALANCE_SHAFTS").unwrap_or_default();
    let current=si(105,38);let health=si(106,38);
    let target=match mode.as_str(){"drag" if st(137)>=5=>150,"drag" if st(137)>=3=>149,"sport" if st(137)>=3=>149,"street" if st(137)>=2=>148,_=>current};
    if current==target&&health>=55{return}
    if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==target&&si(103,i)>=80).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);return}
    if st(18)>=si(111,target)+35&&m.action(28,target){
        for _ in 0..2{m.action(11,0);}
        if let Some(id)=(0..st(100)).find(|&i|si(102,i)==target&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}
    }
}
fn repair(m:&mut Metrics,threshold:u32){repair_for(m,threshold,false)}
fn repair_for(m:&mut Metrics,threshold:u32,hot_lap:bool){
    // Optimistic but costed maintenance strategy: it uses internal condition
    // to decide when to inspect, then performs accepted service actions.
    if st(117)==0&&(!hot_lap||m.races%4==0||st(27)==0) {m.action(31,0);}
    let brakes=si(106,1);
    if st(69)>0&&(healthy_min()<threshold||brakes<45||st(131)<55){
        if healthy_min()<threshold.saturating_sub(15)||(0..5).filter(|&i|si(20,i)<threshold).count()>=2||brakes<25||st(131)<40{m.action(19,0);}
    }
    for i in 0..5{
        // A competent rushed run still acts on an obvious torque-capacity mismatch.
        // Waiting until near total clutch failure is the deliberately reckless profile, not good driving.
        let threshold=if i==2 && de_f_vehicle_stat(0,28)>si(90,st(85)) as f32*0.65{threshold.max(45)}else{threshold};
        if si(20,i)>=threshold{continue}
        // Use the compatible fitted-part inventory first, rather than
        // mistaking an existing spare for a reason to stop the run.
        if i==2{
            // A worn spare is not a free repair. Reserve the labor and
            // prefer a part that can survive the next expected set of passes.
            let min_health=service_spare_floor(threshold,40);
            let installed=st(85);
            if let Some(id)=(0..st(80)).filter(|&j|si(82,j)==installed&&si(83,j)>si(20,i)&&si(83,j)>=min_health).max_by_key(|&j|si(83,j)).map(|j|si(81,j)){
                if m.action(23,id){continue}
            }
            if si(20,i)==0{if let Some(id)=(0..st(80)).filter(|&j|matches!(si(82,j),1|2|4|5)&&si(83,j)>=min_health).max_by_key(|&j|si(83,j)).map(|j|si(81,j)){if m.action(23,id){continue}}}
        }
        if i==3{
            let min_health=service_spare_floor(threshold,30);
            let installed=si(105,0);
            if let Some(id)=(0..st(100)).filter(|&j|si(102,j)==installed&&si(103,j)>si(20,i)&&si(103,j)>=min_health).max_by_key(|&j|si(103,j)).map(|j|si(101,j)){
                if m.action(27,id){continue}
            }
            if st(276)>0&&matches!(installed,199|200){
                // Dimensioned wheels cannot accept unrelated legacy stock tires.
                // Service the installed size directly, without a preparation reserve.
                if st(18)>=si(111,installed)&&m.action(28,installed){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).filter(|&j|si(102,j)==installed&&si(103,j)>=min_health).max_by_key(|&j|si(103,j)).map(|j|si(101,j)){m.action(27,id);}}
                continue
            }
            if si(20,i)==0{if let Some(id)=(0..st(100)).filter(|&j|matches!(si(102,j),1..=3)&&si(103,j)>=min_health).max_by_key(|&j|si(103,j)).map(|j|si(101,j)){if m.action(27,id){continue}}}
        }
        if i==1&&si(105,9)!=32{
            let fitted=si(105,9);
            if let Some(id)=(0..st(100)).find(|&j|si(102,j)==fitted&&si(103,j)>si(20,i)&&si(103,j)>=service_spare_floor(threshold,25)).map(|j|si(101,j)){m.action(27,id);continue}
            let kind=match fitted{210=>32,211=>34,212=>33,_=>fitted};
            if let Some(id)=(0..st(100)).filter(|&j|si(102,j)==kind&&si(103,j)>=80).max_by_key(|&j|si(103,j)).map(|j|si(101,j)){m.action(27,id);continue}
            if st(18)>=si(111,kind)&&m.action(28,kind){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&j|si(102,j)==kind&&si(103,j)>=90).map(|j|si(101,j)){m.action(27,id);}}continue
        }
        if i==2&&st(85)!=1{
            let kind=st(85);if st(18)>=si(96,kind)&&m.action(24,kind){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(80)).find(|&j|si(82,j)==kind&&si(83,j)>=90).map(|j|si(81,j)){m.action(23,id);}}continue
        }
        if si(21,i)==0&&si(29,i)==0&&st(18)>=si(22,i){m.action(6,i);}
        if si(29,i)>0&&si(20,i)<threshold{for _ in 0..2{if si(29,i)==0{break}m.action(11,0);}}
        if si(21,i)>0{m.action(7,i);}
    }
    if axle_grade().is_some()||st(210)>0{repair_axles(m,threshold);}else if si(106,1)<45{
        let kind=si(105,1);
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==kind&&si(103,i)>si(106,1)&&si(103,i)>=service_spare_floor(45,45)).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);}
        else if st(18)>=si(111,kind)&&m.action(28,kind){
            for _ in 0..2{m.action(11,0);}
            if let Some(id)=(0..st(100)).find(|&i|si(102,i)==kind&&si(103,i)>=80).map(|i|si(101,i)){m.action(27,id);}
        }
    }
    if si(174,8)==0&&st(27)==0{m.action(31,7);}
    if si(106,8)<30{
        let kind=si(105,8);
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==kind&&si(103,i)>si(106,8)&&si(103,i)>=service_spare_floor(30,30)).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);}
        else if st(18)>=si(111,kind)&&m.action(28,kind){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==kind&&si(103,i)>=80).map(|i|si(101,i)){m.action(27,id);}}
    }
    if st(131)<55&&st(18)>=st(132){m.action(32,0);}
}
fn card(m:&mut Metrics,priority:bool,policy:u32){
    if st(23)==0{return}
    let raw_policy=policy;let use_tools=(30..=34).contains(&policy);
    let policy=preparation(policy);
    let mut ids=(0..st(23)).map(|i|si(24,i)).collect::<Vec<_>>();
    // Observe only the current offer; never inspect future RNG or listings.
    ids.sort_by_key(|&id|std::cmp::Reverse({
        let base=base_id(id as u16);let active=si(153,id)!=2;
        if base==18&&st(69)<2{if healthy_min()<75{10000}else{85}}
        else if (matches!(raw_policy,36|39|41|42|44|45|46|47|48|50|51|52)&&base==19)||(matches!(raw_policy,37|40|49)&&base==20)||(matches!(raw_policy,38|43)&&matches!(base,19|20)){9000}
        else if matches!(policy,7|20)&&base==11||matches!(policy,8|21)&&base==12{9000}
        else if policy==22{((u32::from(id).wrapping_mul(0x9e3779b9)^m.races.wrapping_mul(0x85ebca6b)).rotate_left(13)%1000)+2} else if !active{1}
        else if priority{let rank=de_f_vehicle_stat(id,0).max(0.) as u32;100*rank+match base{9=>50,12|13=>35,11=>25,10=>20,15=>15,17=>10,1|14=>30,_=>5}}
        else{match base{4|6|15=>80,17=>70,13=>60,12=>50,11=>40,10=>30,9=>20,16=>10,14=>5,_=>10}}
    }));
    // Policy 9 uses limited draft controls, only in response to the
    // current misfit offers. Ban never creates a replacement card.
    if (use_tools||matches!(policy,9|17|18|19|20|21)) && ids.iter().all(|&id|si(153,id)==2||matches!(base_id(id as u16),2|5|8)) {
        if ids.len()>1&&st(25)>0{m.action(9,*ids.last().unwrap());}
        if st(26)>0&&m.action(10,0){return card(m,priority,raw_policy);}
        ids.retain(|id|(0..st(23)).any(|i|si(24,i)==*id));
    }
    assert!(m.action(8,ids[0]));
}
fn specialist(m:&mut Metrics,policy:u32){
    let policy=preparation(policy);
    let (focus,kind)=match policy{7|20=>(11,2),8|21=>(12,2),_=>return};
    if si(151,focus)==0||si(153,focus)!=2{return}
    // Use the actual market listing and inventory APIs; never inject parts.
    for slot in 0..4{
        if matches!(policy,7|20)&&si(38,slot)==3&&si(76,slot)==kind{
            if m.action(22,slot){if let Some(id)=(0..st(80)).filter(|&i|si(82,i)==kind).max_by_key(|&i|picked_spare(si(83,i),i)).map(|i|si(81,i)){m.action(23,id);}return}
        }
        if matches!(policy,8|21)&&si(38,slot)==4&&si(113,slot)==kind{
            if m.action(26,slot){if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==kind).max_by_key(|&i|picked_spare(si(103,i),i)).map(|i|si(101,i)){m.action(27,id);}return}
        }
    }
}
fn prepare_parts(m:&mut Metrics,policy:u32){
    let raw_policy=policy;let policy=preparation(policy);
    if !matches!(policy,15|16|18|19|23){return}
    let balance=st(18);let reserve=if matches!(policy,16|19|23){65}else{40};
    for slot in 0..4{
        let model=si(76,slot);let kind=si(113,slot);let price=si(78,slot);
        if !matches!(raw_policy,53..=55)&&si(38,slot)==3&&model==2&&st(85)==1&&balance>=reserve+price {
            if m.action(22,slot){if let Some(id)=(0..st(80)).filter(|&i|si(82,i)==2).max_by_key(|&i|picked_spare(si(83,i),i)).map(|i|si(81,i)){m.action(23,id);}return}
        }
        let wanted=if matches!(policy,16|19|23){3}else{2};let wanted_brake=match raw_policy{67=>5,68=>6,69=>7,_=>if matches!(policy,16|19|23){7}else{6}};
        if ((kind==wanted&&si(105,0)!=kind&&!matches!(si(105,0),199|200))||(axle_grade().is_none()&&st(210)==0&&kind==wanted_brake&&si(105,1)!=kind))&&balance>=reserve+si(114,slot){
            if m.action(26,slot){if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==kind).max_by_key(|&i|picked_spare(si(103,i),i)).map(|i|si(101,i)){m.action(27,id);}return}
        }
    }
    if (67..=69).contains(&raw_policy)&&st(210)==0{
        let kind=raw_policy-62;
        if si(105,1)!=kind&&st(18)>=reserve+si(111,kind)&&m.action(28,kind){
            for _ in 0..2{m.action(11,0);}
            if let Some(id)=(0..st(100)).find(|&i|si(102,i)==kind&&si(103,i)>=80).map(|i|si(101,i)){m.action(27,id);}
        }
    }
    // Sell worn spares only under pressure; purchases must fund themselves.
    if balance<20{
        if let Some(id)=(0..st(80)).find(|&i|si(83,i)<35).map(|i|si(81,i)){m.action(25,id);}
        else if let Some(id)=(0..st(100)).find(|&i|si(103,i)<35).map(|i|si(101,i)){m.action(29,id);}
    }
}
fn prepare_clutch(m:&mut Metrics,policy:u32){
    let policy=if policy==70{14}else{policy};
    if matches!(policy,13|22|53){return}
    let target=de_f_vehicle_stat(0,28)*(if policy==54{1.02}else if matches!(policy,14|17){1.35}else{1.50});
    let kind=st(85);if target<=si(90,kind) as f32{return}
    let next=[2,4,5].into_iter().find(|&k|si(90,k)as f32>=target).unwrap_or(5);
    if next<=kind{return}
    if let Some(id)=(0..st(80)).filter(|&i|si(82,i)==next&&si(83,i)>=80).max_by_key(|&i|si(83,i)).map(|i|si(81,i)){m.action(23,id);return}
    let reserve=if matches!(policy,14|17|54){15}else{50};
    if st(18)>=si(96,next)+reserve&&m.action(24,next){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(80)).find(|&i|si(82,i)==next&&si(83,i)>=90).map(|i|si(81,i)){m.action(23,id);}}
}
fn prepare_flywheel(m:&mut Metrics,policy:u32){
    let want=match policy{56=>29,57=>30,_=>return};
    if si(105,8)==want{return}
    if let Some(id)=(0..st(100)).find(|&i|si(102,i)==want&&si(103,i)>=service_spare_floor(30,30)).map(|i|si(101,i)){m.action(27,id);return}
    if st(18)>=si(111,want)+50&&m.action(28,want){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==want&&si(103,i)>=80).map(|i|si(101,i)){m.action(27,id);}}
}
fn prepare_gears(m:&mut Metrics,policy:u32){
    let policy=if policy==70{14}else{policy};
    for family in [9,10]{
        if family==10&&differential_policy_active(){continue}
        let current=si(105,family);
        if family==10&&si(174,10)==0&&(st(27)==0||si(105,10)!=37||de_f_vehicle_stat(0,39)>3500.){m.action(31,9);}
        let health=if family==9{si(20,1)}else{si(106,10)};
        let demand=de_f_vehicle_stat(0,if family==9{28}else{39});
        let target=demand*if matches!(policy,14|17|59){1.02}else if policy==60{1.22}else{1.08};
        let planned=if family==9{match policy{61=>34,63=>35,_=>0}}else{match policy{61=>40,62=>41,63=>39,64=>37,65=>38,66=>39,_=>0}};
        let candidates=if family==9{[32,33,35]}else{[37,38,39]};
        let needed=candidates.into_iter().find(|&k|si(182,k)as f32>=target).unwrap_or(candidates[2]);
        let desired=if policy==58{current}else if family==10&&(64..=66).contains(&policy){planned}else if planned!=0&&si(182,planned)>=si(182,current)&&si(182,planned)as f32>=target{planned}else if (si(182,current)as f32)<target{needed}else{current};
        if current==desired&&health>=if family==9{1}else{30}{continue}
        let reserve=if health==0{0}else if matches!(policy,14|17|59){15}else{50};
        let desired=if family==9&&health==0{match desired{210=>32,211=>34,212=>33,_=>desired}}else{desired};
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==desired&&si(103,i)>(if current==desired{health}else{0})&&si(103,i)>=service_spare_floor(30,30)).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,desired)+reserve&&m.action(28,desired){for _ in 0..2{m.action(11,0);}if let Some(id)=(0..st(100)).find(|&i|si(102,i)==desired&&si(103,i)>=90).map(|i|si(101,i)){m.action(27,id);}}
    }
}
fn prepare_manual_build(m:&mut Metrics){
    if std::env::var("BALANCE_MANUAL_BUILD").as_deref()!=Ok("1")||shop_mode()==0||st(199)>0||st(137)<3||st(300)==0{return}
    // Keep a real maintenance reserve, and buy only a real workshop service.
    let diy=shop_mode()==2&&st(197)>=st(304);
    let fee=st(if diy{302}else{301});
    if st(18)<fee+40{return}
    let duration=si(303,diy as u32);
    let before=st(18);
    if m.action(if diy{82}else{81},0){
        let spent=before-st(18);
        m.manual_builds+=1;m.manual_build_spend+=spent;m.service_ticks+=duration;
        let material=st(302);let labor=spent.saturating_sub(material);
        m.purchase_spend+=material;m.spend_family[1]+=material;m.labor_spend+=labor;m.labor_family[1]+=labor;m.repair+=spent;
        if diy{m.diy_fits+=1;}else{m.paid_fits+=1;let before=st(19);assert!(m.raw_action(50,0));m.service_wait_ticks+=st(19)-before;}
    }
}
fn prepare_induction(m:&mut Metrics,policy:u32){
    if !matches!(policy,36..=52){return}
    let current=si(105,2);
    // No free refreshes, no clairvoyance, no credit injection. An early
    // speculative card-first profile can get stuck without its hardware.
    let wanted=match policy{36|39|41|42|44|45|46|47|48|50|51|52=>10,37|40|49=>11,_=>if si(151,19)>si(151,20){10}else if si(151,20)>0{11}else{return}};
    if current==wanted{
        if (50..=52).contains(&policy)&&m.races%4!=0&&st(27)!=0{return}
        if st(168)==0{m.action(31,1);}
        if si(106,2)>=50{return}
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==wanted&&si(103,i)>si(106,2)&&si(103,i)>=service_spare_floor(50,50)).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);return}
        if st(18)>=si(111,wanted)+75&&m.action(28,wanted){
            for _ in 0..2{m.action(11,0);}
            if let Some(id)=(0..st(100)).find(|&i|si(102,i)==wanted&&si(103,i)==100).map(|i|si(101,i)){m.action(27,id);}
        }
        return
    }
    if let Some(id)=(0..st(100)).find(|&i|si(102,i)==wanted&&si(103,i)>=50).map(|i|si(101,i)){m.action(27,id);return}
    if let Some(slot)=(0..4).find(|&i|si(38,i)==8&&si(113,i)==wanted&&si(115,i)>=65&&st(18)>=si(114,i)+75){
        if m.action(26,slot){if let Some(id)=(0..st(100)).find(|&i|si(102,i)==wanted&&si(103,i)>=65).map(|i|si(101,i)){m.action(27,id);}}
    }
}
fn prepare_fuel(m:&mut Metrics,policy:u32){
    // All profiles can recover an exhausted fuel component; specialist
    // profiles compare the value of supporting hardware. No free orders.
    for family in 3..=4{
        let current=si(105,family);
        let want_upgrade=match policy{39|40|44..=52=>st(172)>0,41=>family==3&&st(172)>0,42=>family==4&&st(172)>0,43=>si(151,19)>0||si(151,20)>0,_=>false};
        if st(172)==0&&!want_upgrade&&st(27)!=0{continue}
        if (50..=52).contains(&policy)&&want_upgrade&&current==if family==3{14}else{17}&&m.races%4!=0&&st(27)!=0{continue}
        if si(174,family)==0{m.action(31,family-1);}
        let health=si(106,family);
        let wanted=if want_upgrade{if family==3{14}else{17}}else{current};
        if current==wanted&&health>=if want_upgrade{55}else{15}{continue}
        let reserve=if health==0{0}else{65};
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==wanted&&si(103,i)>(if current==wanted{health}else{0})&&si(103,i)>=service_spare_floor(if want_upgrade{55}else{15},30)).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,wanted)+reserve&&m.action(28,wanted){
            for _ in 0..2{m.action(11,0);}
            if let Some(id)=(0..st(100)).find(|&i|si(102,i)==wanted&&si(103,i)==100).map(|i|si(101,i)){m.action(27,id);}
        }
    }
}
fn prepare_cooling(m:&mut Metrics,policy:u32){
    // Baseline and all specialists can replace a failed radiator; no free parts.
    // A measured hot car can wait rather than spend; the chosen policy is fixed.
    if policy==48&&(si(177,0)>1030||si(177,1)>1200||si(177,2)>550){m.action(11,0);}
    for family in 5..=7{
        let current=si(105,family);
        let upgrade=st(172)>0&&match policy{44=>family==5,45=>family==6,46=>family==7,47|49|52=>true,_=>false};
        if !upgrade&&st(27)!=0{continue}
        if policy==52&&upgrade&&current==20+2*(family-5)&&m.races%4!=0&&st(27)!=0{continue}
        if si(174,family)==0{m.action(31,family-1);}
        let health=si(106,family);let wanted=if upgrade{20+2*(family-5)}else{current};
        if current==wanted&&health>=if upgrade{45}else{1}{continue}
        let reserve=if health==0{0}else{75};
        if let Some(id)=(0..st(100)).filter(|&i|si(102,i)==wanted&&si(103,i)>(if current==wanted{health}else{0})&&si(103,i)>=service_spare_floor(if upgrade{45}else{1},30)).max_by_key(|&i|si(103,i)).map(|i|si(101,i)){m.action(27,id);continue}
        if st(18)>=si(111,wanted)+reserve&&m.action(28,wanted){
            for _ in 0..2{m.action(11,0);}
            if let Some(id)=(0..st(100)).find(|&i|si(102,i)==wanted&&si(103,i)==100).map(|i|si(101,i)){m.action(27,id);}
        }
    }
}
fn spend_progression(m:&mut Metrics,policy:u32){
    if matches!(policy,29|31){return}
    let raw_policy=policy;let policy=preparation(policy);
    let priority:&[u32]=match raw_policy{
        32=>&[0,2,1,5,4,3],
        33=>&[3,4,0,5,2,1],
        34=>&[5,0,4,3,2,1],
        _=>match policy{
        17=>&[0,2,5,3,4,1],
        18=>&[0,1,5,4,3,2],
        19|23=>if st(35)>=2{&[1,4,3,0,2,5]}else{return},
        20|21=>&[4,3,5,2,0,1],
        22=>&[1,2,5,4,3,0],
        _=>return,
        },
    };
    // Actual paid transactions only. The same order is replayable and cannot
    // look ahead at future cards, future market listings or future seeds.
    for _ in 0..16{
        let Some(id)=priority.iter().copied().find(|&i|si(161,i)>0&&((32..=34).contains(&raw_policy)||st(159)>=si(161,i)))else{break};
        // Focused profiles save for the first not-maxed desired perk rather
        // than spending every spare point on cheaper unrelated alternatives.
        if st(159)<si(161,id){break}
        if !m.action(38,id){break}
    }
}
fn route(m:&mut Metrics,seed:u32,assists:u32,policy:u32)->bool{
    let highest=st(137);let rank=st(35);
    let plan=preparation(policy);
    let desired=if stroker_farming(){2}else if policy==24{1}else if policy==25{0}else if matches!(plan,15|16|18|19|23){rank.saturating_sub(if matches!(plan,16|19|23){2}else{1}).clamp(1,highest.saturating_sub(1).max(1))}else if policy>=3&&policy!=4&&policy!=11{0}else if policy==0{1}else{rank.saturating_sub(if policy==1||policy==4{2}else{1}).clamp(1,highest.saturating_sub(1).max(1))};
    if highest>1&&st(138)!=desired{m.action(33,desired);}
    let stage=st(5);let mut options=(0..st(2)).map(|i|{
        let id=si(3,i);let reward=si(4,i);
        let level=(0..4).find(|&j|si(64,stage*4+j)==id).map_or(2,|j|si(139,stage*4+j));
        (id,reward,level)
    }).collect::<Vec<_>>();
    options.sort_by_key(|&(id,reward,level)|{
        let safety=if reward==4{0}else if level==4{8}else{level.max(1)};
        let preference=if reward==4{0}else if matches!(policy,5|7|8|20|21)&&reward==2{1}else if policy==6&&reward==1{1}else if policy==12&&reward==3{0}else if rank==1&&reward==2{1}else if reward==1{2}else if reward==2{3}else{4};
        if stroker_farming(){
            (safety,if reward==1{0}else if reward==4{1}else{2},id)
        }else if policy==70{
            // Budget-aware impatient driver: still enters every available
            // championship, but preserves ready-to-fit cash before taking
            // another card. No waiting or future knowledge is injected.
            let cash_needed=st(18)<50;
            let reward_priority=if reward==4{0}else if cash_needed&&reward==1{1}else if !cash_needed&&reward==2{1}else if reward==1{2}else if reward==2{3}else{4};
            (safety,reward_priority,id)
        }else if policy==35{
            // Only route policy changes: seek hard ordinary races where
            // offered, not the distinct extra challenge.
            (if reward==4{0}else if level==3{1}else if reward==3{3}else{2},preference,id)
        }else if (26..=28).contains(&policy){
            // Same safety/maintenance outside routing; deliberately choose
            // the reward family first, then prefer the less difficult lane.
            let target=match policy{26=>2,27=>1,_=>3};
            (if reward==4{0}else if reward==target{1}else{2},safety,id)
        }else if policy==12{(if reward==3{0}else{1},4-level.min(4),id)}else if matches!(policy,13|22){(0,0,((id.wrapping_mul(0x9e37_79b9))^seed.wrapping_mul(0x85eb_ca6b)^m.races.wrapping_mul(0xc2b2_ae35)).rotate_left(13))}else if matches!(policy,5|6|7|8|20|21){(preference,safety,id)}else{(safety,preference,id)}
    });
    let (choice,hard)=if let Some(&(id,reward,level))=options.first(){
        if reward==4{let accepted=m.action(34,id);if accepted{m.route_choices[3]+=1;}return accepted}
        if !m.action(1,id){return false}
        if (1..=3).contains(&reward){m.route_choices[(reward-1)as usize]+=1;}
        let hard=level==3&&matches!(reward,1|2);if hard{m.hard_ordinary_selected+=1;}(reward,hard)
    }else if st(6)>0{if !m.action(1,st(47)){return false}(0,false)}
    else{return false};
    let p=m.pass(seed,assists,0);
    if p.won&&(1..=3).contains(&choice){m.route_wins[(choice-1)as usize]+=1;}
    if hard&&p.won{m.hard_ordinary_wins+=1;m.hard_ordinary_points+=st(164);}
    if st(0)==5{return false}
    if p.foul!=0{return false}
    card(m,st(35)<3,policy);
    true
}
#[derive(Default)]
struct End{result:&'static str,m:Metrics,medals:u32,rank:u32,cash:u32,start_cash:u32,days:f32,last_et:f32,last_rival:f32}
fn campaign_run_with_start(seed:u32,d:u32,a:u32,policy:u32,xp:[u32;4],meta:bool,points:u32,levels:u32)->End{
    init_with_progression(seed,d,a,xp,meta,points,levels);
    let start_cash=st(18);
    let single_car=std::env::var_os("BALANCE_SINGLE_CAR").is_some();
    if std::env::var_os("BALANCE_TRACE").is_some(){eprintln!("RUN mode={} seed={} difficulty={} assists={} policy={} meta={} single_car={}",shop_mode(),seed,d,a,policy,meta,single_car);}
    if std::env::var_os("BALANCE_RANK_TRACE").is_some(){eprintln!("RANK_RUN,{},{},{},{},{},{}",shop_mode(),seed,d,a,policy,u8::from(meta));}
    ACTIVE_POLICY.with(|p|p.set(policy));
    let plan=preparation(policy);
    let mut m=Metrics::default();let mut failed=[0u32;8];let mut last_champ=[0u32;8];let mut last=Pass::default();let mut reason="decision_limit";let mut since_unlock=0;
    let race_limit=std::env::var("BALANCE_RACE_LIMIT").ok().and_then(|v|v.parse().ok()).unwrap_or(120u32);
    let decision_limit=std::env::var("BALANCE_DECISION_LIMIT").ok().and_then(|v|v.parse().ok()).unwrap_or(500u32);
    let mut switch_retry_at=0;let mut last_state=None;let mut unchanged=0;
    for _ in 0..decision_limit{
        let fingerprint=(st(0),st(18),st(19),st(35),st(41),st(44),st(135),st(5),st(23),healthy_min(),m.races,m.actions);
        if last_state==Some(fingerprint){unchanged+=1}else{unchanged=0;last_state=Some(fingerprint)}
        if unchanged>=4{reason="policy_stalled";break}
        if st(0)==6{reason="win";break}
        if st(0)==5{reason="lost";break}
        if m.races>=race_limit{reason="race_limit";break}
        if st(0)==4{assert!(m.action(16,0));since_unlock=m.races;continue}
        if st(0)==3{m.action(37,0);continue}
        if st(23)>0{card(&mut m,st(35)<3,policy);continue}
        if st(0)==2{
            if st(69)>0&&(healthy_min()<65||si(106,1)<35){m.action(19,0);}
            if !m.action(3,0){reason="heat_blocked";break}
            if st(1)>0{let kind=if st(45)==8{2}else{1};last=m.pass(seed,a,kind);}
            if st(0)==0&&st(45)<8{let r=st(45);if st(46)&(1<<(r-1))==0{failed[r as usize]+=1;m.failed_editions+=1;m.champ_fail[(r-1)as usize]+=1;last_champ[r as usize]=m.races;}}
            continue
        }
        if shop_mode()==3&&st(199)>0{
            if st(40)>0&&si(158,1-st(41))>0&&si(143,1-st(41))>=st(44)&&m.action(14,1-st(41)){
                m.fleet_switches+=1;
                // Use the available car now, rather than repeatedly swapping
                // without advancing the clock. A real pass advances time.
                let before=m.races;
                if !route(&mut m,seed,a,policy)&&st(0)==5{reason="route_loss";break}
                if m.races==before&&st(0)==0&&st(23)==0{let time=st(19);if m.action(11,0){m.service_wait_ticks+=st(19)-time;}}
                continue
            }
            let before=st(19);if m.action(50,0){m.service_wait_ticks+=st(19)-before;continue}
            reason="workshop_blocked";break
        }
        let hot_lap=(50..=52).contains(&policy);
        if policy==51&&(si(177,0)>1000||si(177,1)>1150){m.action(11,0);}
        if st(70)>0&&(!hot_lap&&!matches!(plan,4|13|14|17|20|21|22)||st(18)<35||stroker_farming()){m.action(20,0);}
        repair_for(&mut m,if hot_lap{45}else{match plan{10|11=>80,16|19|23=>62,12=>45,13|14|17|20|21|22=>30,15|18=>68,_=>55}},hot_lap);prepare_crank(&mut m);if !stroker_farming(){specialist(&mut m,policy);prepare_parts(&mut m,policy);prepare_induction(&mut m,policy);prepare_fuel(&mut m,policy);prepare_cooling(&mut m,policy);prepare_clutch(&mut m,policy);prepare_flywheel(&mut m,policy);prepare_gears(&mut m,policy);prepare_manual_build(&mut m);prepare_chassis_parts(&mut m);}prepare_internals(&mut m);prepare_valvetrain(&mut m);prepare_ecu(&mut m);prepare_ignition(&mut m);prepare_intake(&mut m);prepare_airpath(&mut m);prepare_service(&mut m);prepare_boost_control(&mut m);prepare_shafts(&mut m);prepare_differential(&mut m);prepare_safety(&mut m);prepare_fitment(&mut m);spend_progression(&mut m,policy);
        if shop_mode()==3&&st(199)>0{continue}
        if st(27)==0{
            if st(70)>0&&m.action(20,0){continue}
            if (0..5).any(|i|si(29,i)>0)||st(86)>0||st(107)>0{if m.action(11,0){continue}}
            if st(40)>0&&(shop_mode()==0||si(158,1-st(41))>0)&&m.action(14,1-st(41))&&st(27)>0{continue}
            if recover_budget(&mut m,policy){continue}
            reason="immobilized";break
        }
        if stroker_farming(){
            if !route(&mut m,seed,a,policy){reason=if st(0)==5{"route_loss"}else{"route_blocked"};break}
            continue
        }
        let rank=st(35);let highest=st(137);let installed=st(144);
        if rank==7&&st(46)&64!=0&&(!matches!(plan,15|16|18|19|23)||m.races>=since_unlock+if matches!(plan,16|19|23){8}else{3}){
            repair(&mut m,if matches!(plan,14|17|20|21|22){30}else if plan==13{40}else{85});
            if shop_mode()==3&&st(199)>0{continue}
            if st(27)==1&&m.action(36,0){continue}
        }
        // A fresh, operable car of the appropriate rank may attempt a
        // championship. After failure, repair, obtain new perk or change
        // build through accepted actions before retrying.
        let not_done=rank>0&&st(46)&(1<<(rank-1))==0;
        let times=campaign::wheel_tier(rank).opponents;
        let pace=times[1].min(times[3])*campaign::rival_time_multiplier(true,d,rank)*if meta{campaign::META_RIVAL_FACTOR}else{1.};
        let est=st(37)as f32/1000.+0.30;
        let ready_to_enter=match plan{
            14|17|20|21|22=>true,
            15|18=>m.races>=since_unlock+3&&est<pace-0.20&&healthy_min()>=60,
            16|19=>m.races>=since_unlock+8&&est<pace-0.45&&healthy_min()>=70,
            23=>{let waited=m.races.saturating_sub(since_unlock.max(last_champ[rank as usize]));
                healthy_min()>=70&&((waited>=8&&est<pace-0.45)||(waited>=30&&est<pace+0.15)||waited>=60)},
            _=>est<pace+0.15||m.tree==0&&d==0,
        };
        if not_done&&(failed[rank as usize]==0||m.races>=last_champ[rank as usize]+2)&&ready_to_enter{
            repair(&mut m,if matches!(plan,14|17|20|21|22){25}else if plan==13{35}else if d==2{80}else{65});
            if shop_mode()==3&&st(199)>0{continue}
            if st(35)==rank&&m.action(2,rank){m.editions+=1;continue}
        }
        if !single_car&&rank<3&&highest>=2&&st(40)==0{
            if let Some(slot)=(0..4).find(|&i|si(38,i)==6&&st(18)>=si(39,i)){
                if m.action(13,slot){assert!(m.action(14,1));continue}
            }
            if st(18)>=110&&m.refresh<32{m.action(12,0);}
        }
        if rank<3&&st(40)>0&&st(41)==0&&si(143,1)>rank&&m.races>=switch_retry_at&&(si(158,1)>0||st(18)>=80){
            if m.action(14,1){repair(&mut m,55);if shop_mode()==3&&st(199)>0{continue}if st(27)==0{assert!(m.action(14,0));switch_retry_at=m.races.saturating_add(2);}else{continue}}
        }
        // Only packages permitted by current catalog unlocks; do not skip
        // the expense or artificially set the rank.
        if highest>=3&&(rank<highest||plan==23&&installed<highest&&m.races>=since_unlock+8){
            let desired=if plan==23&&rank>=highest{(installed+1).max(3).min(highest)}else{(rank+1).max(3).min(highest)};
            if desired>installed&&st(18)>=si(145,desired)&&m.action(35,desired){continue}
        }
        if !route(&mut m,seed,a,policy){reason=if st(0)==5{"route_loss"}else{"route_blocked"};break}
    }
    if std::env::var_os("BALANCE_TRACE").is_some(){eprintln!("END outcome={} races={} cash={}",reason,m.races,st(18));}
    if std::env::var_os("BALANCE_RANK_TRACE").is_some(){
        eprintln!("RANK_END,{},{},{},{},{},{},{},{},{},{}",reason,st(35),st(137),st(46),m.races,st(18),m.editions,m.failed_editions,m.perk_purchases,m.lower_rank_passes);
    }
    End{result:reason,m,medals:st(46),rank:st(35),cash:st(18),start_cash,days:st(19)as f32/8.,last_et:last.et,last_rival:last.rival}
}
fn campaign_run(seed:u32,d:u32,a:u32,policy:u32)->End{
    campaign_run_with_start(seed,d,a,policy,initial_xp(a),false,0,0)
}
fn progression(careers:u32,max_attempts:u32,policies:&[u32],diffs:&[u32],assists:&[u32]){
    println!("career,difficulty,assists,policy,meta,attempt,seed,outcome,rank,medals,run_races,run_race_ticks,run_actions,run_days,cumulative_races,cumulative_race_ticks,cumulative_actions,cumulative_days,start_xp,end_xp,start_points,end_points,start_perks,end_perks,perk_spend,perk_purchases,part_spend,part_fits,part_sales,repair_spend,package_spend,vehicle_spend,workshop_credits,waits,failed_editions,bans,rerolls,first_clear,route_rank_f_to_s,lower_rank_passes,selected_cash,selected_cards,selected_challenge,selected_mystery,won_cash,won_cards,won_challenge,ending_cash,ending_card_types,ending_card_levels,ending_active_card_types,hard_ordinary_selected,hard_ordinary_wins,hard_ordinary_points,induction_buys,induction_spend,induction_passes,active_boost_passes,fuel_buys,fuel_spend,fuel_supported_passes,fuel_limited_passes,cooling_buys,cooling_spend,cooling_all_passes,thermal_hot_passes,hot_charge_passes,peak_coolant,peak_oil,peak_intake,clutch_buys,clutch_spend,clutch_overloaded_passes,clutch_energy_kj,clutch_peak_rpm,clutch_peak_temp,flywheel_buys,flywheel_spend,light_flywheel_passes,heavy_flywheel_passes,gearbox_buys,gearbox_spend,differential_buys,differential_spend,gear_overloaded_passes,axle_overloaded_passes,lsd_passes,gear_wear_points,axle_wear_points,mechanical_dnfs,wheel_energy_kj,peak_tire_temp,peak_wheel_slip_pct,peak_diff_transfer_nm,tire_slip_wear,wheelspin_passes,brake_buys,brake_spend,rotor_work_kj,shutdown_tire_kj,brake_lock_ms,peak_brake_slip_pct,shutdown_overshoots,shutdown_hot,shutdown_boil");
    for &d in diffs{for &a in assists{for &policy in policies{for career in 0..careers{for meta in [false,true]{
        let mut xp=initial_xp(a);let(mut points,mut levels)=(0u32,0u32);let(mut races,mut ticks,mut actions,mut days)=(0u32,0u64,0u32,0f32);
        for attempt in 1..=max_attempts{
            CAREER_ATTEMPT.with(|a|a.set(attempt));
            // Matched retry seeds between the two modes. No foreknowledge
            // of which future seed will be favorable.
            let seed=std::env::var("BALANCE_CAREER_SEED_START").ok().and_then(|x|x.parse::<u32>().ok()).unwrap_or(0).wrapping_add(career).wrapping_add((attempt-1).wrapping_mul(0x9e37_79b9));
            let begin=if meta{xp}else{initial_xp(a)};
            let (begin_points,begin_levels)=if meta{(points,levels)}else{(0,0)};
            let e=campaign_run_with_start(seed,d,a,policy,begin,meta,begin_points,begin_levels);
            points=st(159);levels=st(165);
            let end:[u32;4]=std::array::from_fn(|i|de_f_driver_xp(i as u32));xp=end;
            races+=e.m.races;ticks+=e.m.race_ticks;actions+=e.m.actions;days+=e.days;
            let pack=|x:[u32;4]|x.iter().map(|v|v.to_string()).collect::<Vec<_>>().join("-");
            println!("{career},{d},{a},{policy},{meta},{attempt},{seed},{},{},{},{},{},{},{:.3},{races},{ticks},{actions},{days:.3},{},{},{begin_points},{points},{begin_levels},{levels},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}, {}, {}, {},{}, {}, {}, {}, {}, {}, {}, {},{},{},{},{},{},{},{},{},{},{},{}, {}, {}, {}, {}, {}, {}, {}, {},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",e.result,e.rank,e.medals,e.m.races,e.m.race_ticks,e.m.actions,e.days,pack(begin),pack(end),e.m.perk_spend,e.m.perk_purchases,e.m.part_spend,e.m.part_fits,e.m.part_sales,e.m.repair,e.m.package,e.m.vehicle,e.m.job,e.m.waits,e.m.failed_editions,e.m.bans,e.m.rerolls,e.result=="win",
                e.m.route_rank.iter().map(|v|v.to_string()).collect::<Vec<_>>().join("-"),e.m.lower_rank_passes,
                e.m.route_choices[0],e.m.route_choices[1],e.m.route_choices[2],e.m.route_choices[3],
                e.m.route_wins[0],e.m.route_wins[1],e.m.route_wins[2],e.cash,st(156),
                (1..=u32::from(drag_engine::card_rewards::MAX_CARD)).map(|id|si(151,id)).sum::<u32>(),(1..=u32::from(drag_engine::card_rewards::MAX_CARD)).filter(|&id|si(151,id)>0&&si(153,id)!=2).count(),e.m.hard_ordinary_selected,e.m.hard_ordinary_wins,e.m.hard_ordinary_points,e.m.induction_buys,e.m.induction_spend,e.m.induction_passes,e.m.active_boost_passes,e.m.fuel_buys,e.m.fuel_spend,e.m.fuel_supported_passes,e.m.fuel_limited_passes,e.m.cooling_buys,e.m.cooling_spend,e.m.cooling_all_passes,e.m.thermal_hot_passes,e.m.hot_charge_passes,e.m.peak_coolant,e.m.peak_oil,e.m.peak_intake,e.m.clutch_buys,e.m.clutch_spend,e.m.clutch_overloaded_passes,e.m.clutch_energy_kj,e.m.clutch_peak_rpm,e.m.clutch_peak_temp,e.m.flywheel_buys,e.m.flywheel_spend,e.m.light_flywheel_passes,e.m.heavy_flywheel_passes,e.m.gearbox_buys,e.m.gearbox_spend,e.m.differential_buys,e.m.differential_spend,e.m.gear_overloaded_passes,e.m.axle_overloaded_passes,e.m.lsd_passes,e.m.gear_wear_points,e.m.axle_wear_points,e.m.mechanical_dnfs,e.m.wheel_energy_kj,e.m.peak_tire_temp,e.m.peak_wheel_slip_pct,e.m.peak_diff_transfer_nm,e.m.tire_slip_wear,e.m.wheelspin_passes,e.m.brake_buys,e.m.brake_spend,e.m.rotor_work_kj,e.m.shutdown_tire_kj,e.m.brake_lock_ms,e.m.peak_brake_slip_pct,e.m.shutdown_overshoots,e.m.shutdown_hot,e.m.shutdown_boil);
            if e.result=="win"||!matches!(e.result,"lost"|"route_loss"){break}
        }
    }}}}}
}
fn workshop_matrix(count:u32,start:u32,policies:&[u32]){
    let modes=std::env::var("BALANCE_WORKSHOP_MODES").unwrap_or("0,1,2,3".into()).split(',').map(|x|x.parse::<u32>().unwrap()).collect::<Vec<_>>();
    let diffs=std::env::var("BALANCE_DIFFICULTIES").unwrap_or("0,1,2".into()).split(',').map(|x|x.parse::<u32>().unwrap()).collect::<Vec<_>>();
    let assists=std::env::var("BALANCE_ASSISTS").unwrap_or("0,3".into()).split(',').map(|x|x.parse::<u32>().unwrap()).collect::<Vec<_>>();
    let metas=std::env::var("BALANCE_METAS").unwrap_or("0,1".into()).split(',').map(|x|x.parse::<u32>().unwrap()).collect::<Vec<_>>();
    let families=["engine","gearbox","clutch","tires","fluids","brakes","induction","pump","injectors","radiator","oilcooler","intercooler","flywheel","differential","suspension","rims","block","piston_rods","crank","head","cam","ecu","ignition","intake_manifold","external_intake","exhaust_header","exhaust_line","oil_pump","oil_pan","water_pump","coolant_circuit","timing","wastegate","bov","nitrous","shafts","reserved36","reserved37","reserved38","reserved39","reserved40","reserved41","reserved42","reserved43","interior","fuel_tank","cage","seat","harness","panels","parachute","wing"];
    let mut header="mode,seed,difficulty,assists,policy,meta,outcome,rank,medals,races,losses,days,starting_cash,ending_cash,gross_income,gross_spend,purchase_spend,labor_spend,resale_income,package_spend,part_fits,paid_fits,diy_fits,fit_denied,service_ticks,service_wait_ticks,fleet_switches,budget_declined,duplicate_declined,mechanic_xp,mechanical_dnfs,runoffs,reward,job_income,orders,kits,balance_error".to_string();
    for f in families{header+=&format!(",{f}_buys,{f}_purchase,{f}_labor");}
    header+=",crank_pair_fits,stroker_passes,crank_wear_milli,peak_crank_load_milli,rank_passes,route_ranks,champ_failures,highest_unlocked,championship_entries,failed_editions,perk_purchases,perk_spend,part_sales,waits,lower_rank_passes,card_types,card_levels,driver_fouls,final_et,final_rival,ecu_tunes,ecu_tuned_passes,ecu_tune_spend,diff_welds,diff_tunes,diff_service_spend,advanced_diff_passes,manual_builds,manual_build_spend,manual_build_passes";
    println!("{header}");
    for &mode in &modes{assert!(mode<=3);WORKSHOP_MODE.with(|m|m.set(mode));
        for &d in &diffs{for &a in &assists{for &policy in policies{for seed in start..start+count{for &meta in &metas{
            let e=campaign_run_with_start(seed,d,a,policy,initial_xp(a),meta!=0,0,0);let m=e.m;
            let error=i64::from(e.start_cash)+m.all_income as i64-m.all_spend as i64-e.cash as i64;
            let mut row=vec![mode.to_string(),seed.to_string(),d.to_string(),a.to_string(),policy.to_string(),meta.to_string(),e.result.into(),e.rank.to_string(),e.medals.to_string(),m.races.to_string(),m.losses.to_string(),format!("{:.3}",e.days),e.start_cash.to_string(),e.cash.to_string(),m.all_income.to_string(),m.all_spend.to_string(),m.purchase_spend.to_string(),m.labor_spend.to_string(),m.resale_income.to_string(),m.package.to_string(),m.part_fits.to_string(),m.paid_fits.to_string(),m.diy_fits.to_string(),m.fit_denied.to_string(),m.service_ticks.to_string(),m.service_wait_ticks.to_string(),m.fleet_switches.to_string(),m.budget_declined.to_string(),m.duplicate_declined.to_string(),st(197).to_string(),m.mechanical_dnfs.to_string(),m.runoff.to_string(),m.reward.to_string(),m.job.to_string(),m.orders.to_string(),m.kits.to_string(),error.to_string()];
            for i in 0..families.len(){row.extend([m.buy_family[i].to_string(),m.spend_family[i].to_string(),m.labor_family[i].to_string()]);}
            let pack=|a:&[u32]|a.iter().map(|v|v.to_string()).collect::<Vec<_>>().join("-");
            row.extend([m.crank_pair_fits.to_string(),m.stroker_passes.to_string(),m.crank_wear_milli.to_string(),m.peak_crank_load_milli.to_string(),pack(&m.rank_at_pass),pack(&m.route_rank),pack(&m.champ_fail),st(137).to_string(),m.editions.to_string(),m.failed_editions.to_string(),m.perk_purchases.to_string(),m.perk_spend.to_string(),m.part_sales.to_string(),m.waits.to_string(),m.lower_rank_passes.to_string(),st(156).to_string(),(1..=u32::from(drag_engine::card_rewards::MAX_CARD)).map(|id|si(151,id)).sum::<u32>().to_string(),m.fouls.to_string(),format!("{:.3}",e.last_et),format!("{:.3}",e.last_rival),m.ecu_tunes.to_string(),m.ecu_tuned_passes.to_string(),m.ecu_tune_spend.to_string(),m.diff_welds.to_string(),m.diff_tunes.to_string(),m.diff_service_spend.to_string(),m.advanced_diff_passes.to_string(),m.manual_builds.to_string(),m.manual_build_spend.to_string(),m.manual_build_passes.to_string()]);
            println!("{}",row.join(","));
        }}}}}
    }
    WORKSHOP_MODE.with(|m|m.set(0));
}
fn main(){
    let args=std::env::args().collect::<Vec<_>>();
    if args.get(1).is_some_and(|a|a=="--workshop"){
        let count=args.get(2).and_then(|s|s.parse().ok()).unwrap_or(4);
        let start=args.get(3).and_then(|s|s.parse().ok()).unwrap_or(21100);
        let policies=args.get(4).map(|v|v.split(',').map(|s|s.parse().unwrap()).collect::<Vec<_>>()).unwrap_or(vec![14,15,22]);
        workshop_matrix(count,start,&policies);return
    }
    if args.get(1).is_some_and(|a|a=="--catalog"){
        println!("id,name,base_rarity,requirement");
        for def in drag_engine::card_rewards::DEFINITIONS{
            if def.id==drag_engine::card_rewards::BOOST&&!drag_engine::card_rewards::TURBO_CATALOGUE_AVAILABLE{continue}
            println!("{},\"{}\",{},\"{}\"",def.id,def.name.replace('"',"\"\""),def.rarity.name(),def.requirement.label().replace('"',"\"\""));
        }
        return
    }
    if args.get(1).is_some_and(|a|a=="--progression"||a=="--workshop-career"){
        if args[1]=="--workshop-career"{
            let mode=std::env::var("BALANCE_WORKSHOP_MODE").ok().and_then(|v|v.parse::<u32>().ok()).unwrap_or(2);
            assert!((1..=3).contains(&mode));WORKSHOP_MODE.with(|m|m.set(mode));
        }
        let careers=args.get(2).and_then(|s|s.parse().ok()).unwrap_or(8);
        let max_attempts=args.get(3).and_then(|s|s.parse().ok()).unwrap_or(5);
        let policies=args.get(4).map(|v|v.split(',').map(|s|s.parse().unwrap()).collect::<Vec<_>>()).unwrap_or(vec![3,5,7]);
        let diffs=std::env::var("BALANCE_DIFFICULTIES").unwrap_or("0,1".into()).split(',').map(|x|x.parse().unwrap()).collect::<Vec<_>>();
        let assists=std::env::var("BALANCE_ASSISTS").unwrap_or("0,3".into()).split(',').map(|x|x.parse().unwrap()).collect::<Vec<_>>();
        progression(careers,max_attempts,&policies,&diffs,&assists);return
    }
    let count=args.get(1).and_then(|s|s.parse::<u32>().ok()).unwrap_or(12);
    let tag=args.get(2).map(String::as_str).unwrap_or("baseline");
    let start=args.get(3).and_then(|v|v.parse::<u32>().ok()).unwrap_or(0);
    let policies=args.get(4).map(|v|v.split(',').map(|s|s.parse::<u32>().unwrap()).collect::<Vec<_>>()).unwrap_or(vec![0,1,2,3,4,5,6,7,8,9]);
    println!("tag,test,seed,difficulty,assists,policy,outcome,rank,medals,races,tree,champ,final_pass,losses,fouls,editions,failed_editions,repair,package,vehicle,job,reward,refresh,kits,orders,waits,mystery,runoff,cash,days,last_et,last_rival,cards,clutch_perk,clutch_active,tire_perk,tire_active,bans,rerolls,part_spend,part_fits,part_sales,perk_spend,perk_purchases,progression_points,progression_levels");
    let diffs=std::env::var("BALANCE_DIFFICULTIES").unwrap_or("0,1,2".into()).split(',').map(|x|x.parse::<u32>().unwrap()).collect::<Vec<_>>();
    let assists=std::env::var("BALANCE_ASSISTS").unwrap_or("0,3".into()).split(',').map(|x|x.parse::<u32>().unwrap()).collect::<Vec<_>>();
    for d in diffs{for &a in &assists{for seed in start..start+count{
        init(seed,d,a);assert!(act(1,si(3,0)));let p=drive(seed,a,1);
        println!("{tag},opener,{seed},{d},{a},0,{},{},0,1,1,0,0,{}, {},0,0,0,0,0,0,0,0,0,0,0,0,0,{},1,{:.3},{:.3},0,0,0,0,0,0,0,0,0,0,0,0,0,0",if p.won{"win"}else{"loss"},st(35),u32::from(!p.won),p.foul,st(18),p.et,p.rival);
        init(seed,d,a);assert!(act(2,1));let mut m=Metrics::default();let mut p=Pass::default();
        for _ in 0..3{assert!(act(3,0));p=m.pass(seed,a,1);}
        println!("{tag},stock_champ,{seed},{d},{a},0,{},{},{},3,0,3,0,{},{},1,{},0,0,0,0,{},0,0,0,0,0,{}, {},{:.3},{:.3},{:.3},0,0,0,0,0,0,0,0,0,0,0,0,0,0",if st(0)==4{"qualified"}else{"failed"},st(35),st(46),m.losses,m.fouls,u32::from(st(0)!=4),m.reward,m.runoff,st(18),st(19)as f32/8.,p.et,p.rival);
        for &policy in &policies{
            let e=campaign_run(seed,d,a,policy);let m=e.m;
            println!("{tag},campaign,{seed},{d},{a},{policy},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.3},{:.3},{:.3},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",e.result,e.rank,e.medals,m.races,m.tree,m.champ,m.final_pass,m.losses,m.fouls,m.editions,m.failed_editions,m.repair,m.package,m.vehicle,m.job,m.reward,m.refresh,m.kits,m.orders,m.waits,m.mystery,m.runoff,e.cash,e.days,e.last_et,e.last_rival,st(156),si(151,11),u32::from(si(151,11)>0&&si(153,11)==1),si(151,12),u32::from(si(151,12)>0&&si(153,12)==1),m.bans,m.rerolls,m.part_spend,m.part_fits,m.part_sales,m.perk_spend,m.perk_purchases,st(159),st(165));
        }
    }}}
}
