use super::*;
use drag_engine::card_rewards::{self,Rarity,Requirement};
impl Runtime{
    pub(super)fn card_collection(&self,p:&Painter,l:Layout){
        txt(p,l,68.,197.,12.16,"GARAGE / BONUS",GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,207.),"Bonus de run",86.,ui_type::Role::Display,-0.065,WHITE);
        txt(p,l,68.,327.,20.,format!("{} cartes acquises · Cumul automatique",de_f_status(156,0)),DIM,TextRole::Body);
        let owned:Vec<_>=card_rewards::DEFINITIONS.iter().filter(|c|de_f_status(151,c.id.into())>0).collect();
        if owned.is_empty(){txt(p,l,68.,417.,30.,"Aucun bonus acquis",DIM,TextRole::Strong);}
        let divider=Color32::from_rgb(59,79,92);
        for(i,d)in owned.iter().enumerate(){
            let rows=if owned.len()>18{10}else{9};let col=i/rows;let row=i%rows;let x=68.+col as f32*900.;let y=386.+row as f32*if rows==10{62.}else{70.};
            let rarity=Rarity::from_id(de_f_status(152,d.id.into())as u8);
            let tone=match rarity{Rarity::Common=>DIM,Rarity::Rare=>Color32::from_rgb(126,190,229),Rarity::Epic=>Color32::from_rgb(182,144,221),Rarity::Legendary=>Color32::from_rgb(237,186,103)};
            ui_layout::divider(p,l,x,x+845.,y,divider);
            txt(p,l,x+5.,y+10.,22.,d.name,WHITE,TextRole::Strong);
            txt(p,l,x+5.,y+33.,15.,if d.id==10&&de_f_status(231,0)!=0{"Puissance + · Usure moteur + · Limiteur réglé par ECU"}else{d.description},DIM,TextRole::Body);
            p.text(l.pos(x+839.,y+20.),Align2::RIGHT_CENTER,format!("{} · Niv. {}",rarity.name(),de_f_status(151,d.id.into())),l.font(18.,TextRole::Strong),tone);
            if d.requirement!=Requirement::None{
                let active=de_f_status(153,d.id.into())==1;
                p.text(l.pos(x+839.,y+42.),Align2::RIGHT_CENTER,format!("{} · {}",d.requirement.label(),if active{"Actif"}else{"Inactif"}),l.font(15.,TextRole::Body),if active{GREEN}else{Color32::from_rgb(225,160,100)});
            }
        }
    }
}
