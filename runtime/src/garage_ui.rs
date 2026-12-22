use super::*;
const NAV:[&str;5]=["Carte","Championnat","Garage","Marché","Menu"];
const TABS:[&str;7]=["Aperçu","Véhicules","Peinture","Dyno","Diagnostic","Entretien","Pièces"];
const PARTS:[&str;6]=["Moteur","Boîte","Embrayage","Pneus","Fluides","Freins"];
const PAINT_COLORS:[Color32;5]=[Color32::from_rgb(34,180,182),Color32::from_rgb(224,117,67),Color32::from_rgb(179,162,107),Color32::from_rgb(167,134,220),Color32::from_rgb(215,225,234)];
pub(super) fn status(k:u32)->u32{de_f_status(k,0)}
pub(super) fn rank(n:u32)->&'static str{["—","F","E","D","C","B","A","S"].get(n as usize).copied().unwrap_or("—")}
fn label(p:&Painter,l:Layout,x:f32,y:f32,s:&str){txt(p,l,x,y,19.,s,DIM,false);}
pub(super) fn small(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,title:&str,enabled:bool,active:bool)->bool{
    let response=nav_ui::interact(ui,r,Id::new(id),if enabled{Sense::click()}else{Sense::hover()});
    let hot=enabled&&(response.hovered()||response.has_focus());
    let fill=if active{GREEN}else if hot{Color32::from_rgb(54,76,73)}else{Color32::from_rgb(21,35,45)};
    p.rect_filled(r,3.*l.scale,fill);
    p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,if active{GREEN}else{Color32::from_rgb(67,88,100)}),StrokeKind::Inside);
    p.text(r.center(),Align2::CENTER_CENTER,title,l.font(20.,false),if active{DARK}else if enabled{WHITE}else{Color32::from_rgb(95,110,122)});
    enabled&&response.clicked()
}
fn row(p:&Painter,l:Layout,y:f32,left:&str,right:&str){
    p.text(l.pos(1275.,y),Align2::LEFT_CENTER,left,l.font(18.,false),WHITE);
    p.text(l.pos(1828.,y),Align2::RIGHT_CENTER,right,l.font(18.,false),WHITE);
    p.line_segment([l.pos(1275.,y+19.),l.pos(1831.,y+19.)],Stroke::new(l.scale,Color32::from_rgb(49,67,80)));
}
fn fmt(v:f32,n:usize,unit:&str)->String{if v<0.||!v.is_finite(){"—".into()}else{format!("{v:.n$} {unit}")}}
fn stat(k:u32)->f32{de_f_vehicle_stat(0,k)}
fn symptom()->&'static str{match status(71){1=>"Comportement dégradé signalé.",2=>"Véhicule immobilisé.",_=>"Aucun symptôme notable rapporté."}}
impl Runtime{
    pub(super) fn garage(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,dt:f32){
        // Same screen hierarchy as v9: fixed navigation and car area, right
        // detail pane only scrolls. All numerical rows come from shared Rust.
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,Color32::from_rgb(19,31,43));
        gradient(p,l.rect(0.,153.,1240.,927.),Color32::from_rgb(26,43,55),Color32::from_rgb(19,31,43),true);
        p.rect_filled(l.rect(0.,0.,1920.,98.),0.,Color32::from_rgb(16,26,36));
        txt(p,l,68.,21.,16.,"QUART DE MILLE / HORS LIGNE",GREEN,true);
        txt(p,l,68.,40.,49.,"DRAG",WHITE,true);txt(p,l,172.,40.,49.,"ENGINE",GREEN,true);
        for(i,label)in NAV.iter().enumerate(){
            let (x,w)=[(1210.,88.),(1305.,151.),(1465.,105.),(1581.,101.),(1707.,96.)][i];
            let r=l.rect(x,30.,w,42.);
            if ui_style::nav_button(ui,p,l,r,("nav",i),label,true,i==2,Some([ui_style::Icon::Map,ui_style::Icon::Cup,ui_style::Icon::Garage,ui_style::Icon::Shop,ui_style::Icon::Menu][i])){
                match i{0=>{if status(1)!=0||status(23)!=0||status(0)==5{self.enter_race(ctx);}else{self.route=Some(std::sync::Arc::new(route_ui::Route::read()));self.change(Scene::Map);}return},1=>{self.change(Scene::Champ);return},3=>{self.parts.reset(parts_ui::View::Market);self.change(Scene::Market);return},4=>{self.change(Scene::Title);return},_=>{}}
            }
        }
        if ui_style::nav_button(ui,p,l,l.rect(1814.,30.,64.,42.),"settings","",true,false,Some(ui_style::Icon::Settings)){self.open_settings();return}
        let day=status(30).max(1);let time=status(19);
        p.text(l.pos(1851.,125.),Align2::RIGHT_CENTER,format!("{} crédits · Jour {} · {}/{}",status(18),1+time/day,time%day,day),l.font(17.,false),GREEN);
        for(i,label)in TABS.iter().enumerate(){
            let x=68.+i as f32*103.;
            let r=l.rect(x,99.,100.,52.);
            let enabled=true;
            let response=nav_ui::interact(ui,r,Id::new(("garage-tab",i)),if enabled{Sense::click()}else{Sense::hover()});
            let selected=self.garage_tab==i;
            p.text(r.center(),Align2::CENTER_CENTER,*label,l.font(20.,false),
                if selected{WHITE}else if !enabled{Color32::from_rgb(84,103,116)}else if response.hovered()||response.has_focus(){GREEN}else{DIM});
            if selected{p.line_segment([r.left_bottom(),r.right_bottom()],Stroke::new(3.*l.scale,GREEN));}
            if response.clicked()&&enabled{if self.garage_tab==3&&i!=3{self.leave_dyno();}if i==6{self.parts.reset(parts_ui::View::Inventory);}self.garage_tab=i;self.details=false;self.detail_scroll=0.;}
        }
        p.line_segment([l.pos(0.,98.),l.pos(1920.,98.)],Stroke::new(l.scale,Color32::from_rgb(54,73,87)));
        p.line_segment([l.pos(68.,152.),l.pos(1852.,152.)],Stroke::new(l.scale,Color32::from_rgb(54,73,87)));
        p.line_segment([l.pos(1242.,185.),l.pos(1242.,1040.)],Stroke::new(l.scale,Color32::from_rgb(52,69,81)));
        let trim=status(41).min(1)as usize;
        let palette=self.current.and_then(|i|self.saves.get(i)).map_or(profile::DEFAULT_PAINT[trim],|s|s.paint[trim]);
        self.art.set_paint(ctx,palette);
        if self.garage_tab==3{self.dyno_screen(ctx,ui,p,l,dt);return}
        if self.garage_tab==6{self.parts_screen(ctx,frame,ui,p,l);return}
        let free=status(73)!=0;let kit_usable=free||(status(0)==2&&status(1)==0&&status(23)==0);
        let head=match self.garage_tab{0=>"Civic EK",1=>"Collection",2=>"Peinture",4=>"Diagnostic",5=>"Entretien",_=>"Civic EK"};
        txt(p,l,68.,207.,18.,format!("GARAGE / {}",match self.garage_tab{0=>"VÉHICULE ACTIF",1=>"VÉHICULES",2=>"PEINTURE",4=>"DIAGNOSTIC",5=>"ENTRETIEN",_=>"APERÇU"}),GREEN,true);
        txt(p,l,68.,225.,99.,head,WHITE,true);
        if self.garage_tab<=2{
            label(p,l,68.,340.,&format!("Civic EK {} · Rang {}",if trim==0{"d’origine"}else{"bricolée"},rank(status(35))));
            if self.garage_tab==0{label(p,l,68.,365.,&format!("Arbre {} #{} · {} / {} étapes · {} rép.",rank(status(44)),status(135),status(5),status(48),status(17)));}
            let car=l.rect(141.,505.,987.,987.*357./963.);
            self.art.shadow(p,Rect::from_center_size(car.center_bottom()+vec2(0.,-22.*l.scale),vec2(car.width()*1.02,117.*l.scale)));
            self.art.vehicle(p,car,trim==1,0.,0.,WHITE);
        }
        if self.garage_tab==0{
            p.line_segment([l.pos(68.,982.),l.pos(1200.,982.)],Stroke::new(l.scale,Color32::from_rgb(59,79,92)));
            if small(ui,p,l,l.rect(68.,998.,224.,42.),"job",&format!("Contrat · +{} cr · {}/{} j",status(32),status(31),day),free&&status(70)!=0,status(70)!=0){self.run_action(frame,20,0);}
            if small(ui,p,l,l.rect(303.,998.,200.,42.),"wait","Attendre une journée",free,false){self.run_action(frame,11,0);}
            ui_style::icon(p,l.rect(513.,1008.,23.,23.),ui_style::Icon::Clock,DIM);p.text(l.pos(1200.,1019.),Align2::RIGHT_CENTER,if status(70)!=0{"Contrat disponible"}else{"Nouveau contrat après une passe"},l.font(17.,false),DIM);
        }else if self.garage_tab==2{label(p,l,68.,1019.,"La peinture ne change pas les performances.");}
        let right=p.with_clip_rect(l.rect(1258.,184.,600.,854.));
        match self.garage_tab{
            0=>{
                txt(&right,l,1270.,197.,17.,"APERÇU",GREEN,true);txt(&right,l,1270.,220.,48.,"Fiche technique",WHITE,false);
                let summary=[("Rang",rank(status(35)).into()),("Couple",fmt(stat(1),0,"% réf.")),("Régime max.",format!("{} tr/min",status(58))),("Patinage",fmt(stat(3),0,"%")),("Température des freins",match status(130){2=>"Très chauds",1=>"Chauds",_=>"Refroidis"}.into()),("Freins froids",if status(117)!=0{fmt(stat(5),2,"m/s²")}else{"Non mesuré".into()})];
                for(i,(name,value))in summary.iter().enumerate(){row(&right,l,305.+i as f32*39.,name,value);}
                for(i,k)in [0u32,2,3,6].into_iter().enumerate(){let known=if k==6{status(117)!=0}else{de_f_status(74,k)!=0};let v=if k==6{de_f_status(106,1)}else{de_f_status(20,k)};
                    let y=553.+i as f32*28.;label(&right,l,1275.,y,if k==6{"Freins"}else{PARTS[k as usize]});
                    if known{let rr=l.rect(1550.,y+6.,170.,9.);right.rect_filled(rr,2.,DARK);right.rect_filled(Rect::from_min_size(rr.min,vec2(rr.width()*v.min(100)as f32/100.,rr.height())),2.,GREEN);}
                    right.text(l.pos(1830.,y+10.),Align2::RIGHT_CENTER,if known{format!("{v} %")}else{"Non mesuré".into()},l.font(18.,false),DIM);
                }
                txt(&right,l,1270.,672.,20.,symptom(),DIM,false);
                if small(ui,&right,l,l.rect(1270.,705.,220.,42.),"diag-open","Ouvrir le diagnostic",true,false){self.garage_tab=4;}
                if status(69)>0&&small(ui,&right,l,l.rect(1510.,705.,316.,42.),"kit","Kit de réparation complet",kit_usable&&status(125)!=0,false){self.run_action(frame,19,0);}
                if small(ui,&right,l,l.rect(1270.,774.,300.,40.),"details",if self.details{"Statistiques détaillées  −"}else{"Statistiques détaillées  +"},true,false){self.details=!self.details;self.detail_scroll=0.;}
                if self.details{
                    let bounds=l.rect(1265.,815.,586.,216.);
                    let clip=right.with_clip_rect(bounds);
                    if ui.rect_contains_pointer(bounds){self.detail_scroll=(self.detail_scroll-ctx.input(|i|i.smooth_scroll_delta.y)/l.scale).clamp(0.,432.);}
                    let rows=[("Couple",fmt(stat(1),0,"% réf.")),("Régime max.",fmt(stat(2),0,"tr/min")),("Rapports",fmt(stat(15),0,"% réf.")),("Patinage",fmt(stat(3),0,"%")),("Freins froids",fmt(stat(5),2,"m/s²")),("Freins chauds",fmt(stat(5)*(1.-stat(7)*((0.8_f32-0.32)/0.67).clamp(0.,1.)),2,"m/s²")),("Refroidissement",fmt(stat(8)*100.,0,"% réf.")),("Usure pneus",fmt(stat(9),0,"pts")),("Usure embrayage",fmt(stat(10),0,"pts")),("Usure moteur",fmt(stat(13),0,"pts")),("Usure boîte",fmt(stat(14),0,"pts")),("Pneus",if de_f_status(74,3)!=0{fmt(stat(11),0,"%")}else{"Non mesuré".into()}),("Embrayage",if de_f_status(74,2)!=0{fmt(stat(12),0,"%")}else{"Non mesuré".into()}),("Kits secours",status(69).to_string())];
                    for(i,(name,v))in rows.iter().enumerate(){row(&clip,l,836.+i as f32*40.-self.detail_scroll,name,v);}
                }
            }
            1=>{
                txt(&right,l,1270.,197.,17.,"VÉHICULES DISPONIBLES",GREEN,true);txt(&right,l,1270.,220.,48.,"Sélection",WHITE,false);
                for i in 0..=usize::from(status(40)!=0){let title=format!("Civic EK · {}{}",if i==0{"D’origine"}else{"Bricolée"},if i==trim{"  ·  Voiture active"}else{""});if small(ui,&right,l,l.rect(1270.,310.+i as f32*90.,560.,64.),("car",i),&title,free&&i!=trim,i==trim){self.run_action(frame,14,i as u32);}}
            }
            2=>{
                txt(&right,l,1270.,197.,17.,"CARROSSERIE",GREEN,true);txt(&right,l,1270.,220.,48.,"Panneaux",WHITE,false);
                for (i,name) in sprite::PANEL_NAMES.iter().enumerate(){
                    let x=1270.+(i%2)as f32*285.;let y=310.+(i/2)as f32*104.;
                    let cell=l.rect(x,y,270.,89.);right.rect_stroke(cell,3.*l.scale,Stroke::new(l.scale,Color32::from_rgb(54,73,87)),StrokeKind::Inside);
                    label(&right,l,x+10.,y+5.,name);
                    for (j,color)in PAINT_COLORS.iter().enumerate(){let rr=l.rect(x+10.+j as f32*49.,y+36.,42.,42.);let b=nav_ui::interact(ui,rr,Id::new(("paint",i,j)),Sense::click());right.rect_filled(rr,3.*l.scale,*color);right.rect_stroke(rr,3.*l.scale,Stroke::new(if palette[i]==j as u8||b.hovered()||b.has_focus(){3.*l.scale}else{l.scale},if palette[i]==j as u8||b.hovered()||b.has_focus(){WHITE}else{DARK}),StrokeKind::Inside);if b.clicked(){if let Some(save)=self.current.and_then(|idx|self.saves.get_mut(idx)){save.paint[trim][i]=j as u8;self.store(frame);ctx.request_repaint();}}}
                }

            }
            4=>{
                txt(p,l,68.,340.,20.,"Choisis un contrôle. Les causes restent inconnues avant le diagnostic.",DIM,false);
                let titles=["Inspection des pneus","Contrôle de la réponse moteur","Contrôle de transmission du couple","Inspection des freins"];
                let methods=["Vérifier la bande de roulement.","Comparer la réponse à la référence d’atelier.","Isoler la perte de transmission lors d’un essai statique.","Contrôler l’état des surfaces de freinage."];
                let results=[["Aucun écart notable sur la bande de roulement.","Usure de la bande de roulement observée."],["Réponse moteur dans la plage attendue.","Réponse sous la référence; cause non identifiée."],["Aucune perte anormale mesurée.","Perte mesurée au niveau de l’embrayage."]];
                let known=status(117)!=0;let health=de_f_status(106,1);
                for(i,title)in titles.iter().enumerate(){let y=400.+i as f32*128.;
                    txt(p,l,86.,y,28.,*title,WHITE,false);label(p,l,86.,y+36.,methods[i]);
                    let outcome=if i<3{de_f_status(72,i as u32)}else{u32::from(known)};
                    if i==3{label(p,l,86.,y+62.,match status(130){2=>"Freins très chauds. Laisser refroidir.",1=>"Freins encore chauds.",_=>"Freins refroidis."});}
                    else if outcome>0{txt(p,l,86.,y+62.,20.,results[i][(outcome-1).min(1) as usize],GREEN,false);}
                    let title=if outcome>0{if i==3{format!("Mesuré · {health} %")}else{"Mesuré".into()}}else{format!("Contrôler · {}/{} j",if i==3{status(124)}else{de_f_status(75,i as u32)},day)};
                    if small(ui,p,l,l.rect(934.,y+23.,255.,45.),("diagnostic-test",i),&title,free&&outcome==0,false){self.run_action(frame,if i==3{31}else{21},if i==3{0}else{i as u32});}
                    p.line_segment([l.pos(68.,y+111.),l.pos(1200.,y+111.)],Stroke::new(l.scale,Color32::from_rgb(49,67,80)));
                }
                txt(&right,l,1270.,197.,17.,"ÉTAT DU VÉHICULE",GREEN,true);txt(&right,l,1270.,220.,48.,"Constat",WHITE,true);
                label(&right,l,1270.,305.,symptom());
                let confirmed=de_f_status(72,2)==2;let brake_issue=known&&health<100;
                let incomplete=de_f_status(72,0)==2||de_f_status(72,1)==2;
                let tested=known||(0..3).any(|i|de_f_status(72,i)>0);
                txt(&right,l,1270.,370.,21.,"CONCLUSION",GREEN,true);
                let conclusion=if confirmed{"Embrayage en cause. Autres défauts non exclus."}else if brake_issue{"Usure des freins constatée."}else if incomplete{"Écart observé. Aucune pièce confirmée."}else if tested{"Aucune pièce à remplacer confirmée."}else{"Aucune cause confirmée. Choisis un contrôle."};
                label(&right,l,1270.,411.,conclusion);
                if (confirmed||brake_issue)&&small(ui,&right,l,l.rect(1270.,460.,280.,42.),"diag-maint","Ouvrir l’entretien",true,false){self.garage_tab=5;self.details=false;}
                label(&right,l,1270.,535.,"Les contrôles ne réparent pas les pièces.");
            }
            5=>{
                txt(p,l,68.,340.,20.,"Pièces, commandes et remplacements.",DIM,false);
                for (x,name)in [(70.,"PIÈCE"),(280.,"ÉTAT"),(465.,"STOCK"),(645.,"ATELIER")]{txt(p,l,x,385.,16.,name,DIM,true);}
                txt(&right,l,1270.,197.,17.,"ATELIER",GREEN,true);txt(&right,l,1270.,220.,48.,"Récupération",WHITE,true);
                // Keep tuning and repair table visible simultaneously.
                {
                    let tuning=free&&status(1)==0&&status(23)==0;
                    let target=status(57);
                    txt(&right,l,1270.,304.,28.,"Réglage du départ",WHITE,true);
                    if small(ui,&right,l,l.rect(1270.,354.,420.,45.),"two-step",if target>0{"✓  Limiteur de départ (2-step)"}else{"Limiteur de départ (2-step)"},tuning,target>0){self.run_action(frame,17,if target>0{0}else{4000.min(status(58).saturating_sub(100))});}
                    let max=status(58).saturating_sub(100).max(1500);let current=if target==0{4000.min(max)}else{target};
                    label(&right,l,1270.,427.,&format!("Régime cible : {current} tr/min"));
                    let rr=l.rect(1270.,466.,556.,28.);let hit=nav_ui::adjust(ui,rr,Id::new("two-step-slider"),if tuning&&target>0{Sense::click_and_drag()}else{Sense::hover()});
                    let rail=Rect::from_center_size(rr.center(),vec2(rr.width(),8.*l.scale));right.rect_filled(rail,3.*l.scale,Color32::from_rgb(53,72,82));
                    let fraction=(current.saturating_sub(1500)as f32/(max-1500).max(1)as f32).clamp(0.,1.);let x=rail.left()+rail.width()*fraction;right.rect_filled(Rect::from_min_max(rail.min,pos2(x,rail.bottom())),3.*l.scale,GREEN);right.rect_filled(Rect::from_center_size(pos2(x,rail.center().y),vec2(16.,26.)*l.scale),3.*l.scale,GREEN);
                    if tuning&&target>0&&hit.navigated(){let delta=match nav_ui::direction(ctx){input::Direction::Left=>-100,input::Direction::Right=>100,_=>0};if delta!=0{let rpm=(current as i32+delta).clamp(1500,max as i32)as u32;if rpm!=target{self.run_action(frame,17,rpm);}}}
                    if tuning&&target>0&&(hit.clicked()||hit.drag_stopped()){if let Some(mouse)=hit.interact_pointer_pos(){let rpm=(1500.+((mouse.x-rr.left())/rr.width()).clamp(0.,1.)*(max-1500)as f32).round()as u32;let rpm=((rpm+50)/100*100).clamp(1500,max);if rpm!=target{self.run_action(frame,17,rpm);}}}
                    label(&right,l,1270.,518.,"Tient le régime en N. Se coupe en 1re.");
                    txt(&right,l,1270.,590.,28.,"Échappement",WHITE,true);
                    for i in 0..2{if small(ui,&right,l,l.rect(1270.,640.+i as f32*58.,555.,45.),("exhaust",i),if i==0{"A · Type origine"}else{"B · Moins étouffé"},tuning,status(15)==i as u32){self.run_action(frame,4,i as u32);}}
                    label(&right,l,1270.,770.,"Modifie le son, pas les performances.");

                }
                let mut footer=920.;
                // Same core operations, with stock and delivery information kept
                // in their own column. The player never sees hidden condition.
                for(i,name)in PARTS.iter().enumerate(){let y=419.+i as f32*79.;let k=i as u32;let rolling=i==3||i==5;let cat=if i==5{6}else{k};
                    let known=if i==5{status(117)!=0}else{de_f_status(74,k)!=0};let health=if rolling{de_f_status(106,u32::from(i==5))}else{de_f_status(20,k)};
                    txt(p,l,70.,y+11.,24.,*name,WHITE,false);label(p,l,280.,y+14.,&if known{format!("{health} %")}else{"Non mesuré".into()});
                    let (count,due)=parts_ui::maintenance_stock(cat);label(p,l,465.,y+7.,&format!("{count}"));
                    if let Some(d)=due{label(p,l,465.,y+31.,&format!("Arrive {d}/{day} j"));}
                    if rolling{
                        let kind=de_f_status(105,u32::from(i==5));
                        for (j,op,arg,cost,name)in [(0,28,kind,de_f_status(111,kind),"Commander"),(1,28,kind+256,de_f_status(112,kind),"Express")]{if small(ui,p,l,l.rect(645.+j as f32*185.,y+6.,177.,43.),("rolling-order",i,j),&format!("{name} · {cost} cr"),free&&status(18)>=cost,false){self.run_action(frame,op,arg);}}
                        if small(ui,p,l,l.rect(1015.,y+6.,177.,43.),("stock-open",cat),"Inventaire",true,false){self.parts.open_category(cat);self.garage_tab=6;}
                    }else{
                        for(j,(op,arg,cost,title))in [(6,k,de_f_status(22,k),"Commander"),(6,k+256,de_f_status(28,k),"Express"),(7,k,0,"Installer")].into_iter().enumerate(){
                            let text=if j==2{if i==2{"Inventaire".into()}else{title.into()}}else{format!("{title} · {cost} cr")};
                            let enabled=if j==2&&i==2{true}else{free&&(if j==2{de_f_status(21,k)>0}else{status(18)>=cost})};
                            if small(ui,p,l,l.rect(645.+j as f32*185.,y+6.,177.,43.),("maint",i,j),&text,enabled,false){if i==2&&j==2{self.parts.open_category(2);self.garage_tab=6;}else{self.run_action(frame,op,arg);}}
                        }
                    }
                    p.line_segment([l.pos(68.,y+65.),l.pos(1200.,y+65.)],Stroke::new(l.scale,Color32::from_rgb(49,67,80)));
                }
                if status(131)<100{label(p,l,70.,footer+4.,&format!("Châssis · {} %",status(131)));if small(ui,p,l,l.rect(645.,footer,310.,42.),"chassis",&format!("Réparer · {} cr",status(132)),free&&status(18)>=status(132),false){self.run_action(frame,32,0);}footer+=50.;}
                if status(43)>0&&status(1)==0&&de_f_status(21,4)>0&&small(ui,p,l,l.rect(645.,footer,310.,42.),"maint-pit-fluid","Aux puits · Fluides",true,false){self.run_action(frame,15,4);}
                if status(117)==0&&small(ui,&right,l,l.rect(1270.,815.,265.,42.),"maintenance-check-brake","Contrôler les freins",free,false){self.run_action(frame,31,0);}
                if status(69)>0&&small(ui,&right,l,l.rect(1270.,877.,555.,42.),"kit-maint",&format!("Kit complet · {}",status(69)),kit_usable&&status(125)!=0,false){self.run_action(frame,19,0);}
                if small(ui,&right,l,l.rect(1270.,939.,265.,42.),"maintenance-wait","Attendre une journée",free,false){self.run_action(frame,11,0);}

            }
            _=>{}
        }
        txt(p,l,68.,1050.,18.,&self.message,DIM,false);
    }
}
