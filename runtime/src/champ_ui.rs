//! Existing F/E championship session presentation. No edition, race,
//! ranking, points or qualifying logic is reproduced in the frontend.
use super::*;
use garage_ui::{small,status,rank};
const PILOTS:[&str;5]=["Vous","Pilote 1","Pilote 2","Pilote 3","Rival de l’arbre"];
const RUNNING:[&str;9]=["—","Pneus standard","Pneus départ","Pneus endurance","Autre jante","Freins standard","Freins sprint","Freins endurance","Autre fixation"];
impl Runtime{
    pub(super) fn championship(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,DARK);
        gradient(p,l.rect(0.,95.,1920.,985.),Color32::from_rgb(30,44,55),DARK,true);
        if Self::back_at(ui,p,l,l.rect(40.,18.,64.,52.),true){self.change(Scene::Garage);return}
        txt(p,l,126.,22.,42.,"CHAMPIONNATS",WHITE,true);
        p.text(l.pos(1875.,43.),Align2::RIGHT_CENTER,format!("{} crédits · Jour {}",status(18),1+status(19)/status(30).max(1)),l.font(19.,false),GREEN);
        p.line_segment([l.pos(40.,91.),l.pos(1880.,91.)],Stroke::new(l.scale,DIM.gamma_multiply(0.4)));
        let state=status(0);let active=status(1)!=0;let edition=status(45);let medals=status(46);let available=state==0&&!active&&status(27)!=0&&status(23)==0;
        txt(p,l,92.,150.,57.,"Championnats de rang",WHITE,true);
        txt(p,l,94.,225.,23.,"4 pilotes · 1 point par victoire · 2 places qualificatives",DIM,false);
        txt(p,l,94.,262.,21.,"Une voiture du rang demandé suffit. Aucun rival d’arbre requis.",DIM,false);
        txt(p,l,94.,314.,22.,if medals==0{"Aucun championnat validé.".into()}else{format!("Championnats validés : {}",[if medals&1!=0{"F"}else{""},if medals&2!=0{"E"}else{""}].into_iter().filter(|s|!s.is_empty()).collect::<Vec<_>>().join(", "))},GREEN,true);
        for (n,tier) in [(0,1u32),(1,2u32)]{
            let y=386.+n as f32*142.;let done=medals&(1<<(tier-1))!=0;
            p.rect_filled(l.rect(94.,y,665.,119.),4.,Color32::from_rgb(18,31,42));p.rect_stroke(l.rect(94.,y,665.,119.),4.,Stroke::new(l.scale,Color32::from_rgb(65,84,96)),StrokeKind::Inside);
            txt(p,l,117.,y+14.,58.,rank(tier),if done{GREEN}else{WHITE},true);
            txt(p,l,198.,y+20.,28.,format!("Championnat {}",rank(tier)),WHITE,true);
            txt(p,l,198.,y+55.,19.,if done{"Rang validé"}else if status(35)!=tier{"Voiture non admissible"}else if !available{"Indisponible"}else{"Prêt à courir"},DIM,false);
            if small(ui,p,l,l.rect(532.,y+37.,202.,45.),("champ-enter",tier),if done{"Validé"}else{"S’inscrire"},available&&status(35)==tier&&!done,false){self.run_action(frame,2,tier);}
        }
        let info=match state{2=>"Championnat en cours",3=>"Égalité non résolue",4=>"Championnat validé",5=>"Run terminée",_=>""};
        if !info.is_empty(){txt(p,l,94.,688.,35.,info,GREEN,true);}
        if active&&self.race_origin==Scene::Champ{if small(ui,p,l,l.rect(94.,743.,365.,54.),"champ-resume","Reprendre la manche",true,true){self.enter_race(ctx);return}}
        else if state==2&&!active{
            if small(ui,p,l,l.rect(94.,743.,365.,54.),"champ-heat","Lancer la prochaine manche",true,true){
                if self.run_action(frame,3,0)&&status(1)!=0{self.race_origin=Scene::Champ;self.enter_race(ctx);return}
            }
            txt(p,l,94.,819.,20.,format!("Créneau aux puits : {} / {} j",status(43),status(30).max(1)),DIM,false);
            if status(69)>0&&small(ui,p,l,l.rect(94.,860.,365.,44.),"champ-kit",&format!("Kit secours complet · {}",status(69)),status(125)>0,false){self.run_action(frame,19,0);}
            if status(43)>0{
                if small(ui,p,l,l.rect(470.,743.,289.,54.),"champ-pit","Atelier / pièces aux puits",true,false){self.garage_tab=6;self.parts.reset(parts_ui::View::Inventory);self.change(Scene::Garage);return}
                if de_f_status(21,4)>0&&small(ui,p,l,l.rect(470.,860.,257.,44.),"pit-fluids","Aux puits · Fluides",true,false){self.run_action(frame,15,4);}
                if de_f_status(21,3)>0&&small(ui,p,l,l.rect(470.,915.,257.,44.),"pit-tires","Aux puits · Pneus",true,false){self.run_action(frame,15,3);}
                if status(100)>0{let mut y=915.;for i in 0..status(100).min(3){let kind=de_f_status(102,i);let id=de_f_status(101,i);if kind>=4{continue}let name=RUNNING.get(kind as usize).copied().unwrap_or("Pneus");if small(ui,p,l,l.rect(94.,y,420.,38.),("pit-running",id),&format!("{name} · {} %",de_f_status(103,i)),de_f_status(116,kind)!=0&&de_f_status(103,i)>0,false){self.run_action(frame,30,id);}y+=43.;}}
            }
        } else if state==4{if small(ui,p,l,l.rect(94.,743.,365.,54.),"champ-advance",if status(137)<2{"Ouvrir l’arbre E"}else{"Revenir aux parcours"},true,true){self.run_action(frame,16,0);}}
        else if state==3{txt(p,l,94.,743.,21.,"Aucun départage arbitraire.",DIM,false);}
        let count=status(9);
        if count>0{txt(p,l,842.,150.,21.,"CLASSEMENT",GREEN,true);txt(p,l,842.,181.,48.,format!("Championnat {}",rank(edition)),WHITE,true);
            let cols=[852.,1005.,1340.,1500.,1710.];for(i,label)in ["PLACE","PILOTE","POINTS","MEILLEUR TEMPS","RÉSULTAT"].iter().enumerate(){txt(p,l,cols[i],290.,17.,*label,DIM,true);}
            for i in 0..count{
                let y=329.+i as f32*80.;let driver=de_f_status(10,i);let place=de_f_status(11,i);let points=de_f_status(12,i);let best=de_f_status(13,i);let qualified=de_f_status(14,i);let col=if driver==1{GREEN}else{WHITE};let qual=match qualified{1=>"Qualifié",2=>"Non qualifié",_=>"—"};
                p.rect_filled(l.rect(840.,y,1034.,70.),3.,if driver==1{Color32::from_rgb(50,65,50)}else{Color32::from_rgb(26,42,54)});
                let values=[place.to_string(),PILOTS.get(driver.saturating_sub(1)as usize).copied().unwrap_or("—").into(),points.to_string(),if best==0{"—".into()}else{format!("{:.3} s",best as f64/1e6).replace(".",",")},qual.into()];
                for(j,value)in values.iter().enumerate(){txt(p,l,cols[j],y+20.,25.,value,if j==4&&qualified==2{Color32::from_rgb(222,154,115)}else{col},false);}
            }
        }
        if !self.message.is_empty(){txt(p,l,94.,1050.,20.,&self.message,DIM,false);}
    }
}
