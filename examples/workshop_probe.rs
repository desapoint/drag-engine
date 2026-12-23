//! Reproducible developer probe of the real career API, not a UI mock.
//! cargo run --release --example workshop_probe
use drag_engine::{session::*,workshop};
fn st(k:u32,i:u32)->u32{de_f_status(k,i)}
fn action(op:u32,arg:u32){assert_eq!(de_f_action(op,arg),1,"op {op}, arg {arg}")}
fn main(){
    println!("catalogue_key,labor,professional_ticks,diy_ticks,expertise");
    for key in (0..=4).chain(101..=105).chain(201..=242){
        if let Some(q)=workshop::catalogue_quote(key){println!("{key},{},{},{},{}",q.labor,q.professional_ticks,q.self_ticks,q.expertise_required);}
    }
    assert_eq!(de_f_configure_route(123,0,3,2),1);
    assert_eq!(de_f_reward_model(3),1);
    action(45,0);action(20,0);
    assert_eq!(st(113,3),5);
    action(26,3);let id=st(101,0);let credits=st(18,0);let previous=st(104,1);
    assert_eq!(de_f_action(40,id),0,"novice brake installation is locked");
    action(39,id);
    println!("professional_booked,credits={},paid={},active_part={},pending_ticks={},ready={}",st(18,0),credits-st(18,0),st(104,1),st(199,0),st(27,0));
    assert_eq!(st(104,1),previous);assert_eq!(st(27,0),0);
    assert_eq!(de_f_action(29,id),0);assert_eq!(de_f_action(1,1),0);
    action(11,0);
    println!("professional_completed,credits={},active_part={},pending_ticks={},ready={}",st(18,0),st(104,1),st(199,0),st(27,0));
    assert_eq!(st(104,1),id);assert_eq!(st(199,0),0);assert_eq!(st(27,0),1);
}
