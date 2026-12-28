//! Real-time run records are independent of simulation ticks and calendar
//! days. All events are retained so an attempt can be studied/reproduced.
use crate::profile::{Event,Save};
use drag_engine::session::*;
use serde::{Serialize,Deserialize};

pub fn now_ms()->u64{
    #[cfg(target_arch="wasm32")]
    {js_sys::Date::now().max(0.) as u64}
    #[cfg(not(target_arch="wasm32"))]
    {std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0,|d|d.as_millis().min(u64::MAX as u128)as u64)}
}
pub fn elapsed(start:u64,end:u64)->Option<u64>{if start==0{None}else{end.checked_sub(start)}}
pub fn clock_string(ms:Option<u64>)->String{
    let Some(ms)=ms else{return "—".into()};let s=ms/1000;
    format!("{:02}:{:02}:{:02}.{:03}",s/3600,s/60%60,s%60,ms%1000)
}
#[derive(Clone,Copy,Serialize,Deserialize,Debug,PartialEq,Eq)]
pub enum Outcome{Victory,Defeat,Abandoned}
impl Outcome{pub fn name(self)->&'static str{match self{Self::Victory=>"Réussie",Self::Defeat=>"Défaite",Self::Abandoned=>"Abandonnée"}}}
#[derive(Clone,Serialize,Deserialize,Debug,PartialEq,Eq)]
pub struct Record{
    pub seed:u32,pub rules:u32,pub difficulty:u32,pub assists:u32,pub meta:bool,
    pub start_xp:[u32;4],#[serde(default)] pub start_progression_points:u32,#[serde(default)] pub start_progression_levels:u32,pub started_ms:u64,pub ended_ms:u64,pub elapsed_ms:Option<u64>,
    pub outcome:Outcome,pub rank:u32,pub medals:u32,pub day_ticks:u32,pub races:u32,
    pub trees:u32,pub trace:Vec<String>,pub events:Vec<Event>,
}
fn st(k:u32)->u32{de_f_status(k,0)}
fn cash(value:u32)->String{drag_engine::economy::EconomyVersion::from_id(st(445)).expect("active economy").format(value)}
fn rank(n:u32)->&'static str{crate::garage_ui::rank(n)}
fn action_label(op:u32,arg:u32)->String{
    match op{
        1=>format!("Arbre {} #{} · Étape {} · Nœud {arg}{}",rank(st(44)),st(135),st(5)+1,if arg==st(47){" · Rival"}else{""}),
        2=>format!("Inscription · Championnat {}",rank(arg.max(1))),
        3=>if st(45)==8{format!("Finale · Passe {}",st(147)+de_f_status(147,1)+1)}else{format!("Championnat {} · Manche",rank(st(45)))},
        4=>format!("Échappement · {arg}"),5|20=>"Contrat atelier".into(),
        6=>format!("Commande · Pièce {}{}",arg&7,if arg&256!=0{" · Express"}else{""}),
        7=>format!("Installation · Pièce {arg}"),8 if arg==18=>"Carte choisie · Kit secours".into(),8=>if drag_engine::card_rewards::promotion(arg as u16){format!("Rareté + · {} · {}",crate::reward_ui::card_name(arg),drag_engine::card_rewards::promoted_rarity(arg as u16).unwrap().name())}else{format!("Carte choisie · {} · Niv. {}",crate::reward_ui::card_name(arg),de_f_status(154,arg))},9=>format!("Carte bloquée · {}",crate::reward_ui::card_name(arg)),10=>"Relance des cartes".into(),
        11=>"Attendre une journée".into(),12=>"Rafraîchir le marché".into(),
        13|22|26=>format!("Achat · Offre {arg} · Catégorie {} · {}",de_f_status(38,arg),cash(de_f_status(39,arg))),
        14=>format!("Véhicule sélectionné · {}",arg+1),15=>format!("Service aux puits · Pièce {arg}"),
        16=>format!("Championnat {} · Qualification confirmée",rank(st(45))),
        17=>format!("2-step · {arg} tr/min"),18|19=>"Kit secours".into(),
        21=>format!("Diagnostic · Test {arg}"),23|27|30=>format!("Installation · Pièce #{arg}"),
        24|28=>format!("Commande · Modèle #{arg}"),25|29=>format!("Revente · Pièce #{arg}"),
        31=>if arg==1{"Diagnostic · Suralimentation".into()}else{"Diagnostic · Freins".into()},32=>"Réparation · Châssis".into(),
        33=>format!("Préférence d’arbre · {}",if arg==0{"Auto"}else{rank(arg)}),
        34=>format!("Mystère · Arbre {} #{} · Nœud {arg}",rank(st(44)),st(135)),
        35=>format!("Préparation installée · {}",drag_engine::campaign::package(arg).map_or("—",|p|p.name)),
        38=>format!("Investissement · {} · Niveau {}",drag_engine::run_progression::NAMES.get(arg as usize).copied().unwrap_or("—"),de_f_status(160,arg)+1),
        36=>"Inscription · Championnat final".into(),37=>"Égalité · Retour aux parcours".into(),
        39|41|43=>format!("Atelier · Montage professionnel · {arg}"),40|42|44=>format!("Atelier · Montage autonome · {arg}"),45=>"Atelier · Règles de montage".into(),46|47=>format!("Kit · Achat · {arg}"),48|49=>format!("Kit · Compléter · {arg}"),50=>"Atelier · Attendre la fin du montage".into(),57=>"Atelier · Culasse et arbre à cames (alpha)".into(),58=>"Atelier · Réglage ECU (alpha)".into(),59|60=>format!("ECU · Préréglage {arg}"),61=>"ECU · Réglage personnalisé".into(),62=>"ECU · Diagnostic professionnel".into(),63=>"Atelier · Allumage (alpha)".into(),64=>"Atelier · Collecteur admission (alpha)".into(),65=>"Atelier · Admission et échappement (alpha)".into(),66=>"Atelier · Lubrification, refroidissement, distribution".into(),67=>"Atelier · Suralimentation et nitrous".into(),68=>format!("Nitrous · Mode {arg}"),69=>"Nitrous · Remplissage".into(),_=>format!("Action {op} · {arg}"),
    }
}
impl Record{
    /// Replay canonical accepted actions, extracting route/race context rather
    /// than guessing identities from seed alone. This leaves the shared core
    /// exactly at the save's final journal state.
    pub fn capture(save:&Save,outcome:Outcome,end:u64)->Self{
        assert!(save.restore_base());
        let mut trace=Vec::new();let mut races=0;let mut trees=0;let mut last_race=0;
        for &e in &save.events{
            match e{
                Event::Action(op,arg)=>{
                    let label=action_label(op,arg);
                    assert_eq!(de_f_action(op,arg),1);
                    trace.push(label);
                    if matches!(op,1|3){last_race=op;}
                    if op==3&&st(1)==0{races+=1;trace.push("Passe non disputée · Défaite".into());}
                    if op==34{let award=de_f_status(141,arg);
                        let desc=match award{1|2=>cash(de_f_status(142,award-1)),3=>"Kit secours".into(),4=>cash(de_f_status(142,2)),1001..=1420=>{let id=award-1000;format!("{} · Niv. {} · {}",crate::reward_ui::card_name(id),de_f_status(151,id),drag_engine::card_rewards::Rarity::from_id(de_f_status(152,id)as u8).name())},_=>"—".into()};
                        trace.push(format!("Mystère révélé · {desc}"));}

                },
                Event::Ticks(n,cmd,throttle)=>{
                    for _ in 0..n{
                        assert_ne!(st(1),0);de_f_tick(cmd,throttle as f32/100.);
                        if st(1)==0{
                            races+=1;let result=st(8);if result==4{trees+=1;}
                            let et=de_f_slip(8,0);let rival=de_f_slip(8,1);
                            let label=match result{1=>"Victoire",2=>"Défaite",3=>"Invalide",4=>"Rival battu",_=>"Passe"};
                            trace.push(format!("{label} · {:.3} / {:.3} s",et.max(0.),rival.max(0.)));
                            if last_race==3&&st(45)==8{trace.push(format!("Finale · {} : {}",de_f_status(147,0),de_f_status(147,1)));}
                            else if last_race==3&&st(9)>0&&st(0)!=2&&st(45)>0{
                                if let Some(i)=(0..st(9)).find(|&i|de_f_status(10,i)==1){
                                    trace.push(format!("Championnat {} · Place {} · {} pts",rank(st(45)),de_f_status(11,i),de_f_status(12,i)));
                                }
                            }
                        }
                    }
                }
            }
        }
        Self{seed:save.seed,rules:save.rules_version,difficulty:save.difficulty,assists:save.assists,meta:save.meta,start_xp:save.start_xp,start_progression_points:save.start_progression_points,start_progression_levels:save.start_progression_levels,started_ms:save.started_ms,ended_ms:end,elapsed_ms:elapsed(save.started_ms,end),outcome,rank:st(35),medals:st(46),day_ticks:st(19),races,trees,trace,events:save.events.clone()}
    }
    pub fn eligible(&self)->bool{self.outcome==Outcome::Victory&&self.elapsed_ms.is_some()&&crate::profile::rules_economy(self.rules).is_some()}
}
#[cfg(test)]mod tests{use super::*;#[test]fn wall_time_includes_closed_game_and_rejects_backwards_clock(){assert_eq!(elapsed(1000,7201000),Some(7200000));assert_eq!(elapsed(5000,4999),None);assert_eq!(elapsed(0,5000),None);assert_eq!(clock_string(Some(3661234)),"01:01:01.234");}}
