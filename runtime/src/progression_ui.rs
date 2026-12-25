//! Identical shop in both modes. One paid action, no preview changes state.
use super::*;
use drag_engine::run_progression::{NAMES,DESCRIPTIONS,COUNT};
impl Runtime{
    pub(super)fn progression_screen(&mut self,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        txt(p,l,68.,197.,12.16,"GARAGE / PROGRESSION",GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,207.),"Progression",86.,ui_type::Role::Display,-0.065,WHITE);
        let meta=de_f_status(163,0)!=0;
        txt(p,l,68.,324.,21.,if meta{"Améliorations persistantes entre les runs"}else{"Améliorations de cette run · Réinitialisées au recommencement"},DIM,TextRole::Body);
        p.text(l.pos(1850.,262.),Align2::RIGHT_CENTER,format!("{} pts",de_f_status(159,0)),l.font(40.,TextRole::Heavy),GREEN);
        for i in 0..COUNT{
            let x=68.+(i/3)as f32*900.;let y=400.+(i%3)as f32*175.;
            let level=de_f_status(160,i as u32);let max=de_f_status(162,i as u32);let cost=de_f_status(161,i as u32);
            ui_layout::divider(p,l,x,x+845.,y,Color32::from_rgb(59,79,92));
            txt(p,l,x+5.,y+18.,26.,NAMES[i],WHITE,TextRole::Strong);
            txt(p,l,x+5.,y+60.,17.,DESCRIPTIONS[i],DIM,TextRole::Body);
            for n in 0..max{let r=l.rect(x+5.+n as f32*45.,y+105.,35.,9.);p.rect_filled(r,1.5*l.scale,if n<level{GREEN}else{Color32::from_rgb(61,78,89)});}
            p.text(l.pos(x+178.,y+109.),Align2::LEFT_CENTER,format!("{level} / {max}"),l.font(15.,TextRole::Mono),DIM);
            let button=l.rect(x+602.,y+91.,238.,42.);
            let label=if cost==0{"Niveau max.".into()}else{format!("Améliorer · {cost} pts")};
            if garage_ui::small(ui,p,l,button,("upgrade",i),&label,cost>0&&de_f_status(159,0)>=cost&&de_f_status(73,0)==1,false){
                self.run_action(frame,38,i as u32);return
            }
        }
        txt(p,l,68.,975.,14.,"Les points sont gagnés en course. Les affinités modifient les probabilités, jamais l’admissibilité des cartes.",DIM,TextRole::Body);
    }
}
