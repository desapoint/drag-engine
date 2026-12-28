//! Explicit, seed-bound pre-run acquisition. Previewing never modifies a live
//! session. Only the final confirmed action is permitted to create a save.
use super::*;
use drag_engine::{economy::EconomyVersion,vehicle_platform::{starter_offers,ModelId,StarterOffer}};
#[cfg(test)]use drag_engine::vehicle_platform::STARTER_BUDGET;
use ui_style::{ButtonRole,ControlSpec,ControlDensity};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Origin { Create, Retry {slot:usize, previous:Scene} }
impl Default for Origin { fn default()->Self{Self::Create} }
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
enum Tab { #[default] Overview, Specs, Compare }
#[derive(Default)]
pub(super) struct Selection{
    seed:Option<u32>, economy:EconomyVersion, pub origin:Origin, chosen:Option<ModelId>, comparison:Option<ModelId>,tab:Tab,pub confirm:bool,
}
impl Selection {
    pub fn enter(&mut self,seed:u32,origin:Origin){self.enter_with_economy(seed,origin,EconomyVersion::LegacyCredits)}
    pub fn enter_with_economy(&mut self,seed:u32,origin:Origin,economy:EconomyVersion){
        if self.seed!=Some(seed)||self.origin!=origin||self.economy!=economy{*self=Self{seed:Some(seed),origin,economy,..Self::default()};}
        self.confirm=false;
    }
    #[cfg(test)]pub fn valid_offer(seed:u32,id:ModelId)->Option<StarterOffer>{Self::offer(seed,id,EconomyVersion::LegacyCredits)}
    fn offer(seed:u32,id:ModelId,version:EconomyVersion)->Option<StarterOffer>{
        starter_offers(seed).into_iter().find(|o|o.model==id&&version.starter_remaining(*o).is_some())
    }
    fn choose(&mut self,id:ModelId)->bool{
        if !self.seed.is_some_and(|seed|Self::offer(seed,id,self.economy).is_some()){return false}
        if self.tab==Tab::Compare&&self.chosen.is_some(){
            if self.chosen!=Some(id){self.comparison=Some(id);}
        }else{self.chosen=Some(id);self.comparison=None;}
        self.confirm=false;true
    }
    pub fn confirmed(&self)->Option<(u32,StarterOffer)>{
        if !self.confirm{return None}
        let seed=self.seed?;Some((seed,Self::offer(seed,self.chosen?,self.economy)?))
    }
    pub fn seed(&self)->Option<u32>{self.seed}
    pub fn clear(&mut self){*self=Self::default();}
    pub fn fixture(&mut self,name:&str){
        self.enter(450,Origin::Create);self.choose(ModelId::FocusTitanium16);
        if name=="starter-compare"{self.tab=Tab::Compare;self.choose(ModelId::CorollaSeUpgrade);}
        if name=="starter-fiche"{self.tab=Tab::Specs;}
        self.confirm=name=="starter-confirm";
    }
}
fn pct(v:f32)->u32{(v*100.).round()as u32}
fn et(model:ModelId,key:u32)->String{
    let t=de_f_starter_preview(model as u32,key);
    if t==0{"—".into()}else{format!("{:.2} s",t as f32/1000.)}
}
fn model_rank(id:ModelId)->&'static str{garage_ui::rank(de_f_starter_preview(id as u32,0))}
fn button(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,label:&str,role:ButtonRole,enabled:bool,selected:bool)->bool{
    let spec=ControlSpec::new(role).density(ControlDensity::Standard).enabled(enabled).selected(selected);
    let Some(c)=ui_style::control(ui,p,r,Id::new(id),spec) else{return false};
    let fg=ui_style::button_frame(p,l,r,spec,c.state);
    ui_style::control_text(p,l,r,label,if role==ButtonRole::Primary{25.}else{22.},TextRole::Strong,fg);
    c.clicked()
}
fn meter(p:&Painter,l:Layout,x:f32,y:f32,w:f32,label:&str,v:f32){
    let pc=pct(v);let col=if pc>=90{GREEN}else{Color32::from_rgb(224,193,138)};
    txt(p,l,x,y,20.,label,DIM,TextRole::Body);
    p.text(l.pos(x+w,y+10.),Align2::RIGHT_CENTER,format!("{pc} %"),l.font(20.,TextRole::Strong),col);
    let r=l.rect(x,y+34.,w,10.);p.rect_filled(r,2.*l.scale,DARK);
    p.rect_filled(Rect::from_min_size(r.min,vec2(r.width()*v.clamp(0.,1.),r.height())),2.*l.scale,col);
}
fn trim_name(id:ModelId)->String{
    let m=id.model();let name=m.name.split(" · ").next().unwrap_or(m.name);
    match id{
        ModelId::FocusTitanium16=>format!("Ford {name}"),
        ModelId::ImprezaBase24=>format!("Subaru {name}"),
        ModelId::CruzeL16|ModelId::CruzeLs16=>format!("Chevrolet {name}"),
        ModelId::CorollaSeUpgrade|ModelId::CamryLe17=>format!("Toyota {name}"),
        ModelId::LancerEsMt17=>format!("Mitsubishi {name}"),
        ModelId::ForteEx=>format!("Kia {name}"),
        ModelId::SentraSv=>format!("Nissan {name}"),
        _=>name.to_string(),
    }
}
fn driveline(id:ModelId)->&'static str{
    use drag_engine::driveline::DriveLayout::*;
    match id.model().drive{Front=>"Traction",Rear=>"Propulsion",AllWheel=>"Intégrale"}
}
fn coupling(o:StarterOffer)->String{
    match o.used_part{
        157=>format!("Convertisseur Street · {} %",pct(o.part_health)),
        164=>format!("Double embrayage Street · {} %",pct(o.part_health)),
        181=>"Allègement installé".into(),
        _=>match o.model.model().gearbox{
            drag_engine::driveline::GearboxFamily::Manual|drag_engine::driveline::GearboxFamily::Sequential=>format!("Embrayage d'origine · {} %",pct(o.clutch_health)),
            _=>"Pièces d'origine".into(),
        },
    }
}
fn specs(p:&Painter,l:Layout,o:StarterOffer,x:f32,y:f32,w:f32,row:f32){
    let m=o.model.model();let identity=o.model.identity();
    txt(p,l,x,y,18.,"FICHE TECHNIQUE",GREEN,TextRole::Kicker);
    for (xx,t) in [(x+w*0.66,"Origine / sain"),(x+w,"Actuel")]{p.text(l.pos(xx,y+38.),Align2::RIGHT_CENTER,t,l.font(18.,TextRole::Strong),DIM);}
    let display=|v:f32,unit:&str|format!("{v:.0} {unit}");
    let a=identity.map(|i|display(i.engine.rated_hp,"HP")).unwrap_or("—".into());
    let b=identity.map(|i|display(i.engine.peak_nm,"Nm")).unwrap_or("—".into());
    let rows=[("Puissance",a,"—".into()),("Couple",b,"—".into()),("Masse à vide",display(m.curb_kg,"kg"),"—".into()),("¼ mile estimé",et(o.model,1),et(o.model,2))];
    for (i,(name,a,b)) in rows.iter().enumerate(){let yy=y+65.+i as f32*row;txt(p,l,x,yy,18.,*name,DIM,TextRole::Body);
        p.text(l.pos(x+w*0.66,yy+9.),Align2::RIGHT_CENTER,a,l.font(20.,TextRole::Strong),WHITE);
        p.text(l.pos(x+w,yy+9.),Align2::RIGHT_CENTER,b,l.font(20.,TextRole::Strong),WHITE);
        p.line_segment([l.pos(x,yy+29.),l.pos(x+w,yy+29.)],Stroke::new(l.scale,Color32::from_rgb(55,73,86)));
    }
}
impl Runtime {
    pub(super) fn open_starter(&mut self,seed:u32,origin:Origin){
        let migration=self.migration_from;
        let economy=match origin{
            Origin::Create=>profile::NEW_ECONOMY,
            Origin::Retry{slot,..}=>self.saves.get(slot).and_then(Save::economy).unwrap_or(profile::NEW_ECONOMY),
        };
        self.starter.enter_with_economy(seed,origin,economy);
        self.change(Scene::Starter);
        self.migration_from=migration;
    }
    pub(super) fn starter_back(&mut self){
        if self.starter.confirm{self.starter.confirm=false;return}
        let migration=self.migration_from;let origin=self.starter.origin;
        match origin{
            Origin::Create=>{let form=(self.name.clone(),self.seed.clone(),self.difficulty,self.assists,self.meta);
                self.change(Scene::Create);
                (self.name,self.seed,self.difficulty,self.assists,self.meta)=form;
                self.migration_from=migration;},
            Origin::Retry{previous,..}=>self.change(previous),
        }
    }
    pub(super) fn starter_purchase(&mut self,frame:&mut eframe::Frame){
        if self.fixture{return}
        let Some((seed,offer))=self.starter.confirmed()else{return};
        if !self.journal.writable(){self.message="Sauvegardes inaccessibles.".into();self.starter.confirm=false;return}
        self.starter.confirm=false;
        self.starter_model=offer.model as u32;
        match self.starter.origin{
            Origin::Create=>{if self.seed.parse::<u32>().ok()!=Some(seed){self.message="Seed modifiée.".into();return}self.create(frame);},
            Origin::Retry{slot,..}=>{
                if self.current!=Some(slot)||de_f_status(1,0)!=0||self.fixture{return}
                let Some(old)=self.saves.get(slot).cloned()else{return};
                let mut next=old.next_run(seed);if !next.select_new_starter(offer.model as u32){self.message="Offre indisponible.".into();return}
                if !next.restore_new_run(){let _=old.restore();self.message="Impossible de recommencer.".into();return}
                self.saves[slot]=next;
                if !self.store(frame){self.saves[slot]=old;let _=self.saves[slot].restore();self.message="Nouvelle tentative non enregistrée.".into();return}
                self.sound.vehicle(de_f_status(400,0),de_f_status(15,0));self.sound.silence();self.route=None;self.parts.reset(parts_ui::View::Inventory);self.garage_tab=0;self.starter.clear();self.change(Scene::Garage);
            }
        }
    }
    pub(super) fn starter_scene(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        let Some(seed)=self.starter.seed()else{self.starter_back();return};
        let version=self.starter.economy;
        let price_of=|o:StarterOffer|version.format(version.starter_price(o));
        let reserve_of=|o:StarterOffer|version.format(version.starter_remaining(o).unwrap_or(0));
        let wide=l.wide();p.rect_filled(p.clip_rect(),0.,Color32::from_rgb(19,31,43));p.rect_filled(l.rect(0.,0.,1920.,98.),0.,Color32::from_rgb(16,26,36));
        if Self::back_at(ui,p,l,l.rect(40.,26.,60.,50.),true){self.starter_back();return}
        txt(p,l,125.,21.,12.,"QUART DE MILLE / SOLO",GREEN,TextRole::Kicker);
        let pos=l.pos(125.,43.);let width=ui_type::title(p,l,pos,"DRAG",39.,WHITE).x;ui_type::title(p,l,pos+vec2(width+4.*l.scale,0.),"ENGINE",39.,GREEN);
        p.text(l.pos(1870.,38.),Align2::RIGHT_CENTER,"NOUVELLE RUN / 2 SUR 2",l.font(22.,TextRole::Strong),DIM);
        p.text(l.pos(1870.,69.),Align2::RIGHT_CENTER,format!("SEED {seed}"),l.font(18.,TextRole::Mono),GREEN);
        let (left,rail,right,top,step,height)=if wide{(38.,607.,690.,205.,121.,115.)}else{(68.,630.,750.,273.,104.,91.)};
        txt(p,l,left,if wide{137.}else{125.},if wide{41.}else{51.},if wide{"VOITURE DE DÉPART"}else{"CHOISIR UNE VOITURE"},WHITE,TextRole::Display);
        if !wide{txt(p,l,left,193.,21.,"6 offres pour cette seed · une voiture à acheter",DIM,TextRole::Body);txt(p,l,left,238.,18.,"OFFRES DISPONIBLES",GREEN,TextRole::Kicker);}
        else{p.text(l.pos(left+rail,166.),Align2::RIGHT_CENTER,"6 offres",l.font(18.,TextRole::Strong),DIM);}
        p.line_segment([l.pos(right-24.,top-10.),l.pos(right-24.,933.)],Stroke::new(l.scale,Color32::from_rgb(52,69,81)));
        let offers=starter_offers(seed);
        for (i,o) in offers.iter().copied().enumerate(){
            let y=top+i as f32*step;let r=l.rect(left,y,rail,height);
            let selected=self.starter.chosen==Some(o.model);let compared=self.starter.tab==Tab::Compare&&self.starter.comparison==Some(o.model);
            let hit=nav_ui::interact(ui,r,Id::new(("starter-offer",i)),Sense::click());
            let fill=if selected{Color32::from_rgb(48,68,60)}else if hit.hovered(){Color32::from_rgb(42,60,69)}else{Color32::from_rgb(23,38,48)};
            p.rect_filled(r,3.*l.scale,fill);p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,Color32::from_rgb(65,85,100)),StrokeKind::Inside);
            p.rect_filled(l.rect(left,y,5.,height),1.*l.scale,if selected{GREEN}else if compared{Color32::from_rgb(121,166,186)}else{DIM});
            let car=l.art_rect(left+12.,y+9.,if wide{136.}else{142.},height-18.);
            self.art.starter_vehicle(p,car,o.model as u32);
            let x=left+if wide{160.}else{162.};
            let max=rail-(x-left)-if version==EconomyVersion::DollarV1{158.}else{110.};
            let name=trim_name(o.model);let mut size=if wide{23.}else{22.};
            while ui_type::galley(p,l,&name,size,TextRole::Strong,0.,WHITE).size().x>max*l.x_scale&&size>14.{size-=1.;}
            txt(p,l,x,y+12.,size,name,WHITE,TextRole::Strong);
            let subtitle=if o.model==ModelId::CivicLegacy{"1.6 I4 · BVM"}else{o.model.model().name.split(" · ").last().unwrap_or("")};
            let detail=format!("{} · {}",driveline(o.model),subtitle);let mut detail_size=18.;
            while ui_type::galley(p,l,&detail,detail_size,TextRole::Body,0.,DIM).size().x>max*l.x_scale&&detail_size>12.{detail_size-=1.;}
            txt(p,l,x,y+45.,detail_size,detail,DIM,TextRole::Body);
            let price=price_of(o);p.text(l.pos(left+rail-14.,y+25.),Align2::RIGHT_CENTER,price,l.font(24.,TextRole::Strong),if selected{GREEN}else{WHITE});
            p.text(l.pos(left+rail-14.,y+58.),Align2::RIGHT_CENTER,format!("{} · {} restent",model_rank(o.model),reserve_of(o)),l.font(16.,TextRole::Body),DIM);
            if hit.clicked(){self.starter.choose(o.model);}
        }
        let width=1850.-right;
        // No offer is silently selected to create the run. The user must
        // activate a row; focus alone never sets a purchase.
        let chosen=self.starter.chosen.and_then(|m|Selection::offer(seed,m,version));
        if let Some(o)=chosen{
            let name=trim_name(o.model).to_uppercase();let heading_y=if wide{137.}else{237.};
            txt(p,l,right,heading_y,if wide{38.}else{37.},name,WHITE,TextRole::Display);
            let m=o.model.model();let engine=o.model.identity().map(|i|format!("{:.1} L",i.displacement_cc as f32/1000.)).unwrap_or("1.6 I4".into());
            txt(p,l,right,heading_y+51.,22.,format!("{engine} · {} · {}",driveline(o.model),m.name.split(" · ").last().unwrap_or("")),DIM,TextRole::Body);
            p.rect_filled(l.rect(1735.,heading_y,115.,58.),3.*l.scale,Color32::from_rgb(48,68,60));
            p.text(l.pos(1792.,heading_y+29.),Align2::CENTER_CENTER,format!("RANG {}",model_rank(o.model)),l.font(22.,TextRole::Strong),GREEN);
            let (stage_y,stage_h)=if wide{(245.,330.)}else{(330.,298.)};
            let stage=l.rect(right,stage_y,width,stage_h);
            gradient(p,stage,Color32::from_rgb(19,31,43),DARK,true);
            let car=l.art_rect(right+35.,stage_y+5.,width-70.,stage_h-16.);
            self.art.shadow(p,Rect::from_center_size(car.center_bottom()-vec2(0.,4.*l.scale),vec2(car.width()*0.82,33.*l.scale)));
            self.art.starter_vehicle(p,car,o.model as u32);
            let details=if wide{590.}else{642.};
            if wide||self.starter.tab==Tab::Compare {
                let tabs=[(Tab::Overview,"Aperçu"),(Tab::Specs,"Fiche"),(Tab::Compare,"Comparer")];
                for (i,(t,label)) in tabs.into_iter().enumerate(){if button(ui,p,l,l.rect(right+i as f32*215.,details,205.,66.),("starter-tab",i),label,ButtonRole::Tab,true,self.starter.tab==t){self.starter.tab=t;}}
            }else{if button(ui,p,l,l.rect(1260.,884.,278.,47.),"starter-compare","Comparer les offres",ButtonRole::Secondary,true,false){self.starter.tab=Tab::Compare;}}
            let y=if wide||self.starter.tab==Tab::Compare{details+80.}else{details};
            if self.starter.tab==Tab::Compare{
                txt(p,l,right,y,19.,"Choisir une 2e offre dans la liste",GREEN,TextRole::Strong);
                if let Some(c)=self.starter.comparison.and_then(|m|Selection::offer(seed,m,version)){
                    let rows=[("Modèle",trim_name(o.model),trim_name(c.model)),("Prix / réserve",if version==EconomyVersion::LegacyCredits{format!("{} / {} cr",o.price,o.remaining_credits())}else{format!("{} / {}",price_of(o),reserve_of(o))},if version==EconomyVersion::LegacyCredits{format!("{} / {} cr",c.price,c.remaining_credits())}else{format!("{} / {}",price_of(c),reserve_of(c))}),("¼ mile estimé",et(o.model,2),et(c.model,2)),("Moteur / pneus",format!("{} % / {} %",pct(o.engine_health),pct(o.tire_health)),format!("{} % / {} %",pct(c.engine_health),pct(c.tire_health)))];
                    for (i,(name,a,b)) in rows.iter().enumerate(){let yy=y+43.+i as f32*41.;txt(p,l,right,yy,19.,*name,DIM,TextRole::Body);p.text(l.pos(right+width*0.61,yy+10.),Align2::RIGHT_CENTER,a,l.font(20.,TextRole::Strong),WHITE);p.text(l.pos(1850.,yy+10.),Align2::RIGHT_CENTER,b,l.font(20.,TextRole::Strong),WHITE);}
                }
            }else if self.starter.tab==Tab::Specs{
                specs(p,l,o,right,y,width,40.);
            }else{
                let split=if wide{right+width*0.31}else{1232.};
                if wide{txt(p,l,right,y,17.,"PERFORMANCE",GREEN,TextRole::Kicker);txt(p,l,right,y+45.,19.,o.model.identity().map(|i|format!("{:.0} HP usine",i.engine.rated_hp)).unwrap_or("Puissance —".into()),WHITE,TextRole::Strong);txt(p,l,right,y+87.,19.,format!("¼ mile : {}",et(o.model,2)),WHITE,TextRole::Strong);txt(p,l,right,y+133.,16.,coupling(o),Color32::from_rgb(224,193,138),TextRole::Strong);}
                else{specs(p,l,o,right,y,455.,42.);txt(p,l,right,902.,18.,coupling(o),Color32::from_rgb(224,193,138),TextRole::Strong);}
                p.line_segment([l.pos(split,y),l.pos(split,931.)],Stroke::new(l.scale,Color32::from_rgb(52,69,81)));
                let x=split+24.;txt(p,l,x,y,18.,"ÉTAT DES COMPOSANTS",GREEN,TextRole::Kicker);
                let vals=[("Moteur",o.engine_health),("Boîte",o.gearbox_health),("Fluides",o.fluids_health),("Pneus",o.tire_health),("Plaquettes AV",o.pad_health[0]),("Plaquettes AR",o.pad_health[1])];
                let cols=if wide{3}else{2};let cw=(1850.-x)/cols as f32;
                for (i,(label,v)) in vals.into_iter().enumerate(){meter(p,l,x+(i%cols)as f32*cw,y+48.+(i/cols)as f32*71.,cw-24.,label,v);}
                if !wide{txt(p,l,1555.,907.,17.,"— : non mesuré",DIM,TextRole::Body);}
            }
        }else{txt(p,l,right,if wide{137.}else{237.},40.,"SÉLECTIONNE UNE OFFRE",WHITE,TextRole::Display);txt(p,l,right,if wide{200.}else{296.},23.,"Compare les prix, l'état et les pièces avant l'achat.",DIM,TextRole::Body);}
        p.rect_filled(l.rect(0.,955.,1920.,125.),0.,Color32::from_rgb(16,26,36));
        p.line_segment([l.pos(0.,955.),l.pos(1920.,955.)],Stroke::new(l.scale,Color32::from_rgb(55,73,86)));
        for (x,label,value,col) in [(68.,"BUDGET INITIAL",version.format(version.starter_budget()),WHITE),(358.,"PRIX DE LA VOITURE",chosen.map(price_of).unwrap_or("—".into()),WHITE),(696.,"SOLDE APRÈS ACHAT",chosen.map(reserve_of).unwrap_or("—".into()),GREEN)]{
            txt(p,l,x,977.,17.,label,DIM,TextRole::Kicker);txt(p,l,x,1004.,33.,value,col,TextRole::Strong);
        }
        if button(ui,p,l,l.rect(1510.,973.,342.,79.),"starter-buy","Acheter et commencer",ButtonRole::Primary,chosen.is_some()&&self.journal.writable(),false){self.starter.confirm=true;}
        if self.starter.confirm{
            let Some(o)=chosen else{self.starter.confirm=false;return};
            let panel=l.rect(550.,280.,820.,470.);ui_style::modal(ctx,p,l,panel,GREEN,184);
            txt(p,l,600.,325.,39.,"CONFIRMER L'ACHAT",WHITE,TextRole::Display);
            txt(p,l,600.,400.,26.,trim_name(o.model),WHITE,TextRole::Strong);
            txt(p,l,600.,450.,24.,format!("Prix : {} · réserve : {}",price_of(o),reserve_of(o)),GREEN,TextRole::Strong);
            txt(p,l,600.,495.,19.,if matches!(self.starter.origin,Origin::Retry{..}){"La précédente tentative sera archivée."}else{"Une seule voiture sera achetée."},DIM,TextRole::Body);
            if button(ui,p,l,l.rect(600.,640.,320.,65.),"starter-cancel","Annuler",ButtonRole::Secondary,true,false)||ui_style::close_button(ui,p,l,panel,"starter-close"){self.starter.confirm=false;return}
            if button(ui,p,l,l.rect(970.,640.,350.,65.),"starter-confirm","Confirmer",ButtonRole::Primary,true,false){self.starter_purchase(frame);}
        }
        if !self.message.is_empty(){txt(p,l,right,935.,18.,&self.message,Color32::LIGHT_RED,TextRole::Strong);}
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn explicit_seed_selection_reopen_compare_and_cancel(){
        let mut s=Selection::default();s.enter(450,Origin::Create);let ids=starter_offers(450).map(|o|o.model);assert_eq!(ids,starter_offers(450).map(|o|o.model));
        assert!(s.confirmed().is_none());assert!(!s.choose(ModelId::SequentialCoupe));
        for seed in 0..256{
            let a=starter_offers(seed);assert_eq!(a,starter_offers(seed));
            let ids:std::collections::HashSet<_>=a.iter().map(|o|o.model as u16).collect();
            assert_eq!(ids.len(),6);assert!(a.iter().all(|o|o.price+o.remaining_credits()==STARTER_BUDGET));
        }assert!(s.choose(ids[3]));
        s.confirm=true;let (seed,o)=s.confirmed().unwrap();assert_eq!(seed,450);assert_eq!(o.price+o.remaining_credits(),STARTER_BUDGET);
        s.enter(450,Origin::Create);assert_eq!(s.chosen,Some(ids[3]));assert!(s.confirmed().is_none());
        s.tab=Tab::Compare;s.choose(ids[1]);assert_eq!(s.chosen,Some(ids[3]));assert_eq!(s.comparison,Some(ids[1]));
        s.enter(451,Origin::Create);assert!(s.chosen.is_none());
    }
}

#[cfg(all(test,not(target_arch="wasm32"),not(target_os="android")))]
mod interaction_tests {
    use super::*;
    use eframe::App;
    struct Harness{ctx:Context,app:Runtime,frame:eframe::Frame,time:f64,size:Vec2,touch:bool,path:std::path::PathBuf}
    impl Harness{
        fn new(size:Vec2,touch:bool)->Self{
            let ctx=Context::default();let cc=eframe::CreationContext::_new_kittest(ctx.clone());
            let mut app=Runtime::fixture(&cc,"create");app.fixture=false;app.touch_enabled=touch;app.name="Explicit starter".into();app.seed="450".into();
            let path=std::env::temp_dir().join(format!("drag-starter-{}-{}-{:?}",std::process::id(),size.x,std::thread::current().id())).join("runs.json");
            let _=std::fs::remove_file(&path);app.journal=journal_storage::JournalStore::isolated_test(path.clone());
            let mut h=Self{ctx,app,frame:eframe::Frame::_new_kittest(),time:0.,size,touch,path};h.settle();h
        }
        fn frame(&mut self,events:Vec<Event>){
            self.time+=1./60.;
            let r=Rect::from_min_size(Pos2::ZERO,self.size);let (app,frame)=(&mut self.app,&mut self.frame);
            let _=self.ctx.run(RawInput{screen_rect:Some(r),time:Some(self.time),focused:true,events,..Default::default()},|ctx|app.update(ctx,frame));
        }
        fn settle(&mut self){for _ in 0..5{self.frame(vec![])}}
        fn key(&mut self,key:Key){
            self.frame(vec![Event::Key{key,physical_key:Some(key),pressed:true,repeat:false,modifiers:Modifiers::NONE}]);
            self.frame(vec![Event::Key{key,physical_key:Some(key),pressed:false,repeat:false,modifiers:Modifiers::NONE}]);self.settle();
        }
        fn point(&self,x:f32,y:f32)->Pos2{
            let r=Rect::from_min_size(Pos2::ZERO,self.size);
            (if matches!(self.app.scene,Scene::Starter|Scene::Create){Layout::responsive(r)}else{Layout::new(r)}).pos(x,y)
        }
        fn touch_event(phase:TouchPhase,p:Pos2)->Event{Event::Touch{device_id:TouchDeviceId(1),id:TouchId(1),phase,pos:p,force:None}}
        fn click(&mut self,x:f32,y:f32){
            let p=self.point(x,y);
            let mut down=vec![Event::PointerMoved(p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}];
            let mut up=vec![Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE}];
            if self.touch{down.insert(0,Self::touch_event(TouchPhase::Start,p));up.insert(0,Self::touch_event(TouchPhase::End,p));up.push(Event::PointerGone);}
            self.frame(down);self.frame(up);self.settle()
        }
    }
    impl Drop for Harness{fn drop(&mut self){if let Some(d)=self.path.parent(){let _=std::fs::remove_dir_all(d);}}}
    #[test]fn actual_desktop_and_s24_acquisition_no_hover_or_auto_purchase(){
        for (size,touch) in [(vec2(1920.,1080.),false),(vec2(1560.,720.),true)]{
            let mut h=Harness::new(size,touch);
            h.click(220.,884.);assert_eq!(h.app.scene,Scene::Starter);assert!(h.app.starter.chosen.is_none());
            assert!(h.app.saves.is_empty());assert!(!h.path.exists());
            h.click(1680.,1010.);assert!(!h.app.starter.confirm);assert!(h.app.saves.is_empty());
            let row=if touch{205.+5.*121.+57.}else{273.+5.*104.+45.};
            let p=h.point(250.,row);h.frame(vec![Event::PointerMoved(p)]);assert!(h.app.starter.chosen.is_none(),"hover cannot select");
            if !touch{h.key(Key::ArrowDown);assert!(h.app.starter.chosen.is_none(),"focus cannot select");h.key(Key::Enter);assert!(h.app.starter.chosen.is_some(),"intentional keyboard activation selects");assert!(h.app.saves.is_empty());}
            if touch{
                h.frame(vec![Harness::touch_event(TouchPhase::Start,p)]);
                h.frame(vec![Harness::touch_event(TouchPhase::Move,p+vec2(120.,0.))]);
                h.frame(vec![Harness::touch_event(TouchPhase::Cancel,p+vec2(120.,0.))]);
                assert!(h.app.starter.chosen.is_none());
            }
            h.click(250.,row);assert_eq!(h.app.starter.chosen,Some(ModelId::FocusTitanium16));assert!(h.app.saves.is_empty());
            h.click(if touch{1222.}else{1399.},if touch{623.}else{907.});assert_eq!(h.app.starter.tab,Tab::Compare);
            h.click(250.,if touch{205.+2.*121.+57.}else{273.+2.*104.+45.});
            assert_eq!(h.app.starter.comparison,Some(ModelId::CorollaSeUpgrade));assert_eq!(h.app.starter.chosen,Some(ModelId::FocusTitanium16));
            h.click(if touch{792.}else{850.},if touch{623.}else{675.});assert_eq!(h.app.starter.tab,Tab::Overview);assert!(h.app.saves.is_empty());
            h.click(69.,52.);assert_eq!(h.app.scene,Scene::Create);assert_eq!(h.app.seed,"450");assert_eq!(h.app.name,"Explicit starter");
            h.click(220.,884.);assert_eq!(h.app.starter.chosen,Some(ModelId::FocusTitanium16));
            h.click(1680.,1010.);assert!(h.app.starter.confirm);assert!(h.app.saves.is_empty());
            h.click(750.,672.);assert!(!h.app.starter.confirm);assert!(h.app.saves.is_empty());
            h.click(1680.,1010.);assert!(h.app.starter.confirm);
            h.click(1145.,672.);assert_eq!(h.app.scene,Scene::Garage);
            assert_eq!(h.app.saves.len(),1);let saved=h.app.saves[0].clone();
            assert_eq!(saved.seed,450);assert_eq!(saved.starter_model,ModelId::FocusTitanium16 as u32);assert_eq!(saved.economy(),Some(EconomyVersion::DollarV1));assert_eq!(de_f_status(445,0),1);assert_eq!(de_f_status(18,0),4_200);assert_eq!(de_f_status(402,0),1);
            let o=Selection::valid_offer(450,ModelId::FocusTitanium16).unwrap();
            for (idx,expected) in [(0,pct(o.engine_health)),(1,pct(o.gearbox_health)),(2,pct(o.part_health)),(3,pct(o.tire_health)),(4,pct(o.fluids_health)),(6,pct(o.pad_health[0])),(9,pct(o.pad_health[1]))] {assert_eq!(de_f_status(417,idx),expected,"condition index {idx}");}
            let restored=profile::decode_slots(&std::fs::read_to_string(&h.path).unwrap());assert_eq!(restored[0],saved);assert!(restored[0].restore());assert_eq!(de_f_status(445,0),1);assert_eq!(de_f_status(18,0),4_200);
            assert_eq!(de_f_status(402,0),1);
        }
    }
    #[test]fn failed_initial_storage_rolls_back_and_explicit_retry_creates_once(){
        let mut h=Harness::new(vec2(1920.,1080.),false);
        let dir=h.path.parent().unwrap();std::fs::create_dir_all(dir).unwrap();
        let block=dir.join("not-a-directory");std::fs::write(&block,b"sentinel").unwrap();
        h.app.journal=journal_storage::JournalStore::isolated_test(block.join("runs.json"));
        h.click(220.,884.);h.click(250.,838.);h.click(1680.,1010.);h.click(1145.,672.);
        assert_eq!(h.app.scene,Scene::Starter);assert!(h.app.saves.is_empty());assert!(h.app.current.is_none());assert!(h.app.journal.failure().is_some());
        assert_eq!(std::fs::read(&block).unwrap(),b"sentinel");assert!(!h.path.exists());
        h.app.journal=journal_storage::JournalStore::isolated_test(h.path.clone());
        h.click(1680.,1010.);h.click(1145.,672.);
        assert_eq!(h.app.scene,Scene::Garage);assert_eq!(h.app.saves.len(),1);assert_eq!(h.app.saves[0].economy(),Some(EconomyVersion::DollarV1));assert_eq!(de_f_status(18,0),4_200);assert_eq!(de_f_status(402,0),1);
    }
    #[test]fn retry_dealer_keeps_the_saved_currency_and_bank(){
        for version in [EconomyVersion::LegacyCredits,EconomyVersion::DollarV1]{
            let mut h=Harness::new(vec2(1920.,1080.),false);
            let mut old=Save::new_with_economy("Retry".into(),450,0,3,version);
            old.meta=true;assert!(old.restore_new_run());assert!(old.action(1,1));
            // Finish the actual race before allowing a retry, as in Settings.
            assert!(old.tick(1,100));for _ in 0..2400{if de_f_status(1,0)==0{break}assert!(old.tick(0,100));}
            assert_eq!(de_f_status(1,0),0);let expected_xp=std::array::from_fn(|i|de_f_driver_xp(i as u32));
            h.app.saves.push(old.clone());h.app.current=Some(0);
            h.app.open_starter(450,Origin::Retry{slot:0,previous:Scene::Settings});h.settle();
            assert_eq!(h.app.starter.economy,version);h.click(250.,838.);h.click(1680.,1010.);h.click(1145.,672.);
            assert_eq!(h.app.scene,Scene::Garage,"{}",h.app.message);let saved=&h.app.saves[0];
            assert_eq!(saved.economy(),Some(version));assert_eq!(saved.start_xp,expected_xp);
            assert_eq!(de_f_status(18,0),version.starter_remaining(Selection::valid_offer(450,ModelId::FocusTitanium16).unwrap()).unwrap());
            assert_eq!(saved.history.len(),1);assert_eq!(saved.events,vec![profile::Event::Action(102,0),profile::Event::Action(104,0)]);
        }
    }
    #[test]fn explicit_new_offer_guard_preserves_legacy_restore(){
        let mut s=Save::new("Historic".into(),450,1,0);
        assert!(!s.select_new_starter(ModelId::RearCoupe as u32));
        s.starter_model=ModelId::RearCoupe as u32;assert!(s.restore(),"historically legal catalog model remains replayable");
        assert!(s.select_new_starter(ModelId::FocusTitanium16 as u32));assert!(s.restore_new_run());assert_eq!(de_f_status(18,0),18);
    }
}
