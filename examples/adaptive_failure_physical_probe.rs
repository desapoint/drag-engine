use drag_engine::{race::{Race,Action,Phase},vehicle_platform::{ModelId,PlatformDrive},card_rewards::{Collection,Equipment,promotion_id,Rarity,KIT},platform_workshop::SpecialistWorkshop};
fn main(){
 for id in [ModelId::AltimaSlV616,ModelId::CorollaSeUpgrade,ModelId::Gr86Premium24,ModelId::GolfR19] {
  let catalogs=match id{ModelId::AltimaSlV616|ModelId::CorollaSeUpgrade=>vec![0,167,168],ModelId::Gr86Premium24=>vec![0,160,161],_=>vec![0]};
  for cat in catalogs {for level in [0,1,3] {for health in [1.,0.7] {
   let mut d=PlatformDrive::new(id).unwrap();if cat!=0{assert!(d.fit_new_specialist(cat));}
   let mut c=d.healthy_spec();let mut cards=Collection::default();
   for card in 1..=20 {if card==KIT{continue}for _ in 0..level{assert!(cards.obtain(card));}if level==3{assert!(cards.obtain(promotion_id(card,Rarity::Legendary)));}}
   c=cards.effects(Equipment::default()).apply(c);
   c.gears.transmission.variator.health=health;c.gears.transmission.internal_health=health;c.clutch.health=health;
   let mut r=Race::new(123,c,20.,1.);r.configure_traction_feedback();r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_shift_assist(true);
   let mut green=None;
   for _ in 0..12000 {let f=r.frame();if f.event==2{green=Some(f.tick);}let a=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.gear==0&&green.is_some_and(|g|f.tick-g>=14)=>Action::Launch,_=>Action::None};let f=r.step_controlled(a,1.);if let Some(s)=f.result{let tx=r.transmission_state();let g=r.gear_state();let cap=c.gears.transmission.variator.rating_nm;println!("{id:?},{cat},{level},{health},{:.4},{},{cap:.1},{:.3},{:.2},{:.1},{:.2},{:.2},{:.2},{:.2},{:?}",s.et-s.reaction,s.foul,tx.variator_damage,tx.variator_temperature,tx.variator_peak_nm,tx.converter_damage,tx.internal_damage,g.gear_damage,r.clutch_state().energy_j,SpecialistWorkshop::quote(id,cat).map(|(p,q)|(p,q.labor)));break}}
  }}}
 }
}
