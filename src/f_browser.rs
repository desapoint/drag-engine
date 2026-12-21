//! Adapter for the offline F playtest; the numbers below are synthetic fixtures.
use std::cell::RefCell;
use crate::{
    championship::{PassTime, Standing},
    civic::STOCK,
    f_draft::{Draft, BASE_LIMITS},
    f_garage::{Component, Garage, Policy},
    f_run::{FRun, State},
    f_market::{Market,CAR_ID,REFRESH_COST},
    f_tree::{Outcome, RaceNode, RewardKind, TreeSpec, seeded_tree},
    race::{Action, Frame, Phase, Race},
    vehicle_rank::{self,Rank,Rating,Thresholds},
};
const PARTS: [Component; 5] = [Component::Engine,Component::Gearbox,Component::Clutch,Component::Tires,Component::Fluids];
const DECK: [u16; 8] = [1,2,3,4,5,6,7,8];
const FIXTURE: Policy = Policy {
    starting_credits: 24, job_credits: 12, job_ticks: 2, ticks_per_day: 8, service_ticks: 1,
    prices:[55,42,26,22,12], standard_ticks:16, express_ticks:8, express_cost:10,
    wear_per_pass: [7,5,12,8,6],
};
#[derive(Clone,Copy)]
enum Active { Tree(u16), Heat(usize) }
struct Session {
    seed:u32, difficulty:u32, assists:u32, route_model:u32, green_wait:u32, launch_delay:u32, run:FRun, garage:Garage, draft:Draft, race:Race, active:Option<Active>,
    driver_times:[f32;4], standings:Vec<Standing>, reward:u32, result:u32, reputation:u32,
    tier:u32, edition:u32, medals:u32, exhaust:u32, cards:[u16;2], market:Market,
    second:bool, modified:bool, parked_health:[u8;5], rating:Option<Rating>, pit_ticks:u32,
    revised_launch:bool, two_step:[u32;2],
}
fn state(s:State)->u32 { match s { State::Free=>0,State::TreePass=>1,State::Championship{..}=>2,
    State::ChampionshipTie=>3,State::Qualified(_)=>4,State::RunLost=>5 } }
fn prize(r:RewardKind)->u32 { match r {RewardKind::Credits=>1,RewardKind::PartCards=>2} }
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
            seed,difficulty,assists,route_model,green_wait:0,launch_delay:0,run:FRun::new(tree).unwrap(),
            garage:Garage::new(FIXTURE).unwrap(),draft:Draft::new(seed.into(),BASE_LIMITS),
            race:Race::new(seed,STOCK,19.4,1.),active:None,driver_times:[0.,18.7,16.8,19.8],
            standings:vec![],reward:0,result:0,reputation:0,tier:1,edition:1,medals:0,exhaust:0,cards:[0;2],market:Market::new(seed),
            second:false,modified:false,parked_health:[100;5],rating:None,pit_ticks:0,revised_launch:true,two_step:[0;2],
        };
        s.rate(); s
    }
    fn tuning_points(&self)->u16 { self.cards[usize::from(self.modified)] }
    fn build_for_points(&self,points:u16)->crate::race::CarSpec {
        crate::race::CarSpec {
            power: STOCK.power + 0.007 * f32::from(points) + if self.modified {0.23}else{0.},
            grip: STOCK.grip + if self.modified {0.024}else{0.},
            ..STOCK
        }
    }
    fn build(&self)->crate::race::CarSpec { self.build_for_points(self.tuning_points()) }
    fn rating_for(&self,healthy:crate::race::CarSpec)->Option<Rating> {
        let current=self.garage.current_setup(healthy);
        let test=Thresholds::new([16.15,14.5,13.5,12.5,11.5,10.5]).unwrap();
        let mut rating=vehicle_rank::estimate(healthy,current.unwrap_or(healthy),5,test);
        if current.is_none() {
            if let Some(r)=rating.as_mut() {r.current_et_seconds=None;}
        }
        rating
    }
    fn rate(&mut self) { self.rating=self.rating_for(self.build()); }
    fn rotate_market(&mut self) {
        let weak=(0..PARTS.len()).min_by_key(|&i|self.garage.condition(PARTS[i]))
            .filter(|&i|self.garage.condition(PARTS[i])<100);
        self.market.rotate(weak,self.second);
    }
    fn advance_tree(&mut self)->bool {
        if self.tier!=1 || self.run.state()!=State::Qualified(Rank::F) {return false;}
        let salt=self.run.path_signature(self.garage.time());
        let mut variant=self.seed ^ salt.wrapping_mul(0x9e3779b9);
        variant ^= variant>>16;
        let base = 20 + (variant%4) as u16 * 10;
        use RewardKind::{Credits as C,PartCards as P};
        let forks=if variant&4==0 { [C,P] } else { [P,C] };
        let tree=if self.route_model==2 {seeded_tree(variant,base,65)}else{expanded_tree(base,forks,[forks[1],forks[0]],65)};
        self.run=FRun::new(tree).expect("valid E fixture");
        self.tier=2;self.reputation=0;self.standings.clear();
        self.result=0;self.reward=0;
        true
    }
    fn rival_scale(&self)->f32 { [1.08,1.,0.92][self.difficulty as usize] }
    fn prepare(&mut self, a:Active, et:f32) {
        let healthy=self.build();
        let tuning=self.garage.current_setup(healthy).expect("checked operability");
        let i=match a {Active::Tree(id)=>u32::from(id),Active::Heat(other)=>32+other as u32};
        let stage_seed=self.seed ^ i.wrapping_mul(6107);
        self.race=Race::new(stage_seed,tuning,et,1.);
        self.race.configure_launch(self.revised_launch,self.two_step[usize::from(self.modified)]);
        self.race.set_rival_reaction([0.22,0.13,0.075][self.difficulty as usize]);
        self.green_wait=0;
        self.launch_delay=15+stage_seed.rotate_left(15)%10;
        self.active=Some(a);self.result=0;self.reward=0;
    }
    fn drain_ai(&mut self) {
        while let Some((a,b))=self.run.next_pairing() {
            if a==0 || b==0 { break; }
            self.run.report_next_heat(time(self.driver_times[a]),time(self.driver_times[b])).unwrap();
        }
        self.standings=self.run.standings().unwrap_or_default();
        if state(self.run.state()) != 2 { self.garage.set_in_event(false); }
    }
    fn action(&mut self, op:u32,arg:u32)->bool {
        if self.active.is_some() { return false; }
        if matches!(op,8..=10) {
            if matches!(op,8..=9) && !(1..=8).contains(&arg) {return false;}
            return match op {8=>self.draft.choose(arg as u16).map(|_|{let slot=&mut self.cards[usize::from(self.modified)]; *slot=slot.saturating_add(arg as u16).min(32);self.rate();}).is_ok(),
                9=>self.draft.ban(arg as u16).is_ok(),10=>self.draft.reroll().is_ok(),_=>false};
        }
        if self.draft.visible().is_some() { return false; }
        if op==16 {return self.advance_tree();}
        let free=self.run.state()==State::Free;
        let ready=self.garage.can_start_pass();
        match op {
            17 if free && (arg==0 || (1_500..=self.build().redline as u32-100).contains(&arg))=>{
                self.two_step[usize::from(self.modified)]=arg;true
            },
            1 if free && ready && (1..=u32::from(u16::MAX)).contains(&arg) => {
                if self.run.begin_tree_pass(arg as u16,self.reputation).is_err() {return false;}
                let local=if self.route_model==2 && arg!=u32::from(self.run.rival_id()) {
                    [1.,2.5,4.,5.5,7.][self.run.stages_done().min(4)]
                }else if arg>=100 {match arg%10 {1|2=>4.,3=>6.,_=>7.}} else {(arg%10) as f32};
                let et=if self.tier==1 {20.8-local*0.13} else {20.7-local*0.45};
                self.prepare(Active::Tree(arg as u16),et*self.rival_scale());true
            },
            2 if free && ready => {
                let (edition,rank,times) = match arg {
                    0 | 1 if self.tier==1 && self.medals&1==0 => (1,Rank::F,[0.,18.7,16.8,19.8]),
                    2 => (2,Rank::E,[0.,17.55,15.0,17.9]),
                    _=>return false,
                };
                let Some(car)=self.rating.map(|r|r.rank) else {return false;};
                if self.run.start_rank_edition(rank,car,true).is_err() {return false;}
                self.edition=edition;self.driver_times=times.map(|t|t*self.rival_scale());
                self.garage.set_in_event(true); self.result=0; self.reward=0;self.pit_ticks=0;
                self.drain_ai(); true
            },
            3 => {
                let Some((0,b))=self.run.next_pairing() else {return false;};
                self.pit_ticks=0;
                if ready {self.prepare(Active::Heat(b),self.driver_times[b]);}
                else {self.run.report_next_heat(PassTime::NoTime,time(self.driver_times[b])).unwrap();
                    self.result=3; self.drain_ai();}
                true
            },
            4 if free && arg<2 => {self.exhaust=arg;true},
            5 if free => self.garage.shop_job().is_ok(),
            6 if free && (arg & !0x107)==0 => PARTS.get((arg&7) as usize).is_some_and(|&c|self.garage.place_order(c,arg&0x100!=0).is_ok()),
            7 if free => {
                if !PARTS.get(arg as usize).is_some_and(|&c|self.garage.install(c).is_ok()) {return false;}
                self.rate();true
            },
            11 if free => self.garage.wait_day().is_ok(),
            12 if free => {
                if self.garage.debit(REFRESH_COST).is_err() {return false;}
                self.rotate_market();true
            },
            13 if free => {
                let Some(l)=self.market.listing(arg as usize) else {return false;};
                if l.id==CAR_ID {
                    if self.second || self.garage.debit(l.price).is_err() {return false;}
                    self.second=true;
                } else if self.garage.buy_stock(PARTS[(l.id-1) as usize],l.price).is_err() {return false;}
                self.market.remove(arg as usize);true
            },
            14 if free && self.second && arg<=1 && self.modified!=(arg==1) => {
                self.garage.swap_condition(&mut self.parked_health);self.modified=arg==1;self.rate();true
            },
            15 if state(self.run.state())==2 && self.pit_ticks>0 => {
                let Some(&part)=PARTS.get(arg as usize) else {return false;};
                let Ok(left)=self.garage.pit_service(part,self.pit_ticks) else {return false;};
                self.pit_ticks=left;self.rate();true
            },
            _=>false,
        }
    }
    fn step(&mut self, cmd:u32, throttle:f32) {
        let Some(active)=self.active else {return;};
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
            Phase::Racing if self.assists&2!=0 => {
                if f.gear<5 && f.rpm>=f.shift_low+(f.shift_high-f.shift_low)*0.65 { Action::Shift }
                else {Action::None}
            },
            Phase::Racing if cmd==2 && f.gear<5=>Action::Shift,
            _=>Action::None
        };
        let Some(slip)=self.race.step_controlled(input,throttle).result else {return;};
        let pass=PassTime::from_slip(slip).unwrap_or(PassTime::NoTime);
        self.active=None;
        self.garage.record_pass(); self.rate();
        let won=slip.foul==0 && slip.et<slip.rival_et;
        self.result=if slip.foul!=0 {3} else if won {1} else {2};
        match active {
            Active::Tree(id)=>match self.run.report_tree_pass(id,won).unwrap() {
                Outcome::StageWon(kind)=>{
                    self.rotate_market();
                    self.reward=prize(kind);
                    self.reputation=self.reputation.saturating_add(10);
                    if kind==RewardKind::Credits {self.garage.award(18);}
                    else {self.draft.open(&DECK).expect("fixture pool has enough cards");}
                },
                Outcome::RivalWon=>{self.rotate_market();self.result=4;self.garage.award(25);},
                Outcome::RunLost=>{},
            },
            Active::Heat(b)=>{
                self.run.report_next_heat(pass,time(self.driver_times[b])).unwrap();
                self.drain_ai();
                self.pit_ticks=if state(self.run.state())==2 {FIXTURE.service_ticks} else {0};
                if let State::Qualified(rank)=self.run.state() {
                    self.medals |= if rank==Rank::F {1} else {2};
                    self.reputation=self.reputation.saturating_add(35);
                    self.rotate_market();
                    if let Some(p)=self.standings.iter().find(|s|s.driver==0) {
                        self.garage.award(if p.place==1 {50} else {35});
                    }
                }
            }
        }
    }
    fn status(&self,k:u32,i:u32)->u32 {
        let options=if matches!(k,2..=4) {self.run.tree_options()} else {Vec::new()};let j=i as usize;
        let ready=self.garage.can_start_pass();
        let cards=self.draft.visible().unwrap_or(&[]);
        let standing=self.standings.get(j);
        let part=PARTS.get(j).copied();
        match k {
            0=>state(self.run.state()),1=>self.active.is_some().into(),
            2=>if ready && cards.is_empty(){options.len() as u32}else{0},3=>options.get(j).map_or(0,|n|n.id.into()),
            4=>options.get(j).map_or(0,|n|prize(n.reward_kind)),5=>self.run.stages_done() as u32,
            6=>(ready && cards.is_empty() && self.run.rival_available(self.reputation)).into(),7=>self.reward,8=>self.result,
            9=>self.standings.len() as u32,10=>standing.map_or(0,|s|1+s.driver as u32),
            11=>standing.map_or(0,|s|s.place as u32),12=>standing.map_or(0,|s|s.points.into()),
            13=>standing.and_then(|s|s.best_micros).unwrap_or(0),
            14=>standing.and_then(|s|s.qualified).map_or(0,|b|if b {1}else{2}),
            15=>self.exhaust,17=>self.reputation,
            18=>self.garage.credits(),19=>self.garage.time().min(u32::MAX as u64) as u32,
            20=>part.map_or(0,|p|self.garage.condition(p).into()),21=>part.map_or(0,|p|self.garage.stock(p).into()),
            22=>part.map_or(0,|p|self.garage.quote_order(p,false).0),23=>cards.len() as u32,
            24=>cards.get(j).copied().unwrap_or(0).into(),25=>self.draft.bans_left().into(),
            26=>self.draft.rerolls_left().into(),27=>ready.into(),28=>part.map_or(0,|p|self.garage.quote_order(p,true).0),
            29=>part.and_then(|p|self.garage.orders().iter().filter(|o|o.component==p).map(|o|o.ready_at).min())
                .map_or(0,|t|t.saturating_sub(self.garage.time()).min(u32::MAX as u64) as u32),
            30=>FIXTURE.ticks_per_day,31=>FIXTURE.job_ticks,32=>FIXTURE.job_credits,
            33=>FIXTURE.standard_ticks,34=>FIXTURE.express_ticks,
            35=>self.rating.map_or(0,|r|r.rank as u32+1),
            36=>self.rating.map_or(0,|r|(r.healthy_et_seconds*1000.).round() as u32),
            37=>self.rating.and_then(|r|r.current_et_seconds).map_or(0,|t|(t*1000.).round() as u32),
            38=>self.market.listing(j).map_or(0,|l|u32::from(l.id)),
            39=>self.market.listing(j).map_or(0,|l|l.price),
            40=>self.second.into(),41=>self.modified.into(),42=>REFRESH_COST,43=>self.pit_ticks,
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
#[no_mangle] pub extern "C" fn de_f_launch_model(version:u32)->u32 {
    if !matches!(version,1|2) {return 0;}
    HOST.with(|h| {
        let mut h=h.borrow_mut();
        h.revised_launch=version==2;
        let target=h.two_step[usize::from(h.modified)];
        h.race.configure_launch(version==2,target);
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
        11=>f.shift_low,12=>f.shift_high,13=>f.result.map_or(0.,|s|s.foul as f32),14=>f.result.map_or(0.,|s|s.rival_et),15=>h.race.start_ambers() as f32,16=>h.race.rollout_metres(),17=>f.slip,_=>0.
    }})
}

#[no_mangle] pub extern "C" fn de_f_slip(key:u32,lane:u32)->f32 {
    HOST.with(|h|h.borrow().race.timing_value(key,lane!=0))
}

#[no_mangle] pub extern "C" fn de_f_rival_timing(key:u32)->f32 {
    HOST.with(|h|h.borrow().race.rival_timing_value(key))
}
