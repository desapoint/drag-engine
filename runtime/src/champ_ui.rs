//! Existing F/E championship session presentation. No edition, race,
//! ranking, points or qualifying logic is reproduced in the frontend.
use super::*;
use garage_ui::{small,status,rank,cash};
const PILOTS:[&str;5]=["Vous","Pilote 1","Pilote 2","Pilote 3","Rival de l’arbre"];
const QUALIFYING_PLACES:u32=2; // display-only boundary; engine owns actual qualification.
const RUNNING:[&str;9]=["—","Pneus standard","Pneus départ","Pneus endurance","Autre jante","Freins standard","Freins sprint","Freins endurance","Autre fixation"];
/// Noninteractive status markers never register focus or pretend to be actions.
fn status_chip(p:&Painter,l:Layout,r:Rect,text:&str,tone:Color32){
    ui_style::pill(p,l,Rect::from_center_size(r.center(),vec2(136.,28.)*l.scale),text,tone);
}
fn column(p:&Painter,l:Layout,x:f32,y:f32,text:&str,align:Align2,color:Color32,head:bool){
    p.text(l.pos(x,y),align,text,l.font(if head{15.2}else{23.},if head{TextRole::TableHead}else{TextRole::Body}),color);
}
impl Runtime{
    pub(super) fn championship(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,DARK);
        gradient(p,l.rect(0.,95.,1920.,985.),Color32::from_rgb(30,44,55),DARK,true);
        if self.session_header(ctx,ui,p,l,None){return}
        self.session_budget(p,l,120.);
        let state=status(0);let active=status(1)!=0;let edition=status(45);let medals=status(46);let available=state==0&&!active&&status(27)!=0&&status(23)==0;
        let safety=|tier|de_f_status(280,tier);
        let count=status(9);
        let player_result=(0..count).find(|i|de_f_status(10,*i)==1).map_or(0,|i|de_f_status(14,i));
        let failed=state==0&&count>0&&player_result==2;
        let final_event=edition==8;
        txt(p,l,92.,150.,57.,"Championnats de rang",WHITE,TextRole::Display);
        txt(p,l,94.,225.,23.,"4 pilotes · 1 point par victoire · 2 places qualificatives",DIM,TextRole::Body);
        txt(p,l,94.,262.,21.,"Une voiture du rang demandé est requise. Aucun rival d’arbre requis.",DIM,TextRole::Body);
        txt(p,l,94.,314.,22.,if medals==0{"Aucun championnat validé.".into()}else{format!("Championnats validés : {}",(1..=7).filter(|&n|medals&(1<<(n-1))!=0).map(rank).collect::<Vec<_>>().join(", "))},GREEN,TextRole::Strong);
        for (n,tier) in [(0,1u32),(1,2u32)]{
            let y=386.+n as f32*142.;let done=medals&(1<<(tier-1))!=0;
            p.rect_filled(l.rect(94.,y,665.,119.),4.,Color32::from_rgb(18,31,42));p.rect_stroke(l.rect(94.,y,665.,119.),4.,Stroke::new(l.scale,Color32::from_rgb(65,84,96)),StrokeKind::Inside);
            let glyph=l.rect(110.,y+17.,70.,85.);
            p.rect_filled(glyph,3.*l.scale,Color32::from_rgb(29,45,53));
            p.rect_stroke(glyph,3.*l.scale,Stroke::new(l.scale,if done{GREEN}else{Color32::from_rgb(65,84,96)}),StrokeKind::Inside);
            p.text(glyph.center(),Align2::CENTER_CENTER,rank(tier),l.font(49.,TextRole::Display),if done{GREEN}else{WHITE});
            txt(p,l,198.,y+20.,28.,format!("Championnat {}",rank(tier)),WHITE,TextRole::Strong);
            txt(p,l,198.,y+55.,19.,if done{"Rang validé"}else if status(35)!=tier{"Voiture non admissible"}else if !available{"Indisponible"}else{"Prêt à courir"},DIM,TextRole::Body);
            let action=l.rect(532.,y+37.,202.,45.);
            if done{status_chip(p,l,action.shrink(4.*l.scale),"Validé",GREEN);}
            else if status(35)!=tier{status_chip(p,l,action.shrink(4.*l.scale),"Inadmissible",DIM);}
            else if !available{status_chip(p,l,action.shrink(4.*l.scale),"Indisponible",DIM);}
            else if small(ui,p,l,action,("champ-enter",tier),if failed&&edition==tier{"Réessayer"}else{"S’inscrire"},true,true){self.run_action(frame,2,tier);}
        }
        // Additional rank entries use the same status and eligibility logic
        // as the original F/E cards. Keep their established layout unchanged.
        for (i,tier) in (3u32..=7).enumerate(){
            let rect=l.rect(94.+i as f32*133.,344.,126.,32.);
            let done=medals&(1<<(tier-1))!=0;
            if done{ui_style::pill(p,l,rect,&format!("{} · Validé",rank(tier)),GREEN);}
            else if small(ui,p,l,rect,("rank-champ",tier),rank(tier),available&&status(35)==tier&&safety(tier)==0,false){self.run_action(frame,2,tier);}
        }
        if status(276)!=0{let missing=safety(status(35).clamp(1,7));let labels=[(1,"arceau"),(2,"siège"),(4,"harnais"),(8,"cellule"),(16,"parachute")];
            let text=labels.iter().filter(|(bit,_)|missing&bit!=0).map(|(_,s)|*s).collect::<Vec<_>>().join(" · ");
            if missing!=0{txt(p,l,94.,654.,16.,format!("Contrôle technique : {text}"),Color32::from_rgb(235,174,112),TextRole::Strong);}
        }
        if status(424)!=0{
            let prizes=(2..=5).filter_map(|tier|drag_engine::vehicle_platform::ModelId::from_id(de_f_status(431,tier)as u16).map(|m|format!("{} : {}",rank(tier),m.model().name))).collect::<Vec<_>>();
            if !prizes.is_empty(){txt(p,l,94.,630.,16.,format!("Prix 1ère place · {}",prizes.join(" / ")),GREEN,TextRole::Body);}
        }
        let info=match state{0 if failed=>"Championnat non validé",2 if final_event=>"Finale en cours",2=>"Championnat en cours",3=>"Égalité non résolue",4=>"Championnat validé",5=>"Run terminée",6=>"Run réussie",_=>""};
        if !info.is_empty(){txt(p,l,94.,688.,35.,info,if failed{Color32::from_rgb(222,154,115)}else{GREEN},TextRole::Heavy);}
        if failed{txt(p,l,94.,743.,21.,if available&&status(35)==edition{"Nouvel essai disponible."}else{"Préparez une voiture admissible."},DIM,TextRole::Body);}
        if active&&self.race_origin==Scene::Champ{if small(ui,p,l,l.rect(94.,743.,365.,54.),"champ-resume","Reprendre la manche",true,true){self.enter_race(ctx);return}}
        else if state==2&&!active{
            if small(ui,p,l,l.rect(94.,743.,365.,54.),"champ-heat","Lancer la prochaine manche",true,true){
                if self.run_action(frame,3,0)&&status(1)!=0{self.race_origin=Scene::Champ;self.enter_race(ctx);return}
            }
            txt(p,l,94.,819.,20.,format!("Créneau aux puits : {} / {} j",status(43),status(30).max(1)),DIM,TextRole::Body);
            if status(69)>0&&small(ui,p,l,l.rect(94.,860.,365.,44.),"champ-kit",&format!("Kit secours complet · {}",status(69)),status(125)>0,false){self.run_action(frame,19,0);}
            if status(43)>0{
                if small(ui,p,l,l.rect(470.,743.,289.,54.),"champ-pit","Atelier / pièces aux puits",true,false){self.garage_tab=6;self.parts.reset(parts_ui::View::Inventory);self.change(Scene::Garage);return}
                if status(400)>1{
                    let labor=status(439);
                    if small(ui,p,l,l.rect(470.,860.,310.,44.),"named-pit-fluids",&format!("Fluides · {} · {} en stock",cash(labor),de_f_status(21,4)),de_f_status(21,4)>0&&de_f_status(417,4)<100&&status(18)>=labor,false){self.run_action(frame,15,4);}
                    let id=status(440);let labor=de_f_status(441,id);
                    if small(ui,p,l,l.rect(470.,915.,310.,44.),"named-pit-tires",&format!("Pneus en réserve · {}",cash(labor)),id>0&&status(18)>=labor,false){self.run_action(frame,30,id);}
                }else{
                let fluid_fee=de_f_status(450,4);if de_f_status(21,4)>0&&small(ui,p,l,l.rect(470.,860.,257.,44.),"pit-fluids",&if fluid_fee>0{format!("Fluides · {}",cash(fluid_fee))}else{"Aux puits · Fluides".into()},status(18)>=fluid_fee,false){self.run_action(frame,15,4);}
                let tire_fee=de_f_status(450,3);if de_f_status(21,3)>0&&small(ui,p,l,l.rect(470.,915.,257.,44.),"pit-tires",&if tire_fee>0{format!("Pneus · {}",cash(tire_fee))}else{"Aux puits · Pneus".into()},status(18)>=tire_fee,false){self.run_action(frame,15,3);}
                if status(100)>0{let mut y=915.;for i in 0..status(100).min(3){let kind=de_f_status(102,i);let id=de_f_status(101,i);if kind>=4{continue}let name=RUNNING.get(kind as usize).copied().unwrap_or("Pneus");let fee=de_f_status(451,id);let label=if fee>0{format!("{name} · {} % · {}",de_f_status(103,i),cash(fee))}else{format!("{name} · {} %",de_f_status(103,i))};if small(ui,p,l,l.rect(94.,y,420.,38.),("pit-running",id),&label,de_f_status(116,kind)!=0&&de_f_status(103,i)>0&&status(18)>=fee,false){self.run_action(frame,30,id);}y+=43.;}}
                }
            }
        } else if state==4{if small(ui,p,l,l.rect(94.,743.,365.,54.),"champ-advance",&if edition>=status(137)&&status(137)<7{format!("Ouvrir l’arbre {}",rank((edition+1).min(7)))}else{"Revenir aux parcours".into()},true,true){self.run_action(frame,16,0);}}
        else if state==5||state==6{
            if small(ui,p,l,l.rect(94.,743.,365.,54.),"champ-new-run","Nouvelle tentative",true,true){
                if let Some((slot,seed))=self.current.and_then(|i|self.saves.get(i).map(|s|(i,s.seed))){self.open_starter(seed,starter_ui::Origin::Retry{slot,previous:Scene::Champ});}return
            }
        }
        else if state==3{if small(ui,p,l,l.rect(94.,743.,365.,54.),"champ-tie","Revenir aux parcours",true,true){self.run_action(frame,37,0);}txt(p,l,94.,810.,21.,"Égalité : aucune qualification.",DIM,TextRole::Body);}
        // The fixed final's fiche is accessible throughout the run. During
        // the event, the same panel displays the two independent scores.
        if count==0||final_event{
            txt(p,l,842.,150.,21.,"FINALE",GREEN,TextRole::Kicker);
            txt(p,l,842.,181.,48.,"Championnat final",WHITE,TextRole::Heavy);
            let line=Color32::from_rgb(59,79,92);
            let rows=[("Rival","Le champion"),("Piste","1/4 mile · asphalte sec"),("Format","2 victoires sur 3"),("Championnat S",if medals&64!=0{"Validé"}else{"Non validé"}),("Voiture S",if status(428)==0{"Classe Sport ou Track requise"}else if status(35)==7{"Admissible"}else{"Non admissible"}),("Aux puits","Entretien sommaire entre les passes")];
            for (i,(name,value)) in rows.iter().enumerate(){let y=295.+i as f32*61.;ui_layout::divider(p,l,842.,1856.,y,line);txt(p,l,852.,y+15.,21.,*name,DIM,TextRole::Body);p.text(l.pos(1845.,y+29.),Align2::RIGHT_CENTER,*value,l.font(23.,TextRole::Strong),WHITE);}
            if final_event{
                txt(p,l,852.,696.,33.,format!("Vous  {}  :  {}  Champion",de_f_status(147,0),de_f_status(147,1)),WHITE,TextRole::Strong);
                if state==6{
                    txt(p,l,852.,754.,48.,"VICTOIRE FINALE",GREEN,TextRole::Display);
                    if let Some(r)=self.current.and_then(|i|self.saves.get(i)).and_then(|s|s.terminal.as_ref()){
                        txt(p,l,852.,832.,28.,run_history::clock_string(r.elapsed_ms),WHITE,TextRole::Mono);
                        txt(p,l,852.,877.,20.,format!("{} courses · {} arbres achevés",r.races,r.trees),DIM,TextRole::Body);
                    }
                    if small(ui,p,l,l.rect(852.,940.,350.,54.),"final-history","Voir le bilan",true,false){self.open_current_record();return;}
                }
            }else if small(ui,p,l,l.rect(852.,696.,350.,54.),"final-entry","S’inscrire à la finale",available&&medals&64!=0&&status(35)==7&&safety(7)==0&&status(428)!=0,true){self.run_action(frame,36,0);}
        }else{
            if small(ui,p,l,l.rect(842.,780.,350.,48.),"final-sheet","Fiche du championnat final",true,false){self.details=!self.details;}
            if self.details{
                p.rect_filled(l.rect(840.,842.,1034.,160.),4.,Color32::from_rgb(18,31,42));
                txt(p,l,864.,861.,24.,"Championnat final · 1/4 mile · Asphalte sec",WHITE,TextRole::Strong);
                txt(p,l,864.,901.,21.,"Le champion · Deux victoires sur trois · Puits entre les passes",DIM,TextRole::Body);
                txt(p,l,864.,940.,21.,format!("Championnat S : {} · Voiture S : {}",if medals&64!=0{"validé"}else{"non validé"},if status(428)==0{"classe Sport/Track requise"}else if status(35)==7{"admissible"}else{"non admissible"}),DIM,TextRole::Body);
                if small(ui,p,l,l.rect(1470.,941.,365.,47.),"final-entry-table","S’inscrire",available&&medals&64!=0&&status(35)==7&&safety(7)==0&&status(428)!=0,true){self.run_action(frame,36,0);}
            }
        }
        if count>0&&!final_event{
            txt(p,l,842.,150.,21.,"CLASSEMENT",GREEN,TextRole::Kicker);
            txt(p,l,842.,181.,48.,format!("Championnat {}",rank(edition)),WHITE,TextRole::Heavy);
            let cols=[895.,1015.,1390.,1610.,1784.];
            let aligns=[Align2::CENTER_CENTER,Align2::LEFT_CENTER,Align2::RIGHT_CENTER,Align2::RIGHT_CENTER,Align2::CENTER_CENTER];
            for(i,label)in ["PLACE","PILOTE","POINTS","MEILLEUR TEMPS","RÉSULTAT"].iter().enumerate(){
                column(p,l,cols[i],301.,label,aligns[i],DIM,true);
            }
            for i in 0..count{
                let y=329.+i as f32*80.+if i>=QUALIFYING_PLACES{26.}else{0.};
                let driver=de_f_status(10,i);let place=de_f_status(11,i);let points=de_f_status(12,i);let best=de_f_status(13,i);let qualified=de_f_status(14,i);
                let player=driver==1;
                // A blue accent identifies the player, never the green awarded
                // to the canonical qualification status.
                let blue=Color32::from_rgb(128,198,224);
                p.rect_filled(l.rect(840.,y,1034.,70.),3.*l.scale,if player{Color32::from_rgb(36,57,71)}else{Color32::from_rgb(26,42,54)});
                if player{p.rect_filled(l.rect(840.,y,4.,70.),0.,blue);}
                let values=[place.to_string(),PILOTS.get(driver.saturating_sub(1)as usize).copied().unwrap_or("—").into(),points.to_string(),if best==0{"—".into()}else{format!("{:.3} s",best as f64/1e6).replace(".",",")}];
                for(j,value)in values.iter().enumerate(){column(p,l,cols[j],y+35.,value,aligns[j],if player&&j==1{blue}else{WHITE},false);}
                let (qual,tone)=match qualified{1=>("Qualifié",GREEN),2=>("Non qualifié",Color32::from_rgb(222,154,115)),_=>("—",DIM)};
                status_chip(p,l,l.rect(1700.,y+15.,168.,40.),qual,tone);
            }
            if count>QUALIFYING_PLACES{
                let i=QUALIFYING_PLACES;let crossing_tie=de_f_status(11,i-1)==de_f_status(11,i);
                let label=if crossing_tie{"SEUIL · ÉGALITÉ"}else{"SEUIL · 2 PLACES"};
                let y=329.+i as f32*80.+8.;
                let tone=if crossing_tie{Color32::from_rgb(222,154,115)}else{GREEN};
                p.line_segment([l.pos(840.,y),l.pos(1270.,y)],Stroke::new(1.5*l.scale,tone));
                p.line_segment([l.pos(1444.,y),l.pos(1874.,y)],Stroke::new(1.5*l.scale,tone));
                p.text(l.pos(1357.,y),Align2::CENTER_CENTER,label,l.font(12.4,TextRole::Strong),tone);
            }
        }
        if !self.message.is_empty(){txt(p,l,94.,1050.,20.,&self.message,DIM,TextRole::Body);}
    }
}
