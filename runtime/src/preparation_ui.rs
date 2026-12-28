//! Temporary campaign workshop packages. Real rank is always evaluated by
//! the core against the healthy reference pass; there is no predicted ET.
use super::*;
use garage_ui::{rank,small,status};
use drag_engine::campaign;
impl Runtime{
    pub(super) fn preparation_screen(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        txt(p,l,68.,207.,12.16,"GARAGE / PRÉPARATION",GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,207.),"Préparation",96.8,ui_type::Role::Display,-0.075,WHITE);
        txt(p,l,68.,340.,21.,format!("Montage actif · Rang {}",rank(status(35))),DIM,TextRole::Body);
        let car=l.rect(141.,505.,987.,987.*357./963.);
        garage_ui::studio_floor(p,l,&self.art,car);
        self.art.vehicle(p,car,status(41)!=0,0.,0.,WHITE);
        txt(p,l,68.,930.,20.,campaign::package(status(144)).map_or("Montage initial",|p|p.name),WHITE,TextRole::Strong);
        txt(p,l,68.,971.,17.,"Le montage conserve son usure et ses pièces.",DIM,TextRole::Body);
        txt(p,l,1270.,197.,12.16,"ATELIER / MONTAGES",GREEN,TextRole::Kicker);
        ui_type::subhead(p,l,l.pos(1270.,220.),"Catalogue",48.,WHITE);
        let key=(self.current,self.current.and_then(|i|self.saves.get(i)).map_or(0,|s|s.events.len()),status(41));
        let id=Id::new("package-rank-cache");
        let cached=ctx.data(|d|d.get_temp::<((Option<usize>,usize,u32),[u32;5])>(id));
        let previews=if let Some((k,v))=cached.filter(|(k,_)|*k==key){let _=k;v}else{let v=std::array::from_fn(|i|de_f_status(146,i as u32+3));ctx.data_mut(|d|d.insert_temp(id,(key,v)));v};
        let installed=status(144);let unlocked=status(137);let free=status(73)!=0&&status(27)!=0;
        for (i,pkg) in campaign::PACKAGES.iter().enumerate(){
            let tier=i as u32+3;let y=308.+i as f32*124.;
            ui_layout::divider(p,l,1270.,1828.,y,Color32::from_rgb(59,79,92));
            txt(p,l,1270.,y+14.,24.,if unlocked>=tier{pkg.name}else{"Montage inconnu"},WHITE,TextRole::Strong);
            txt(p,l,1270.,y+53.,17.,if unlocked>=tier{format!("Rang {} · {}/{} j",rank(previews[i]),1,status(30).max(1))}else{format!("Rang {}",rank(tier))},DIM,TextRole::Body);
            let price=de_f_status(145,tier);let caption=if installed==tier{"Installé".into()}else if installed>tier{"Dépassé".into()}else if unlocked<tier{format!("Rang {} verrouillé",rank(tier))}else{format!("Installer · {}",garage_ui::cash(price))};
            if small(ui,p,l,l.rect(1570.,y+43.,258.,44.),("package-install",tier),&caption,free&&installed<tier&&unlocked>=tier&&status(18)>=price,false){self.run_action(frame,35,tier);ctx.data_mut(|d|d.remove::<((Option<usize>,usize,u32),[u32;5])>(id));}
        }
        if status(231)!=0&&small(ui,p,l,l.rect(68.,1000.,400.,43.),"prepare-ecu","Ouvrir le réglage ECU",true,false){self.garage_tab=11;return}
        txt(p,l,1270.,958.,17.,"Montages de progression · valeurs d’essai",DIM,TextRole::Body);
    }
}
