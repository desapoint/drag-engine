//! Presentation-side event journal. The existing Rust rules remain authority.
use drag_engine::session::*;
use serde::{Serialize,Deserialize};
pub const MAX_EVENTS:usize=40_000;
pub const MAX_TICKS:u64=1_000_000;
pub const DEFAULT_PAINT:[[u8;8];2]=[[0;8],[2,2,0,0,1,1,1,2]];
fn default_paint()->[[u8;8];2]{DEFAULT_PAINT}
#[derive(Clone,Serialize,Deserialize,Debug,PartialEq,Eq)]
pub enum Event { Action(u32,u32), Ticks(u32,u32,u32) }
#[derive(Clone,Serialize,Deserialize,Debug,PartialEq,Eq)]
pub struct Save {
    pub name:String,pub seed:u32,pub difficulty:u32,pub assists:u32,
    #[serde(default)] pub events:Vec<Event>,
    #[serde(default="default_paint")] pub paint:[[u8;8];2],
}
impl Save {
    pub fn new(name:String,seed:u32,difficulty:u32,assists:u32)->Self{
        Self{name,seed,difficulty,assists,events:Vec::new(),paint:DEFAULT_PAINT}
    }
    pub fn valid(&self)->bool{
        !self.name.trim().is_empty()&&self.name.chars().count()<=32&&self.difficulty<=2&&self.assists<=3&&self.events.len()<=MAX_EVENTS&&
        self.paint.iter().flatten().all(|&color|color<5)&&self.events.iter().map(|e|match *e{Event::Action(_,_)=>0,Event::Ticks(n,_,_)=>u64::from(n)}).sum::<u64>()<=MAX_TICKS&&
        self.events.iter().all(|e|match *e{Event::Action(op,arg)=>op<=34&&arg<=65535,Event::Ticks(n,cmd,throttle)=>(1..=12000).contains(&n)&&cmd<=2&&throttle<=100})
    }
    pub fn restore(&self)->bool{
        if !self.valid()||de_f_configure_route(self.seed,self.difficulty,self.assists,2)==0||de_f_reward_model(2)==0||de_f_launch_model(3)==0{return false}
        for e in &self.events{
            match *e{
                Event::Action(op,arg)=>if de_f_action(op,arg)==0{return false},
                Event::Ticks(n,cmd,g)=>for _ in 0..n{if de_f_status(1,0)==0{return false}de_f_tick(cmd,g as f32/100.)},
            }
        }
        true
    }
    pub fn action(&mut self,op:u32,arg:u32)->bool{
        if self.events.len()>=MAX_EVENTS||op>34||arg>65535||de_f_action(op,arg)==0{return false}
        self.events.push(Event::Action(op,arg));true
    }
    pub fn tick(&mut self,cmd:u32,throttle:u32)->bool{
        if self.events.len()>=MAX_EVENTS||de_f_status(1,0)==0||cmd>2||throttle>100{return false}
        let ticks=self.events.iter().map(|e|match *e{Event::Ticks(n,_,_)=>u64::from(n),_=>0}).sum::<u64>();
        if ticks>=MAX_TICKS{return false}
        de_f_tick(cmd,throttle as f32/100.);
        if let Some(Event::Ticks(n,c,t))=self.events.last_mut(){
            if *n<12000&&*c==cmd&&*t==throttle{*n+=1;return true}
        }
        self.events.push(Event::Ticks(1,cmd,throttle));true
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn persistent_action_matches_core(){
        let mut s=Save::new("Test".into(),450,1,0);
        assert!(s.restore());let cash=de_f_status(18,0);
        assert!(s.action(20,0));let earned=de_f_status(18,0);assert!(earned>cash);
        let day=de_f_status(19,0);assert!(s.action(11,0));assert!(de_f_status(19,0)>day);
        let expected=(de_f_status(18,0),de_f_status(19,0),de_f_status(3,0));
        let copy:Save=serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(copy.restore());assert_eq!(expected,(de_f_status(18,0),de_f_status(19,0),de_f_status(3,0)));
    }
    #[test]fn old_preview_loads(){let s:Save=serde_json::from_str(r#"{"name":"Old","seed":450,"difficulty":1,"assists":0}"#).unwrap();assert!(s.restore());assert_eq!(s.paint,DEFAULT_PAINT);}
}
