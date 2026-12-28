//! Local leaderboard and per-attempt history. All rows are sourced from the
//! saved canonical journal; no server, synthetic time or time estimate.
use super::*;
use garage_ui::{small,rank};
use run_history::{Record,Outcome};
#[derive(Default)]
pub(super)struct HistoryView{
    personal:bool,meta:bool,assists:u8,rules:u32,page:usize,detail:Option<(bool,usize,usize)>,detail_page:usize,
}
#[derive(Clone,Copy)]
struct Row<'a>{archived:bool,save:usize,index:usize,name:&'a str,record:&'a Record}
fn records<'a>(saves:&'a[Save],archives:&'a[Save])->Vec<Row<'a>>{
    let mut out=Vec::new();
    for (archived,slots)in [(false,saves),(true,archives)]{
        for (save,s)in slots.iter().enumerate(){
            for (index,r)in s.history.iter().chain(s.terminal.iter()).enumerate(){
                out.push(Row{archived,save,index,name:&s.name,record:r});
            }
        }
    }out
}
fn key(r:Row)->(bool,usize,usize){(r.archived,r.save,r.index)}
fn medals(n:u32)->String{let s=(1..=7).filter(|i|n&(1<<(i-1))!=0).map(rank).collect::<Vec<_>>().join(" · ");if s.is_empty(){"—".into()}else{s}}
fn filtered<'a>(mut all:Vec<Row<'a>>,v:&HistoryView)->Vec<Row<'a>>{
    if v.personal{all.sort_by_key(|r|std::cmp::Reverse(r.record.ended_ms));}
    else {all.retain(|r|r.record.outcome==Outcome::Victory&&r.record.elapsed_ms.is_some()&&r.record.rules==(if v.rules==0{profile::CURRENT_RULESET_VERSION}else{v.rules})&&r.record.meta==v.meta&&(v.assists==0||(r.record.assists==0)==(v.assists==1)));all.sort_by_key(|r|(r.record.elapsed_ms.unwrap_or(u64::MAX),r.record.ended_ms));}
    all
}
impl Runtime{
    pub(super)fn open_current_record(&mut self){
        self.history_view=Default::default();self.history_view.personal=true;
        if let Some(i)=self.current{if let Some(s)=self.saves.get(i){if s.terminal.is_some(){self.history_view.detail=Some((false,i,s.history.len()));}}}
        self.change(Scene::History);
    }
    pub(super)fn history_screen(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        p.rect_filled(p.clip_rect(),0.,DARK);
        let bg=if self.touch_enabled{Layout::backdrop(p.clip_rect())}else{l};
        gradient(p,bg.full(),Color32::from_rgb(29,44,55),DARK,true);
        if Self::back_at(ui,p,l,l.rect(58.,29.,44.,44.),true){if self.history_view.detail.take().is_none(){self.change(Scene::Title);}return}
        txt(p,l,126.,44.,20.,"DRAG ENGINE / RECORDS",GREEN,TextRole::Kicker);
        if small(ui,p,l,l.rect(1370.,30.,225.,43.),"records-global","Classement local",true,!self.history_view.personal){self.history_view.personal=false;self.history_view.page=0;self.history_view.detail=None;}
        if small(ui,p,l,l.rect(1605.,30.,250.,43.),"records-history","Historique",true,self.history_view.personal){self.history_view.personal=true;self.history_view.page=0;self.history_view.detail=None;}
        let line=Color32::from_rgb(59,79,92);
        if let Some(id)=self.history_view.detail{
            let all=records(&self.saves,&self.archives);
            let Some(row)=all.into_iter().find(|r|key(*r)==id)else{self.history_view.detail=None;return};
            let r=row.record;
            txt(p,l,94.,135.,64.,&format!("Tentative · {}",r.outcome.name()),WHITE,TextRole::Display);
            txt(p,l,94.,225.,25.,format!("{} · Seed {} · Règles v{}",row.name,r.seed,r.rules),DIM,TextRole::Body);
            txt(p,l,94.,279.,44.,run_history::clock_string(r.elapsed_ms),GREEN,TextRole::Mono);
            txt(p,l,94.,361.,23.,format!("Rang {} · Championnats {}",rank(r.rank),medals(r.medals)),WHITE,TextRole::Strong);
            txt(p,l,94.,402.,21.,format!("{} courses · {} arbres achevés · {} jours de jeu",r.races,r.trees,r.day_ticks/8),DIM,TextRole::Body);
            txt(p,l,94.,443.,21.,format!("{} · {} · {}",["Facile","Moyen","Difficile"][r.difficulty.min(2)as usize],if r.assists==0{"Sans aides"}else{"Avec aides"},if r.meta{"Méta"}else{"Sans méta"}),DIM,TextRole::Body);
            if !row.archived&&profile::rules_economy(r.rules).is_some()&&self.saves.get(row.save).is_some_and(|s|s.rules_version==r.rules)&&small(ui,p,l,l.rect(94.,526.,420.,56.),"records-retry","Retenter cette seed",true,true){
                let i=row.save;let seed=r.seed;
                if self.saves.get(i).is_some_and(|s|s.restore())&&de_f_status(1,0)==0{
                    self.current=Some(i);self.settings_origin=Scene::History;self.change(Scene::Settings);self.reset_seed=seed.to_string();self.pending_reset=Some((i,seed));return
                }else{if let Some(previous)=self.current.and_then(|i|self.saves.get(i)){let _=previous.restore();}self.message="Terminez la passe active avant de recommencer.".into();}
            }
            if small(ui,p,l,l.rect(94.,600.,420.,50.),"records-copy-seed","Copier la seed",true,false){ctx.copy_text(r.seed.to_string());}
            txt(p,l,94.,682.,19.,format!("XP initiale : {:?}",r.start_xp),DIM,TextRole::Body);
            txt(p,l,94.,730.,19.,if r.eligible(){"Admissible au classement"}else{"Hors classement"},if r.eligible(){GREEN}else{DIM},TextRole::Strong);
            if !self.message.is_empty(){txt(p,l,94.,800.,18.,&self.message,DIM,TextRole::Body);}
            txt(p,l,790.,135.,44.,"Parcours et décisions",WHITE,TextRole::Display);
            let offset=self.history_view.detail_page*17;
            for(i,t)in r.trace.iter().skip(offset).take(17).enumerate(){let y=225.+i as f32*45.;ui_layout::divider(p,l,790.,1850.,y,line);txt(p,l,802.,y+11.,19.,format!("{:03}   {}",offset+i+1,t),DIM,TextRole::Body);}
            if small(ui,p,l,l.rect(790.,1002.,200.,42.),"trace-prev","Précédent",offset>0,false){self.history_view.detail_page-=1;}
            if small(ui,p,l,l.rect(1650.,1002.,200.,42.),"trace-next","Suivant",offset+17<r.trace.len(),false){self.history_view.detail_page+=1;}
            return
        }
        txt(p,l,94.,135.,64.,if self.history_view.personal{"Historique des runs"}else{"Classement local"},WHITE,TextRole::Display);
        if !self.history_view.personal{
            for(i,n)in ["Sans méta","Avec méta"].into_iter().enumerate(){if small(ui,p,l,l.rect(94.+i as f32*220.,230.,210.,45.),("history-meta",i),n,true,self.history_view.meta==(i==1)){self.history_view.meta=i==1;self.history_view.page=0;}}
            let mut versions=records(&self.saves,&self.archives).iter().map(|r|r.record.rules).collect::<Vec<_>>();versions.push(profile::CURRENT_RULESET_VERSION);versions.sort_unstable();versions.dedup();
            let current=if self.history_view.rules==0{profile::CURRENT_RULESET_VERSION}else{self.history_view.rules};
            let label=format!("Règles v{current}");
            if small(ui,p,l,l.rect(535.,230.,200.,45.),"history-rules",&label,versions.len()>1,false){
                let i=versions.iter().position(|&v|v==current).unwrap_or(0);self.history_view.rules=versions[(i+1)%versions.len()];self.history_view.page=0;
            }
            for(i,n)in ["Toutes","Sans aides","Avec aides"].into_iter().enumerate(){if small(ui,p,l,l.rect(1170.+i as f32*220.,230.,210.,45.),("history-assists",i),n,true,self.history_view.assists==i as u8){self.history_view.assists=i as u8;self.history_view.page=0;}}
        }
        let rows=filtered(records(&self.saves,&self.archives),&self.history_view);
        let offset=self.history_view.page*10;
        for (x,s) in [(94.,"PLACE"),(200.,"SAUVEGARDE"),(650.,"SEED"),(900.,"DIFFICULTÉ"),(1170.,"RÉSULTAT"),(1450.,"CHRONO")]{txt(p,l,x,315.,16.,s,DIM,TextRole::Kicker);}
        for(i,row)in rows.iter().skip(offset).take(10).enumerate(){let y=350.+i as f32*62.;let r=row.record;
            ui_layout::divider(p,l,94.,1850.,y,line);
            txt(p,l,94.,y+18.,22.,if self.history_view.personal{"—".into()}else{format!("{}",offset+i+1)},DIM,TextRole::Strong);
            txt(p,l,200.,y+18.,22.,row.name,WHITE,TextRole::Strong);
            txt(p,l,650.,y+18.,21.,r.seed,DIM,TextRole::Mono);
            txt(p,l,900.,y+18.,21.,["Facile","Moyen","Difficile"][r.difficulty.min(2)as usize],DIM,TextRole::Body);
            txt(p,l,1170.,y+18.,21.,r.outcome.name(),if r.outcome==Outcome::Victory{GREEN}else{DIM},TextRole::Strong);
            txt(p,l,1450.,y+18.,21.,run_history::clock_string(r.elapsed_ms),WHITE,TextRole::Mono);
            if small(ui,p,l,l.rect(1710.,y+9.,140.,44.),("record-row",i),"Détails",true,false){self.history_view.detail=Some(key(*row));self.history_view.detail_page=0;}
        }
        if rows.is_empty(){txt(p,l,94.,407.,29.,if self.history_view.personal{"Aucune tentative terminée"}else{"Aucun chrono admissible"},DIM,TextRole::Body);}
        if small(ui,p,l,l.rect(94.,1002.,200.,42.),"history-prev","Précédent",offset>0,false){self.history_view.page-=1;}
        if small(ui,p,l,l.rect(1650.,1002.,200.,42.),"history-next","Suivant",offset+10<rows.len(),false){self.history_view.page+=1;}
        let _=frame;
    }
}
