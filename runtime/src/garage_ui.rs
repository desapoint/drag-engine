use super::*;
use ui_style::{ButtonContent,ButtonRole,ButtonSkin,ControlSpec,Icon,ControlDensity};
const TABS:[&str;11]=["Aperçu","Véhicules","Peinture","Dyno","Diagnostic","Entretien","Pièces","Pilote","Préparation","Bonus","Progression"];
const PARTS:[&str;6]=["Moteur","Boîte","Embrayage","Pneus","Fluides","Freins"];
pub(super) fn status(k:u32)->u32{de_f_status(k,0)}
pub(super) fn economy()->drag_engine::economy::EconomyVersion{drag_engine::economy::EconomyVersion::from_id(status(445)).expect("active economy")}
pub(super) fn cash(amount:u32)->String{economy().format(amount)}
pub(super) fn cash_long(amount:u32)->String{if economy()==drag_engine::economy::EconomyVersion::LegacyCredits{format!("{amount} crédits")}else{cash(amount)}}
pub(super) fn rank(n:u32)->&'static str{["—","F","E","D","C","B","A","S"].get(n as usize).copied().unwrap_or("—")}
fn label(p:&Painter,l:Layout,x:f32,y:f32,s:&str){txt(p,l,x,y,15.2,s,DIM,TextRole::Body);}
pub(super) fn small(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,title:&str,enabled:bool,active:bool)->bool{
    ui_style::button(ui,p,l,r,id,title,ui_style::ControlSpec::new(if active{ui_style::ButtonRole::Primary}else{ui_style::ButtonRole::Secondary}).density(if r.height()/l.scale>=50.{ControlDensity::Standard}else{ControlDensity::Compact}).enabled(enabled))
}
fn fmt(v:f32,n:usize,unit:&str)->String{display_prefs::value_unit(v,n,unit)}
fn stat(k:u32)->f32{de_f_vehicle_stat(0,k)}
const VEHICLE_RANK_CACHE:&str="garage-vehicle-ranks";
fn vehicle_choice(l:Layout,i:usize)->Rect{l.stack(1270.,310.,560.,60.,10.,i)}
fn vehicle_ranks(ctx:&Context,save:Option<&Save>,slot:Option<usize>)->[u32;2]{
    let key=(slot,save.map_or(0,|s|s.seed),save.map_or(0,|s|s.events.len()),status(41),status(35),status(40));
    let id=Id::new(VEHICLE_RANK_CACHE);
    if let Some((k,r))=ctx.data(|d|d.get_temp::<((Option<usize>,u32,usize,u32,u32,u32),[u32;2])>(id)){if k==key{return r}}
    let r=[de_f_status(143,0),if status(40)>0{de_f_status(143,1)}else{0}];
    ctx.data_mut(|d|d.insert_temp(id,(key,r)));r
}
const CONDITION_WARN:Color32=Color32::from_rgb(224,193,138);
const CONDITION_FAULT:Color32=Color32::from_rgb(235,174,112);
pub(super) fn condition_color(health:Option<u32>)->Color32{match health{None=>DIM,Some(v)if v<50=>CONDITION_FAULT,Some(_)=>GREEN}}
/// Empty track for an unmeasured part; only a known reading may fill it.
/// Both workspaces use the same meter and the same right-aligned text.
fn condition_meter(p:&Painter,l:Layout,x:f32,right:f32,y:f32,w:f32,health:Option<u32>){
    let r=l.rect(x,y-4.5,w,9.);let col=condition_color(health);
    p.rect_filled(r,2.*l.scale,DARK);
    if let Some(v)=health{
        p.rect_filled(Rect::from_min_size(r.min,vec2(r.width()*v.min(100) as f32/100.,r.height())),2.*l.scale,col);
    }else{
        p.rect_stroke(r,2.*l.scale,Stroke::new(l.scale,Color32::from_rgb(76,94,102)),StrokeKind::Inside);
    }
    p.text(l.pos(right,y),Align2::RIGHT_CENTER,display_prefs::condition_percent(health),l.font(13.,TextRole::Body),col);
}
/// Sprites share the same stock and modified wheel anchors. Position the
/// actual narrow contact shadows using those anchors, not the image bounds.
/// The studio floor fades back into the workshop background without a box.
pub(super) fn studio_floor(p:&Painter,l:Layout,art:&sprite::CarArt,car:Rect){
    let clip=p.with_clip_rect(l.rect(68.,410.,1132.,566.));
    // Use the exact same fit and contact centers as the rendered EK. The
    // floor/shadow dimensions retain the previous visual scale independently
    // of the source canvas, whose pixel dimensions are now different.
    let geometry=super::roster_sprite::geometry(1);
    let fit=super::roster_sprite::fit(car,1).unwrap_or(car);
    let s=fit.width()/963.;
    let source_scale=geometry.map_or(s,|g|fit.width()/g.canvas[0]);
    let floor_y=geometry.map_or(car.min.y+346.*s,|g|fit.min.y+g.ground_y*source_scale);
    let clear=Color32::TRANSPARENT;
    let tint=Color32::from_rgba_unmultiplied(111,141,154,15);
    let mut m=Mesh::default();
    for (i,y) in [floor_y-130.*s,floor_y-30.*s,floor_y+85.*s].into_iter().enumerate(){
        for (j,x) in [l.pos(68.,0.).x,car.center().x,l.pos(1200.,0.).x].into_iter().enumerate(){
            m.colored_vertex(pos2(x,y),if i==1&&j==1{tint}else{clear});
        }
    }
    for i in 0..2{for j in 0..2{let a=(i*3+j)as u32;m.add_triangle(a,a+1,a+4);m.add_triangle(a,a+4,a+3);}}
    clip.add(Shape::mesh(m));
    // Broad, soft chassis shadow behind the smaller tire contact patches.
    art.shadow(&clip,Rect::from_center_size(pos2(car.center().x,floor_y-4.*s),vec2(920.*s,66.*s)));
    let axles=geometry.map_or([(156.,270.,75.),(774.,269.,78.)],|g|std::array::from_fn(|i|(g.axles[i][0],g.axles[i][1],g.radii[i])));
    for (x,y,r) in axles{
        let contact=fit.min+vec2(x,y+r)*source_scale;
        art.shadow(&clip,Rect::from_center_size(contact+vec2(0.,2.*s),vec2(r*1.65*source_scale,22.*s)));
        art.shadow(&clip,Rect::from_center_size(contact,vec2(r*1.08*source_scale,8.*s)));
    }
}
fn diagnostic_pill(p:&Painter,l:Layout,r:Rect,status:&str,color:Color32){ui_style::pill(p,l,r,status,color);}
fn symptom()->&'static str{match status(71){1=>"Comportement dégradé signalé.",2=>"Véhicule immobilisé.",3=>"Régime monte sans accélération correspondante.",_=>"Aucun symptôme notable rapporté."}}
pub(super) fn placeholder(p:&Painter,r:Rect,model:u32){
    let Some(m)=u16::try_from(model).ok().and_then(drag_engine::vehicle_platform::ModelId::from_id)else{return};
    let body=Rect::from_min_max(r.min+vec2(r.width()*0.04,r.height()*0.20),r.max-vec2(r.width()*0.04,r.height()*0.05));
    p.rect_filled(body,0.,Color32::from_rgb(57,75,87));
    p.rect_stroke(body,0.,Stroke::new((r.height()*0.012).max(1.),DIM),StrokeKind::Inside);
    p.text(body.center(),Align2::CENTER_CENTER,m.model().name,FontId::proportional((body.height()*0.16).clamp(10.,34.)),WHITE);
}
impl Runtime{
    fn platform_panel(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        use drag_engine::vehicle_platform::ModelId;
        let active=status(400);let current=status(401);let free=status(73)!=0;
        let model=ModelId::from_id(active as u16).unwrap_or(ModelId::CivicLegacy).model();
        txt(p,l,68.,205.,16.,"GARAGE / VÉHICULES",GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,235.),model.name,50.,ui_type::Role::Display,-0.075,WHITE);
        let r=l.art_rect(141.,360.,987.,365.);
        if active==1{self.art.vehicle(p,r,status(41)!=0,0.,0.,WHITE);}else if !self.art.platform_vehicle(p,r,active){placeholder(p,r,active);}
        if active!=1{
            txt(p,l,68.,753.,18.,format!("Rang {} · Carburant {:.2} L · Pneus {:.0} %",rank(status(35)),status(405)as f32/1000.,stat(11)),WHITE,TextRole::Body);
            txt(p,l,68.,785.,16.,if model.forward_gears==0{format!("{} tr/min · CVT",model.redline)}else{format!("{} tr/min · {} rapports",model.redline,model.forward_gears)},DIM,TextRole::Body);
            if small(ui,p,l,l.rect(68.,830.,270.,56.),"fleet-fuel","Carburant +5 L",free&&status(405)<status(415),false){self.run_action(frame,96,0);}
            if small(ui,p,l,l.rect(350.,830.,270.,56.),"fleet-wait","Jour suivant",free,false){self.run_action(frame,11,0);}
            if small(ui,p,l,l.rect(632.,830.,270.,56.),"fleet-kit","Kit de réparation",status(69)>0&&free,false){self.run_action(frame,19,0);}
            if small(ui,p,l,l.rect(68.,902.,360.,55.),"fleet-job",if status(70)==0&&status(432)!=0{"Contrat demain"}else{"Contrat"},free&&status(70)!=0,false){self.run_action(frame,20,0);}
        }
        txt(p,l,1270.,205.,16.,"VÉHICULES",GREEN,TextRole::Kicker);
        let names=(0..status(402)).map(|i|{let m=ModelId::from_id(de_f_status(404,i)as u16).unwrap();format!("#{} · {}",de_f_status(403,i),m.model().name)}).collect::<Vec<_>>();
        let labels=names.iter().map(String::as_str).collect::<Vec<_>>();
        let selected=(0..status(402)).find(|&i|de_f_status(403,i)==current).unwrap_or(0)as usize;
        let layer=ctx.layer_painter(LayerId::new(Order::Foreground,Id::new("fleet-model-list"))).with_clip_rect(l.full());
        if let Some(i)=ui_style::dropdown(ui,&layer,l,l.rect(1270.,250.,560.,54.),Id::new("fleet-active"),&labels,selected,free){self.run_action(frame,95,de_f_status(403,i as u32));}
        if active==1&&status(40)!=0{
            let title=if status(41)==0{"Choisir Civic bricolée"}else{"Choisir Civic d’origine"};
            if small(ui,p,l,l.rect(1270.,312.,560.,48.),"fleet-civic",title,free,false){self.run_action(frame,14,1-status(41));}
        }
        if active==1&&small(ui,p,l,l.rect(1270.,950.,560.,58.),"fleet-return","Retour aux Civic",true,false){self.garage_tab=1;}
        txt(p,l,1270.,378.,16.,"ACHETER UNE PLATEFORME",GREEN,TextRole::Kicker);
        const PAGE_SIZE:usize=6;
        let catalog=if status(432)!=0{&ModelId::ALL[7..]}else{&ModelId::ALL[1..]};
        let page_count=catalog.len().div_ceil(PAGE_SIZE);
        let page_id=Id::new("fleet-market-page");
        let mut page=ctx.data(|d|d.get_temp::<usize>(page_id)).unwrap_or(0).min(page_count-1);
        if small(ui,p,l,l.rect(1270.,801.,123.,38.),"fleet-prev","Précédent",page>0,false){page-=1;}
        if small(ui,p,l,l.rect(1707.,801.,123.,38.),"fleet-next","Suivant",page+1<page_count,false){page+=1;}
        ctx.data_mut(|d|d.insert_temp(page_id,page));
        txt(p,l,1503.,820.,16.,format!("{} / {}",page+1,page_count),DIM,TextRole::Body);
        for(i,&id)in catalog.iter().skip(page*PAGE_SIZE).take(PAGE_SIZE).enumerate(){
            let m=id.model();let price=economy().factory_price(id);let unlocked=de_f_status(426,id as u32)!=0;
            let pending=status(432)!=0&&de_f_status(427,id as u32)!=0;
            let label=if pending{format!("{} · Récompense",m.name)}else if unlocked{format!("{} · {}",m.name,cash(price))}else{format!("{} · Classe {}",m.name,id.factory_class())};
            if small(ui,p,l,l.rect(1270.,413.+i as f32*62.,560.,53.),("fleet-buy",id as u16),&label,free&&unlocked&&!pending&&status(18)>=price,false){self.run_action(frame,94,id as u32);}
        }
        if status(424)!=0{
            let prize=ModelId::ALL.into_iter().find(|id|de_f_status(427,*id as u32)!=0&&de_f_status(426,*id as u32)!=0);
            if let Some(id)=prize{
                if small(ui,p,l,l.rect(1270.,850.,560.,54.),"fleet-prize",&format!("Réclamer · {}",id.model().name),free,false){self.run_action(frame,103,id as u32);}
            }else if let Some(id)=ModelId::ALL.into_iter().find(|id|de_f_status(427,*id as u32)!=0){
                txt(p,l,1270.,850.,16.,format!("Récompense en attente · {} · Classe 3 requise",id.model().name),DIM,TextRole::Body);
            }else{txt(p,l,1270.,850.,16.,match status(430){1=>"Classe 2 : premier championnat validé",2=>"Classe 3 : championnat D ou supérieur",3=>"Classe 4 : championnat B ou supérieur",_=>"Toutes les classes accessibles"},DIM,TextRole::Body);}
        }
    }
    fn platform_condition_names()->[&'static str;27]{
        use drag_engine::{vehicle_platform::ModelId,driveline::GearboxFamily};
        let m=ModelId::from_id(status(400)as u16).unwrap().model();
        let coupling=match m.gearbox{GearboxFamily::ConverterAutomatic=>"Embrayages internes",GearboxFamily::DualClutch=>"Double embrayage",GearboxFamily::Cvt=>"Variateur",_=>"Embrayage"};
        ["Moteur","Boîte",coupling,"Pneus","Fluides","Châssis","Plaquettes AV","Disques AV","Étriers AV","Plaquettes AR","Disques AR","Étriers AR","Différentiel principal","Demi-arbres principaux","Différentiel AR","Demi-arbres AR","Boîte de transfert","Arbre de transmission","Convertisseur","Suralimentation","Pompe à carburant","Injecteurs","Refroidissement","Bas moteur","Culasse","Arbres à cames","Collecteur admission"]
    }
    fn platform_maintenance(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        let m=drag_engine::vehicle_platform::ModelId::from_id(status(400)as u16).unwrap().model();
        let names=Self::platform_condition_names();
        let targets=(0..drag_engine::platform_upgrade::TARGETS).filter(|&i|de_f_status(417,i)<=100).collect::<Vec<_>>();
        txt(p,l,68.,205.,16.,"GARAGE / ENTRETIEN",GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,235.),m.name,50.,ui_type::Role::Display,-0.075,WHITE);
        for (row,&i) in targets.iter().enumerate(){
            let h=de_f_status(417,i);let x=68.+(row/14)as f32*570.;let y=340.+(row%14)as f32*43.;
            txt(p,l,x,y,19.,names[i as usize],DIM,TextRole::Body);
            txt(p,l,x+360.,y,19.,format!("{h} %"),if h<=25{Color32::LIGHT_RED}else{WHITE},TextRole::Body);
        }
        let key=Id::new(("fleet-service",status(401)));let mut selected=ctx.data(|d|d.get_temp::<usize>(key)).unwrap_or(0).min(targets.len().saturating_sub(1));
        let labels=targets.iter().map(|&i|names[i as usize]).collect::<Vec<_>>();
        let layer=ctx.layer_painter(LayerId::new(Order::Foreground,Id::new("fleet-service-dropdown"))).with_clip_rect(l.full());
        txt(p,l,1270.,205.,16.,"INTERVENTION",GREEN,TextRole::Kicker);
        if let Some(i)=ui_style::dropdown(ui,&layer,l,l.rect(1270.,250.,560.,55.),key,&labels,selected,true){selected=i;ctx.data_mut(|d|d.insert_temp(key,i));}
        if let Some(&i)=targets.get(selected){
            let material=de_f_status(418,i);let labor=de_f_status(419,i);let ticks=de_f_status(420,i);let diy=de_f_status(421,i);let xp=de_f_status(422,i);let free=status(73)!=0&&status(423)!=0&&ticks>0;
            txt(p,l,1270.,340.,19.,format!("Pièces / entretien · {}",cash(material)),WHITE,TextRole::Body);
            txt(p,l,1270.,380.,19.,format!("Main-d’œuvre · {}",cash(labor)),DIM,TextRole::Body);
            txt(p,l,1270.,420.,19.,format!("Expertise · {xp} requise"),DIM,TextRole::Body);
            if small(ui,p,l,l.rect(1270.,480.,560.,58.),"fleet-service-paid",&format!("Garage · {} · {ticks} unités",cash(material+labor)),free&&status(18)>=material+labor,false){self.run_action(frame,100,i);}
            if small(ui,p,l,l.rect(1270.,550.,560.,58.),"fleet-service-diy",&format!("Moi-même · {} · {diy} unités",cash(material)),free&&status(18)>=material&&status(197)>=xp,false){self.run_action(frame,101,i);}
            if i==4&&status(429)!=0{
                let cost=de_f_status(22,4);let labor=status(439);
                if small(ui,p,l,l.rect(1270.,610.,560.,34.),"fleet-order-pit-fluid",&format!("Réserve aux puits : {} · achat {} · montage {}",de_f_status(21,4),cash(cost),cash(labor)),status(73)!=0&&status(18)>=cost,false){self.run_action(frame,6,4);}
            }
        }
        let pending=status(410);
        if small(ui,p,l,l.rect(1270.,650.,560.,58.),"fleet-service-wait",&format!("Attendre · {pending} unités"),status(73)!=0&&pending>0,false){self.run_action(frame,50,0);}
        self.platform_tcu(ctx,frame,ui,p,l,735.);
    }
    fn platform_tcu(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,y:f32){
        if status(433)!=0{
            txt(p,l,1270.,y,16.,"TCU / PRÉRÉGLAGES (INDÉPENDANTS DES AIDES)",GREEN,TextRole::Kicker);
            if status(433)==1{txt(p,l,1270.,y+40.,16.,"Installer un TCU programmable pour ajuster la boîte.",DIM,TextRole::Body);}
            else{
                let key=Id::new(("fleet-tcu-preset",status(401)));
                let current=status(434)as usize;
                let mut selected=ctx.data(|d|d.get_temp::<usize>(key)).unwrap_or(current).min(2);
                let options=["Origine","Sport","Drag"];
                let layer=ctx.layer_painter(LayerId::new(Order::Foreground,Id::new("fleet-tcu-dropdown"))).with_clip_rect(l.full());
                let free=status(73)!=0&&status(423)!=0;
                if let Some(i)=ui_style::dropdown(ui,&layer,l,l.rect(1270.,y+35.,560.,50.),key,&options,selected,free){selected=i;ctx.data_mut(|d|d.insert_temp(key,i));}
                let fee=status(435);let paid_ticks=status(436);let xp=status(437);let diy_ticks=status(438);
                if small(ui,p,l,l.rect(1270.,y+105.,560.,53.),"fleet-tcu-paid",&format!("Garage · {} · {paid_ticks} unités",cash(fee)),free&&current!=selected&&status(18)>=fee,false){self.run_action(frame,105,selected as u32);}
                if small(ui,p,l,l.rect(1270.,y+170.,560.,53.),"fleet-tcu-diy",&format!("Moi-même · {diy_ticks} unités · Expertise {xp}"),free&&current!=selected&&status(197)>=xp,false){self.run_action(frame,105,0x100|selected as u32);}
            }
        }
    }
    fn platform_heading(&self,p:&Painter,l:Layout,title:&str){
        let model=drag_engine::vehicle_platform::ModelId::from_id(status(400)as u16).unwrap().model();
        txt(p,l,68.,205.,16.,title,GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,235.),model.name,50.,ui_type::Role::Display,-0.075,WHITE);
    }
    fn platform_car(&self,p:&Painter,l:Layout){
        let model=status(400);let r=l.art_rect(141.,360.,987.,365.);
        if !self.art.platform_vehicle(p,r,model){placeholder(p,r,model);}
    }
    fn platform_overview(&mut self,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        use drag_engine::{vehicle_platform::ModelId,driveline::DriveLayout};
        self.platform_heading(p,l,"GARAGE / APERÇU");self.platform_car(p,l);
        let id=ModelId::from_id(status(400)as u16).unwrap();let m=id.model();
        let free=status(73)!=0;
        txt(p,l,68.,753.,18.,format!("Rang {} · Carburant {:.2} L",rank(status(35)),status(405)as f32/1000.),WHITE,TextRole::Body);
        for(i,k)in [0,1,3,4].into_iter().enumerate(){
            let x=68.+(i%2)as f32*565.;let y=798.+(i/2)as f32*39.;
            let h=de_f_status(417,k);
            txt(p,l,x,y-8.,17.,Self::platform_condition_names()[k as usize],DIM,TextRole::Body);
            condition_meter(p,l,x+208.,x+500.,y+3.,200.,(h<=100).then_some(h));
        }
        if small(ui,p,l,l.rect(68.,902.,270.,55.),"overview-fuel","Carburant +5 L",free&&status(405)<status(415),false){self.run_action(frame,96,0);}
        if small(ui,p,l,l.rect(350.,902.,270.,55.),"overview-wait","Jour suivant",free,false){self.run_action(frame,11,0);}
        if small(ui,p,l,l.rect(632.,902.,270.,55.),"overview-kit","Kit de réparation",free&&status(69)>0,false){self.run_action(frame,19,0);}
        if small(ui,p,l,l.rect(68.,970.,360.,55.),"overview-job","Contrat",free&&status(70)!=0,false){self.run_action(frame,20,0);}
        txt(p,l,1270.,205.,16.,"FICHE TECHNIQUE",GREEN,TextRole::Kicker);
        let drive=match m.drive{DriveLayout::Front=>"Traction",DriveLayout::Rear=>"Propulsion",DriveLayout::AllWheel=>"Intégrale"};
        let (u,unit)=self.units.torque();
        let rows=[("Motricité",drive.to_owned()),("Transmission",if m.forward_gears==0{"CVT".into()}else{format!("{} rapports",m.forward_gears)}),("Masse d’origine",format!("{:.0} kg",m.curb_kg)),("Régime max.",format!("{:.0} tr/min",stat(2))),("Potentiel moteur",display_prefs::value_unit64(stat(28)as f64*u,0,unit)),("Capacité boîte",display_prefs::value_unit64(stat(36)as f64*u,0,unit)),("Capacité diff.",display_prefs::value_unit64(stat(37)as f64*u,0,unit)),("Carburant",format!("{:.1} / {:.0} L",status(405)as f32/1000.,status(415)as f32/1000.))];
        for(i,(label,value))in rows.iter().enumerate(){ui_style::stat_row(p,l,1270.,1830.,260.+i as f32*55.,label,value,19.,WHITE);}
        if let Some(identity)=id.identity(){txt(p,l,1270.,726.,17.,format!("Origine · {:.0} hp · {:.1} L",identity.engine.rated_hp,identity.displacement_cc as f32/1000.),DIM,TextRole::Body);}
        if small(ui,p,l,l.rect(1270.,830.,560.,58.),"overview-diagnostics","Diagnostic",true,false){self.garage_tab=4;}
    }
    fn platform_diagnostic(&mut self,ui:&mut Ui,p:&Painter,l:Layout){
        self.platform_heading(p,l,"GARAGE / DIAGNOSTIC");
        let names=Self::platform_condition_names();
        let targets=(0..drag_engine::platform_upgrade::TARGETS).filter(|&i|de_f_status(417,i)<=100).collect::<Vec<_>>();
        for(row,&i)in targets.iter().enumerate(){
            let x=68.+(row/14)as f32*570.;let y=340.+(row%14)as f32*43.;
            let h=de_f_status(417,i);
            txt(p,l,x,y-8.,16.,names[i as usize],DIM,TextRole::Body);
            condition_meter(p,l,x+330.,x+520.,y+5.,125.,Some(h));
        }
        txt(p,l,1270.,205.,16.,"ÉTAT ACTUEL",GREEN,TextRole::Kicker);
        txt(p,l,1270.,263.,20.,format!("{} / {} composants à 60 % ou moins",targets.iter().filter(|&&i|de_f_status(417,i)<=60).count(),targets.len()),WHITE,TextRole::Body);
        txt(p,l,1270.,313.,17.,symptom(),DIM,TextRole::Body);
        if small(ui,p,l,l.rect(1270.,385.,560.,58.),"diagnostic-service","Voir les interventions",true,false){self.garage_tab=5;}
        if small(ui,p,l,l.rect(1270.,455.,560.,58.),"diagnostic-dyno","Banc dynamométrique",true,false){self.garage_tab=3;}
    }
    fn platform_preparation(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        self.platform_heading(p,l,"GARAGE / PRÉPARATION");self.platform_car(p,l);
        txt(p,l,1270.,205.,16.,"PRÉPARATION DU VÉHICULE",GREEN,TextRole::Kicker);
        txt(p,l,1270.,265.,17.,"Les modifications doivent être compatibles.",DIM,TextRole::Body);
        if small(ui,p,l,l.rect(1270.,320.,560.,58.),"preparation-parts","Pièces compatibles et préparation",true,false){self.garage_tab=6;}
        if small(ui,p,l,l.rect(1270.,390.,560.,58.),"preparation-dyno","Mesurer au dyno",true,false){self.garage_tab=3;}
        if status(433)==0{txt(p,l,1270.,535.,17.,"Pas de gestion électronique de boîte réglable.",DIM,TextRole::Body);}
        else{self.platform_tcu(ctx,frame,ui,p,l,535.);}
        txt(p,l,1270.,830.,17.,"La configuration ECU avancée n'est pas disponible",DIM,TextRole::Body);
        txt(p,l,1270.,858.,17.,"sur cette plateforme pour le moment.",DIM,TextRole::Body);
    }
    fn platform_paint(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        self.platform_heading(p,l,"GARAGE / PEINTURE");self.platform_car(p,l);
        let model=status(400);let instance=status(401);
        let palette=super::mazda_sprite::factory_palette(model).or_else(||super::roster_sprite::factory_palette(model)).unwrap_or_default();
        let selected=self.current.and_then(|i|self.saves.get(i)).and_then(|s|s.platform_paint.get(&instance)).copied();
        txt(p,l,1270.,205.,16.,"COULEURS D’ORIGINE",GREEN,TextRole::Kicker);
        txt(p,l,68.,800.,17.,"La peinture ne change pas les performances.",DIM,TextRole::Body);
        if palette.is_empty(){txt(p,l,1270.,265.,17.,"Palette vérifiée non disponible pour ce modèle.",DIM,TextRole::Body);return}
        let free=status(73)!=0&&self.journal.writable()&&self.current.is_some();let mut choice=None;
        if small(ui,p,l,l.rect(1270.,250.,560.,55.),"platform-paint-default","Couleur d’origine",free,selected.is_none()){choice=Some(None);}
        let key=Id::new(("platform-paint-page",model));
        let pages=palette.len().div_ceil(8);let mut page=ctx.data(|d|d.get_temp::<usize>(key)).unwrap_or(0).min(pages-1);
        for(i,(name,rgb))in palette.iter().skip(page*8).take(8).enumerate(){
            let y=320.+i as f32*63.;let c=profile::custom_paint(*rgb);
            p.rect_filled(l.rect(1270.,y,48.,52.),4.*l.scale,Color32::from_rgb(rgb[0],rgb[1],rgb[2]));
            if small(ui,p,l,l.rect(1330.,y,500.,52.),("platform-factory-color",c),name,free,selected==Some(c)){choice=Some(Some(c));}
        }
        if pages>1{
            if small(ui,p,l,l.rect(1270.,850.,200.,45.),"paint-prev","Précédent",page>0,false){page-=1;}
            if small(ui,p,l,l.rect(1630.,850.,200.,45.),"paint-next","Suivant",page+1<pages,false){page+=1;}
            txt(p,l,1500.,864.,15.,format!("{} / {}",page+1,pages),DIM,TextRole::Body);
            ctx.data_mut(|d|d.insert_temp(key,page));
        }
        if let (Some(color),Some(i))=(choice,self.current){if color!=selected{
            match color{Some(c)=>{self.saves[i].platform_paint.insert(instance,c);},None=>{self.saves[i].platform_paint.remove(&instance);}}
            if !self.store(frame){
                // Garage synchronizes the active paint before drawing on the next frame.
                // Never release the current texture after queuing meshes that reference it.
                match selected{Some(c)=>{self.saves[i].platform_paint.insert(instance,c);},None=>{self.saves[i].platform_paint.remove(&instance);}}
            }
            ctx.request_repaint();
        }}
    }
    fn platform_parts(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        use drag_engine::{vehicle_platform::ModelId,platform_workshop::SpecialistWorkshop};
        let model=ModelId::from_id(status(400)as u16).unwrap();let m=model.model();let free=status(73)!=0;
        txt(p,l,68.,205.,16.,"GARAGE / PIÈCES COMPATIBLES",GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,235.),m.name,52.,ui_type::Role::Display,-0.075,WHITE);
        let r=l.art_rect(145.,420.,985.,340.);if !self.art.platform_vehicle(p,r,model as u32){placeholder(p,r,model as u32);}
        let part_name=|id:u16|->String{
            if let Some(p)=drag_engine::platform_upgrade::Upgrade::from_id(id){p.name()}
            else if let Some(p)=drag_engine::powertrain_transmission::Part::from_id(id){format!("{p:?}")}
            else if let Some(p)=drag_engine::driveline::TransferPart::from_id(id){format!("{p:?} · transfert")}
            else if let Some(p)=drag_engine::driveline::PropShaftPart::from_id(id){format!("{p:?} · arbre")}
            else if let Some(p)=drag_engine::f_garage::RunningPartKind::from_id(id.into()){format!("{p:?}")}else{"Origine".into()}
        };
        txt(p,l,1270.,205.,16.,"COMMANDES SPÉCIALISÉES",GREEN,TextRole::Kicker);
        let all_parts=(156u16..=198).chain(drag_engine::platform_upgrade::FIRST..=drag_engine::platform_upgrade::LAST).filter_map(|id|SpecialistWorkshop::quote_for_economy(model,id,economy()).map(|(cost,quote)|(id,cost,quote))).collect::<Vec<_>>();
        let pagekey=Id::new(("fleet-part-page",model as u16));let pages=all_parts.len().div_ceil(12).max(1);
        let mut page=ctx.data(|d|d.get_temp::<usize>(pagekey)).unwrap_or(0).min(pages-1);
        if small(ui,p,l,l.rect(1270.,232.,110.,25.),"parts-prev","‹",page>0,false){page-=1;ctx.data_mut(|d|d.insert_temp(pagekey,page));}
        if small(ui,p,l,l.rect(1720.,232.,110.,25.),"parts-next","›",page+1<pages,false){page+=1;ctx.data_mut(|d|d.insert_temp(pagekey,page));}
        txt(p,l,1470.,235.,12.,format!("{} / {}",page+1,pages),DIM,TextRole::Body);
        let parts=&all_parts[(page*12).min(all_parts.len())..((page+1)*12).min(all_parts.len())];
        let labels=parts.iter().map(|(id,cost,_)|format!("{} · {}",part_name(*id),cash(*cost))).collect::<Vec<_>>();
        let labels=labels.iter().map(String::as_str).collect::<Vec<_>>();
        let key=Id::new(("fleet-part-selection",model as u16));
        let mut index=ctx.data(|d|d.get_temp::<usize>(key)).unwrap_or(0).min(parts.len().saturating_sub(1));
        let layer=ctx.layer_painter(LayerId::new(Order::Foreground,Id::new("fleet-parts-dropdown"))).with_clip_rect(l.full());
        if !parts.is_empty(){
            if let Some(i)=ui_style::dropdown(ui,&layer,l,l.rect(1270.,260.,560.,55.),key,&labels,index,free){index=i;ctx.data_mut(|d|d.insert_temp(key,i));}
            let (id,cost,q)=parts[index];
            txt(p,l,1270.,334.,16.,format!("Montage {} · {} unités · Expertise {}",cash(q.labor),q.professional_ticks,q.expertise_required),DIM,TextRole::Body);
            if small(ui,p,l,l.rect(1270.,376.,560.,55.),"fleet-order","Commander",free&&status(18)>=cost,false){self.run_action(frame,97,id as u32);}
        }
        txt(p,l,1270.,466.,16.,"PIÈCES EN INVENTAIRE",GREEN,TextRole::Kicker);
        let spare=(0..status(406)).filter(|&i|de_f_status(409,i)==model as u32).take(4).collect::<Vec<_>>();
        for (row,i) in spare.into_iter().enumerate(){
            let id=de_f_status(407,i);let cat=de_f_status(408,i)as u16;let y=504.+row as f32*80.;
            let quote=SpecialistWorkshop::quote_for_economy(model,if cat==0{162}else{cat},economy());
            txt(p,l,1270.,y,16.,format!("{} · {} %",part_name(cat),de_f_status(414,i)),WHITE,TextRole::Body);
            if let Some((_,q))=quote {
                let pit_tire=status(43)>0&&drag_engine::platform_upgrade::Upgrade::from_id(cat).is_some_and(|p|p.target==3);
                if small(ui,p,l,l.rect(1270.,y+27.,270.,45.),("fleet-fit",id),&format!("{} · {}",if pit_tire{"Aux puits"}else{"Garage"},cash(q.labor)),(free||pit_tire)&&status(18)>=q.labor,false){self.run_action(frame,if pit_tire{30}else{98},id);}
                if small(ui,p,l,l.rect(1558.,y+27.,270.,45.),("fleet-diy",id),"Installer soi-même",free&&q.self_available(status(197)),false){self.run_action(frame,99,id);}
            }
        }
        let pending=status(410);
        if small(ui,p,l,l.rect(1270.,970.,560.,55.),"fleet-complete", &format!("Attendre · {} unités",pending),free&&pending>0,false){self.run_action(frame,50,0);}
        txt(p,l,68.,812.,16.,"PIÈCES INSTALLÉES",GREEN,TextRole::Kicker);
        let ikey=Id::new(("fleet-installed-page",model as u16));let ipages=status(411).div_ceil(10).max(1);let mut ipage=ctx.data(|d|d.get_temp::<u32>(ikey)).unwrap_or(0).min(ipages-1);
        if small(ui,p,l,l.rect(850.,810.,90.,28.),"installed-prev","‹",ipage>0,false){ipage-=1;ctx.data_mut(|d|d.insert_temp(ikey,ipage));}
        if small(ui,p,l,l.rect(970.,810.,90.,28.),"installed-next","›",ipage+1<ipages,false){ipage+=1;ctx.data_mut(|d|d.insert_temp(ikey,ipage));}
        for row in 0..10{let i=ipage*10+row;if i>=status(411){break}txt(p,l,68.+(row%2)as f32*550.,850.+(row/2)as f32*32.,15.,format!("{} · {} %",part_name(de_f_status(412,i)as u16),de_f_status(413,i)),WHITE,TextRole::Body);}
    }
    pub(super) fn garage(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,dt:f32){
        // Same screen hierarchy as v9: fixed navigation and car area, right
        // detail pane only scrolls. All numerical rows come from shared Rust.
        ui_layout::workshop_background(p,l);
        if self.session_header(ctx,ui,p,l,None){return}
        let day=status(30).max(1);
        self.session_budget(p,l,125.);
        let mut choice=None;
        if l.wide(){
            for(i,label)in TABS[..7].iter().enumerate(){
                if ui_style::session_tab(ui,p,l,l.row(ui_layout::GUTTER,99.,153.,52.,4.,i),("garage-tab",i),label,self.garage_tab==i){choice=Some(i);}
            }
            let extra=["Plus · Pilote","Préparation","Bonus","Progression"];
            let idx=match self.garage_tab{7=>0,8|11=>1,9=>2,10=>3,_=>0};
            let layer=ctx.layer_painter(LayerId::new(Order::Foreground,Id::new("garage-mobile-tabs"))).with_clip_rect(l.full());
            let menu_id=Id::new("garage-more");
            let was_open=ui_style::dropdown_is_open(ctx,menu_id);
            if let Some(i)=ui_style::dropdown(ui,&layer,l,l.rect(1175.,99.,290.,52.),menu_id,&extra,idx,true){choice=Some(7+i);}
            if was_open||ui_style::dropdown_is_open(ctx,menu_id){nav_ui::block_underlay(ctx);}
        }else{
            for(i,label)in TABS.iter().enumerate(){
                if ui_style::session_tab(ui,p,l,l.row(ui_layout::GUTTER,99.,100.,52.,3.,i),("garage-tab",i),label,self.garage_tab==i||i==8&&self.garage_tab==11){choice=Some(i);}
            }
        }
        if let Some(i)=choice{
            if self.garage_tab==3&&i!=3{self.leave_dyno();}
            if i==6{self.parts.reset(parts_ui::View::Inventory);}
            if i==1{ctx.data_mut(|d|d.remove::<((Option<usize>,u32,usize,u32,u32,u32),[u32;2])>(Id::new(VEHICLE_RANK_CACHE)));}
            self.garage_tab=i;self.details=false;self.detail_scroll=0.;
        }
        ui_style::tab_rule(p,l);
        ui_layout::workshop_divider(p,l);
        let trim=status(41).min(1)as usize;
        let palette=self.current.and_then(|i|self.saves.get(i)).map_or(profile::DEFAULT_PAINT[trim],|s|s.paint[trim]);
        // Preview is derived from transient pointer/focus only. The active
        // vehicle and its palette are never swapped until an explicit action.
        let owned=usize::from(status(40)!=0);
        let ranks=if self.garage_tab==1&&status(400)==1{vehicle_ranks(ctx,self.current.and_then(|i|self.saves.get(i)),self.current)}else{[0;2]};
        let preview=if self.garage_tab==1{
            let focused=nav_ui::focused_rect(ctx);
            (0..=owned).find(|&i|if let Some(f)=focused{vehicle_choice(l,i).contains(f.center())}else{ui.rect_contains_pointer(vehicle_choice(l,i))}).unwrap_or(trim)
        }else{trim};
        let preview_palette=self.current.and_then(|i|self.saves.get(i)).map_or(profile::DEFAULT_PAINT[preview],|s|s.paint[preview]);
        self.art.set_paint(ctx,if self.garage_tab==2{self.paint.preview(trim,palette)}else{palette});
        let platform_color=self.current.and_then(|i|self.saves.get(i)).and_then(|s|s.platform_paint.get(&status(401))).copied();
        self.art.set_platform_paint(ctx,status(400),platform_color);
        if self.garage_tab==3{self.dyno_screen(ctx,ui,p,l,dt);return}
        if self.garage_tab==12{self.platform_panel(ctx,frame,ui,p,l);return}
        if status(400)>1{
            let platform_tab=self.garage_tab;
            match platform_tab{
                0=>self.platform_overview(frame,ui,p,l),
                1=>self.platform_panel(ctx,frame,ui,p,l),
                2=>self.platform_paint(ctx,frame,ui,p,l),
                4=>self.platform_diagnostic(ui,p,l),
                5=>self.platform_maintenance(ctx,frame,ui,p,l),
                6=>self.platform_parts(ctx,frame,ui,p,l),
                8|11=>self.platform_preparation(ctx,frame,ui,p,l),
                _=>{}
            }
            if matches!(platform_tab,0..=6|8|11){return}
        }
        if self.garage_tab==6{self.parts_screen(ctx,frame,ui,p,l);return}
        if self.garage_tab==7{self.driver_screen(p,l);return}
        if self.garage_tab==8{self.preparation_screen(ctx,frame,ui,p,l);return}
        if self.garage_tab==9{self.card_collection(p,l);return}
        if self.garage_tab==11{self.ecu_screen(ctx,frame,ui,p,l);return}
        if self.garage_tab==10{self.progression_screen(frame,ui,p,l);return}
        if self.garage_tab==0{
            p.rect_filled(l.rect(44.,176.,1176.,880.),0.,Color32::from_rgb(22,38,49));
            p.rect_filled(l.rect(1258.,176.,620.,880.),0.,Color32::from_rgb(20,34,45));
        }
        let free=status(73)!=0;let kit_usable=free||(status(0)==2&&status(1)==0&&status(23)==0);
        let head=match self.garage_tab{0=>"Civic EK",1=>"Collection",2=>"Peinture",4=>"Diagnostic",5=>"Entretien",_=>"Civic EK"};
        txt(p,l,68.,207.,12.16,format!("GARAGE / {}",match self.garage_tab{0=>"VÉHICULE ACTIF",1=>"VÉHICULES",2=>"PEINTURE",4=>"DIAGNOSTIC",5=>"ENTRETIEN",_=>"APERÇU"}),GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,229.),head,83.,ui_type::Role::Display,-0.075,WHITE);
        if self.garage_tab<=2{
            let shown_rank=if self.garage_tab==1{ranks[preview]}else{status(35)};
            label(p,l,68.,340.,&format!("Civic EK {} · Rang {}{}",if preview==0{"d’origine"}else{"bricolée"},rank(shown_rank),if preview!=trim{" · Aperçu"}else{""}));
            if self.garage_tab==0{label(p,l,68.,365.,&format!("Arbre {} #{} · {} / {} étapes · {} rép.",rank(status(44)),status(135),status(5),status(48),status(17)));}
            let car=l.art_rect(141.,if self.garage_tab==0{410.}else{505.},987.,987.*357./963.);
            studio_floor(p,l,&self.art,car);
            if self.garage_tab==1{self.art.preview_vehicle(ctx,p,car,preview_palette,preview==1,WHITE);}else{self.art.vehicle(p,car,trim==1,0.,0.,WHITE);}
        }
        if self.garage_tab==0{
            // The vehicle condition is permanently visible beside its car,
            // not painted over the technical specification table.
            ui_layout::divider(p,l,68.,1200.,800.,Color32::from_rgb(59,79,92));
            txt(p,l,68.,812.,18.,"ÉTAT DU VÉHICULE",GREEN,TextRole::Kicker);
            p.text(l.pos(1200.,822.),Align2::RIGHT_CENTER,"— : non mesuré",l.font(15.,TextRole::Body),DIM);
            for(i,k)in [0u32,2,3,6].into_iter().enumerate(){
                let known=if k==6{status(117)!=0}else{de_f_status(74,k)!=0};
                let v=if k==6{de_f_status(106,1)}else{de_f_status(20,k)};
                let x=68.+(i%2)as f32*580.;let y=852.+(i/2)as f32*37.;
                txt(p,l,x,y-8.,20.,if k==6{"Freins"}else{PARTS[k as usize]},DIM,TextRole::Strong);
                condition_meter(p,l,x+208.,x+505.,y+5.,205.,known.then_some(v));
            }
            txt(p,l,68.,931.,19.,symptom(),DIM,TextRole::Body);
            p.line_segment([l.pos(68.,982.),l.pos(1200.,982.)],Stroke::new(l.scale,Color32::from_rgb(59,79,92)));
            let message=format!("Contrat · +{} · {}/{} j",cash(status(32)),status(31),day);let job=ButtonContent::new(&message).icon(Icon::Wrench).density(ControlDensity::Standard);let job_size=job.measure(p,l,ButtonRole::Primary);
            let wait=ButtonContent::new("Attendre une journée").icon(Icon::Clock).density(ControlDensity::Standard);let wait_size=wait.measure(p,l,ButtonRole::Secondary);
            let (job_w,wait_w,h)=if l.wide(){(550.,570.,58.)}else{(job_size.x,wait_size.x,ControlDensity::Standard.height())};
            if ui_style::content_button(ui,p,l,l.rect(68.,998.,job_w,h),"job",job,ControlSpec::new(ButtonRole::Primary).enabled(free&&status(70)!=0)){self.run_action(frame,20,0);}
            if ui_style::content_button(ui,p,l,l.rect(68.+job_w+10.,998.,wait_w,h),"wait",wait,ControlSpec::new(ButtonRole::Secondary).enabled(free)){self.run_action(frame,11,0);}
            if !l.wide(){p.text(l.pos(1200.,1019.),Align2::RIGHT_CENTER,if status(70)!=0{"Contrat disponible"}else if status(432)!=0{"Nouveau contrat demain"}else{"Nouveau contrat après une passe"},l.font(12.48,TextRole::Body),DIM);}
        }else if self.garage_tab==2{ui_layout::divider(p,l,68.,1200.,982.,Color32::from_rgb(59,79,92));txt(p,l,68.,1019.,12.48,"La peinture ne change pas les performances.",DIM,TextRole::Body);}
        let right=p.with_clip_rect(ui_layout::garage_right().screen(l));
        match self.garage_tab{
            0=>{
                txt(&right,l,1270.,197.,12.16,"APERÇU",GREEN,TextRole::Kicker);ui_type::subhead(&right,l,l.pos(1270.,220.),"Fiche technique",48.,WHITE);
                let summary=[("Rang",rank(status(35)).into()),("Couple",fmt(stat(1),0,"% réf.")),("Potentiel moteur",{let(u,label)=self.units.torque();display_prefs::value_unit64(stat(28)as f64*u,0,label)}),("Capacité boîte",{let(u,label)=self.units.torque();display_prefs::value_unit64(stat(36)as f64*u,0,label)}),("Capacité diff.",{let(u,label)=self.units.torque();display_prefs::value_unit64(stat(37)as f64*u,0,label)}),("Capacité embr.",{let(u,label)=self.units.torque();display_prefs::value_unit64(stat(29)as f64*u,0,label)}),("Régime max.",format!("{} tr/min",ui_type::grouped_integer(status(58)))),("Patinage (indice)",fmt(stat(3),0,"/100")),("Inertie roue",fmt(stat(42),2,"kg·m²")),("Pneus AV G/D",format!("{:.0} / {:.0} °C",stat(40),stat(41))),("Pneus AR G/D",format!("{:.0} / {:.0} °C",stat(43),stat(44))),("Température des freins",match status(130){2=>"Très chauds",1=>"Chauds",_=>"Refroidis"}.into()),("Freins froids",if status(117)!=0{fmt(stat(5),2,"m/s²")}else{display_prefs::UNMEASURED.into()})];
                // Summary and full technical detail share the same pane; the
                // active vehicle and diagnostic actions stay fixed.
                let mobile=l.wide();
                let toggle_y=if mobile{282.}else{870.};
                if mobile {
                    let choice=if self.details{1}else{0};
                    for(i,title)in ["Fiche technique","État détaillé"].into_iter().enumerate(){
                        if small(ui,&right,l,l.rect(1270.+i as f32*282.,toggle_y,276.,52.),("garage-overview-tab",i),title,true,choice==i){self.details=i==1;self.detail_scroll=0.;}
                    }
                }else{
                    let title=if self.details{"Retour à la fiche technique"}else{"Statistiques détaillées"};
                    if small(ui,&right,l,l.rect(1270.,toggle_y,556.,45.),"details",title,true,false){self.details=!self.details;self.detail_scroll=0.;}
                }
                let rows_top=if mobile{355.}else{292.};
                let rows_bottom=if mobile{865.}else{855.};
                if !self.details{
                    txt(&right,l,1275.,rows_top,15.,"MOTEUR & TRANSMISSION",GREEN,TextRole::Kicker);
                    for(i,(name,value))in summary.iter().take(7).enumerate(){
                        ui_style::stat_row(&right,l,1275.,1828.,rows_top+34.+i as f32*39.,name,value,19.,WHITE);
                    }
                    if !mobile{
                        let y=rows_top+305.;
                        txt(&right,l,1275.,y,15.,"ROUES & FREINAGE",GREEN,TextRole::Kicker);
                        for(i,(name,value))in summary.iter().skip(7).enumerate(){ui_style::stat_row(&right,l,1275.,1828.,y+30.+i as f32*33.,name,value,18.,if value==display_prefs::UNMEASURED{DIM}else{WHITE});}
                    }else{
                        txt(&right,l,1275.,rows_top+325.,18.,"Les mesures secondaires restent dans État détaillé.",DIM,TextRole::Body);
                    }
                }
                if self.details{
                    let bounds=l.rect(1265.,rows_top,586.,rows_bottom-rows_top);
                    let clip=right.with_clip_rect(bounds);
                    ui_layout::scrollbar(ctx,ui,&right,l,bounds,&mut self.detail_scroll,22.*40.+16.,true,Id::new("garage-details-scroll"));
                    let rows=[("Couple",fmt(stat(1),0,"% réf.")),("Potentiel moteur",{let(u,label)=self.units.torque();display_prefs::value_unit64(stat(28)as f64*u,0,label)}),("Capacité boîte",{let(u,label)=self.units.torque();display_prefs::value_unit64(stat(36)as f64*u,0,label)}),("Capacité diff.",{let(u,label)=self.units.torque();display_prefs::value_unit64(stat(37)as f64*u,0,label)}),("Capacité embr.",{let(u,label)=self.units.torque();display_prefs::value_unit64(stat(29)as f64*u,0,label)}),("Régime max.",fmt(stat(2),0,"tr/min")),("Rapports",fmt(stat(15),0,"% réf.")),("Inertie moteur",fmt(stat(35),3,"kg·m²")),("Patinage (indice)",fmt(stat(3),0,"/100")),("Inertie roue",fmt(stat(42),2,"kg·m²")),("Pneus AV G/D",format!("{:.0} / {:.0} °C",stat(40),stat(41))),("Pneus AR G/D",format!("{:.0} / {:.0} °C",stat(43),stat(44))),("Freins froids (nom.)",fmt(stat(5),2,"m/s²")),("Freins chauds (nom.)",fmt(stat(5)*(1.-stat(7)*((0.8_f32-0.32)/0.67).clamp(0.,1.)),2,"m/s²")),("Refroidissement",fmt(stat(8)*100.,0,"% réf.")),("Usure pneus",fmt(stat(9),0,"pts")),("Usure embrayage",fmt(stat(10),0,"pts")),("Usure moteur",fmt(stat(13),0,"pts")),("Usure boîte",fmt(stat(14),0,"pts")),("Pneus",if de_f_status(74,3)!=0{fmt(stat(11),0,"%")}else{display_prefs::UNMEASURED.into()}),("Embrayage",if de_f_status(74,2)!=0{fmt(stat(12),0,"%")}else{display_prefs::UNMEASURED.into()}),("Kits secours",status(69).to_string())];
                    for(i,(name,v))in rows.iter().enumerate(){ui_style::stat_row(&clip,l,1275.,1828.,rows_top+20.+i as f32*40.-self.detail_scroll,name,v,19.,if v==display_prefs::UNMEASURED{DIM}else{WHITE});}
                }
                txt(&right,l,1270.,929.,17.,format!("Eau {:.0}° · Huile {:.0}° · Admission {:.0}°",de_f_status(177,0)as f32/10.,de_f_status(177,1)as f32/10.,de_f_status(177,2)as f32/10.),DIM,TextRole::Body);
                let kit_available=status(69)>0;
                let diag_width=if kit_available{272.}else{556.};
                if small(ui,&right,l,l.rect(1270.,980.,diag_width,60.),"diag-open","Ouvrir le diagnostic",true,true){self.garage_tab=4;}
                if kit_available&&small(ui,&right,l,l.rect(1554.,980.,272.,60.),"kit","Kit de réparation complet",kit_usable&&status(125)!=0,false){self.run_action(frame,19,0);}
            }
            1=>{
                txt(&right,l,1270.,197.,12.16,"VÉHICULES DISPONIBLES",GREEN,TextRole::Kicker);ui_type::subhead(&right,l,l.pos(1270.,220.),"Sélection",48.,WHITE);
                for i in 0..=owned{let title=if i==0{"Civic EK · D’origine"}else{"Civic EK · Bricolée"};
                    let subtitle=format!("1,6 L · Traction · 5 MT · {}",if i==trim{"Voiture active"}else{"Choisir cette voiture"});
                    let content=ButtonContent::new(title).subtitle(&subtitle);
                    let r=vehicle_choice(l,i);
                    if ui_style::content_button(ui,&right,l,r,("car",i),content,ControlSpec::new(ButtonRole::Segment).skin(ButtonSkin::ChoiceRow).enabled(free&&i!=trim).selected(i==trim)){self.run_action(frame,14,i as u32);}
                    ui_style::pill(&right,l,Rect::from_center_size(r.right_center()-vec2(55.*l.scale,0.),vec2(70.,27.)*l.scale),&format!("RANG {}",rank(ranks[i])),if i==trim{GREEN}else{DIM});
                }
                if small(ui,&right,l,l.rect(1270.,520.,560.,58.),"fleet-open","Autres plateformes",true,false){self.garage_tab=12;}

            }
            2=>{
                txt(&right,l,1270.,197.,12.16,"CARROSSERIE",GREEN,TextRole::Kicker);ui_type::subhead(&right,l,l.pos(1270.,220.),"Panneaux",48.,WHITE);
                if let Some(panel)=self.paint_panel(ctx,frame,ui,&right,l,trim,palette){self.art.highlight_panel(ctx,p,l.art_rect(141.,505.,987.,987.*357./963.),panel);}
            }
            4=>{
                txt(p,l,68.,336.,15.2,"Choisis un contrôle. Les causes restent inconnues avant le diagnostic.",DIM,TextRole::Body);
                let titles=["Inspection des pneus","Contrôle de la réponse moteur","Contrôle de transmission du couple","Inspection des freins"];
                let methods=["Vérifier la bande de roulement.","Comparer la réponse à la référence d’atelier.","Isoler la perte de transmission lors d’un essai statique.","Contrôler l’état des surfaces de freinage."];
                let results=[["Aucun écart notable sur la bande de roulement.","Usure de la bande de roulement observée."],["Réponse moteur dans la plage attendue.","Réponse sous la référence; cause non identifiée."],["Aucune perte anormale mesurée.","Perte mesurée au niveau de l’embrayage."]];
                let known=status(117)!=0;let health=de_f_status(106,1);
                for(i,title)in titles.iter().enumerate(){let y=380.+i as f32*88.;
                    self.parts.category_art(ctx,p,l.rect(78.,y+8.,parts_ui::CATEGORY_SLOT,parts_ui::CATEGORY_SLOT),[3,0,2,6][i],DIM);
                    txt(p,l,138.,y,15.2,*title,WHITE,TextRole::Strong);label(p,l,138.,y+23.,methods[i]);
                    let outcome=if i<3{de_f_status(72,i as u32)}else{u32::from(known)};
                    if i==3{label(p,l,138.,y+44.,match status(130){2=>"Freins très chauds. Laisser refroidir.",1=>"Freins encore chauds.",_=>"Freins refroidis."});}
                    else if outcome>0{txt(p,l,138.,y+44.,15.2,results[i][(outcome-1).min(1) as usize],if outcome==2{CONDITION_WARN}else{GREEN},TextRole::Body);}
                    let confirmed=(i==2&&outcome==2)||(i==3&&known&&health<100);
                    let (tag,col)=if confirmed{("Confirmé",CONDITION_FAULT)}else if outcome==2{("Écart mesuré",CONDITION_WARN)}else if outcome>0{("Mesuré",GREEN)}else{("Non mesuré",DIM)};
                    diagnostic_pill(p,l,l.rect(858.,y+13.,126.,28.),tag,col);
                    if outcome==0{
                        let title=format!("Contrôler · {}",display_prefs::day_text(if i==3{status(124)}else{de_f_status(75,i as u32)},day));
                        let c=ButtonContent::new(&title).icon(Icon::Clock).density(ControlDensity::Compact);
                        if ui_style::content_button(ui,p,l,l.rect(1000.,y+8.,189.,ControlDensity::Compact.height()),("diagnostic-test",i),c,ControlSpec::new(ButtonRole::Secondary).enabled(free)){self.run_action(frame,if i==3{31}else{21},if i==3{0}else{i as u32});}
                    }else if i==3{condition_meter(p,l,1010.,1189.,y+27.,85.,Some(health));}
                    p.line_segment([l.pos(68.,y+77.),l.pos(1200.,y+77.)],Stroke::new(l.scale,Color32::from_rgb(49,67,80)));
                }
                for (j,title) in ["Débit de pompe","Contrôle des injecteurs"].iter().enumerate(){
                    let family=3+j as u32;let y=732.+j as f32*88.;
                    self.parts.category_art(ctx,p,l.rect(78.,y+8.,parts_ui::CATEGORY_SLOT,parts_ui::CATEGORY_SLOT),10,DIM);
                    txt(p,l,138.,y,15.2,*title,WHITE,TextRole::Strong);
                    label(p,l,138.,y+23.,if j==0{"Mesurer la capacité d’alimentation."}else{"Tester le débit du jeu d’injecteurs."});
                    let measured=de_f_status(174,family)!=0;
                    diagnostic_pill(p,l,l.rect(858.,y+13.,126.,28.),if measured{"Mesuré"}else{"Non mesuré"},if measured{GREEN}else{DIM});
                    if !measured{if small(ui,p,l,l.rect(1000.,y+8.,189.,36.),("fuel-test",family),"Contrôler",free,false){self.run_action(frame,31,family-1);}}
                    else{condition_meter(p,l,1010.,1189.,y+27.,85.,Some(de_f_status(106,family)));}
                    p.line_segment([l.pos(68.,y+77.),l.pos(1200.,y+77.)],Stroke::new(l.scale,Color32::from_rgb(49,67,80)));
                }
                self.parts.category_art(ctx,p,l.rect(78.,916.,parts_ui::CATEGORY_SLOT,parts_ui::CATEGORY_SLOT),11,DIM);
                txt(p,l,138.,908.,15.2,"Refroidissement",WHITE,TextRole::Strong);
                label(p,l,138.,934.,&format!("Eau {:.0}° · Huile {:.0}° · Admission {:.0}°",de_f_status(177,0)as f32/10.,de_f_status(177,1)as f32/10.,de_f_status(177,2)as f32/10.));
                if small(ui,p,l,l.rect(1000.,916.,189.,36.),"cooling-diagnostic","Contrôles",true,false){self.parts.open_category(11);self.garage_tab=6;}
                txt(&right,l,1270.,197.,12.16,"ÉTAT DU VÉHICULE",GREEN,TextRole::Kicker);ui_type::subhead(&right,l,l.pos(1270.,220.),"Constat",48.,WHITE);
                label(&right,l,1270.,305.,symptom());
                let confirmed=de_f_status(72,2)==2;let brake_issue=known&&health<100;
                let fuel_issue=(3..=4).any(|i|de_f_status(174,i)!=0&&de_f_status(106,i)<100);
                let incomplete=de_f_status(72,0)==2||de_f_status(72,1)==2;
                let tested=known||(0..3).any(|i|de_f_status(72,i)>0);
                ui_layout::divider(&right,l,1270.,1850.,345.,Color32::from_rgb(55,73,84));txt(&right,l,1270.,360.,15.2,"Conclusion",WHITE,TextRole::Strong);
                let conclusion=if confirmed{"Embrayage en cause. Autres défauts non exclus."}else if brake_issue{"Usure des freins constatée."}else if fuel_issue{"Usure d’alimentation constatée."}else if incomplete{"Écart observé. Aucune pièce confirmée."}else if tested{"Aucune pièce à remplacer confirmée."}else{"Aucune cause confirmée. Choisis un contrôle."};
                label(&right,l,1270.,388.,conclusion);
                if (confirmed||brake_issue||fuel_issue)&&small(ui,&right,l,l.rect(1270.,460.,280.,42.),"diag-maint","Ouvrir l’entretien",true,true){self.garage_tab=5;self.details=false;}
                label(&right,l,1270.,if confirmed||brake_issue||fuel_issue{522.}else{460.},"Les contrôles ne réparent pas les pièces.");
            }
            5=>{
                txt(p,l,68.,336.,15.2,"Pièces, commandes et remplacements.",DIM,TextRole::Body);
                p.rect_filled(l.rect(68.,367.,1132.,34.),0.,Color32::from_rgb(37,54,68));for (x,name)in [(78.,"PIÈCE"),(465.,"STOCK"),(645.,"ATELIER")]{txt(p,l,x,377.,12.,name,DIM,TextRole::TableHead);}p.text(l.pos(430.,387.),Align2::RIGHT_CENTER,"ÉTAT",l.font(12.,TextRole::TableHead),DIM);
                txt(&right,l,1270.,197.,12.16,"ATELIER",GREEN,TextRole::Kicker);ui_type::subhead(&right,l,l.pos(1270.,220.),"Réglages",48.,WHITE);
                // Keep tuning and repair table visible simultaneously.
                {
                    let tuning=free&&status(1)==0&&status(23)==0;
                    let target=status(57);
                    txt(&right,l,1270.,304.,17.,"Départ",WHITE,TextRole::Strong);
                    if ui_style::toggle_sized(ui,&right,l,l.rect(1270.,354.,556.,48.),Id::new("two-step"),"Limiteur de départ (2-step)",target>0,false,tuning,ControlDensity::Large.toggle()){self.run_action(frame,17,if target>0{0}else{4000.min(status(58).saturating_sub(100))});}
                    let max=status(58).saturating_sub(100).max(1500);let current=if target==0{4000.min(max)}else{target};
                    label(&right,l,1270.,427.,&format!("Régime cible : {} tr/min",ui_type::grouped_integer(current)));
                    let rr=l.rect(1270.,466.,556.,28.);let span=(max-1500).max(1)as f32;
                    let fraction=(current.saturating_sub(1500)as f32/span).clamp(0.,1.);
                    if let Some(v)=ui_style::slider(ui,&right,l,rr,Id::new("two-step-slider"),fraction,tuning&&target>0,100./span,true){
                        let rpm=(1500.+v*span).round()as u32;let rpm=((rpm+50)/100*100).clamp(1500,max);
                        if rpm!=target{self.run_action(frame,17,rpm);}
                    }
                    label(&right,l,1270.,518.,"Tient le régime en N. Se coupe en 1re.");
                    ui_layout::divider(&right,l,1270.,1830.,566.,Color32::from_rgb(55,73,85));
                    txt(&right,l,1270.,590.,17.,"Échappement",WHITE,TextRole::Strong);
                    label(&right,l,1270.,697.,"Modifie le son, pas les performances.");
                    if let Some(i)=ui_style::dropdown(ui,&right,l,l.rect(1270.,640.,260.,36.),Id::new("exhaust-dropdown"),&["A · Type origine","B · Moins étouffé"],status(15)as usize,tuning&&status(250)==0){self.run_action(frame,4,i as u32);}

                }
                let boosted=status(172)>0;let mut footer=if boosted{862.}else{800.};
                // Same core operations, with stock and delivery information kept
                // in their own column. The player never sees hidden condition.
                for(i,name)in PARTS.iter().copied().chain(boosted.then_some("Boost")).enumerate(){let y=403.+i as f32*62.;let k=i as u32;let rolling=i==3||i>=5;let cat=if i==6{8}else if i==5{6}else{k};let family=if i==6{2}else{u32::from(i==5)};
                    let known=if i==6{status(168)!=0}else if i==5{status(117)!=0}else{de_f_status(74,k)!=0};let health=if rolling{de_f_status(106,family)}else{de_f_status(20,k)};
                    self.parts.category_art(ctx,p,l.rect(78.,y+8.,parts_ui::CATEGORY_SLOT,parts_ui::CATEGORY_SLOT),cat,DIM);
                    txt(p,l,134.,y+15.,15.2,name,WHITE,TextRole::Strong);condition_meter(p,l,242.,430.,y+24.,78.,known.then_some(health));
                    let (count,due)=parts_ui::maintenance_stock(cat);label(p,l,465.,y+7.,&format!("{count}"));
                    if let Some(d)=due{ui_style::icon(p,l.rect(465.,y+30.,16.,16.),Icon::Clock,DIM);label(p,l,487.,y+30.,&display_prefs::day_text(d,day));}
                    if rolling{
                        let kind=de_f_status(105,family);
                        for (j,op,arg,cost,name)in [(0,28,kind,de_f_status(111,kind),"Commander"),(1,28,kind+256,de_f_status(112,kind),"Express")]{if small(ui,p,l,l.rect(645.+j as f32*138.,y+10.,130.,38.),("rolling-order",i,j),&format!("{name} · {}",cash(cost)),free&&status(18)>=cost,false){self.run_action(frame,op,arg);}}
                        if i>=5&&!known&&small(ui,p,l,l.rect(921.,y+10.,130.,38.),("maintenance-check",i),"Contrôler",free,false){self.run_action(frame,31,u32::from(i==6));}
                        if small(ui,p,l,l.rect(1059.,y+10.,130.,38.),("stock-open",cat),"Inventaire",true,false){self.parts.open_category(cat);self.garage_tab=6;}
                    }else{
                        for(j,(op,arg,cost,title))in [(6,k,de_f_status(22,k),"Commander"),(6,k+256,de_f_status(28,k),"Express"),(7,k,0,"Installer")].into_iter().enumerate(){
                            let text=if j==2{if i==2{"Inventaire".into()}else{title.into()}}else{format!("{title} · {}",cash(cost))};
                            let enabled=if j==2&&i==2{true}else{free&&(if j==2{de_f_status(21,k)>0}else{status(18)>=cost})};
                            if small(ui,p,l,l.rect(if j==2{1059.}else{645.+j as f32*138.},y+10.,130.,38.),("maint",i,j),&text,enabled,false){if i==2&&j==2{self.parts.open_category(2);self.garage_tab=6;}else{self.run_action(frame,op,arg);}}
                        }
                    }
                    p.line_segment([l.pos(68.,y+58.),l.pos(1200.,y+58.)],Stroke::new(l.scale,Color32::from_rgb(49,67,80)));
                }
                if status(131)<100{label(p,l,70.,footer+4.,&format!("Châssis · {} %",status(131)));if small(ui,p,l,l.rect(645.,footer,310.,42.),"chassis",&format!("Réparer · {}",cash(status(132))),free&&status(18)>=status(132),false){self.run_action(frame,32,0);}footer+=50.;}
                if status(43)>0&&status(1)==0&&de_f_status(21,4)>0&&small(ui,p,l,l.rect(645.,footer,310.,42.),"maint-pit-fluid","Aux puits · Fluides",true,false){self.run_action(frame,15,4);}
                if small(ui,&right,l,l.rect(1270.,735.,280.,38.),"fuel-maint","Alimentation carburant",true,false){self.parts.open_category(10);self.garage_tab=6;}
                if small(ui,&right,l,l.rect(1560.,735.,267.,38.),"cooling-maint","Refroidissement",true,false){self.parts.open_category(11);self.garage_tab=6;}
                if small(ui,&right,l,l.rect(1270.,681.,280.,38.),"gear-maint","Boîte de vitesses",true,false){self.parts.open_category(1);self.garage_tab=6;}
                if small(ui,&right,l,l.rect(1560.,681.,267.,38.),"diff-maint","Différentiel",true,false){self.parts.open_category(12);self.garage_tab=6;}
                if status(69)>0&&status(125)!=0{
                    ui_layout::divider(&right,l,1270.,1830.,785.,Color32::from_rgb(55,73,85));
                    txt(&right,l,1270.,807.,17.,"Récupération",WHITE,TextRole::Strong);
                    let text=format!("Kit complet · {}",status(69));
                    let content=ButtonContent::new(&text).icon(Icon::Wrench).density(ControlDensity::Compact);
                    let width=content.measure(&right,l,ButtonRole::Secondary).x;
                    if ui_style::content_button(ui,&right,l,l.rect(1270.,853.,width,38.),"kit-maint",content,ControlSpec::new(ButtonRole::Secondary).enabled(kit_usable)){self.run_action(frame,19,0);}
                }

            }
            _=>{}
        }
        txt(p,l,68.,1050.,18.,&self.message,DIM,TextRole::Body);
        if self.garage_tab==2{self.paint_modal(ctx,frame,ui,p,l);}
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn workshop_condition_palette_preserves_unknown_state(){
        assert_eq!(condition_color(None),DIM);
        assert_eq!(condition_color(Some(100)),GREEN);
        assert_eq!(condition_color(Some(0)),CONDITION_FAULT);
        assert_eq!(condition_color(Some(49)),CONDITION_FAULT);
        assert_eq!(condition_color(Some(50)),GREEN);
        assert_eq!(display_prefs::condition_percent(None),display_prefs::UNMEASURED);
    }
    #[test]
    fn vehicle_rank_preview_preserves_save_and_matches_activation(){
        let mut save:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).unwrap();
        save.events.truncate(18);assert!(save.restore());assert_ne!(status(40),0);
        let initial=save.clone();let active=status(41);let other=1-active;
        let before=(status(18),status(19),status(35),status(41),status(84),de_f_status(104,0),de_f_status(104,1));
        let preview=de_f_status(143,other);
        assert!(preview>0);
        assert_eq!(save,initial);
        assert_eq!((status(18),status(19),status(35),status(41),status(84),de_f_status(104,0),de_f_status(104,1)),before);
        assert!(save.action(14,other));assert_eq!(status(35),preview);
        assert_eq!(save.events.len(),initial.events.len()+1);
        assert_eq!(save.events.last(),Some(&profile::Event::Action(14,other)));
    }
}
