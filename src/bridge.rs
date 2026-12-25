//! Small numeric ABI shared by the web UI and its AudioWorklet.
//! Two Wasm instances keep audio on its own thread. No JS callbacks from Rust.
use std::cell::RefCell;
use crate::{audio::Audio, career_car, progression::Campaign, race::{Action, Frame, Phase, Race}};

struct Host {
    race: Race,
    campaign: Campaign,
    frame: Frame,
    seed: u32,
    attempt: u32,
    save: String,
    incoming: Vec<u8>,
    audio: Option<Audio>,
    pcm: Box<[f32; 2048]>,
}
impl Host {
    fn new(seed: u32, car: u32) -> Self {
        let campaign = Campaign::new(seed, car.min(1));
        let race = Race::new(seed, career_car(&campaign), campaign.rival_et(), 1.0);
        let frame = race.frame();
        Self { race,campaign,frame,seed,attempt:0,save:String::new(),incoming:Vec::new(),audio:None,pcm:Box::new([0.;2048]) }
    }
    fn rebuild(&mut self) {
        let track = self.campaign.surface_grip();
        self.race = Race::new(self.seed ^ self.campaign.round.wrapping_mul(0x9e3779b9) ^ self.attempt, career_car(&self.campaign),self.campaign.rival_et(),track);
        self.frame = self.race.frame();
    }
}
thread_local! { static HOST:RefCell<Host> = RefCell::new(Host::new(307,0)); }

#[no_mangle]
pub extern "C" fn de_new(seed: u32, car: u32) {
    HOST.with(|h| { let mut h=h.borrow_mut(); h.seed=seed; h.attempt=0;
        h.campaign=Campaign::new(seed,car.min(1)); h.rebuild(); });
}
#[no_mangle]
pub extern "C" fn de_step(code: u32) -> u32 {
    HOST.with(|h| {
        let mut h=h.borrow_mut();
        if h.campaign.state!=0 { return 0; }
        let a=match code {1=>Action::Stage,2=>Action::Launch,3=>Action::Shift,_=>Action::None};
        h.frame=h.race.step(a);
        if let Some(r)=h.frame.result { h.campaign.report(r.won,r.et); }
        h.frame.event
    })
}
#[no_mangle]
pub extern "C" fn de_frame(key: u32) -> f32 {
    HOST.with(|h| {
        let h=h.borrow(); let f=h.frame;
        match key {
          0=>f.tick as f32,1=>f.phase as u32 as f32,2=>f.green as u32 as f32,3=>f.rpm,4=>f.load,
          5=>f.speed,6=>f.distance,7=>f.rival_distance,8=>f.shift_low,9=>f.shift_high,
          10=>f.elapsed,11=>f.reaction,12=>f.slip,13=>f.gear as f32,14=>f.engine_on as u32 as f32,
          15=>f.shift_grade as f32,16=>f.result.map_or(0.,|r| if r.won {1.} else {-1.}),
          17=>f.result.map_or(0.,|r|r.foul as f32),18=>f.result.map_or(0.,|r|r.clean_shifts as f32),
          19=>f.result.map_or(0.,|r|r.trap),20=>f.result.map_or(h.campaign.rival_et(),|r|r.rival_et),_=>0.,
        }
    })
}
#[no_mangle]
pub extern "C" fn de_career(key: u32)->u32 {
    HOST.with(|h| {
        let h=h.borrow();let c=&h.campaign;
        match key {0=>c.state,1=>c.round,2=>c.chips,3=>c.car,4=>c.rerolls,5=>c.perk_rank,6=>c.district(),_=>0}
    })
}
#[no_mangle]
pub extern "C" fn de_offer(i: u32)->u32 {
    HOST.with(|h| h.borrow().campaign.offers().get(i as usize).copied().unwrap_or(u32::MAX))
}
#[no_mangle]
pub extern "C" fn de_draft(i: u32)->u32 {
    HOST.with(|h| {let mut h=h.borrow_mut(); if !h.campaign.draft(i){return 0;} h.rebuild(); 1})
}
#[no_mangle]
pub extern "C" fn de_reroll()->u32 {
    HOST.with(|h| h.borrow_mut().campaign.reroll().into())
}
#[no_mangle]
pub extern "C" fn de_spend()->u32 {
    HOST.with(|h| {let mut h=h.borrow_mut();
        if !h.campaign.spend() {return 0;}
        if h.frame.phase==Phase::Ready {h.rebuild();}1})
}
#[no_mangle]
pub extern "C" fn de_continue()->u32 {
    HOST.with(|h| {let mut h=h.borrow_mut(); if !matches!(h.campaign.state,2|3){return 0;}
        let seed=h.seed.wrapping_add(h.attempt.wrapping_add(1).wrapping_mul(101));let car=h.campaign.car;
        h.campaign.next_run(seed,car);
        if h.campaign.state!=0{return 0;}
        h.attempt=h.attempt.wrapping_add(1);h.rebuild();1})
}
#[no_mangle]
pub extern "C" fn de_save_len()->u32 {
    HOST.with(|h| {let mut h=h.borrow_mut();
        h.save=format!("DE1/{}/{}/{}",h.seed,h.attempt,h.campaign.export());h.save.len() as u32})
}
#[no_mangle]
pub extern "C" fn de_save_byte(i:u32)->u32 {
    HOST.with(|h| h.borrow().save.as_bytes().get(i as usize).copied().unwrap_or(0).into())
}
#[no_mangle]
pub extern "C" fn de_load_reset() { HOST.with(|h|h.borrow_mut().incoming.clear()); }
#[no_mangle]
pub extern "C" fn de_load_byte(v:u32) {
    HOST.with(|h| {let mut h=h.borrow_mut();if h.incoming.len()<16_384 {h.incoming.push(if v<=127{v as u8}else{255});}});
}
#[no_mangle]
pub extern "C" fn de_load()->u32 {
    HOST.with(|h| {
        let mut h=h.borrow_mut();
        let Ok(text)=std::str::from_utf8(&h.incoming) else {return 0};
        let mut parts=text.splitn(4,'/');
        if parts.next()!=Some("DE1"){return 0;}
        let Some(seed)=parts.next().and_then(|s|s.parse().ok()) else{return 0};
        let Some(attempt)=parts.next().and_then(|s|s.parse().ok()) else{return 0};
        let Some(c)=parts.next().and_then(Campaign::import) else{return 0};
        if c.car>1{return 0;}
        h.campaign=c;h.seed=seed;h.attempt=attempt;h.rebuild();1
    })
}
#[no_mangle]
pub extern "C" fn de_audio_init(rate:u32,kind:u32) {
    HOST.with(|h|h.borrow_mut().audio=Some(Audio::new(rate,kind)));
}
#[no_mangle]
pub extern "C" fn de_audio_update(rpm:f32,load:f32,slip:f32,on:u32,event:u32) {
    HOST.with(|h| {if let Some(a)=&mut h.borrow_mut().audio {a.update(rpm,load,slip,on!=0,event);}});
}
#[no_mangle]
pub extern "C" fn de_audio_update_with_speed(rpm:f32,load:f32,slip:f32,on:u32,event:u32,road_mps:f32) {
    HOST.with(|h| {if let Some(a)=&mut h.borrow_mut().audio {a.update_with_speed(rpm,load,slip,on!=0,event,road_mps);}});
}
#[no_mangle]
pub extern "C" fn de_audio_induction(kind:u32,pressure:f32){HOST.with(|h|{if let Some(a)=&mut h.borrow_mut().audio{a.set_induction(kind,pressure);}});}
#[no_mangle] pub extern "C" fn de_audio_induction_mix(gain:f32){HOST.with(|h|{if let Some(a)=&mut h.borrow_mut().audio{a.set_induction_mix(gain);}});}
#[no_mangle]
pub extern "C" fn de_audio_mix(engine:f32,aux:f32) {
    HOST.with(|h| {if let Some(a)=&mut h.borrow_mut().audio {a.set_mix(engine,aux);}});
}
#[no_mangle]
pub extern "C" fn de_audio_runner(id:u32,len:f32)->u32 {
    HOST.with(|h| h.borrow_mut().audio.as_mut().is_some_and(|a|a.set_runner(id,len)).into())
}
#[no_mangle]
pub extern "C" fn de_audio_block(count:u32)->usize {
    HOST.with(|h| {
        let mut h=h.borrow_mut();
        let Host {audio,pcm,..}=&mut *h;
        if let Some(a)=audio {for x in pcm.iter_mut().take(count as usize) {*x=a.sample();}}
        pcm.as_ptr() as usize
    })
}

#[no_mangle]
pub extern "C" fn de_fork(i:u32)->u32 {
    HOST.with(|h|{let mut h=h.borrow_mut();if !h.campaign.choose_branch(i){return 0;}h.rebuild();1})
}
#[no_mangle]
pub extern "C" fn de_reward(kind:u32)->u32 {
    HOST.with(|h|{let mut h=h.borrow_mut();if !h.campaign.take_reward(kind){return 0;}h.rebuild();1})
}
#[no_mangle]
pub extern "C" fn de_detail(group:u32,index:u32,key:u32)->f32 {
    HOST.with(|h|{let h=h.borrow();let c=&h.campaign;
        match group {
            0=>crate::progression::PARTS.get(index as usize).and_then(|x|x.1.get(key as usize)).copied().unwrap_or(0.),
            1=>c.branch_options().get(index as usize).map_or(0.,|x|if key==0{x.1}else{x.2}),
            2=>c.tuning().get(key as usize).copied().unwrap_or(0.),
            3=>{if key==0 {c.surface_grip()} else {crate::progression::RIVALS.len() as f32}},
            _=>0.
        }
    })
}
#[no_mangle]
pub extern "C" fn de_text(group:u32,index:u32,i:u32)->u32 {
    HOST.with(|h|{
        let h=h.borrow(); let c=&h.campaign;
        let s=match group {
           0=>crate::CARS.get(index as usize).map_or("",|x|x.name),
           1=>crate::progression::PARTS.get(index as usize).map_or("",|x|x.0),
           2=>c.rival_name(),
           3=>crate::progression::DISTRICTS.get(c.district() as usize).copied().unwrap_or(""),
           4=>c.branch_options().get(index as usize).map_or("",|x|x.0),
           _=>"",
        };
        s.as_bytes().get(i as usize).copied().unwrap_or(0).into()
    })
}

#[no_mangle]
pub extern "C" fn de_audio_model(rate:u32,model:u32,variant:u32){
    HOST.with(|h|h.borrow_mut().audio=Some(Audio::for_model(rate,model,variant)));
    de_audio_mix(0.84,0.);
}
#[no_mangle]
pub extern "C" fn de_audio_civic(rate:u32, variant:u32) {
    de_audio_init(rate,4);
    de_audio_civic_exhaust(variant);
    de_audio_mix(0.84,0.);
}
#[no_mangle]
pub extern "C" fn de_audio_civic_exhaust(variant:u32) {
    HOST.with(|h| {
        if let Some(a)=h.borrow_mut().audio.as_mut() {
            a.set_exhaust(if variant==1 {crate::civic::FREER_FLOW} else {crate::civic::FACTORY_STYLE});
        }
    });
}
