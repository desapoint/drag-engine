//! Presentation-side event journal. The existing Rust rules remain authority.
use drag_engine::{session::*,economy::EconomyVersion};
use serde::{Serialize,Deserialize};
use crate::run_history::{self,Record,Outcome};
pub const RULESET_VERSION:u32=29;
// A dollar journal must not be interpreted as credits by an older binary.
// Existing rules-29 journals retain their exact historical economy.
pub const DOLLAR_RULESET_VERSION:u32=30;
// Candidate on the unreleased economy branch; retain historical journal IDs.
pub const NEW_ECONOMY:EconomyVersion=EconomyVersion::DollarV1;
pub const CURRENT_RULESET_VERSION:u32=DOLLAR_RULESET_VERSION;
pub fn rules_economy(rules:u32)->Option<EconomyVersion>{match rules{RULESET_VERSION=>Some(EconomyVersion::LegacyCredits),DOLLAR_RULESET_VERSION=>Some(EconomyVersion::DollarV1),_=>None}}
fn is_zero(v:&u32)->bool{*v==0}
fn unknown_rules()->u32{0}
fn is_false(v:&bool)->bool{!*v}
fn default_starter()->u32{1}
fn is_default_starter(v:&u32)->bool{*v==1}
// No cumulative run/event cap. Individual tick records are bounded by
// the run-length encoder; storage failures are handled by JournalStore.
pub const DEFAULT_PAINT:[[u32;8];2]=[[0;8],[2,2,0,0,1,1,1,2]];
// Values 0..4 retain the original palette and save representation. Explicit
// RGB uses a disjoint tagged range, including exact black.
pub const CUSTOM_PAINT:u32=0x01000000;
pub const PAINT_RGB:[[u8;3];5]=[[34,180,182],[224,117,67],[179,162,107],[167,134,220],[215,225,234]];
pub fn valid_paint(color:u32)->bool{color<5||(CUSTOM_PAINT..=0x01ffffff).contains(&color)}
pub fn custom_paint(rgb:[u8;3])->u32{CUSTOM_PAINT|u32::from(rgb[0])<<16|u32::from(rgb[1])<<8|u32::from(rgb[2])}
pub fn paint_rgb(color:u32)->[u8;3]{if color<5{PAINT_RGB[color as usize]}else if valid_paint(color){[(color>>16)as u8,(color>>8)as u8,color as u8]}else{PAINT_RGB[0]}}
fn default_paint()->[[u32;8];2]{DEFAULT_PAINT}
#[derive(Clone,Copy,Serialize,Deserialize,Debug,PartialEq,Eq)]
pub enum Event { Action(u32,u32), Ticks(u32,u32,u32) }
#[derive(Clone,Serialize,Deserialize,Debug,PartialEq,Eq)]
pub struct Save {
    #[serde(default="unknown_rules")] pub rules_version:u32,
    #[serde(default,skip_serializing_if="is_zero")] pub economy_version:u32,
    #[serde(default,skip_serializing_if="Option::is_none")] pub incompatible_raw:Option<serde_json::Value>,
    #[serde(default,skip_serializing_if="Option::is_none")] pub legacy_key:Option<String>,
    pub name:String,pub seed:u32,pub difficulty:u32,pub assists:u32,
    #[serde(default="default_starter",skip_serializing_if="is_default_starter")] pub starter_model:u32,
    #[serde(default)] pub meta:bool,
    #[serde(default)] pub start_xp:[u32;4],
    #[serde(default)] pub start_progression_points:u32,
    #[serde(default)] pub start_progression_levels:u32,
    #[serde(default)] pub started_ms:u64,
    #[serde(default,skip_serializing_if="Option::is_none")] pub terminal:Option<Record>,
    #[serde(default,skip_serializing_if="Vec::is_empty")] pub history:Vec<Record>,
    #[serde(default,skip_serializing_if="is_false")] pub archive_only:bool,
    #[serde(default,skip_serializing_if="is_false")] pub migration_claimed:bool,
    #[serde(default,skip_serializing_if="is_false")] pub archived_by_v29:bool,
    #[serde(default)] pub events:Vec<Event>,
    #[serde(default="default_paint")] pub paint:[[u32;8];2],
    #[serde(default,skip_serializing_if="std::collections::BTreeMap::is_empty")] pub platform_paint:std::collections::BTreeMap<u32,u32>,
}
impl Save {
    pub fn new(name:String,seed:u32,difficulty:u32,assists:u32)->Self{
        Self{rules_version:RULESET_VERSION,economy_version:0,incompatible_raw:None,legacy_key:None,name,seed,difficulty,assists,starter_model:1,meta:false,start_xp:[0;4],start_progression_points:0,start_progression_levels:0,started_ms:run_history::now_ms(),terminal:None,history:Vec::new(),archive_only:false,migration_claimed:false,archived_by_v29:false,events:Vec::new(),paint:DEFAULT_PAINT,platform_paint:Default::default()}
    }
    pub fn new_with_economy(name:String,seed:u32,difficulty:u32,assists:u32,version:EconomyVersion)->Self{
        let mut s=Self::new(name,seed,difficulty,assists);
        s.economy_version=version as u32;
        if version==EconomyVersion::DollarV1{s.rules_version=DOLLAR_RULESET_VERSION;}
        s
    }
    pub fn economy(&self)->Option<EconomyVersion>{
        EconomyVersion::from_id(self.economy_version).filter(|&v|rules_economy(self.rules_version)==Some(v))
    }
    /// Apply only at an explicit new purchase; legacy journal restoration
    /// continues to use historical model identities without a newer seed gate.
    pub fn select_new_starter(&mut self,model:u32)->bool{
        let Some(version)=self.economy()else{return false};
        if !self.events.is_empty()||!drag_engine::vehicle_platform::starter_offers(self.seed).iter().any(|o|o.model as u32==model&&version.starter_remaining(*o).is_some()){return false}
        self.starter_model=model;true
    }
    pub fn valid(&self)->bool{
        !self.archive_only&&self.economy().is_some()&&self.incompatible_raw.is_none()&&!self.name.trim().is_empty()&&self.name.chars().count()<=32&&self.difficulty<=2&&self.assists<=3&&u16::try_from(self.starter_model).ok().and_then(drag_engine::vehicle_platform::ModelId::from_id).and_then(drag_engine::vehicle_platform::StarterOffer::by_model).is_some()&&
        drag_engine::run_progression::Progression::from_start(self.meta,self.start_progression_points,self.start_progression_levels).is_some()&&self.start_xp.iter().all(|&xp|xp<=drag_engine::driver_progress::MAX_XP)&&(self.meta||self.start_xp==[0;4])&&
        self.start_xp[if self.assists&1==0{2}else{0}]==0&&self.start_xp[if self.assists&2==0{3}else{1}]==0&&
        self.paint.iter().flatten().all(|&color|valid_paint(color))&&
        self.platform_paint.iter().all(|(&id,&color)|id<=65535&&(CUSTOM_PAINT..=0x01ffffff).contains(&color))&&
        self.events.iter().all(|e|match *e{Event::Action(op,arg)=>op<=105&&arg<=65535,Event::Ticks(n,cmd,throttle)=>(1..=12000).contains(&n)&&cmd<=6&&cmd&3<=2&&throttle<=100})
    }
    /// Only v28 banked values have an established compatible schema. No
    /// event replay or unbanked current-run award extraction is performed.
    pub fn migration_bank(&self)->Option<([u32;4],u32,u32)>{
        if !self.archive_only||self.migration_claimed||self.rules_version!=28||self.legacy_key.is_some()
            ||self.name.trim().is_empty()||self.name.chars().count()>32||self.difficulty>2||self.assists>3
            ||!self.meta||self.start_xp.iter().any(|&x|x>drag_engine::driver_progress::MAX_XP)
            ||self.start_xp[if self.assists&1==0{2}else{0}]!=0||self.start_xp[if self.assists&2==0{3}else{1}]!=0
            ||drag_engine::run_progression::Progression::from_start(true,self.start_progression_points,self.start_progression_levels).is_none(){return None}
        // Decode a genuinely typed original, never award from synthesized metadata.
        let original:Save=serde_json::from_value(self.incompatible_raw.clone()?).ok()?;
        if original.archive_only||original.migration_claimed||original.rules_version!=28||original.meta!=self.meta
            ||original.start_xp!=self.start_xp||original.start_progression_points!=self.start_progression_points
            ||original.start_progression_levels!=self.start_progression_levels||original.assists!=self.assists{return None}
        Some((self.start_xp,self.start_progression_points,self.start_progression_levels))
    }
    pub fn migration_fresh(&self,seed:u32)->Option<Self>{
        let (xp,points,levels)=self.migration_bank()?;
        let mut s=Self::new_with_economy(self.name.clone(),seed,self.difficulty,self.assists,NEW_ECONOMY);
        s.meta=true;s.start_xp=xp;s.start_progression_points=points;s.start_progression_levels=levels;
        let offers=drag_engine::vehicle_platform::starter_offers(seed);
        s.starter_model=offers.iter().find(|o|o.model as u32==self.starter_model).unwrap_or(&offers[0]).model as u32;
        Some(s)
    }

    pub fn restore_base(&self)->bool{
        if !self.valid()||de_f_configure_starter_economy(self.seed,self.difficulty,self.assists,2,self.starter_model,self.economy_version)==0||de_f_reward_model(3)==0||de_f_launch_model(3)==0||de_f_driver_start(self.start_xp[0],self.start_xp[1],self.start_xp[2],self.start_xp[3])==0||de_f_progression_start(u32::from(self.meta),self.start_progression_points,self.start_progression_levels)==0{return false}
        true
    }
    pub fn restore(&self)->bool{
        if !self.restore_base(){return false}
        for e in &self.events{
            match *e{
                Event::Action(op,arg)=>if de_f_action(op,arg)==0{return false},
                Event::Ticks(n,cmd,g)=>for _ in 0..n{if de_f_status(1,0)==0{return false}de_f_tick(cmd,g as f32/100.)},
            }
        }
        true
    }
    /// The Civic's old save journals opted into the expanded workshop
    /// explicitly. New UI-created careers must journal those same actions,
    /// rather than silently making fleet purchases impossible only for Civic.
    /// Never replay or change an existing save with this entry point.
    pub fn restore_new_run(&mut self)->bool {
        if !self.events.is_empty()||!self.restore(){return false}
        if self.starter_model==1 {
            for op in [45,77] {if !self.action(op,0){return false}}
        }
        self.action(102,0)&&self.action(104,0)
    }
    /// Called while this is the active restored run. The journal is cleared
    /// only after banking earned skill XP according to the locked save mode.
    pub fn next_run(&self,seed:u32)->Self{
        let mut next=self.clone();
        let record=self.terminal.clone().unwrap_or_else(||Record::capture(self,Outcome::Abandoned,run_history::now_ms()));
        next.history.push(record);next.terminal=None;
        next.seed=seed;next.events.clear();next.started_ms=run_history::now_ms();
        next.start_xp=if self.meta{std::array::from_fn(|i|de_f_driver_xp(i as u32))}else{[0;4]};
        next.start_progression_points=if self.meta{de_f_status(159,0)}else{0};next.start_progression_levels=if self.meta{de_f_status(165,0)}else{0};
        next
    }
    pub fn action(&mut self,op:u32,arg:u32)->bool{
        if op>105||arg>65535||de_f_action(op,arg)==0{return false}
        self.events.push(Event::Action(op,arg));self.finish_if_terminal();true
    }
    pub fn tick(&mut self,cmd:u32,throttle:u32)->bool{
        if de_f_status(1,0)==0||cmd>6||cmd&3>2||throttle>100{return false}
        de_f_tick(cmd,throttle as f32/100.);
        if let Some(Event::Ticks(n,c,t))=self.events.last_mut(){
            if *n<12000&&*c==cmd&&*t==throttle{*n+=1;self.finish_if_terminal();return true}
        }
        self.events.push(Event::Ticks(1,cmd,throttle));self.finish_if_terminal();true
    }
    fn finish_if_terminal(&mut self){
        if self.terminal.is_some(){return}
        let outcome=match de_f_status(0,0){5=>Outcome::Defeat,6=>Outcome::Victory,_=>return};
        // Capture the wall clock before journal inspection.
        self.terminal=Some(Record::capture(self,outcome,run_history::now_ms()));
    }
    pub fn elapsed_ms(&self)->Option<u64>{
        self.terminal.as_ref().map_or_else(||run_history::elapsed(self.started_ms,run_history::now_ms()),|r|r.elapsed_ms)
    }
}
/// Explicit older alpha rule versions are not playable. Preserve
/// incompatible metadata and original payload for deletion;
/// never let a bad row discard or partially restore other saves.
pub fn decode_slots(raw:&str)->Vec<Save>{
    let Ok(values)=serde_json::from_str::<Vec<serde_json::Value>>(raw)else{return Vec::new()};
    values.into_iter().map(|v|{
        if let Ok(mut s)=serde_json::from_value::<Save>(v.clone()){
            if (!s.archive_only&&!s.valid())||(s.archive_only&&s.economy().is_none()&&!s.archived_by_v29){
                if s.incompatible_raw.is_none(){s.incompatible_raw=Some(v);}
                s.archive_only=true;s.archived_by_v29=true;
            }
            s
        }else{
            let name=v.get("name").and_then(|n|n.as_str()).filter(|n|!n.trim().is_empty()).unwrap_or("Sauvegarde incompatible").chars().take(32).collect();
            let seed=v.get("seed").and_then(|n|n.as_u64()).and_then(|n|u32::try_from(n).ok()).unwrap_or(0);
            let mut s=Save::new(name,seed,1,0);s.rules_version=0;s.incompatible_raw=Some(v);s.archive_only=true;s.archived_by_v29=true;s
        }
    }).collect()
}
#[cfg(any(target_arch="wasm32",test))]
fn legacy_id(key:&str)->Option<(u32,&str)>{
    let rest=key.strip_prefix("drag-engine/f-e-save-v")?;let (version,id)=rest.split_once('/')?;
    let version=version.parse::<u32>().ok()?;if !(1..=9).contains(&version){return None}
    let (a,b)=id.split_once('-')?;let clean=|s:&str|!s.is_empty()&&s.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit());
    (clean(a)&&clean(b)).then_some((version,id))
}
#[cfg(any(target_arch="wasm32",test))]
fn convert_legacy(key:&str,raw:serde_json::Value)->Option<Save>{
    let (version,id)=legacy_id(key)?;
    let name=raw.get("name").and_then(|n|n.as_str()).filter(|n|!n.trim().is_empty()).unwrap_or("Sauvegarde ancienne").chars().take(32).collect::<String>();
    let seed=raw.get("seed").and_then(|n|n.as_u64()).and_then(|n|u32::try_from(n).ok()).unwrap_or(0);
    let difficulty=raw.get("difficulty").and_then(|v|v.as_u64()).and_then(|v|u32::try_from(v).ok()).unwrap_or(3);
    let assists=raw.get("assists").and_then(|v|v.as_u64()).and_then(|v|u32::try_from(v).ok()).unwrap_or(4);
    let mut s=Save::new(name,seed,difficulty,assists);s.legacy_key=Some(key.into());s.rules_version=version;
    // All legacy browser saves predate driver progression. Preserve only
    // metadata and raw content for display/deletion, not old gameplay rules.
    let _=id;s.incompatible_raw=Some(raw);s.archive_only=true;s.archived_by_v29=true;
    Some(s)
}
#[cfg(target_arch="wasm32")]
pub fn append_legacy_slots(slots:&mut Vec<Save>){
    let Some(storage)=web_sys::window().and_then(|w|w.local_storage().ok().flatten())else{return};
    let count=storage.length().unwrap_or(0);
    for i in 0..count{
        let Some(key)=storage.key(i).ok().flatten()else{continue};
        if legacy_id(&key).is_none()||slots.iter().any(|s|s.legacy_key.as_deref()==Some(&key)){continue}
        let value=storage.get_item(&key).ok().flatten().and_then(|s|serde_json::from_str(&s).ok()).unwrap_or(serde_json::Value::Null);
        if let Some(s)=convert_legacy(&key,value){slots.push(s);}
    }
}
#[cfg(not(target_arch="wasm32"))]
pub fn append_legacy_slots(_: &mut Vec<Save>){}
#[cfg(target_arch="wasm32")]
pub fn delete_legacy_slot(s:&Save)->bool{if let Some(key)=s.legacy_key.as_deref().filter(|k|legacy_id(k).is_some()){web_sys::window().and_then(|w|w.local_storage().ok().flatten()).is_some_and(|storage|storage.remove_item(key).is_ok())}else{true}}
#[cfg(not(target_arch="wasm32"))]
pub fn delete_legacy_slot(_: &Save)->bool{true}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn currency_journals_are_explicit_and_replay_cash_without_rescaling(){
        use drag_engine::vehicle_platform::{StarterOffer,ModelId};
        for version in [EconomyVersion::LegacyCredits,EconomyVersion::DollarV1]{
            let mut s=Save::new_with_economy("Currency witness".into(),450,0,3,version);
            s.starter_model=ModelId::CivicLegacy as u32;
            assert!(s.restore_new_run());
            let initial=version.starter_remaining(StarterOffer::by_model(ModelId::CivicLegacy).unwrap()).unwrap();
            assert_eq!(de_f_status(18,0),initial);
            assert_eq!(de_f_status(445,0),version as u32);
            let pay=de_f_status(32,0);assert!(s.action(20,0));
            assert_eq!(de_f_status(18,0),initial+pay);
            // Record a live market quote alongside wallet and calendar for exact replay.
            let price=de_f_status(39,0);
            let job_end=de_f_status(19,0);
            let expected=(de_f_status(18,0),job_end,de_f_status(402,0),de_f_status(35,0),price);
            let serialized=serde_json::to_value(&s).unwrap();
            if version==EconomyVersion::LegacyCredits{assert!(serialized.get("economy_version").is_none());}
            else{assert_eq!(serialized["economy_version"],1);assert_eq!(serialized["rules_version"],DOLLAR_RULESET_VERSION);}
            let decoded=decode_slots(&serde_json::to_string(&vec![serialized.clone()]).unwrap());
            assert_eq!(decoded[0],s);assert!(decoded[0].restore());
            assert_eq!(expected,(de_f_status(18,0),de_f_status(19,0),de_f_status(402,0),de_f_status(35,0),de_f_status(39,0)));
            let record=Record::capture(&s,Outcome::Abandoned,run_history::now_ms());assert_eq!(record.rules,s.rules_version);
            let next=s.next_run(451);assert_eq!(next.economy(),Some(version));assert!(next.events.is_empty());
            let mut invalid=serialized;invalid["economy_version"]=serde_json::json!(if version==EconomyVersion::LegacyCredits{1}else{0});
            let old=decode_slots(&serde_json::to_string(&vec![invalid.clone()]).unwrap());
            assert!(old[0].archive_only);assert!(!old[0].restore());assert_eq!(old[0].incompatible_raw,Some(invalid));
        }
        assert_eq!(de_f_configure_starter_economy(450,0,3,2,1,999),0);
        assert_eq!(de_f_status(445,0),EconomyVersion::DollarV1 as u32);
    }
    #[test]fn named_pit_service_journal_replays_actual_paid_inventory_and_calendar(){
        let mut s=Save::new("Named pit witness".into(),450,0,3);
        s.starter_model=drag_engine::vehicle_platform::ModelId::FocusTitanium16 as u32;
        assert!(s.restore_new_run());
        while de_f_status(18,0)<120{assert!(s.action(20,0));assert!(s.action(11,0));}
        assert!(s.action(97,310));assert!(s.action(6,4));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(406,0)).find(|&i|de_f_status(408,i)==310).map(|i|de_f_status(407,i)).unwrap();
        assert!(s.action(2,de_f_status(35,0)));
        assert!(!s.action(30,id));assert!(s.action(3,0));assert!(s.tick(1,100));
        for _ in 0..12000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
        assert_eq!(de_f_status(43,0),1);let money=de_f_status(18,0);let ticks=de_f_status(19,0);let labor=de_f_status(441,id);
        assert!(s.action(30,id));assert_eq!(de_f_status(18,0),money-labor);assert_eq!(de_f_status(19,0),ticks+1);
        assert_eq!(de_f_status(417,3),100);assert!(!s.action(15,4));
        assert!(s.action(3,0));assert!(s.tick(1,100));
        for _ in 0..12000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
        assert!(s.action(15,4));assert!(!s.action(15,4));
        let state=(de_f_status(18,0),de_f_status(19,0),de_f_status(417,3),de_f_status(417,4),de_f_status(21,4),de_f_status(406,0),de_f_status(43,0));
        let copy:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(copy.restore());assert_eq!(state,(de_f_status(18,0),de_f_status(19,0),de_f_status(417,3),de_f_status(417,4),de_f_status(21,4),de_f_status(406,0),de_f_status(43,0)));
    }
    #[test]fn platform_maintenance_journal_replays_cost_time_and_condition(){
        let mut s=Save::new("Starter service".into(),450,0,3);
        s.starter_model=drag_engine::vehicle_platform::ModelId::RearCoupe as u32;
        assert!(s.restore());
        assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));
        for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
        while de_f_status(23,0)>0{assert!(s.action(8,de_f_status(24,0)));}
        assert_eq!(de_f_status(0,0),0);
        let h=de_f_status(417,4);assert!(h<100);
        let paid=de_f_status(418,4)+de_f_status(419,4);let ticks=de_f_status(420,4);assert!(ticks>0);
        let cash=de_f_status(18,0);let clock=de_f_status(19,0);assert!(s.action(100,4));
        assert_eq!(de_f_status(18,0),cash-paid);assert_eq!(de_f_status(417,4),h);assert!(!s.action(100,4));
        assert!(s.action(50,0));assert_eq!(de_f_status(19,0),clock+ticks);assert_eq!(de_f_status(417,4),100);
        let serialized=serde_json::to_string(&s).unwrap();let loaded:Save=serde_json::from_str(&serialized).unwrap();
        assert!(loaded.restore());assert_eq!(de_f_status(18,0),cash-paid);assert_eq!(de_f_status(19,0),clock+ticks);assert_eq!(de_f_status(417,4),100);
    }
    #[test]fn fresh_civic_uses_real_workshop_and_preserves_old_journal(){
        let mut s=Save::new("Starter Civic".into(),450,0,3);
        assert!(s.restore_new_run());
        assert_eq!(de_f_status(200,0),1);
        assert_eq!(de_f_status(18,0),24);
        assert_eq!(de_f_status(402,0),1);
        assert_eq!(s.events.len(),4);
        assert!(matches!(s.events.last(),Some(Event::Action(104,0))));
        assert!(!s.restore_new_run());
        let copy:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(copy.restore());assert_eq!(de_f_status(200,0),1);
        assert_eq!(de_f_status(18,0),24);
        let mut next=copy.next_run(451);assert!(next.restore_new_run());
        assert_eq!(de_f_status(200,0),1);
        let old=Save::new("Legacy".into(),450,0,3);
        assert!(old.restore());assert_eq!(de_f_status(200,0),0);
    }
    #[test]fn starter_selection_roundtrips_without_free_civic(){
        for o in drag_engine::vehicle_platform::STARTERS {
            let mut s=Save::new("Starter".into(),450,0,3);s.starter_model=o.model as u32;
            let encoded=serde_json::to_string(&s).unwrap();let s:Save=serde_json::from_str(&encoded).unwrap();
            assert!(s.restore());assert_eq!(de_f_status(400,0),s.starter_model);
            assert_eq!(de_f_status(402,0),1);assert_eq!(de_f_status(18,0),o.remaining_credits());
            assert!(!s.meta);assert_eq!(s.next_run(451).starter_model,s.starter_model);
        }
        let old:Save=serde_json::from_str(r#"{"name":"Legacy","seed":450,"difficulty":0,"assists":3}"#).unwrap();
        assert_eq!(old.starter_model,1);
    }
    #[test]fn paid_tcu_preset_journal_replays_wallet_time_and_actual_hardware(){
        use drag_engine::vehicle_platform::ModelId;
        let mut s=Save::new("TCU replay".into(),450,0,3);s.starter_model=ModelId::FocusTitanium16 as u32;
        assert!(s.restore_new_run());assert_eq!(de_f_status(433,0),1);assert!(!s.action(105,2));
        // Earn every token through actual day jobs; no state injection.
        while de_f_status(18,0)<80{if de_f_status(70,0)==0{assert!(s.action(11,0));}assert!(s.action(20,0));}
        assert!(s.action(97,162));assert!(s.action(11,0));assert!(s.action(11,0));
        let i=(0..de_f_status(406,0)).find(|&i|de_f_status(408,i)==162).unwrap();let id=de_f_status(407,i);
        assert!(s.action(98,id));assert!(s.action(50,0));assert_eq!(de_f_status(433,0),2);
        let cash=de_f_status(18,0);let time=de_f_status(19,0);assert!(s.action(105,2));
        assert_eq!(de_f_status(434,0),2);assert_eq!(de_f_status(18,0),cash-de_f_status(435,0));assert_eq!(de_f_status(19,0),time+de_f_status(436,0));
        let expected=(de_f_status(18,0),de_f_status(19,0),de_f_status(434,0),de_f_status(37,0));
        assert!(s.restore());assert_eq!(expected,(de_f_status(18,0),de_f_status(19,0),de_f_status(434,0),de_f_status(37,0)));
    }
    #[test]fn named_starter_new_journal_replays_actual_race_and_seed_prizes(){
        use drag_engine::vehicle_platform::{ModelId,starter_offers};
        let seed=450;let offers=starter_offers(seed);
        for offer in offers.into_iter().skip(1){
            // Factory reference can be E after the corrected converter
            // ratios/shift logic; the actual worn starter remains F pace
            // and acquisition class 1 (checked below).
            assert!((1..=2).contains(&de_f_starter_preview(offer.model as u32,0)));
            assert!(de_f_starter_preview(offer.model as u32,2)>16_150);
            let mut s=Save::new("Named starter".into(),seed,0,3);s.starter_model=offer.model as u32;
            assert!(s.restore_new_run());assert_eq!(de_f_status(400,0),offer.model as u32);assert_eq!(de_f_status(402,0),1);
            assert_eq!(de_f_status(18,0),offer.remaining_credits());assert_eq!(de_f_status(429,0),1);
            let prize=(de_f_status(431,2),de_f_status(431,5));
            assert!(ModelId::from_id(prize.0 as u16).is_some_and(|m|m.is_daily_roster()&&m.factory_class()==2));
            assert!(ModelId::from_id(prize.1 as u16).is_some_and(|m|m.is_daily_roster()&&m.factory_class()==4));
            assert_ne!(prize.0,offer.model as u32);
            assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));
            for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
            assert_eq!(de_f_status(1,0),0);
            let snapshot=(de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0),de_f_status(431,2),de_f_status(431,5));
            let copy:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();assert!(copy.restore());
            assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0),de_f_status(431,2),de_f_status(431,5)),snapshot);
        }
        // A pre-M95 staged journal retains old prize policy on restoration.
        let mut old=Save::new("Old policy".into(),seed,0,3);assert!(old.restore());
        for op in [45,77,102]{assert!(old.action(op,0));}
        let snapshot=(de_f_status(18,0),de_f_status(431,2),de_f_status(431,5));
        assert_eq!(snapshot,(24,[6,2,3][seed as usize%3],[5,4][seed as usize%2]));
        let copy:Save=serde_json::from_str(&serde_json::to_string(&old).unwrap()).unwrap();assert!(copy.restore());
        assert_eq!((de_f_status(18,0),de_f_status(431,2),de_f_status(431,5)),snapshot);
    }
    #[test]fn canonical_pit_kit_and_mystery_preserve_time(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/pit-kit.json")).unwrap();
        assert!(s.restore());assert_eq!(de_f_status(0,0),2);assert_eq!(de_f_status(43,0),1);assert_eq!(de_f_status(69,0),1);
        let t=de_f_status(19,0);let c=de_f_status(18,0);
        assert!(s.action(19,0));assert_eq!(de_f_status(19,0),t);assert_eq!(de_f_status(43,0),1);assert_eq!(de_f_status(69,0),0);
        assert!(s.action(15,4));assert_eq!(de_f_status(19,0),t+1);assert_eq!(de_f_status(43,0),0);assert_eq!(de_f_status(18,0),c);
        let mut m=Save::new("Mystère".into(),450,0,3);assert!(m.restore());assert!(m.action(1,1));assert!(m.tick(1,100));for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(m.tick(0,100));}assert_eq!(de_f_status(1,0),0);assert!(m.restore());
        let before=(de_f_status(19,0),de_f_status(17,0),de_f_status(18,0));
        assert!(m.action(34,204));assert_eq!(de_f_status(141,204),3);assert_eq!((de_f_status(19,0),de_f_status(17,0),de_f_status(18,0)),before);assert!(!m.action(34,204));
    }
    #[test]fn progression_browser_witness_affords_one_block_but_not_two(){
        for meta in [false,true]{
            let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).unwrap();
            s.meta=meta;s.events.truncate(16);
            assert!(s.restore());assert_eq!(de_f_status(0,0),0);
            assert!(s.action(38,1));assert_eq!(de_f_status(160,1),1);
            let old=s.events.clone();assert!(!s.action(38,1));assert_eq!(s.events,old);
            assert!(s.restore());assert_eq!(de_f_status(160,1),1);
        }
    }
    #[test]fn purchased_progression_replays_and_carries_only_in_meta_mode(){
        for meta in [false,true]{
            let mut s=Save::new("Perks".into(),450,0,3);s.meta=meta;
            assert!(s.restore());assert_eq!(de_f_status(159,0),0);assert!(!s.action(38,1));
            assert!(s.action(2,1));
            for _ in 0..3{assert!(s.action(3,0));assert!(s.tick(1,100));for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}}
            assert_eq!(de_f_status(0,0),4);assert!(s.action(16,0));
            assert!(s.action(1,1));assert!(s.tick(1,100));for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
            assert_eq!(de_f_status(8,0),1);
            let before=de_f_status(159,0);let price=de_f_status(161,1);assert!(before>=price);
            assert!(s.action(38,1));assert_eq!(de_f_status(159,0),before-price);
            assert_eq!(de_f_status(160,1),1);assert_eq!(de_f_status(25,0),4);
            let packed=de_f_status(165,0);let points=de_f_status(159,0);
            let same:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
            assert!(same.restore());assert_eq!((de_f_status(159,0),de_f_status(165,0)),(points,packed));
            let new=same.next_run(99);assert!(new.restore());
            assert_eq!((de_f_status(159,0),de_f_status(165,0)),if meta{(points,packed)}else{(0,0)});
            assert_eq!(de_f_status(25,0),if meta{4}else{3});
        }
    }
    #[test]fn progression_replay_and_meta_reset(){
        for meta in [false,true]{
            let mut s=Save::new("XP".into(),450,0,3);s.meta=meta;
            assert!(s.restore());assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));
            for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
            assert_eq!(de_f_status(1,0),0);
            let earned:[u32;4]=std::array::from_fn(|i|de_f_driver_xp(i as u32));assert_eq!(earned,[0,0,5,5]);
            let copy:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
            assert!(copy.restore());assert_eq!(std::array::from_fn::<_,4,_>(|i|de_f_driver_xp(i as u32)),earned);
            let next=copy.next_run(999);assert!(next.events.is_empty());assert!(next.restore());
            assert_eq!(std::array::from_fn::<_,4,_>(|i|de_f_driver_xp(i as u32)),if meta{earned}else{[0;4]});
        }
    }
    #[test]fn persistent_action_matches_core(){
        let mut s=Save::new("Test".into(),450,1,0);
        assert!(s.restore());let cash=de_f_status(18,0);
        assert!(s.action(20,0));let earned=de_f_status(18,0);assert!(earned>cash);
        let day=de_f_status(19,0);assert!(s.action(11,0));assert!(de_f_status(19,0)>day);
        let expected=(de_f_status(18,0),de_f_status(19,0),de_f_status(3,0));
        let copy:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(copy.restore());assert_eq!(expected,(de_f_status(18,0),de_f_status(19,0),de_f_status(3,0)));
    }
    #[test]fn race_event_replay_preserves_core_result(){
        let mut s=Save::new("Pass".into(),450,0,3);
        assert!(s.restore());let node=de_f_status(3,0);assert!(s.action(1,node));assert!(s.tick(1,100));
        for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
        assert_eq!(de_f_status(1,0),0);assert!(de_f_status(8,0)>0);
        let expected=(de_f_status(8,0),de_f_status(18,0),de_f_status(5,0),de_f_status(17,0),de_f_slip(5,0).to_bits());
        let restored:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();assert!(restored.restore());
        assert_eq!(expected,(de_f_status(8,0),de_f_status(18,0),de_f_status(5,0),de_f_status(17,0),de_f_slip(5,0).to_bits()));
    }
    #[test]fn championship_journal_preserves_qualification(){
        let mut s=Save::new("Championnat".into(),450,0,3);assert!(s.restore());assert!(s.action(2,1));
        let mut results=Vec::new();
        for _ in 0..3{assert!(s.action(3,0));assert!(s.tick(1,100));for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}results.push(de_f_status(8,0));}
        assert_eq!(results.iter().filter(|&&r|r==1).count(),2);
        assert_eq!(results.iter().filter(|&&r|r==2).count(),1);
        assert_eq!(de_f_status(0,0),4);assert_eq!(de_f_status(46,0),1);let player=(0..4).find(|&i|de_f_status(10,i)==1).unwrap();assert_eq!(de_f_status(12,player),2);assert_eq!(de_f_status(14,player),1);let table:Vec<_>=(0..4).map(|i|(de_f_status(10,i),de_f_status(12,i),de_f_status(13,i),de_f_status(14,i))).collect();
        let copy:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();assert!(copy.restore());assert_eq!(table,(0..4).map(|i|(de_f_status(10,i),de_f_status(12,i),de_f_status(13,i),de_f_status(14,i))).collect::<Vec<_>>());assert!(s.action(16,0));assert_eq!(de_f_status(137,0),2);assert!(s.restore());assert_eq!(de_f_status(137,0),2);
    }
    #[test]fn full_fe_legacy_journal(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).unwrap();assert!(s.restore());
        assert_eq!(de_f_status(46,0),3);assert_eq!(de_f_status(0,0),4);assert_eq!(de_f_status(35,0),2);assert_eq!(de_f_status(41,0),1);assert_eq!(de_f_status(12,0),3);
        assert!(s.action(16,0));assert_eq!(de_f_status(0,0),0);assert_eq!(de_f_status(137,0),3);assert!(s.restore());assert_eq!(de_f_status(46,0),3);
    }
    #[test]fn legacy_current_rules_only(){
        let raw=serde_json::json!({"version":9,"id":"a-b","name":"Current","seed":450,"difficulty":1,"assists":0,"routeModel":2,"rewardModel":2,"events":[["m",3],["a",20,0]],"paint":[[0,1,2],[2,1,0]]});
        let s=convert_legacy("drag-engine/f-e-save-v9/a-b",raw.clone()).unwrap();assert!(!s.valid());assert!(s.legacy_key.is_some());assert_eq!(s.incompatible_raw,Some(raw.clone()));
        let mut old=raw.clone();old["events"]=serde_json::json!([["m",2],["a",1,1],["t",1,1,100]]);assert!(!convert_legacy("drag-engine/f-e-save-v9/a-b",old).unwrap().valid());assert!(!convert_legacy("drag-engine/f-e-save-v4/a-b",raw).unwrap().valid());
    }
    #[test]fn long_run_journal_has_no_action_or_tick_total_cutoff(){
        let mut s=Save::new("Longue".into(),450,0,3);assert!(s.restore());
        // Legal in-game waiting, not injected cash or forced wins.
        for _ in 0..40005{assert!(s.action(11,0));}
        assert!(s.valid());assert!(s.restore());
        assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));assert!(s.tick(0,100));
        assert!(s.restore());assert!(de_f_status(1,0)>0);
        // Structural validation bounds each RLE block independently. It
        // does not mistake elapsed race simulation time for an invalid slot.
        let mut long=Save::new("Long format".into(),450,0,3);
        long.events=vec![Event::Ticks(12000,0,100);84];
        assert!(long.valid());
        long.events.push(Event::Ticks(12001,0,100));assert!(!long.valid());
    }
    #[test]fn prior_balance_rules_cannot_replay_in_new_alpha(){
        let mut s=Save::new("Before tuning".into(),450,1,0);
        s.rules_version=RULESET_VERSION-1;assert!(!s.restore());
        let rows=decode_slots(&serde_json::to_string(&[s]).unwrap());
        assert_eq!(rows.len(),1);assert!(!rows[0].valid());assert!(rows[0].incompatible_raw.is_some());
    }
    #[test]fn incompatible_records_remain_isolated(){
        let raw=serde_json::json!([
            {"name":"Current","seed":450,"difficulty":1,"assists":0,"rules_version":RULESET_VERSION},
            {"name":"Future","seed":123,"difficulty":1,"assists":0,"rules_version":RULESET_VERSION+1,"events":[]},
            {"name":"Broken","seed":789,"difficulty":"bad","assists":0}
        ]);
        let v=decode_slots(&raw.to_string());
        assert_eq!(v.len(),3);assert!(v[0].restore());assert!(!v[1].valid());assert!(!v[2].valid());assert!(v[1].incompatible_raw.is_some()&&v[2].incompatible_raw.is_some());let copy=decode_slots(&serde_json::to_string(&v).unwrap());assert_eq!(copy[1].name,"Future");assert!(!copy[1].valid());assert_eq!(copy[2].name,"Broken");assert!(!copy[2].valid());
    }
    #[test]fn custom_paint_survives_serialization_without_rules_changes(){
        let mut s=Save::new("Paint test".into(),450,1,0);
        s.paint[1][7]=custom_paint([0,32,255]);s.paint[0][0]=custom_paint([0,0,0]);
        assert!(s.valid());assert_eq!(decode_slots(&serde_json::to_string(&vec![s.clone()]).unwrap()),vec![s.clone()]);
        assert_eq!(paint_rgb(s.paint[1][7]),[0,32,255]);assert_eq!(paint_rgb(s.paint[0][0]),[0;3]);
        s.paint[0][2]=5;assert!(!s.valid());
    }
    #[test]fn platform_paint_is_per_instance_and_backward_compatible(){
        let mut s=Save::new("Named".into(),400,1,0);s.starter_model=8;
        let before=serde_json::to_value(&s).unwrap();assert!(before.get("platform_paint").is_none());
        let c=custom_paint([40,57,82]);s.platform_paint.insert(1,c);s.platform_paint.insert(2,custom_paint([156,42,48]));
        let restored:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(restored.valid());assert_eq!(restored.platform_paint.get(&1),Some(&c));assert_ne!(restored.platform_paint.get(&1),restored.platform_paint.get(&2));assert_eq!(restored.events.len(),0);
        let old:Save=serde_json::from_value(before).unwrap();assert!(old.platform_paint.is_empty());
        s.platform_paint.insert(1,42);assert!(!s.valid());
    }
    #[test]fn old_preview_is_archived_without_replay(){let rows=decode_slots(r#"[{"name":"Old","seed":450,"difficulty":1,"assists":0}]"#);assert!(rows[0].archive_only);assert!(!rows[0].restore());assert_eq!(rows[0].paint,DEFAULT_PAINT);}
}

#[cfg(test)]
mod phase_one_tests{
    use super::*;
    fn st(k:u32)->u32{de_f_status(k,0)}
    fn tickpass(s:&mut Save){
        assert!(s.tick(1,100));
        for _ in 0..8000{if st(1)==0{break}assert!(s.tick(0,100));}
        assert_eq!(st(1),0);
        assert_ne!(st(8),3);
        if st(8)==2 {eprintln!("LOSS tier={} rank={} et={} rival={}",st(44),st(35),de_f_slip(8,0),de_f_slip(8,1));}
    }
    fn repair(s:&mut Save){
        if st(69)>0 && (0..5).any(|i|de_f_status(20,i)<65){assert!(s.action(19,0));}
        for i in 0..5{
            if de_f_status(20,i)<55 && st(18)>=de_f_status(22,i){
                if i==1&&de_f_status(105,9)!=32{let kind=de_f_status(105,9);if st(18)>=de_f_status(111,kind){assert!(s.action(28,kind));assert!(s.action(11,0));assert!(s.action(11,0));let id=(0..st(100)).find(|&j|de_f_status(102,j)==kind&&de_f_status(103,j)==100).map(|j|de_f_status(101,j)).unwrap();assert!(s.action(27,id));}continue}
                if i==2&&st(85)!=1{let kind=st(85);if st(18)>=de_f_status(96,kind){assert!(s.action(24,kind));assert!(s.action(11,0));assert!(s.action(11,0));let id=(0..st(80)).find(|&j|de_f_status(82,j)==kind&&de_f_status(83,j)==100).map(|j|de_f_status(81,j)).unwrap();assert!(s.action(23,id));}continue}
                if de_f_status(21,i)==0{assert!(s.action(6,i));for _ in 0..2{assert!(s.action(11,0));}}
                assert!(s.action(7,i));
            }
        }
        if st(117)==0{assert!(s.action(31,0));}
        if de_f_status(106,1)<45 && st(18)>=de_f_status(111,5){
            assert!(s.action(28,5));assert!(s.action(11,0));assert!(s.action(11,0));
            let id=(0..st(100)).find(|&i|de_f_status(102,i)==5&&de_f_status(103,i)==100).map(|i|de_f_status(101,i)).unwrap();
            assert!(s.action(27,id));
        }
        if st(131)<55&&st(18)>=st(132){assert!(s.action(32,0));}
    }
    fn fund(s:&mut Save,target:u32){
        for _ in 0..200{
            repair(s);
            if st(18)>=target && (0..5).all(|i|de_f_status(20,i)>=55) && st(27)!=0{return}
            if st(70)!=0{assert!(s.action(20,0));}
            if st(137)>1&&st(138)!=1{assert!(s.action(33,1));}
            if st(27)==0 {continue}
            let n=st(2);
            if n>0{
                let i=(0..n).find(|&i|de_f_status(4,i)==1).or_else(||(0..n).find(|&i|de_f_status(4,i)==4)).or_else(||(0..n).find(|&i|de_f_status(4,i)==2)).unwrap_or(0);
                let id=de_f_status(3,i);
                if de_f_status(4,i)==4{assert!(s.action(34,id));continue}
                assert!(s.action(1,id));
            }else{assert!(st(6)>0);assert!(s.action(1,st(47)));}
            tickpass(s);assert_ne!(st(0),5);
            if st(23)>0{
                let ids=(0..st(23)).map(|i|de_f_status(24,i)).collect::<Vec<_>>();
                let priority=[18,4,6,8,15,17,16,11,12,13,2,5,3,7,1,9,10,14];
                let id=ids.iter().min_by_key(|&&i|priority.iter().position(|&v|v==drag_engine::card_rewards::base_id(i as u16)).unwrap_or(priority.len())).unwrap();
                assert!(s.action(8,*id));
            }
        }
        panic!("funding failed cash={} health={:?} brakes={} chassis={} ready={} target={target}",st(18),(0..5).map(|i|de_f_status(20,i)).collect::<Vec<_>>(),de_f_status(106,1),st(131),st(27));
    }
    fn fit_clutch_for(s:&mut Save,kind:u32){
        if st(85)==kind{return}
        let price=de_f_status(96,kind);
        fund(s,price+30);
        assert!(s.action(24,kind));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..st(80)).find(|&i|de_f_status(82,i)==kind&&de_f_status(83,i)==100).map(|i|de_f_status(81,i)).unwrap();
        assert!(s.action(23,id));
    }
    #[test]
    fn forced_induction_real_market_and_journal(){
        // Real cash, seeded market, journal replay. No artificial part grants.
        for (seed,kind) in [(0,11),(15,10)]{
            let mut s=Save::new(format!("Induction {seed}"),seed,0,3);assert!(s.restore());
            assert!(s.action(20,0));assert!(s.action(2,1));
            for _ in 0..3{assert!(s.action(3,0));tickpass(&mut s);}
            assert_eq!(st(0),4);assert!(s.action(16,0));
            assert!(s.action(1,st(3)));tickpass(&mut s);
            if st(23)>0{assert!(s.action(8,st(24)));}
            assert!(s.action(20,0));
            let slot=loop{
                if let Some(slot)=(0..4).find(|&i|de_f_status(38,i)==8&&de_f_status(113,i)==kind&&st(18)>=de_f_status(114,i)){break slot}
                assert!(s.action(12,0));assert!(s.events.len()<60);
            };
            let cash=st(18);let cost=de_f_status(114,slot);
            let rpm=de_f_dyno(0,0.)*0.70;let base=de_f_dyno(2,rpm);
            assert_eq!(de_f_instrument_mask()&1,0);assert!(s.action(26,slot));assert_eq!(st(18),cash-cost);
            assert!(!s.action(26,slot));assert_eq!(st(18),cash-cost);
            let id=(0..st(100)).find(|&i|de_f_status(102,i)==kind).map(|i|de_f_status(101,i)).unwrap();
            assert!(s.action(27,id));assert_eq!(de_f_status(105,2),kind);
            assert!(de_f_dyno(2,rpm)>base);assert!(de_f_dyno(3,rpm)>0.);
            assert_eq!(de_f_instrument_mask()&1,1);assert!(de_f_instrument(0).is_finite());
            let after=de_f_dyno(2,rpm).to_bits();
            let saved=s.clone();assert!(saved.restore());assert_eq!(de_f_dyno(2,rpm).to_bits(),after);
            let stock=(0..st(100)).find(|&i|de_f_status(102,i)==9).map(|i|de_f_status(101,i)).unwrap();
            assert!(s.action(27,stock));assert_eq!(de_f_instrument_mask()&1,0);
            assert_eq!(de_f_dyno(3,rpm),0.);assert_eq!(de_f_dyno(2,rpm).to_bits(),base.to_bits());
            assert!(s.action(27,id));assert_eq!(de_f_dyno(2,rpm).to_bits(),after);assert!(s.restore());
            if let Ok(dir)=std::env::var("DRAG_INDUCTION_WITNESS"){std::fs::write(std::path::Path::new(&dir).join(format!("induction-{kind}.json")),serde_json::to_string(&s).unwrap()).unwrap();}
        }
    }
    #[test]
    fn fuel_upgrade_real_orders_and_replay(){
        let mut s=Save::new("Fuel support".into(),15,0,3);assert!(s.restore());
        assert!(s.action(20,0));assert!(s.action(2,1));
        for _ in 0..3{assert!(s.action(3,0));tickpass(&mut s);}
        assert_eq!(st(0),4);assert!(s.action(16,0));
        for _ in 0..3{
            repair(&mut s);assert!(s.action(1,st(3)));tickpass(&mut s);
            if st(23)>0{assert!(s.action(8,st(24)));}
            if st(70)>0{assert!(s.action(20,0));}
        }
        let price=de_f_status(111,14)+de_f_status(111,17);fund(&mut s,price);let cash=st(18);
        assert!(cash>=price);assert!(s.action(28,14));assert!(s.action(28,17));assert_eq!(st(18),cash-price);
        assert!(s.action(11,0));assert!(s.action(11,0));
        for (family,kind) in [(3,14),(4,17)]{let id=(0..st(100)).find(|&i|de_f_status(102,i)==kind).map(|i|de_f_status(101,i)).unwrap();
            assert!(s.action(27,id));assert_eq!(de_f_status(105,family),kind);}
        let snapshot=s.events.clone();assert!(s.restore());assert_eq!(s.events,snapshot);
        assert_eq!((de_f_status(105,3),de_f_status(105,4)),(14,17));
        if let Ok(dir)=std::env::var("DRAG_FUEL_WITNESS"){std::fs::write(std::path::Path::new(&dir).join("fuel-upgrades.json"),serde_json::to_string(&s).unwrap()).unwrap();}
    }
    #[test]
    fn flywheel_install_changes_inertia_and_survives_replay(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).unwrap();
        let stop=s.events.iter().position(|e|matches!(e,Event::Action(13,_))).unwrap();
        s.events.truncate(stop);s.name="Light flywheel".into();s.started_ms=0;assert!(s.restore());
        let old=de_f_status(104,8);let normal=de_f_dyno(17,0.);let torque=de_f_dyno(2,4500.);let price=de_f_status(111,29);let before=st(18);assert!(before>=price);
        assert!(s.action(28,29));assert_eq!(st(18),before-price);assert_eq!(de_f_status(105,8),28);
        assert!(s.action(11,0));assert!(s.action(11,0));let id=(0..st(100)).find(|&i|de_f_status(102,i)==29).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(27,id));assert_eq!(de_f_status(105,8),29);assert!(de_f_dyno(17,0.)<normal);assert_eq!(de_f_dyno(2,4500.),torque);
        assert!((0..st(100)).any(|i|de_f_status(101,i)==old));
        let journal=s.events.clone();assert!(s.restore());assert_eq!(s.events,journal);assert_eq!(de_f_status(105,8),29);
        if let Ok(dir)=std::env::var("DRAG_FLYWHEEL_WITNESS"){std::fs::write(std::path::Path::new(&dir).join("flywheel-upgrade.json"),serde_json::to_string(&s).unwrap()).unwrap();}
    }
    #[test]
    fn clutch_catalogue_orders_are_paid_and_replayed(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).unwrap();
        let stop=s.events.iter().position(|e|matches!(e,Event::Action(13,_))).unwrap();
        s.events.truncate(stop);s.name="Clutch support".into();s.started_ms=0;assert!(s.restore());
        let kind=2;let current=st(84);let price=de_f_status(96,kind);
        let before=st(18);assert!(before>=price);
        assert!(!s.action(24,3));assert!(s.action(24,kind));assert_eq!(st(18),before-price);
        assert_eq!(st(85),1);assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..st(80)).find(|&i|de_f_status(82,i)==kind).map(|i|de_f_status(81,i)).unwrap();
        assert!(s.action(23,id));assert_eq!(st(85),kind);assert_eq!(st(84),id);
        assert!((0..st(80)).any(|i|de_f_status(81,i)==current));
        let journal=s.events.clone();assert!(s.restore());assert_eq!(s.events,journal);assert_eq!(st(85),kind);
        if let Ok(dir)=std::env::var("DRAG_CLUTCH_WITNESS"){std::fs::write(std::path::Path::new(&dir).join("clutch-upgrade.json"),serde_json::to_string(&s).unwrap()).unwrap();}
    }
    #[test]
    fn cooling_order_install_and_save_replay(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/fuel-upgrades.json")).unwrap();
        let stop=s.events.iter().position(|e|matches!(e,Event::Action(28,14))).unwrap();s.events.truncate(stop);
        s.name="Cooling support".into();assert!(s.restore());
        let before=st(18);let cost=de_f_status(111,20);assert!(s.action(28,20));assert_eq!(st(18),before-cost);
        assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..st(100)).find(|&i|de_f_status(102,i)==20).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(27,id));assert_eq!(de_f_status(105,5),20);
        assert!(s.restore());assert_eq!(de_f_status(105,5),20);
        if let Ok(dir)=std::env::var("DRAG_COOLING_WITNESS"){s.started_ms=0;std::fs::write(std::path::Path::new(&dir).join("cooling-upgrades.json"),serde_json::to_string(&s).unwrap()).unwrap();}
    }
    #[test]
    fn intercooler_purchased_with_boost_and_reloaded(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/induction-10.json")).unwrap();assert!(s.restore());
        let order=de_f_status(111,24);
        for _ in 0..7{
            if st(18)>=order{break}
            assert!(s.action(1,st(3)));tickpass(&mut s);
            if st(23)>0{assert!(s.action(8,st(24)));}
            if st(70)>0{assert!(s.action(20,0));}
        }
        assert!(st(18)>=order);
        assert_eq!(de_f_status(105,2),10);assert_eq!(de_f_status(105,7),23);
        let before=st(18);assert!(s.action(28,24));assert_eq!(st(18),before-order);
        assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..st(100)).find(|&i|de_f_status(102,i)==24).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(27,id));assert!(s.restore());assert_eq!(de_f_status(105,7),24);
        assert!(de_f_dyno(11,0.)>=1.7);
        if let Ok(dir)=std::env::var("DRAG_COOLING_WITNESS"){s.started_ms=0;std::fs::write(std::path::Path::new(&dir).join("cooling-boosted.json"),serde_json::to_string(&s).unwrap()).unwrap();}
    }
    #[test]
    fn generate_fe_fixture(){
        let mut s=Save::new("Full F E".into(),3,0,3);assert!(s.restore());
        assert!(s.action(20,0));assert!(s.action(2,1));
        for _ in 0..3{assert!(s.action(3,0));tickpass(&mut s);}
        assert_eq!(st(0),4);assert!(s.action(16,0));assert!(s.action(33,1));
        assert!(s.action(1,1));tickpass(&mut s);assert!(s.action(20,0));
        let slot=(0..4).find(|&slot|de_f_status(38,slot)==6).expect("real seeded second-car listing");
        assert!(s.action(13,slot));assert!(s.action(14,1));assert!(s.action(2,2));
        for _ in 0..3{assert!(s.action(3,0));tickpass(&mut s);}
        assert_eq!(st(0),4);assert_eq!(st(46),3);
        if let Ok(path)=std::env::var("DRAG_FE_WITNESS"){std::fs::write(path,serde_json::to_string(&s).unwrap()).unwrap();}
        assert!(s.restore());
    }
    #[test]
    fn generate_pit_fixture(){
        for seed in 0..500{
            let mut s=Save::new(format!("Puits {seed}"),seed,0,3);assert!(s.restore());
            let mut found=false;
            for _ in 0..5{
                let nodes=(0..st(2)).map(|i|(de_f_status(3,i),de_f_status(4,i))).collect::<Vec<_>>();
                let Some(&(id,_))=nodes.iter().find(|(_,kind)|*kind==2).or_else(||nodes.iter().find(|(_,kind)|*kind==1))else{break};
                if !s.action(1,id){break}tickpass(&mut s);if st(8)!=1{break}
                if st(23)>0{
                    let ids=(0..st(23)).map(|i|de_f_status(24,i)).collect::<Vec<_>>();
                    if ids.contains(&18){assert!(s.action(8,18));found=true;break}
                    assert!(s.action(8,ids[0]));
                }
            }
            if !found||st(27)==0{continue}
            if !s.action(6,4){continue}assert!(s.action(11,0));assert!(s.action(11,0));
            if !s.action(2,1){continue}assert!(s.action(3,0));tickpass(&mut s);
            if st(0)!=2||st(43)!=1||st(69)!=1{continue}
            if let Ok(path)=std::env::var("DRAG_PIT_WITNESS"){std::fs::write(path,serde_json::to_string(&s).unwrap()).unwrap();}
            assert!(s.restore());return
        }
        panic!("no legal pit fixture");
    }
    #[test]
    fn probe_seed_450_offers(){
        let mut s=Save::new("Cards".into(),450,0,3);assert!(s.restore());
        assert!(s.action(1,1));tickpass(&mut s);assert!(s.action(1,206));tickpass(&mut s);
        assert_eq!(st(23),3);assert_eq!((0..st(23)).map(|i|de_f_status(24,i)).collect::<Vec<_>>(),vec![13,4,7]);
        if let Ok(dir)=std::env::var("DRAG_450_WITNESS"){s.started_ms=0;std::fs::write(std::path::Path::new(&dir).join("route-450.json"),serde_json::to_string(&s).unwrap()).unwrap();let mut c=Save::new("Qualification 450".into(),450,0,3);assert!(c.restore());assert!(c.action(2,1));for _ in 0..3{assert!(c.action(3,0));tickpass(&mut c);}assert_eq!(st(0),4);c.started_ms=0;std::fs::write(std::path::Path::new(&dir).join("champ-450.json"),serde_json::to_string(&c).unwrap()).unwrap();}
    }
    fn fit_running_for(s:&mut Save,kind:u32){
        let family=if kind<37{9}else{10};if de_f_status(105,family)==kind{return}
        fund(s,de_f_status(111,kind));assert!(s.action(28,kind));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..st(100)).find(|&i|de_f_status(102,i)==kind&&de_f_status(103,i)==100).map(|i|de_f_status(101,i)).unwrap();assert!(s.action(27,id));assert_eq!(de_f_status(105,family),kind);
    }
    #[test]
    fn gearbox_differential_purchase_and_exact_reload(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).unwrap();
        let stop=s.events.iter().position(|e|matches!(e,Event::Action(13,_))).unwrap();s.events.truncate(stop);s.started_ms=0;s.name="Transmission".into();assert!(s.restore());
        for (kind,family,invalid,name) in [(33,9,36,"gearbox-upgrade.json"),(40,10,42,"differential-upgrade.json")] {
            let mut s=s.clone();assert!(s.restore());let old=de_f_status(104,family);let before=st(18);let price=de_f_status(111,kind);let ratio=de_f_dyno(1,4500.);
            assert!(before>=price);assert!(!s.action(28,invalid));assert!(s.action(28,kind));assert_eq!(st(18),before-price);assert!(s.action(11,0));assert!(s.action(11,0));let id=(0..st(100)).find(|&i|de_f_status(102,i)==kind).map(|i|de_f_status(101,i)).unwrap();assert!(s.action(27,id));
            assert!((0..st(100)).any(|i|de_f_status(101,i)==old));let saved=s.events.clone();assert!(s.restore());assert_eq!(saved,s.events);assert_eq!(de_f_status(105,family),kind);
            if family==10{assert!(de_f_dyno(1,4500.)>ratio);}
            if let Ok(dir)=std::env::var("DRAG_GEARS_WITNESS"){std::fs::write(std::path::Path::new(&dir).join(name),serde_json::to_string(&s).unwrap()).unwrap();}
        }
    }
    #[test]
    fn complete_seeded_campaign_through_final(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).unwrap();
        s.started_ms=run_history::now_ms().saturating_sub(3_600_000);
        assert!(s.restore());assert!(s.action(16,0));
        assert!(!s.action(36,0));assert!(!s.action(35,7));
        for tier in 3..=7{
            fit_clutch_for(&mut s,match tier{3|4=>2,5|6=>4,_=>5});
            if tier>=4{fit_running_for(&mut s,if tier>=6{35}else{33});fit_running_for(&mut s,if tier>=6{39}else{38});}
            fund(&mut s,de_f_status(145,tier)+if tier>=6{80}else{0});
            assert!(s.action(35,tier));
            let rank=st(35);
            eprintln!("Package tier={tier} measured rank={rank} ET={} cash={}",st(36),st(18));
            if st(46)&(1<<(rank-1))==0{
                assert!(s.action(2,rank));
                for _ in 0..3{assert!(s.action(3,0));tickpass(&mut s);}
                assert_eq!(st(0),4,"failed rank {rank}, cash={}",st(18));
                assert!(s.action(16,0));
            }
        }
        assert!(st(46)&64!=0);
        fund(&mut s,0);assert_eq!(st(35),7);
        assert!(s.action(36,0));
        for _ in 0..3{if st(0)!=2{break}if st(69)>0 && st(125)>0{assert!(s.action(19,0));}assert!(s.action(3,0));tickpass(&mut s);}
        assert_eq!(st(0),6,"final score {}:{}",de_f_status(147,0),de_f_status(147,1));
        assert_eq!(de_f_status(147,0),2);
        assert!(!s.action(3,0));assert!(!s.action(36,0));assert!(!s.action(1,st(47)));
        let r=s.terminal.as_ref().expect("record automatically captured on second win");
        assert_eq!(r.outcome,Outcome::Victory);assert!(r.eligible());assert_eq!(r.medals,127);
        assert!(r.elapsed_ms.unwrap()>=3_600_000);assert!(r.trace.iter().any(|t|t=="Finale · 2 : 0"));
        assert!(r.trace.iter().any(|t|t.starts_with("Arbre F #")));assert!(r.races>=23);
        let journal=serde_json::to_string(&s).unwrap();
        let frozen:Save=serde_json::from_str(&journal).unwrap();
        assert!(frozen.restore());assert_eq!(st(0),6);assert_eq!(de_f_status(147,0),2);
        eprintln!("full campaign complete medals={}, actions={}, cash={}",st(46),s.events.len(),st(18));
        if let Ok(path)=std::env::var("DRAG_CAMPAIGN_WITNESS"){std::fs::write(path,journal).unwrap();}
        let next=frozen.next_run(3);assert!(next.restore());assert_eq!(next.history.len(),1);assert!(next.terminal.is_none());assert_eq!(next.history[0],*r);assert_eq!(st(46),0);
        assert_eq!(next.start_xp,[0;4]);
    }
    #[test]
    fn aborted_attempt_retains_seed_trace_and_time(){
        let mut s=Save::new("Abandon".into(),450,1,0);s.started_ms=run_history::now_ms().saturating_sub(20_000);
        assert!(s.restore());assert!(s.action(20,0));let n=s.next_run(123);
        assert_eq!(n.history.len(),1);assert_eq!(n.history[0].outcome,Outcome::Abandoned);assert_eq!(n.history[0].seed,450);
        assert!(n.history[0].elapsed_ms.unwrap()>=20_000);assert!(!n.history[0].eligible());assert_eq!(n.history[0].trace,vec!["Contrat atelier"]);assert!(n.restore());

    }
}

#[cfg(test)]
mod workshop_journal_tests{
    use super::*;
    #[test]
    fn kit_purchase_completion_replays_as_independent_catalogue_orders(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fs.json")).unwrap();
        // Find the earliest free-state journal prefix with sufficient real cash.
        let source=s.clone();s.events.clear();s.terminal=None;assert!(s.restore());
        for e in source.events{
            match e{
                Event::Action(op,arg)=>assert!(s.action(op,arg)),
                Event::Ticks(n,cmd,g)=>for _ in 0..n{assert!(s.tick(cmd,g));},
            }
            if de_f_status(73,0)!=0&&de_f_status(18,0)>=de_f_status(207,1)+20{break}
        }
        assert!(de_f_status(18,0)>=de_f_status(207,1)+20);
        assert!(s.action(45,0));let quote=de_f_status(207,1);let cash=de_f_status(18,0);
        assert!(s.action(47,1));assert_eq!(de_f_status(18,0),cash-quote);
        assert_eq!(de_f_status(201,0),1);assert_eq!(de_f_status(202,0),1);
        assert!(s.action(11,0));let oil=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==22).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(29,oil));assert_eq!(de_f_status(205,1),1);
        let missing=de_f_status(204,1);let cash=de_f_status(18,0);
        assert!(s.action(49,1));assert_eq!(de_f_status(18,0),cash-missing);
        assert!(!s.action(49,1));
        let snapshot=(de_f_status(18,0),de_f_status(107,0),de_f_status(201,0),de_f_status(205,1));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(107,0),de_f_status(201,0),de_f_status(205,1)),snapshot);
    }
    #[test]
    fn separate_brake_purchase_install_and_replay(){
        let mut s=Save::new("Freins".into(),123,0,3);
        assert!(s.restore());assert!(s.action(45,0));assert!(s.action(51,0));
        assert!(s.action(20,0));assert!(s.action(28,45));
        assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==45).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));assert!(s.action(50,0));
        let snapshot=(de_f_status(18,0),de_f_status(19,0),(11..=16).map(|i|de_f_status(104,i)).collect::<Vec<_>>());
        assert_eq!(snapshot.2[0],id);
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),(11..=16).map(|i|de_f_status(104,i)).collect::<Vec<_>>()),snapshot);
    }
    #[test]
    fn chassis_parts_and_paid_setup_replay(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fs.json")).unwrap();
        let source=s.clone();s.events.clear();s.terminal=None;assert!(s.restore());
        // Earn the budget with legal campaign actions, not repeatable workshop jobs.
        for e in source.events{
            match e{
                Event::Action(op,arg)=>assert!(s.action(op,arg)),
                Event::Ticks(n,cmd,g)=>for _ in 0..n{assert!(s.tick(cmd,g));},
            }
            if de_f_status(73,0)!=0&&de_f_status(18,0)>=130{break}
        }
        assert!(de_f_status(18,0)>=130);
        assert!(s.action(45,0));
        for target in [62,65]{
            assert!(s.action(28,target));assert!(s.action(11,0));assert!(s.action(11,0));
            let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==target).map(|i|de_f_status(101,i)).unwrap();
            assert!(s.action(39,id));assert!(s.action(50,0));
        }
        assert!(s.action(52,1));
        let snapshot=(de_f_status(18,0),de_f_status(19,0),de_f_status(105,17),de_f_status(105,18),de_f_status(212,0));
        assert_eq!((snapshot.2,snapshot.3,snapshot.4),(62,65,1));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(105,17),de_f_status(105,18),de_f_status(212,0)),snapshot);
    }
    #[test]
    fn bottom_end_paid_install_replays(){
        let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fs.json")).unwrap();
        let source=s.clone();s.events.clear();s.terminal=None;assert!(s.restore());
        for e in source.events{
            match e{
                Event::Action(op,arg)=>assert!(s.action(op,arg)),
                Event::Ticks(n,cmd,g)=>for _ in 0..n{assert!(s.tick(cmd,g));},
            }
            if de_f_status(73,0)!=0&&de_f_status(18,0)>=130{break}
        }
        assert!(s.action(45,0));assert!(s.action(53,0));
        assert!(s.action(28,73));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==73).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));assert!(s.action(50,0));
        let snapshot=(de_f_status(18,0),de_f_status(19,0),de_f_status(213,0),de_f_status(104,20),de_f_status(105,20));
        assert_eq!((snapshot.2,snapshot.3,snapshot.4),(1,id,73));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(213,0),de_f_status(104,20),de_f_status(105,20)),snapshot);
    }
    #[test]
    fn stroker_pair_replays_pending_then_completed(){
        // Seed the journal with the legacy replay-only job events, explicitly
        // a synthetic persistence fixture rather than an economy strategy.
        let mut s=Save::new("Stroker".into(),95,0,3);assert!(s.restore());
        while de_f_status(18,0)<310{assert!(s.action(5,0));}
        assert!(s.action(45,0));assert!(s.action(53,0));assert!(s.action(54,0));
        assert!(s.action(46,12));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==79).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(55,id));let before=(de_f_status(18,0),de_f_status(199,0),de_f_status(105,21),de_f_status(105,20));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(199,0),de_f_status(105,21),de_f_status(105,20)),before);
        assert!(s.action(50,0));let after=(de_f_status(18,0),de_f_status(19,0),de_f_status(105,21),de_f_status(105,20));
        assert_eq!((after.2,after.3),(79,80));assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(105,21),de_f_status(105,20)),after);
    }
    #[test]
    fn valvetrain_replays_pending_then_completed(){
        let mut s=Save::new("Culasse".into(),95,0,3);assert!(s.restore());
        while de_f_status(18,0)<350{assert!(s.action(5,0));}
        assert!(s.action(45,0));assert!(s.action(53,0));assert!(s.action(57,0));
        for (family,kind) in [(22,83),(23,88)]{
            assert!(s.action(28,kind));assert!(s.action(11,0));assert!(s.action(11,0));
            let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==kind).map(|i|de_f_status(101,i)).unwrap();
            assert!(s.action(39,id));
            let before=(de_f_status(18,0),de_f_status(199,0),de_f_status(105,family));
            assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(199,0),de_f_status(105,family)),before);
            assert!(s.action(50,0));assert_eq!(de_f_status(105,family),kind);
            assert!(s.restore());assert_eq!(de_f_status(105,family),kind);
        }
        assert_eq!(de_f_status(225,0),1);
    }
    #[test]
    fn ignition_replays_pending_install_and_retains_removed_kit(){
        let mut s=Save::new("Allumage".into(),95,0,3);assert!(s.restore());
        while de_f_status(18,0)<350{assert!(s.action(5,0));}
        for op in [45,53,57,58,63]{assert!(s.action(op,0));}
        assert!(s.action(28,95));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==95).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));let pending=(de_f_status(18,0),de_f_status(199,0),de_f_status(105,25));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(199,0),de_f_status(105,25)),pending);
        assert!(s.action(50,0));assert_eq!(de_f_status(105,25),95);
        assert!((0..de_f_status(100,0)).any(|i|de_f_status(102,i)==94));
        let cash=de_f_status(18,0);assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(105,25)),(cash,95));
    }
    #[test]
    fn intake_replays_pending_install_and_retains_removed_kit(){
        let mut s=Save::new("Admission".into(),100,0,3);assert!(s.restore());
        while de_f_status(18,0)<350{assert!(s.action(5,0));}
        for op in [45,53,57,58,63,64]{assert!(s.action(op,0));}
        assert!(s.action(28,100));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==100).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));let pending=(de_f_status(18,0),de_f_status(199,0),de_f_status(105,26));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(199,0),de_f_status(105,26)),pending);
        assert!(s.action(50,0));assert_eq!(de_f_status(105,26),100);
        assert!((0..de_f_status(100,0)).any(|i|de_f_status(102,i)==98));
        let cash=de_f_status(18,0);assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(105,26)),(cash,100));
    }
    #[test]
    fn service_replays_high_id_pending_install_and_retains_removed_kit(){
        let mut s=Save::new("Distribution".into(),100,0,3);assert!(s.restore());
        while de_f_status(18,0)<350{assert!(s.action(5,0));}
        for op in [45,53,57,58,63,64,65,66]{assert!(s.action(op,0));}
        assert!(s.action(28,132));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==132).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));let pending=(de_f_status(18,0),de_f_status(199,0),de_f_status(105,34));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(199,0),de_f_status(105,34)),pending);
        assert!(s.action(50,0));assert_eq!(de_f_status(105,34),132);
        assert!((0..de_f_status(100,0)).any(|i|de_f_status(102,i)==131));
        let cash=de_f_status(18,0);assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(105,34)),(cash,132));
    }
    #[test]
    fn nitrous_replays_cost_reserve_and_mode(){
        let mut s=Save::new("Nitrous".into(),100,0,3);assert!(s.restore());
        while de_f_status(18,0)<350{assert!(s.action(5,0));}
        for op in [45,53,57,58,63,64,65,66,67]{assert!(s.action(op,0));}
        assert!(s.action(28,144));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==144).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));assert!(s.action(50,0));assert!(s.action(69,0));assert!(s.action(68,0));
        let cash=de_f_status(18,0);assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(254,0),de_f_status(256,0)),(cash,1800,0));
    }
    #[test]
    fn airpath_replays_pending_install_and_retains_removed_part(){
        let mut s=Save::new("Echappement".into(),100,0,3);assert!(s.restore());
        while de_f_status(18,0)<350{assert!(s.action(5,0));}
        for op in [45,53,57,58,63,64,65]{assert!(s.action(op,0));}
        assert!(s.action(28,112));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==112).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));let pending=(de_f_status(18,0),de_f_status(199,0),de_f_status(105,29));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(199,0),de_f_status(105,29)),pending);
        assert!(s.action(50,0));assert_eq!(de_f_status(105,29),112);
        assert!((0..de_f_status(100,0)).any(|i|de_f_status(102,i)==111));
        let cash=de_f_status(18,0);assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(105,29)),(cash,112));
    }
    #[test]
    fn ecu_replays_pending_calibration_and_custom_settings(){
        use drag_engine::powertrain_ecu::Tune;
        let mut s=Save::new("ECU".into(),95,0,3);assert!(s.restore());
        while de_f_status(18,0)<350{assert!(s.action(5,0));}
        for op in [45,53,57,58]{assert!(s.action(op,0));}
        assert!(s.action(59,1));
        let pending=(de_f_status(18,0),de_f_status(199,0),de_f_status(232,0));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(199,0),de_f_status(232,0)),pending);
        assert!(s.action(50,0));assert_eq!(de_f_status(232,0),de_f_status(235,1));
        assert!(s.action(28,92));assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==92).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));assert!(s.action(50,0));
        let arg=Tune{rpm:8000,spark:1,..Tune::STOCK}.encode().unwrap();
        assert!(s.action(62,arg));assert!(s.action(61,arg));
        let after=(de_f_status(18,0),de_f_status(19,0),de_f_status(232,0),de_f_status(233,0));
        assert_eq!(after.2,arg);assert_eq!(after.3,1);
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(232,0),de_f_status(233,0)),after);
    }
    #[test]
    fn professional_job_replays_pending_then_completed_and_diy_is_deterministic(){
        let mut s=Save::new("Atelier".into(),123,0,3);
        assert!(s.restore());
        assert!(s.action(45,0));
        assert!(s.action(20,0)); // cash for the seed's brake market offer
        assert_eq!(de_f_status(113,3),5);
        assert!(s.action(26,3));
        let id=de_f_status(101,0);
        let before=de_f_status(104,1);
        let credits=de_f_status(18,0);
        assert!(s.action(39,id));
        let pending=(de_f_status(18,0),de_f_status(19,0),de_f_status(199,0),de_f_status(104,1));
        assert_eq!(pending.0,credits-de_f_status(193,205));assert_eq!(pending.3,before);
        assert!(pending.2>0);
        assert!(s.restore());
        assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(199,0),de_f_status(104,1)),pending);
        assert!(s.action(50,0));assert_eq!(de_f_status(19,0),pending.1+pending.2);assert_eq!(de_f_status(199,0),0);assert_eq!(de_f_status(104,1),id);
        assert!(s.restore());assert_eq!(de_f_status(104,1),id);assert_eq!(de_f_status(199,0),0);
    }
}

#[cfg(test)]
mod halfshaft_journal_tests {
    use super::*;
    #[test]
    fn halfshaft_activation_purchase_and_queued_fitting_replay(){
        let mut s=Save::new("Cardans".into(),123,0,3);
        assert!(s.restore());assert!(s.action(45,0));assert!(s.action(70,0));
        assert_eq!(de_f_status(105,38),147);
        assert!(s.action(20,0));
        let cash=de_f_status(18,0);let price=de_f_status(111,147);
        assert!(s.action(28,147));assert_eq!(de_f_status(18,0),cash-price);
        assert!(s.action(11,0));assert!(s.action(11,0));
        let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==147).map(|i|de_f_status(101,i)).unwrap();
        assert!(s.action(39,id));
        let pending=(de_f_status(18,0),de_f_status(19,0),de_f_status(199,0),de_f_status(104,38));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(199,0),de_f_status(104,38)),pending);
        assert!(s.action(50,0));assert_eq!(de_f_status(104,38),id);
        let completed=(de_f_status(18,0),de_f_status(19,0),de_f_status(104,38),de_f_status(106,38));
        let encoded=serde_json::to_string(&s).unwrap();let decoded:Save=serde_json::from_str(&encoded).unwrap();
        assert!(decoded.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(104,38),de_f_status(106,38)),completed);
    }
}

#[cfg(test)]mod differential_journal_tests{
 use super::*;
 #[test]fn manual_strength_job_replays_paid_once_and_retains_condition(){
   let mut s=Save::new("Renfort 5MT".into(),123,0,3);assert!(s.restore());
   // Legacy job records remain replayable; start from a funded historical journal.
   for _ in 0..3{assert!(s.action(5,0));}assert!(s.action(45,0));
   let id=de_f_status(104,9);let condition=de_f_status(106,9);let cash=de_f_status(18,0);
   assert_eq!(de_f_status(300,0),1);assert_eq!(de_f_status(209,210),0);
   assert!(!s.action(28,210));assert!(!s.action(82,0));
   assert!(s.action(81,0));assert_eq!(de_f_status(18,0),cash-54);assert!(!s.action(81,0));
   let encoded=serde_json::to_string(&s).unwrap();let mut decoded:Save=serde_json::from_str(&encoded).unwrap();assert!(decoded.restore());
   for _ in 0..4{if de_f_status(105,9)==210{break}assert!(decoded.action(50,0));}
   assert_eq!(de_f_status(105,9),210);assert_eq!(de_f_status(104,9),id);
   assert_eq!(de_f_status(106,9),condition);assert_eq!(de_f_status(182,210),1800);
   assert_eq!(de_f_status(300,0),0);assert!(!decoded.action(81,0));assert!(decoded.restore());
   assert_eq!(de_f_status(105,9),210);assert_eq!(de_f_status(18,0),cash-54);
 }
 #[test]fn welding_job_and_conversion_replay(){
   let mut s=Save::new("Différentiel".into(),123,0,3);
   assert!(s.restore());for op in [45,70,71]{assert!(s.action(op,0));}
   let id=de_f_status(104,10);let cash=de_f_status(18,0);
   assert!(s.action(74,0));assert_eq!(de_f_status(18,0),cash-12);
   let pending=(de_f_status(199,0),de_f_status(19,0),de_f_status(105,10));
   let encoded=serde_json::to_string(&s).unwrap();let mut decoded:Save=serde_json::from_str(&encoded).unwrap();
   assert!(decoded.restore());assert_eq!((de_f_status(199,0),de_f_status(19,0),de_f_status(105,10)),pending);
   assert!(decoded.action(50,0));assert_eq!(de_f_status(105,10),154);assert_eq!(de_f_status(104,10),id);
   assert!(decoded.restore());assert_eq!(de_f_status(105,10),154);assert_eq!(de_f_status(104,10),id);
 }
}


#[cfg(test)]mod chassis_safety_journal_tests{
 use super::*;
 use crate::de_f_status;
 #[test]fn gate_and_fuel_refill_replay_exactly(){
     let mut s=Save::new("Chassis".into(),95,0,3);
     assert!(s.restore());assert!(s.action(45,0));assert!(s.action(77,0));
     let before=de_f_status(18,0);assert!(s.action(78,0));assert_eq!(de_f_status(18,0),before-2);
     let expected=(de_f_status(18,0),de_f_status(19,0),de_f_status(277,0),de_f_status(281,0),de_f_status(280,7));
     assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(277,0),de_f_status(281,0),de_f_status(280,7)),expected);
 }
}

#[cfg(test)]mod suspension_fitment_journal_tests{
 use super::*;
 #[test]fn paid_custom_tune_and_wheel_pair_replay(){
    let mut s:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fs.json")).unwrap();
    let source=s.clone();s.events.clear();s.terminal=None;assert!(s.restore());
    for e in source.events{match e{Event::Action(op,arg)=>assert!(s.action(op,arg)),Event::Ticks(n,cmd,g)=>for _ in 0..n{assert!(s.tick(cmd,g));}}
        if de_f_status(73,0)!=0&&de_f_status(18,0)>=185{break}}
    assert!(de_f_status(18,0)>=185);assert!(s.action(45,0));assert!(s.action(77,0));
    for k in [62,199,201]{assert!(s.action(28,k));assert!(s.action(11,0));assert!(s.action(11,0));}
    let available=|kind|(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==kind).map(|i|de_f_status(101,i)).unwrap();
    assert!(s.action(39,available(62)));assert!(s.action(50,0));
    let tune=drag_engine::chassis_tuning::SuspensionTune([0,2,0,2,0,1]).encode();
    assert!(s.action(79,tune));let pending=(de_f_status(18,0),de_f_status(19,0),de_f_status(199,0),de_f_status(287,0));
    assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(199,0),de_f_status(287,0)),pending);
    assert!(s.action(50,0));assert_eq!(de_f_status(287,0),tune);
    assert!(s.action(90,available(201)));let pending=(de_f_status(18,0),de_f_status(19,0),de_f_status(199,0),de_f_status(105,0));
    assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(199,0),de_f_status(105,0)),pending);
    assert!(s.action(50,0));assert_eq!((de_f_status(105,0),de_f_status(105,18)),(199,201));
    let done=(de_f_status(18,0),de_f_status(19,0),de_f_status(104,0),de_f_status(104,18),de_f_status(287,0));
    let encoded=serde_json::to_string(&s).unwrap();let decoded:Save=serde_json::from_str(&encoded).unwrap();assert!(decoded.restore());
    assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(104,0),de_f_status(104,18),de_f_status(287,0)),done);
 }
}

#[cfg(test)]
mod native_android_shift_replay {
    use super::*;
    #[test]
    fn actual_native_one_to_two() {
        let Ok(path)=std::env::var("DRAG_ANDROID_SHIFT_WITNESS") else {return};
        let raw=std::fs::read_to_string(path).expect("actual Android gesture journal");
        let slots=decode_slots(&raw);
        assert_eq!(slots.len(),1);
        let s=&slots[0];
        assert_eq!(s.assists,1,"automatic launch only, manual gearbox");
        let shifts:Vec<_>=s.events.iter().enumerate().filter_map(|(i,event)|match *event{
            Event::Ticks(n,cmd,gas) if cmd&3==2=>Some((i,n,gas)),_=>None
        }).collect();
        assert_eq!(shifts.len(),1,"a held gesture must never repeat");
        let (index,n,gas)=shifts[0];assert_eq!((n,gas),(1,100));
        let mut before=s.clone();before.events.truncate(index);
        assert!(before.restore(),"replay native before-shift prefix");
        assert_eq!(de_f_frame(0),2.,"actual racing phase, not a launch command");
        assert_eq!(de_f_frame(9),1.,"first gear engaged by assisted launch");
        let speed=de_f_frame(4);let rpm=de_f_frame(2);
        assert!(speed>0.,"vehicle must be moving during swipe");
        let mut after=s.clone();after.events.truncate(index+1);
        assert!(after.restore(),"replay native shift command");
        assert_eq!(de_f_frame(9),2.,"upward swipe must really engage second gear");
        assert!(s.events[index+1..].iter().any(|e|matches!(e,Event::Ticks(_,_,0))),"pedal release after shift");
        println!("ACTUAL ANDROID JOURNAL: gear 1 -> 2, speed {:.1} km/h, rpm {:.0}, one held-throttle command, subsequent release verified",speed*3.6,rpm);
    }
}

#[cfg(test)]
mod platform_journal {
    use super::*;
    #[test]
    fn fleet_safety_install_replay_is_independent() {
        use drag_engine::f_garage::RunningPartKind::*;
        let mut s=Save::new("Safety fixture".into(),450,0,3);assert!(s.restore());
        while de_f_status(18,0)<1000{assert!(s.action(5,0));}
        assert!(s.action(45,0));assert!(s.action(94,2));assert!(s.action(95,2));
        assert_eq!(de_f_status(280,7),31);
        for kind in [RaceCage,RaceSeat,RaceHarness,FuelCell,DragParachute] {
            assert!(s.action(97,kind as u32));assert!(s.action(50,0));
            let part=(0..de_f_status(406,0)).find(|&i|de_f_status(408,i)==kind as u32).unwrap();
            assert!(s.action(98,de_f_status(407,part)));assert!(s.action(50,0));
        }
        assert_eq!(de_f_status(280,7),0);
        assert_eq!(de_f_status(415,0),12000);
        let snapshot=(de_f_status(18,0),de_f_status(19,0),de_f_status(405,0));
        assert!(s.restore());assert_eq!(de_f_status(280,7),0);
        assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(405,0)),snapshot);
        assert!(s.action(95,1));assert!(s.action(95,2));assert_eq!(de_f_status(280,7),0);
    }
    #[test]
    fn daily_forte_seven_speed_replay(){
        use drag_engine::vehicle_platform::ModelId;
        for id in [ModelId::ForteGtLimited,ModelId::ElantraNLine]{
        let mut s=Save::new("Seven speed fixture".into(),450,0,1);
        assert!(s.restore());while de_f_status(18,0)<600{assert!(s.action(5,0));}
        assert!(s.action(45,0));assert!(s.action(94,id as u32));
        assert!(s.action(95,2));assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));
        for _ in 0..2000{if de_f_frame(0)==2.{break}assert!(s.tick(0,100));}
        assert_eq!(de_f_frame(9),1.);
        // Deliberately early manual shifts test the mechanics/controls through
        // the actual Session journal, not a claim that this is a fast pass.
        for next in 2..=7{
            for _ in 0..50{assert!(s.tick(0,100));}
            assert!(s.tick(2,100));assert_eq!(de_f_frame(9),next as f32);
        }
        for _ in 0..50{assert!(s.tick(0,100));}assert!(s.tick(2,100));assert_eq!(de_f_frame(9),7.);
        let snapshot=(de_f_frame(9).to_bits(),de_f_frame(2).to_bits(),de_f_frame(4).to_bits(),de_f_frame(5).to_bits());
        let restored:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();assert!(restored.restore());
        assert_eq!((de_f_frame(9).to_bits(),de_f_frame(2).to_bits(),de_f_frame(4).to_bits(),de_f_frame(5).to_bits()),snapshot);
    }
    }
    #[test]
    fn wave4_vw_manual_dual_final_replay(){
        use drag_engine::vehicle_platform::ModelId;
        for id in [ModelId::GolfGtiRabbit19,ModelId::GolfR19,ModelId::Mx5Club19,ModelId::BrzTs24,ModelId::WrxBase21,ModelId::MustangGt15,ModelId::ChallengerScat15,ModelId::CamaroLtV616,ModelId::Bmw328i11,ModelId::Legacy25Mt17]{
            let mut s=Save::new("VW six-speed fixture".into(),450,0,1);
            assert!(s.restore());while de_f_status(18,0)<800{assert!(s.action(5,0));}
            assert!(s.action(45,0));assert!(s.action(94,id as u32));assert!(s.action(95,2));
            assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));
            for _ in 0..2000{if de_f_frame(0)==2.{break}assert!(s.tick(0,100));}
            assert_eq!(de_f_frame(9),1.);
            for next in 2..=6{
                for _ in 0..100{assert!(s.tick(0,100));}
                assert!(s.tick(2,100));assert_eq!(de_f_frame(9),next as f32);
            }
            for _ in 0..100{assert!(s.tick(0,100));}assert!(s.tick(2,100));assert_eq!(de_f_frame(9),6.);
            let snapshot=(de_f_frame(9).to_bits(),de_f_frame(2).to_bits(),de_f_frame(4).to_bits(),de_f_frame(5).to_bits());
            let restored:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();assert!(restored.restore());
            assert_eq!((de_f_frame(9).to_bits(),de_f_frame(2).to_bits(),de_f_frame(4).to_bits(),de_f_frame(5).to_bits()),snapshot);
        }
    }
    #[test]
    fn wave3_accord_manual_purchase_workshop_and_race_replay(){
        use drag_engine::vehicle_platform::ModelId;
        let id=ModelId::Accord18Sport20Manual;
        let mut s=Save::new("Accord 2.0T fixture".into(),450,0,3);
        assert!(s.restore());while de_f_status(18,0)<700{assert!(s.action(5,0));}
        assert!(s.action(45,0));let before=de_f_status(18,0);
        assert!(s.action(94,id as u32));assert_eq!(de_f_status(18,0),before-id.model().base_price);
        assert!(s.action(95,2));assert!(!s.action(97,166));
        assert!(s.action(97,307));assert!(s.action(50,0));
        let part=(0..de_f_status(406,0)).find(|&i|de_f_status(408,i)==307).unwrap();
        assert!(s.action(98,de_f_status(407,part)));assert!(s.action(50,0));
        assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));
        for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
        assert_eq!(de_f_status(1,0),0);assert!(de_f_status(405,0)<30000);
        let snapshot=(de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0));
        let restored:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(restored.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0)),snapshot);
    }
    #[test]
    fn wave2_cvt_purchase_workshop_and_race_replay(){
        use drag_engine::vehicle_platform::ModelId;
        for id in [ModelId::CivicTouring,ModelId::SentraSr,ModelId::CorollaSeUpgrade,ModelId::ElantraPreferred,ModelId::Accord24Ex,ModelId::ImprezaBase24,ModelId::ImprezaRs24,ModelId::AltimaSlV616,ModelId::LancerEsCvt17]{
            let mut s=Save::new("Wave 2 CVT fixture".into(),450,0,3);
            assert!(s.restore());while de_f_status(18,0)<700{assert!(s.action(5,0));}
            assert!(s.action(45,0));let before=de_f_status(18,0);
            assert!(s.action(94,id as u32));assert_eq!(de_f_status(18,0),before-id.model().base_price);
            assert!(s.action(95,2));assert!(!s.action(97,163));assert!(s.action(97,167));assert!(s.action(50,0));
            let part=(0..de_f_status(406,0)).find(|&i|de_f_status(408,i)==167).unwrap();
            assert!(s.action(98,de_f_status(407,part)));assert!(s.action(50,0));
            assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));
            for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
            assert_eq!(de_f_status(1,0),0);assert!(de_f_status(405,0)<30000);
            let snapshot=(de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0));
            let restored:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
            assert!(restored.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0)),snapshot);
        }
    }
    #[test]
    fn daily_trim_purchase_part_and_race_replay(){
        use drag_engine::vehicle_platform::ModelId;
        let mut s=Save::new("Daily trim fixture".into(),450,0,3);
        // Old journals can still replay the original unrestricted market.
        // Staged medals and unlock are checked separately in the core suite.
        assert!(s.restore());
        while de_f_status(18,0)<700{assert!(s.action(5,0));}
        assert!(s.action(45,0));
        let before=de_f_status(18,0);
        assert!(s.action(94,ModelId::Mazda3GtTurbo as u32));
        assert_eq!(de_f_status(18,0),before-ModelId::Mazda3GtTurbo.model().base_price);
        assert!(s.action(95,2));assert_eq!(de_f_status(400,0),ModelId::Mazda3GtTurbo as u32);
        assert!(s.action(97,157));assert!(s.action(50,0));
        let part=(0..de_f_status(406,0)).find(|&i|de_f_status(408,i)==157).unwrap();
        assert!(s.action(98,de_f_status(407,part)));assert!(s.action(50,0));
        assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));
        for _ in 0..8000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
        assert_eq!(de_f_status(1,0),0);assert!(de_f_status(405,0)<30000);
        let snapshot=(de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0));
        let restored:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(restored.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0)),snapshot);
    }
    #[test]
    fn fleet_purchase_fit_and_actual_race_replay() {
        let mut s=Save::new("Fleet fixture".into(),450,0,3);
        assert!(s.restore());
        while de_f_status(18,0)<600{assert!(s.action(5,0));}
        assert!(s.action(45,0));
        assert!(s.action(94,3));assert!(s.action(95,2));
        assert!(s.action(97,157));assert!(s.action(50,0));
        let part=(0..de_f_status(406,0)).find(|&i|de_f_status(408,i)==157).unwrap();
        assert!(s.action(98,de_f_status(407,part)));
        let before=(de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(401,0));
        assert!(s.restore());assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(401,0)),before);
        assert!(s.action(50,0));assert!(s.action(1,de_f_status(3,0)));
        assert!(s.tick(1,100));for _ in 0..6000{if de_f_status(1,0)==0{break}assert!(s.tick(0,100));}
        assert_eq!(de_f_status(1,0),0);
        let snapshot=(de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0));
        assert!(snapshot.3<30000);
        let decoded:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(decoded.restore());
        assert_eq!((de_f_status(18,0),de_f_status(19,0),de_f_status(400,0),de_f_status(405,0),de_f_status(8,0)),snapshot);
    }
}
