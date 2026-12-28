//! Shared native/Web calibration screen. Editing the draft does not mutate
//! the journal or vehicle; all application, pricing and limits are core rules.
use super::*;
use garage_ui::{status,small,rank};
use drag_engine::powertrain_ecu::{Tune,MIN_RPM,MAX_RPM};
fn st(k:u32,a:u32)->u32{de_f_status(k,a)}
impl Runtime{
    pub(super) fn ecu_screen(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        txt(p,l,68.,207.,12.16,"GARAGE / PRÉPARATION / ECU",GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,207.),"Cartographie",87.,ui_type::Role::Display,-0.06,WHITE);
        let code=status(232);let current=Tune::decode(code).unwrap_or(Tune::STOCK);
        let programmable=status(233)!=0;
        txt(p,l,68.,337.,21.,format!("Rang {} · {} · {} tr/min",rank(status(35)),if programmable{"ECU programmable"}else if current==Tune::STOCK{"ECU origine"}else{"ECU reprogrammé"},current.rpm),DIM,TextRole::Body);
        let car=l.rect(141.,465.,987.,987.*357./963.);
        garage_ui::studio_floor(p,l,&self.art,car);self.art.vehicle(p,car,status(41)!=0,0.,0.,WHITE);
        txt(p,l,68.,870.,19.,"Le limiteur n’augmente pas la résistance du moteur.",WHITE,TextRole::Strong);
        txt(p,l,68.,906.,17.,"Vérifiez la courbe au dyno après le réglage.",DIM,TextRole::Body);
        if small(ui,p,l,l.rect(68.,973.,304.,44.),"ecu-back","Retour à la préparation",true,false){self.garage_tab=8;return}
        if small(ui,p,l,l.rect(390.,973.,304.,44.),"ecu-dyno","Ouvrir le dyno",status(199)==0,false){self.garage_tab=3;return}
        if small(ui,p,l,l.rect(712.,973.,304.,44.),"ecu-parts","ECU et pièces moteur",true,false){self.parts.open_category(0);self.garage_tab=6;return}
        let ready=status(73)!=0&&status(199)==0;
        txt(p,l,1270.,197.,12.16,"ATELIER / CARTOGRAPHIE",GREEN,TextRole::Kicker);
        ui_type::subhead(p,l,l.pos(1270.,220.),"Réglages",48.,WHITE);
        if status(199)>0{
            txt(p,l,1270.,306.,21.,format!("Travail en cours · {} / {} j",status(199),status(30)),DIM,TextRole::Body);
            if small(ui,p,l,l.rect(1270.,353.,555.,44.),"ecu-wait","Attendre la fin du travail",status(73)!=0,true){self.run_action(frame,50,0);}
            return
        }
        let xp=status(197);let fee=status(236);let diy_xp=status(238);
        txt(p,l,1270.,295.,16.,format!("Garage : {} / {} · Soi-même : {} · Expertise {diy_xp}",garage_ui::cash(fee),display_prefs::day_text(status(237),status(30)),display_prefs::day_text(status(239),status(30))),DIM,TextRole::Body);
        for (i,name) in ["Origine","Sport","Haut régime"].into_iter().enumerate(){
            let cand=st(235,i as u32);let rpm=Tune::decode(cand).unwrap_or(Tune::STOCK).rpm;
            let y=329.+i as f32*62.;
            txt(p,l,1270.,y+7.,17.,format!("{name} · {rpm} tr/min"),WHITE,TextRole::Strong);
            if small(ui,p,l,l.rect(1518.,y,150.,42.),("ecu-preset",i),&format!("Garage · {}",garage_ui::cash(fee)),ready&&cand!=code&&status(18)>=fee,false){self.run_action(frame,59,i as u32);return}
            if small(ui,p,l,l.rect(1679.,y,150.,42.),("ecu-self",i),"Soi-même",ready&&cand!=code&&xp>=diy_xp,false){self.run_action(frame,60,i as u32);return}
        }
        ui_layout::divider(p,l,1270.,1828.,520.,Color32::from_rgb(59,79,92));
        if !programmable{
            txt(p,l,1270.,545.,22.,"Réglage personnalisé",WHITE,TextRole::Strong);
            txt(p,l,1270.,590.,17.,"Installez un ECU programmable pour ajuster chaque paramètre.",DIM,TextRole::Body);
            return
        }
        let key=(self.current,status(41),code,st(104,24));let id=Id::new("ecu-draft");
        let mut draft=ctx.data(|d|d.get_temp::<((Option<usize>,u32,u32,u32),Tune)>(id)).filter(|(k,_)|*k==key).map_or(current,|(_,t)|t);
        let adjustable_boost=status(172)==1;
        if !adjustable_boost{draft.boost=100;}
        txt(p,l,1270.,536.,20.,"Configuration personnalisée",WHITE,TextRole::Strong);
        for i in 0..4{
            let y=575.+i as f32*58.;
            let (name,value,minus,plus)=match i{
                0=>("Limiteur",format!("{} tr/min",draft.rpm),draft.rpm>MIN_RPM,draft.rpm<MAX_RPM),
                1=>("Allumage",format!("{:+} pas",draft.spark),draft.spark> -3,draft.spark<3),
                2=>("Richesse",format!("{:+} pas",draft.fuel),draft.fuel> -3,draft.fuel<3),
                _=>("Boost",if adjustable_boost{format!("{} %",draft.boost)}else{"Non réglable".into()},adjustable_boost&&draft.boost>80,adjustable_boost&&draft.boost<120),
            };
            txt(p,l,1270.,y+8.,17.,name,WHITE,TextRole::Strong);
            txt(p,l,1462.,y+8.,17.,value,DIM,TextRole::Body);
            let a=small(ui,p,l,l.rect(1719.,y,48.,40.),("ecu-minus",i),"−",ready&&minus,false);
            let b=small(ui,p,l,l.rect(1780.,y,48.,40.),("ecu-plus",i),"+",ready&&plus,false);
            let delta=i32::from(b)-i32::from(a);
            if delta!=0{match i{0=>draft.rpm=(i32::from(draft.rpm)+delta*100)as u16,1=>draft.spark+=delta as i8,2=>draft.fuel+=delta as i8,_=>draft.boost=(i32::from(draft.boost)+delta*10)as u8}}
        }
        ctx.data_mut(|d|d.insert_temp(id,(key,draft)));
        let arg=draft.encode().unwrap_or(code);
        let warning=st(234,arg);
        let text=if warning&16!=0{if warning&103==0{"Aucun risque détecté par ce contrôle."}else{"Risques détectés (le réglage reste possible)."}}else if warning&8!=0{"Diagnostic partiel · expertise insuffisante."}else{"Risques inconnus · expertise insuffisante."};
        txt(p,l,1270.,811.,15.,text,if warning&103!=0{Color32::from_rgb(235,174,112)}else{DIM},TextRole::Body);
        for (i,(_,risk)) in [(1,"Régime supérieur à la résistance"),(2,"Risque de combustion anormale"),(4,"Débit de carburant insuffisant"),(32,"Allumage insuffisant sous charge"),(64,"Pression hors capacité du collecteur")].into_iter().filter(|(b,_)|warning&b!=0).enumerate(){txt(p,l,1270.,835.+i as f32*18.,14.,risk,Color32::from_rgb(235,174,112),TextRole::Body);}
        if small(ui,p,l,l.rect(1270.,927.,260.,42.),"ecu-diagnostic",&format!("Diagnostic · {}",garage_ui::cash(status(443))),ready&&status(18)>=status(443)&&warning&16==0,false){self.run_action(frame,62,arg);return}
        if small(ui,p,l,l.rect(1540.,927.,288.,42.),"ecu-apply",&format!("Appliquer · {}",display_prefs::day_text(1,status(30))),ready&&arg!=code,true){self.run_action(frame,61,arg);}
        if small(ui,p,l,l.rect(1270.,981.,260.,42.),"ecu-reset","Réinitialiser le brouillon",arg!=code,false){ctx.data_mut(|d|d.insert_temp(id,(key,current)));}
    }
}
