mod sprite;
mod mazda_sprite;
mod roster_sprite;
mod starter_ui;
mod profile;
mod run_history;
mod history_ui;
mod journal_storage;
mod paint_ui;
mod garage_ui;
mod driver_ui;
mod card_collection_ui;
mod progression_ui;
mod preparation_ui;
mod ecu_ui;
mod route_ui;
mod race_ui;
mod race_fx;
mod reward_ui;
mod audio_output;
mod champ_ui;
mod dyno_ui;
mod display_prefs;
mod parts_ui;
mod input;
mod touch_race;
#[cfg(target_os="android")]
mod android;
mod nav_ui;
mod ui_style;
mod ui_layout;
mod ui_type;
use ui_layout::Layout;
use ui_type::Role as TextRole;
#[cfg(not(target_arch="wasm32"))]
pub mod offscreen;
use drag_engine::session::*;
use eframe::egui::*;
use profile::Save;
use sprite::CarArt;

const WHITE:Color32=Color32::from_rgb(239,246,250);
const GREEN:Color32=Color32::from_rgb(201,222,158);
const DIM:Color32=Color32::from_rgb(163,183,190);
const DARK:Color32=Color32::from_rgb(12,22,29);
const DESIGN:Vec2=Vec2::new(1920.,1080.);
// Visual-only metadata cache. Long journals are not replayed merely to
// decorate a menu, and no save format or progression rule is modified.
const SLOT_SUMMARY_TICKS:u64=80_000;
fn slot_summary_ticks(s:&Save)->u64{s.events.iter().map(|e|match e{profile::Event::Ticks(n,_,_)=>*n as u64,_=>0}).sum()}
fn live_slot_summary()->String{
    let rank=garage_ui::rank(de_f_status(35,0));
    let tier=garage_ui::rank(de_f_status(44,0));
    let done=de_f_status(5,0);let total=de_f_status(48,0);
    if de_f_status(0,0)==5{format!("Rang {rank} · Run terminée")}else if de_f_status(0,0)==6{format!("Rang {rank} · Run réussie")}
    else{format!("Rang {rank} · Arbre {tier} {done}/{total}")}
}
pub const PARITY_SCENES:&[&str]=&["title","create","starter","starter-fiche","starter-compare","starter-confirm","slots","delete-confirm","garage","driver","bonus","progression","paint","dyno","dyno-hub","dyno-nitrous","diagnostic","maintenance","parts","market","market-confirm","champ","settings","settings-touch","map","map-hover","map-hover-challenge","map-hover-mystery","race","receipt","draft","draft-expanded","draft-block","slots-empty","vehicles","deliveries","race-active","race-instruments","race-smoke-launch","race-smoke-upshift","race-smoke-fade","loss","mystery-reveal","champ-failed","ui-kit","ui-kit-variants","ui-kit-dialogs","paint-picker","reward-catalog","receipt-0","receipt-1","receipt-2","receipt-3","receipt-feed-0","receipt-feed-1","receipt-feed-2","receipt-feed-3","race-crossing","race-finish-approach","settings-reset-confirm","preparation","final-ready","final-won","history","induction-turbo","induction-blower","dyno-turbo","race-turbo","fuel-upgrades","cooling-upgrades","dyno-cooled","ecu-stock","ecu-programmable","intake-manifold","airpath","engine-service","boost-control","mazda-garage-8","mazda-garage-9","mazda-garage-10","mazda-garage-11","mazda-garage-12","mazda-garage-13","mazda-parts-8","mazda-dyno-10","mazda-hub-13","mazda-race-8"];
// Explicit test-only names for the expanded real-model roster. The six
// existing Mazda fixture names remain unchanged; placeholder platforms 2..7
// are intentionally excluded from the art-integration acceptance matrix.
fn roster_fixture(name:&str)->Option<(&str,u32)>{
    let (view,id)=name.strip_prefix("roster-")?.split_once('-')?;
    let id=id.parse::<u32>().ok()?;
    (matches!(view,"garage"|"parts"|"dyno"|"hub"|"race"|"paint")&&(id==1||(14..=71).contains(&id))).then_some((view,id))
}
pub fn is_parity_scene(name:&str)->bool{PARITY_SCENES.contains(&name)||roster_fixture(name).is_some()}
fn default_name(saves:&[Save])->String {
    let mut n=saves.len()+1;
    loop {let name=format!("Sauvegarde {n}");if !saves.iter().any(|s|s.name.eq_ignore_ascii_case(&name)){return name} n+=1;}
}
fn random_seed()->u32 {let mut b=[0u8;4];getrandom::fill(&mut b).expect("OS or browser entropy");u32::from_le_bytes(b)}
fn start_save(s:&Save)->bool {s.restore()}
#[derive(Copy,Clone,Debug,PartialEq,Eq)] enum Scene { Title, Slots, Create, Garage, Map, Race, Champ, Market, Settings, UiKit, UiKitVariants, UiKitDialogs, RewardCatalog, History, Starter }
fn txt(p:&Painter,l:Layout,x:f32,y:f32,size:f32,value:impl ToString,color:Color32,role:TextRole) {
    ui_type::draw(p,l,l.pos(x,y),&value.to_string(),size,role,role.tracking(),color);
}
fn hero(p:&Painter,l:Layout,x:f32,y:f32,_size:f32,value:&str,color:Color32){ui_type::hero(p,l,l.pos(x,y),value,color);}
fn mix(a:Color32,b:Color32,t:f32)->Color32{let t=t.clamp(0.,1.);let f=|a:u8,b:u8| (a as f32+(b as f32-a as f32)*t).round() as u8;Color32::from_rgb(f(a.r(),b.r()),f(a.g(),b.g()),f(a.b(),b.b()))}
fn gradient(p:&Painter,r:Rect,a:Color32,b:Color32,vertical:bool){let mut m=Mesh::default();let colors=if vertical{[a,a,b,b]}else{[a,b,b,a]};for (pos,c) in [r.left_top(),r.right_top(),r.right_bottom(),r.left_bottom()].into_iter().zip(colors){m.colored_vertex(pos,c);} m.add_triangle(0,1,2);m.add_triangle(0,2,3);p.add(Shape::mesh(m));}
fn smooth(x:f32)->f32{let x=x.clamp(0.,1.);x*x*(3.-2.*x)}
fn background(p:&Painter,l:Layout) {
    let mut m=Mesh::default(); let (cols,rows)=(24,14);
    for y in 0..=rows {for x in 0..=cols {
        let u=x as f32/cols as f32;let v=y as f32/rows as f32;
        let g=(1.-(((u-0.72)/0.79).powi(2)+((v-0.49)/0.80).powi(2)).sqrt()).clamp(0.,1.);
        let floor=smooth((v-0.64)*2.8);
        let c=mix(mix(Color32::from_rgb(10,17,26),Color32::from_rgb(74,93,90),g*g),DARK,floor);
        m.colored_vertex(l.pos(u*1920.,v*1080.),c);
    }}
    for y in 0..rows {for x in 0..cols {let a=(y*(cols+1)+x) as u32;let b=a+cols as u32+1;m.add_triangle(a,a+1,b);m.add_triangle(a+1,b+1,b);}}
    p.add(Shape::mesh(m));
    for n in -2..12 {let x=n as f32*280.;p.line_segment([l.pos(x,1080.),l.pos(x+1870.,0.)],Stroke::new(l.scale,Color32::from_white_alpha(5)));}
}
#[derive(Default)] struct Motion{value:f32,shine:f32,selected:bool}
impl Motion{
    #[cfg(test)] fn step(&mut self,selected:bool,dt:f32){self.timed(selected,dt,0.315,0.235,0.555);}
    fn timed(&mut self,selected:bool,dt:f32,on:f32,off:f32,total:f32){
        if selected&&!self.selected {self.shine=0.;} self.selected=selected;
        self.value=(self.value+if selected{dt/on}else{-dt/off}).clamp(0.,1.);
        self.shine=(self.shine+dt/total).min(1.);
    }
}
pub struct Runtime {
    art:CarArt, paint:paint_ui::PaintUi, sound:audio_output::Sound, units:display_prefs::Display, parts:parts_ui::PartsUi, dyno:Option<dyno_ui::Dyno>, scene:Scene, front_from:Scene, settings_origin:Scene, race_origin:Scene, resume_scene:Scene, reset_seed:String, pending_reset:Option<(usize,u32)>, slot_summary_page:Option<usize>, slot_summaries:Vec<Option<String>>, saves:Vec<Save>, archives:Vec<Save>, history_view:history_ui::HistoryView, journal:journal_storage::JournalStore, pending_legacy_deletions:Vec<Save>, current:Option<usize>, name:String,seed:String,difficulty:u32,assists:u32,meta:bool,starter_model:u32,starter:starter_ui::Selection,
    touch_enabled:bool,touch_art:Option<touch_race::Art>,#[cfg(target_arch="wasm32")] touch_canvas:Option<web_sys::HtmlCanvasElement>,pad:input::Pad, pad_frame:input::PadFrame, nav:Option<usize>, motion:std::collections::HashMap<Id,Motion>, time:f32,scene_time:f32,message:String,delete:Option<usize>, copied:f32,last_mouse:Option<Pos2>,slot_page:usize, slot_archives:bool, migration_from:Option<usize>, last_time:Option<f64>, fixture:bool, fixture_route_hover:Option<u32>, garage_tab:usize, details:bool, detail_scroll:f32, route:Option<std::sync::Arc<route_ui::Route>>, drive:Option<route_ui::Drive>, mystery_reveal:bool, race_art:Option<race_ui::RaceArt>,race:race_ui::RaceView, #[cfg(not(target_arch="wasm32"))] capture:Option<(std::path::PathBuf,u8)>,
}
impl Runtime {
    pub fn new(cc:&eframe::CreationContext<'_>)->Self {
        cc.egui_ctx.set_fonts(ui_type::fonts());cc.egui_ctx.set_visuals(Visuals::dark());
        let (journal,all)=journal_storage::JournalStore::load(cc.storage);
        let (mut archives,saves):(Vec<_>,Vec<_>)=all.into_iter().partition(|s|s.archive_only);
        profile::append_legacy_slots(&mut archives);
        Self {art:CarArt::new(&cc.egui_ctx),paint:paint_ui::PaintUi::load(cc.storage),sound:audio_output::Sound::load(cc.storage),units:display_prefs::Display::load(cc.storage),parts:parts_ui::PartsUi::default(),dyno:None,scene:Scene::Title,front_from:Scene::Title,settings_origin:Scene::Garage,race_origin:Scene::Map,resume_scene:Scene::Garage,reset_seed:String::new(),pending_reset:None,slot_summary_page:None,slot_summaries:Vec::new(),saves,archives,history_view:Default::default(),journal,pending_legacy_deletions:Vec::new(),current:None,name:String::new(),seed:String::new(),difficulty:1,assists:0,meta:false,starter_model:1,starter:Default::default(),touch_enabled:touch_race::capable(),touch_art:None,#[cfg(target_arch="wasm32")] touch_canvas:None,pad:input::Pad::default(),pad_frame:input::PadFrame::default(),nav:None,motion:Default::default(),time:0.,scene_time:0.,message:String::new(),delete:None,copied:0.,last_mouse:None,slot_page:0,slot_archives:false,migration_from:None,last_time:None,fixture:false,fixture_route_hover:None,garage_tab:0,details:false,detail_scroll:0.,route:None,drive:None,mystery_reveal:false,race_art:None,race:race_ui::RaceView::default(),#[cfg(not(target_arch="wasm32"))] capture:None}
    }
    pub fn fixture(cc:&eframe::CreationContext<'_>,name:&str)->Self{
        let mut app=Self::new(cc);app.fixture=true;app.saves.clear();app.archives.clear();app.current=None;app.nav=None;
        if let Some((view,id))=roster_fixture(name){
            // A real replay-compatible API purchase/select fixture, without
            // enabling campaign acquisition gating or touching saved careers.
            let mut save=Save::new("Roster visual fixture".into(),450,0,3);
            assert!(save.restore());
            if id!=1{
                for _ in 0..5000{
                    if de_f_status(18,0)>=1000{break}
                    assert!(save.action(5,0),"fixture job failed for {id}");
                }
                assert!(de_f_status(18,0)>=1000,"fixture budget for {id}");
                assert!(save.action(45,0));
                assert!(save.action(94,id),"fixture model purchase {id}");
                assert!(save.action(95,2),"fixture model selection {id}");
            }else{assert!(save.action(45,0));}
            assert_eq!(de_f_status(400,0),id);
            app.scene=Scene::Garage;
            match view{
                "garage"=>app.garage_tab=0,
                "paint"=>app.garage_tab=2,
                "parts"=>app.garage_tab=6,
                "dyno"=>{app.garage_tab=3;app.dyno=Some(dyno_ui::Dyno::fixture_mode(&cc.egui_ctx,false));},
                "hub"=>{app.garage_tab=3;app.dyno=Some(dyno_ui::Dyno::fixture_mode(&cc.egui_ctx,true));},
                "race"=>{
                    assert!(save.action(1,de_f_status(3,0)));assert!(save.tick(1,100));
                    // Capture genuinely moving vehicles, not a fixed tick in
                    // pre-stage that can show neutral and zero wheel speed.
                    for _ in 0..2400{
                        if de_f_frame(0)==2.&&de_f_frame(4)>=12.{break}
                        assert!(de_f_frame(0)!=3.&&save.tick(0,100),"fixture moving race {id}");
                    }
                    assert_eq!(de_f_frame(0),2.,"actual racing phase {id}");assert!(de_f_frame(4)>=12.,"positive measured speed {id}");
                    let before=[de_f_frame(43),de_f_frame(41)];assert!(save.tick(0,100));
                    if de_f_frame(36)>0.{let after=[de_f_frame(43),de_f_frame(41)];assert!((0..2).all(|i|(after[i]-before[i]).abs()>1e-4),"both actual axle angles must advance {id}: {before:?} to {after:?}");}
                    app.scene=Scene::Race;
                },
                _=>unreachable!(),
            }
            app.saves.push(save);app.current=Some(0);app.time=2.;app.scene_time=1.;
            cc.egui_ctx.set_pixels_per_point(1.);return app
        }
        if let Some(rest)=name.strip_prefix("mazda-"){
            let (view,id)=rest.split_once('-').expect("Mazda fixture name");
            let id=id.parse::<u32>().expect("Mazda model id");
            assert!(mazda_sprite::has_model(id));
            // Use the existing replay-compatible purchase and selection path.
            // The synthetic fixture budget is isolated from normal user saves.
            let mut save=Save::new("Mazda visual fixture".into(),450,0,3);
            assert!(save.restore());while de_f_status(18,0)<1000{assert!(save.action(5,0));}
            assert!(save.action(45,0));assert!(save.action(94,id));assert!(save.action(95,2));
            assert_eq!(de_f_status(400,0),id);
            app.scene=Scene::Garage;
            match view{
                "garage"=>app.garage_tab=0,
                "parts"=>app.garage_tab=6,
                "dyno"=>{app.garage_tab=3;app.dyno=Some(dyno_ui::Dyno::fixture_mode(&cc.egui_ctx,false));},
                "hub"=>{app.garage_tab=3;app.dyno=Some(dyno_ui::Dyno::fixture_mode(&cc.egui_ctx,true));},
                "race"=>{assert!(save.action(1,de_f_status(3,0)));assert!(save.tick(1,100));for _ in 0..400{assert!(save.tick(0,100));}app.scene=Scene::Race;},
                _=>panic!("unknown Mazda fixture"),
            }
            app.saves.push(save);app.current=Some(0);app.time=2.;app.scene_time=1.;
            cc.egui_ctx.set_pixels_per_point(1.);return app
        }
        let paper_variant=name.strip_prefix("receipt-feed-").and_then(|x|x.parse::<usize>().ok()).map(|i|(i,reward_ui::fixture_partial_age(i))).or_else(||name.strip_prefix("receipt-").and_then(|x|x.parse::<usize>().ok()).map(|i|(i,2.)));
        let reset_confirmation=name=="settings-reset-confirm";let demo_instruments=name=="race-instruments";let smoke_fixture=matches!(name,"race-smoke-launch"|"race-smoke-upshift"|"race-smoke-fade");
        if matches!(name,"starter"|"starter-fiche"|"starter-compare"|"starter-confirm"){app.scene=Scene::Starter;app.seed="450".into();app.name="Sauvegarde 1".into();app.starter.fixture(name);app.time=2.;app.scene_time=1.;cc.egui_ctx.set_pixels_per_point(1.);return app}
        let name=if paper_variant.is_some(){"receipt"}else if reset_confirmation{"settings"}else if demo_instruments{"race-active"}else{name};
        if name=="settings-touch"{cc.egui_ctx.data_mut(|d|d.insert_temp(Id::new("mobile-settings-tab"),2usize));}
        app.scene=match name{"ui-kit"=>Scene::UiKit,"ui-kit-variants"=>Scene::UiKitVariants,"ui-kit-dialogs"=>Scene::UiKitDialogs,"reward-catalog"=>Scene::RewardCatalog,"create"=>Scene::Create,"slots"|"slots-empty"|"delete-confirm"=>Scene::Slots,"garage"|"driver"|"bonus"|"progression"|"preparation"|"vehicles"|"paint"|"paint-picker"|"dyno"|"dyno-hub"|"dyno-nitrous"|"diagnostic"|"maintenance"|"parts"|"induction-turbo"|"induction-blower"|"dyno-turbo"|"fuel-upgrades"|"cooling-upgrades"|"dyno-cooled"|"ecu-stock"|"ecu-programmable"|"intake-manifold"|"airpath"|"engine-service"|"boost-control"=>Scene::Garage,"map"|"map-hover"|"map-hover-challenge"|"map-hover-mystery"|"mystery-reveal"=>Scene::Map,"champ"|"champ-failed"|"final-ready"|"final-won"=>Scene::Champ,"history"=>Scene::History,"market"|"market-confirm"|"deliveries"=>Scene::Market,"settings"|"settings-touch"=>Scene::Settings,"race"|"receipt"|"draft"|"draft-expanded"|"draft-block"|"race-active"|"race-crossing"|"race-finish-approach"|"race-turbo"|"race-smoke-launch"|"race-smoke-upshift"|"race-smoke-fade"|"loss"=>Scene::Race,_=>Scene::Title};
        if !matches!(name,"title"|"create"|"slots-empty"|"ui-kit"|"ui-kit-variants"|"ui-kit-dialogs"|"reward-catalog"){
            use profile::Event::{Action,Ticks};
            let (seed,difficulty,assists)=if smoke_fixture{(1929601978,1,1)}else if matches!(name,"market"|"market-confirm"|"deliveries"){(123,1,0)}else if matches!(name,"vehicles"|"progression"){(3,0,3)}else if matches!(name,"bonus"|"driver"|"champ"|"receipt"|"draft"|"draft-expanded"|"draft-block"|"mystery"|"mystery-reveal"|"race-active"|"race-crossing"|"race-finish-approach"|"champ-failed"){(450,0,3)}else if name=="loss"{(6,0,0)}else if matches!(name,"ecu-stock"|"ecu-programmable"|"intake-manifold"){(95,0,3)}else{(450,1,0)};
            let mut s=Save::new("Sauvegarde 1".into(),seed,difficulty,assists);
            // Replay the current canonical journals, not stale hardcoded finish ticks.
            let route_fixture=||serde_json::from_str::<Save>(include_str!("../tests/fixtures/route-450.json")).expect("real route 450 fixture").events;
            let champ_fixture=||serde_json::from_str::<Save>(include_str!("../tests/fixtures/champ-450.json")).expect("real championship 450 fixture").events;
            s.events=match name{
                "market"|"market-confirm"=>vec![Action(20,0)],
                "settings" if reset_confirmation=>vec![Action(20,0)],
                "deliveries"=>vec![Action(20,0),Action(28,5)],
                "vehicles"=>{let f:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).expect("real F/E fixture");f.events[..18].to_vec()},
                "mystery-reveal"=>route_fixture()[..3].to_vec(),
                "progression"=>{let f:Save=serde_json::from_str(include_str!("../tests/fixtures/full-fe.json")).expect("real F/E fixture");let mut events=f.events[..16].to_vec();events.push(Action(38,1));events},
                "bonus"=>{let mut events=route_fixture();events.push(Action(8,13));events},
                "driver"=>route_fixture()[..3].to_vec(),
                "race-active"=>vec![Action(1,1),Ticks(1,1,100),Ticks(1200,0,100)],
                "race-crossing"=>vec![Action(1,1),Ticks(1,1,100),Ticks(500,0,100)],
                "race-finish-approach"=>{let mut events=route_fixture()[..3].to_vec();if let Some(Ticks(n,_,_))=events.last_mut(){*n=n.saturating_sub(12);}events},
                "champ"=>champ_fixture(),
                "receipt"|"draft"|"draft-expanded"|"draft-block"=>route_fixture(),
                _=>Vec::new()
            };
            if matches!(name,"preparation"|"final-ready"|"final-won"|"history"){
                s=serde_json::from_str(include_str!("../tests/fixtures/full-fs.json")).expect("real F–S witness");
                if name=="preparation"{s.events.truncate(s.events.iter().position(|e|matches!(e,Action(35,3))).expect("package C/D witness"));s.terminal=None;}
                if name=="final-ready"{s.events.truncate(s.events.iter().position(|e|matches!(e,Action(36,0))).expect("final witness"));s.terminal=None;}
            }
            if matches!(name,"induction-turbo"|"induction-blower"|"dyno-turbo"|"race-turbo"){
                s=serde_json::from_str(if name=="induction-blower"{include_str!("../tests/fixtures/induction-11.json")}else{include_str!("../tests/fixtures/induction-10.json")}).expect("real purchase and installation witness");
            }
            if name=="fuel-upgrades"{s=serde_json::from_str(include_str!("../tests/fixtures/fuel-upgrades.json")).expect("real paid fuel witness");}
            if matches!(name,"cooling-upgrades"|"dyno-cooled"){s=serde_json::from_str(if name=="dyno-cooled"{include_str!("../tests/fixtures/cooling-boosted.json")}else{include_str!("../tests/fixtures/cooling-upgrades.json")}).expect("real cooling purchase witness");}
            if name=="draft-expanded"{s.meta=true;s.start_progression_levels=drag_engine::run_progression::pack([2,0,0,0,0,0]);}
            assert!(s.restore());
            if smoke_fixture{
                // Actual native Android witness (seed 1929601978, assisted
                // launch + manual shift). Sample the real fixed-step tire
                // slip and camera path; do not fabricate a visible cloud.
                assert!(s.action(1,1));assert!(s.tick(1,0));
                for _ in 0..99{assert!(s.tick(0,0));}
                for _ in 0..418{assert!(s.tick(0,100));app.race.fixture_smoke_sample(1./120.);}
                if name!="race-smoke-launch"{
                    assert!(s.tick(2,100));app.race.fixture_smoke_sample(1./120.);
                    for _ in 0..136{
                        if de_f_frame(4)*3.6>=34.{break}
                        assert!(s.tick(0,100));app.race.fixture_smoke_sample(1./120.);
                    }
                    if name=="race-smoke-fade"{
                        for _ in 0..93{assert!(s.tick(0,0));app.race.fixture_smoke_sample(1./120.);}
                    }
                    assert_eq!(de_f_frame(9),2.);
                }else{assert_eq!(de_f_frame(9),1.);}
                app.touch_enabled=true;
            }
            if matches!(name,"ecu-stock"|"ecu-programmable"){
                // Deterministic synthetic budget for a UI/parity fixture; all
                // actual paid orders, fitting and calibration use the journal.
                while de_f_status(18,0)<350{assert!(s.action(5,0));}
                for op in [45,53,57,58]{assert!(s.action(op,0));}
                if name=="ecu-programmable"{
                    assert!(s.action(28,92));assert!(s.action(11,0));assert!(s.action(11,0));
                    let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==92).map(|i|de_f_status(101,i)).unwrap();
                    assert!(s.action(39,id));assert!(s.action(50,0));
                    let t=drag_engine::powertrain_ecu::Tune{rpm:9000,spark:3,fuel:-3,..drag_engine::powertrain_ecu::Tune::STOCK}.encode().unwrap();
                    assert!(s.action(61,t));assert!(s.action(62,t));
                }
            }
            if name=="intake-manifold"{
                while de_f_status(18,0)<350{assert!(s.action(5,0));}
                for op in [45,53,57,58,63,64]{assert!(s.action(op,0));}
                assert!(s.action(28,100));assert!(s.action(11,0));assert!(s.action(11,0));
                let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==100).map(|i|de_f_status(101,i)).unwrap();
                assert!(s.action(39,id));assert!(s.action(50,0));
            }
            if name=="airpath"{
                while de_f_status(18,0)<350{assert!(s.action(5,0));}
                for op in [45,53,57,58,63,64,65]{assert!(s.action(op,0));}
                assert!(s.action(28,112));assert!(s.action(11,0));assert!(s.action(11,0));
                let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==112).map(|i|de_f_status(101,i)).unwrap();
                assert!(s.action(39,id));assert!(s.action(50,0));
            }
            if name=="boost-control"||name=="dyno-nitrous"{
                while de_f_status(18,0)<350{assert!(s.action(5,0));}
                for op in [45,53,57,58,63,64,65,66,67]{assert!(s.action(op,0));}
                assert!(s.action(28,144));assert!(s.action(11,0));assert!(s.action(11,0));
                let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==144).map(|i|de_f_status(101,i)).unwrap();
                assert!(s.action(39,id));assert!(s.action(50,0));assert!(s.action(69,0));
            }
            if name=="engine-service"{
                while de_f_status(18,0)<350{assert!(s.action(5,0));}
                for op in [45,53,57,58,63,64,65,66]{assert!(s.action(op,0));}
                assert!(s.action(28,132));assert!(s.action(11,0));assert!(s.action(11,0));
                let id=(0..de_f_status(100,0)).find(|&i|de_f_status(102,i)==132).map(|i|de_f_status(101,i)).unwrap();
                assert!(s.action(39,id));assert!(s.action(50,0));
            }
            if name=="race-turbo"{
                assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));for _ in 0..1200{assert!(s.tick(0,100));}
            }
            if name=="loss"{
                assert!(s.action(1,de_f_status(3,0)));assert!(s.tick(1,100));assert!(s.tick(2,100));
                for _ in 0..3000{if de_f_status(1,0)==0{break}assert!(s.tick(0,0));}
                assert_eq!(de_f_status(0,0),5,"loss fixture is a genuine terminal pass");
            }
            if name=="champ-failed"{
                assert!(s.action(2,1));
                for _ in 0..3{
                    assert!(s.action(3,0));assert!(s.tick(1,0));
                    for _ in 0..12000{if de_f_status(1,0)==0{break}assert!(s.tick(0,0));}
                    assert_eq!(de_f_status(1,0),0);
                }
                assert_eq!(de_f_status(46,0)&1,0);
            }
            if name=="mystery-reveal"{
                let id=(0..de_f_status(2,0)).map(|i|de_f_status(3,i)).find(|id| (0..20).any(|k|de_f_status(64,k)==*id&&de_f_status(65,k)==4)).expect("actual reachable mystery");
                assert!(s.action(34,id));
                let award=de_f_status(141,id);
                app.message=match award{1|2=>format!("+{} crédits",de_f_status(142,award-1)),3=>"Kit de réparation complet".into(),4=>format!("+{} crédits",de_f_status(142,2)),1001..=1420=>reward_ui::card_name(award-1000).into(),_=>panic!("mystery missing")};
                app.mystery_reveal=true;
            }
            app.saves.push(s);app.current=Some(0);
            app.route=Some(std::sync::Arc::new(route_ui::Route::read()));
            app.fixture_route_hover=match name{"map-hover"=>Some(0),"map-hover-challenge"=>Some(3),"map-hover-mystery"=>Some(4),_=>None};
            match name{
                "slots"|"delete-confirm"=>{app.current=None;let mut old=Save::new("Sauvegarde ancienne".into(),123,1,0);old.rules_version=8;app.saves.push(old);if name=="delete-confirm"{app.delete=Some(0);}}
                "race"=>{assert_eq!(de_f_action(1,de_f_status(3,0)),1);}
                "receipt"|"draft"|"draft-expanded"|"draft-block"|"loss"=>{app.race=race_ui::RaceView::fixture_result(matches!(name,"draft"|"draft-expanded"|"draft-block"));if name=="draft-block"{app.race.fixture_block();}}
                "vehicles"=>app.garage_tab=1,
                "driver"=>app.garage_tab=7,
                "bonus"=>app.garage_tab=9,
                "progression"=>app.garage_tab=10,
                "preparation"=>app.garage_tab=8,
                "ecu-stock"|"ecu-programmable"=>app.garage_tab=11,
                "intake-manifold"=>{app.garage_tab=6;app.parts.fixture_intake();},"airpath"=>{app.garage_tab=6;app.parts.fixture_airpath();},"engine-service"=>{app.garage_tab=6;app.parts.fixture_service();},"boost-control"=>{app.garage_tab=6;app.parts.fixture_boost_control();},
                "deliveries"=>app.parts.reset(parts_ui::View::Orders),
                "paint"=>app.garage_tab=2,"paint-picker"=>{app.garage_tab=2;app.paint.open_fixture(0,0,profile::custom_paint([151,77,207]));},"dyno-nitrous"=>{app.garage_tab=3;app.dyno=Some(dyno_ui::Dyno::fixture_nitrous(&cc.egui_ctx));},"dyno"|"dyno-hub"=>{app.garage_tab=3;app.dyno=Some(if name=="dyno-hub"{dyno_ui::Dyno::fixture_mode(&cc.egui_ctx,true)}else{dyno_ui::Dyno::fixture_completed(&cc.egui_ctx)});},"diagnostic"=>app.garage_tab=4,"maintenance"=>app.garage_tab=5,
                "cooling-upgrades"=>{app.garage_tab=6;app.parts.open_category(11);},
                "dyno-cooled"=>{app.garage_tab=3;app.dyno=Some(dyno_ui::Dyno::fixture_completed(&cc.egui_ctx));},
                "fuel-upgrades"=>{app.garage_tab=6;app.parts.open_category(10);},
                "induction-turbo"|"induction-blower"=>{app.garage_tab=6;app.parts.open_category(8);},
                "dyno-turbo"=>{app.garage_tab=3;app.dyno=Some(dyno_ui::Dyno::fixture_completed(&cc.egui_ctx));},
                "parts"=>{app.garage_tab=6;app.parts.reset(parts_ui::View::Inventory);}
                "market"=>{app.parts.fixture_market();}
                "market-confirm"=>{app.parts.fixture_confirmation();}
                "settings"=>{app.reset_seed=seed.to_string();if reset_confirmation{app.pending_reset=Some((0,seed));}}
                _=>{}
            }
        }
        if demo_instruments{app.race.fixture_instruments();}
        if let Some((edge,age))=paper_variant{app.race.fixture_paper(edge,age);}
        app.name="Sauvegarde 1".into();app.seed="450".into();app.difficulty=1;app.assists=0;app.time=2.;app.scene_time=1.;
        cc.egui_ctx.set_pixels_per_point(1.);app
    }
    #[cfg(not(target_arch="wasm32"))]
    pub fn capture_fixture(cc:&eframe::CreationContext<'_>,name:&str,path:std::path::PathBuf)->Self{
        let mut app=Self::fixture(cc,name);app.capture=Some((path,0));app
    }
    fn change(&mut self,scene:Scene){
        if self.scene==Scene::Race&&scene!=Scene::Race{self.sound.silence();}if self.scene==Scene::Garage&&scene!=Scene::Garage&&self.garage_tab==3{self.leave_dyno();}if scene==Scene::Title&&!matches!(self.scene,Scene::Title|Scene::Slots|Scene::Create|Scene::History|Scene::Starter){self.resume_scene=self.scene;}self.parts.close_modal();self.paint.close_modal();self.front_from=self.scene;self.scene=scene;self.scene_time=0.;self.nav=None;self.drive=None;self.mystery_reveal=false;self.message.clear();self.delete=None;self.pending_reset=None;self.slot_summary_page=None;self.slot_summaries.clear();self.slot_page=0;self.slot_archives=false;self.migration_from=None;self.motion.clear();
        if scene==Scene::Create&&self.front_from!=Scene::Starter{self.starter.clear();self.name=default_name(&self.saves);self.seed=random_seed().to_string();self.difficulty=1;self.assists=0;self.meta=false;self.starter_model=1;}
    }
    fn open(&mut self,index:usize){if let Some(s)=self.saves.get(index){if start_save(s){self.sound.vehicle(de_f_status(400,0),de_f_status(15,0));self.sound.silence();self.parts.reset(parts_ui::View::Inventory);self.current=Some(index);self.garage_tab=0;if de_f_status(1,0)!=0||de_f_status(23,0)!=0||de_f_status(0,0)==5{self.race_origin=Self::origin(s);self.race=if de_f_status(1,0)==0{race_ui::RaceView::restored()}else{race_ui::RaceView::default()};self.change(Scene::Race);}else if de_f_status(0,0)==6{self.change(Scene::Champ);}else{self.change(Scene::Garage);}}else{if let Some(previous)=self.current.and_then(|i|self.saves.get(i)){let _=previous.restore();}self.message="Sauvegarde incompatible : impossible de rejouer cette carrière.".into();}}}
    fn origin(s:&Save)->Scene{if s.events.iter().rev().find_map(|e|match e{profile::Event::Action(op,_) if matches!(op,1|3)=>Some(*op),_=>None})==Some(3){Scene::Champ}else{Scene::Map}}
    fn return_from_race(&mut self){if self.race_origin==Scene::Map{self.route=Some(std::sync::Arc::new(route_ui::Route::read()));}self.change(self.race_origin);}
    fn run_action(&mut self,frame:&mut eframe::Frame,op:u32,arg:u32)->bool{
        if self.fixture{return false}
        if self.current.and_then(|i|self.saves.get_mut(i)).is_some_and(|s|s.action(op,arg)){
            self.sound.vehicle(de_f_status(400,0),de_f_status(15,0));self.store(frame);self.message.clear();true
        }else{self.message="Action non disponible.".into();false}
    }
    fn leave_dyno(&mut self){if let Some(v)=self.dyno.as_mut(){v.leave();}self.sound.silence();}
    fn refresh_slot_summaries(&mut self,offset:usize,n:usize){
        if self.slot_summary_page==Some(self.slot_page)&&self.slot_summaries.len()==n{return}
        self.slot_summary_page=Some(self.slot_page);self.slot_summaries=vec![None;n];
        let active=self.current.and_then(|i|self.saves.get(i));
        let active_cost=active.map_or(0,slot_summary_ticks);
        let mut remaining=SLOT_SUMMARY_TICKS.saturating_sub(active_cost);
        let mut replayed=false;
        for i in 0..n{
            let Some(s)=self.saves.get(offset+i).filter(|s|s.valid())else{continue};
            if self.current==Some(offset+i)&&!replayed{self.slot_summaries[i]=Some(live_slot_summary());continue}
            let cost=slot_summary_ticks(s);
            if cost>remaining||active_cost>SLOT_SUMMARY_TICKS{continue}
            remaining-=cost;replayed=true;
            if s.restore(){self.slot_summaries[i]=Some(live_slot_summary());}
        }
        // Read only the canonical status fields. Restore the suspended
        // active session before any later gameplay or menu navigation.
        if replayed{if let Some(s)=active{if !s.restore(){self.current=None;self.message="Sauvegarde incompatible".into();}}}
    }
    fn open_settings(&mut self){self.reset_seed=self.current.and_then(|i|self.saves.get(i)).map_or(String::new(),|s|s.seed.to_string());self.settings_origin=self.scene;self.sound.silence();self.change(Scene::Settings);}
    fn touch_preferences(&mut self,ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout){
        let key=Id::new("touch-preference-preview-assets");
        let textures=ctx.data(|d|d.get_temp::<Vec<TextureHandle>>(key)).unwrap_or_else(||{
            let files=[include_bytes!("../assets/touch/round.png").as_slice(),include_bytes!("../assets/touch/barrel.png").as_slice(),include_bytes!("../assets/touch/pear.png").as_slice(),include_bytes!("../assets/touch/floor.png").as_slice(),include_bytes!("../assets/touch/suspended.png").as_slice()];
            let v=files.into_iter().enumerate().map(|(i,bytes)|sprite::texture(ctx,&format!("control preview {i}"),image::load_from_memory(bytes).expect("bundled touch atlas").into_rgba8())).collect::<Vec<_>>();
            ctx.data_mut(|d|d.insert_temp(key,v.clone()));v
        });
        txt(p,l,68.,192.,54.,"Commandes tactiles",WHITE,TextRole::Display);
        txt(p,l,68.,286.,20.,"POMMEAU · TRANSMISSION MANUELLE",DIM,TextRole::Kicker);
        txt(p,l,1120.,286.,20.,"PÉDALE D’ACCÉLÉRATEUR",DIM,TextRole::Kicker);
        ui_layout::divider(p,l,68.,1850.,323.,Color32::from_rgb(55,73,85));
        for (i,label) in ["Boule","Cylindre","Ergonomique","Plancher","Suspendue"].into_iter().enumerate(){
            let (x,w,selected,cols,rows,pose)=if i<3{(68.+i as f32*340.,324.,self.units.touch_knob==i as u8,5.,4.,7.)}else{(1120.+(i-3)as f32*369.,350.,self.units.touch_pedal==(i-3)as u8,5.,1.,0.)};
            let r=l.rect(x,344.,w,568.);
            let click=nav_ui::interact(ui,r,Id::new(("touch-preview-card",i)),Sense::click());
            let color=if selected{GREEN}else if click.hovered(){WHITE}else{DIM};
            p.rect_filled(r,3.*l.scale,if selected{Color32::from_rgb(31,55,51)}else{Color32::from_rgb(21,34,44)});
            p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,color),StrokeKind::Inside);
            let tex=&textures[i];let aspect=(tex.size()[0]as f32/cols)/(tex.size()[1]as f32/rows);
            let area=l.rect(x+15.,375.,w-30.,438.);
            let width=area.width().min(area.height()*aspect);
            let ux=pose%cols;let uy=(pose/cols).floor();
            p.image(tex.id(),Rect::from_center_size(area.center(),vec2(width,width/aspect)),Rect::from_min_max(pos2(ux/cols,uy/rows),pos2((ux+1.)/cols,(uy+1.)/rows)),WHITE);
            p.text(l.pos(x+w/2.,870.),Align2::CENTER_CENTER,label,l.font(22.,TextRole::Strong),color);
            if click.clicked(){if i<3{self.units.touch_knob=i as u8;}else{self.units.touch_pedal=(i-3)as u8;}}
        }
        txt(p,l,68.,960.,22.,"Apparence uniquement : les performances et les rapports ne changent pas.",DIM,TextRole::Body);
    }
    fn sound_settings(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,DARK);
        if self.session_header(ctx,ui,p,l,Some(self.settings_origin)){return}
        let wide=l.wide();
        let tab_key=Id::new("mobile-settings-tab");
        let mut tab=ctx.data(|d|d.get_temp::<usize>(tab_key)).unwrap_or(0);
        if wide{
            for(i,label)in ["Son","Affichage et unités","Commandes tactiles","Session"].into_iter().enumerate(){
                if ui_style::session_tab(ui,p,l,l.row(68.,99.,310.,52.,6.,i),("settings-tab",i),label,tab==i){tab=i;ctx.data_mut(|d|d.insert_temp(tab_key,tab));}
            }
            ui_style::tab_rule(p,l);
        }
        let mut changed=false;
        if !wide||tab==0{
        let l=if wide{Layout{origin:l.origin+vec2(0.,65.*l.scale),..l}}else{l};
        txt(p,l,125.,135.,54.,"SON",GREEN,TextRole::Display);
        let r=l.rect(125.,224.,565.,56.);
        if ui_style::toggle_sized(ui,p,l,r,Id::new("audio-enable"),"Activer le son",self.sound.prefs.enabled,false,true,ui_style::ControlDensity::Large.toggle()){self.sound.prefs.enabled=!self.sound.prefs.enabled;changed=true;}
        for (n,label,val) in [(0,"Volume général",&mut self.sound.prefs.master),(1,"Moteur et échappement",&mut self.sound.prefs.engine)]{
            let y=326.+n as f32*116.;
            txt(p,l,125.,y,25.,label,WHITE,TextRole::Body);
            p.text(l.pos(690.,y),Align2::RIGHT_TOP,format!("{} %",*val),l.font(25.,TextRole::Body),GREEN);
            let rr=l.rect(125.,y+51.,565.,26.);
            if let Some(v)=ui_style::slider(ui,p,l,rr,Id::new(("audio-level",n)),*val as f32/100.,true,0.01,false){let new=(v*100.).round()as u32;if *val!=new{*val=new;changed=true;}}

        }
        if !self.fixture {let audio=self.sound.status();if audio.is_failure(){
            let warning=Color32::from_rgb(239,179,124);
            txt(p,l,125.,568.,17.,audio.message(),warning,TextRole::Strong);
        }}
        }
        let prior=self.units;
        if !wide||tab==1{
        let l=if wide{Layout{origin:l.origin+vec2(-825.*l.x_scale,65.*l.scale),..l}}else{l};
        txt(p,l,950.,135.,54.,"AFFICHAGE ET UNITÉS",GREEN,TextRole::Display);
        let choices:[(&str,&[&str],u8);5]=[("Distance de piste",&["Mètres","Milles","Pieds"],self.units.distance),("Vitesse",&["km/h","mph"],self.units.speed),("Couple",&["N·m","lb·pi"],self.units.torque),("Puissance",&["hp","kW","ch"],self.units.power),("Suralimentation",&["psi","bar","kPa"],self.units.boost)];
        for (i,(label,options,selected)) in choices.into_iter().enumerate(){let y=224.+i as f32*96.;txt(p,l,950.,y,22.,label,WHITE,TextRole::Body);for(j,name)in options.iter().enumerate(){if ui_style::button(ui,p,l,l.row(950.,y+31.,204.,45.,17.,j),("unit",i,j),name,ui_style::ControlSpec::new(ui_style::ButtonRole::Segment).density(ui_style::ControlDensity::Large).skin(ui_style::ButtonSkin::FlatSegment).selected(selected==j as u8)){match i{0=>self.units.distance=j as u8,1=>self.units.speed=j as u8,2=>self.units.torque=j as u8,3=>self.units.power=j as u8,4=>self.units.boost=j as u8,_=>{}}}}}
        }
        if wide&&tab==2{self.touch_preferences(ctx,ui,p,l);}
        if !wide{
        txt(p,l,950.,700.,19.,"Pommeau tactile",WHITE,TextRole::Body);txt(p,l,1400.,700.,19.,"Pédale tactile",WHITE,TextRole::Body);
        for (j,label) in ["Boule","Cylindre","Ergonomique"].into_iter().enumerate(){if ui_style::button(ui,p,l,l.row(950.,732.,138.,46.,8.,j),("touch-knob",j),label,ui_style::ControlSpec::new(ui_style::ButtonRole::Segment).density(ui_style::ControlDensity::Large).skin(ui_style::ButtonSkin::FlatSegment).selected(self.units.touch_knob==j as u8)){self.units.touch_knob=j as u8;}}
        for (j,label) in ["Plancher","Suspendue"].into_iter().enumerate(){if ui_style::button(ui,p,l,l.row(1400.,732.,175.,46.,10.,j),("touch-pedal",j),label,ui_style::ControlSpec::new(ui_style::ButtonRole::Segment).density(ui_style::ControlDensity::Large).skin(ui_style::ButtonSkin::FlatSegment).selected(self.units.touch_pedal==j as u8)){self.units.touch_pedal=j as u8;}}
        }
        if changed{self.sound.prefs_changed();self.sound.unlock(if self.current.is_some(){de_f_status(400,0)}else{1},if self.current.is_some(){de_f_status(15,0)}else{0});}
        if changed||prior!=self.units{if let Some(s)=frame.storage_mut(){self.sound.prefs.save(s);self.units.save(s);s.flush();}ctx.request_repaint();}
        if !wide||tab==3{
        if self.journal.failure()==Some(journal_storage::Failure::Write)&&self.pending_reset.is_none()&&garage_ui::small(ui,p,l,l.rect(950.,948.,425.,46.),"retry-save","Réessayer la sauvegarde",true,false){self.store(frame);ctx.request_repaint();}
        if self.current.is_some()&&de_f_status(1,0)!=0&&garage_ui::small(ui,p,l,l.rect(950.,830.,425.,52.),"resume-race","Reprendre la course",true,true){self.enter_race(ctx);return}
        if let Some(save)=self.current.and_then(|i|self.saves.get(i)){
            let l=if wide{Layout{origin:l.origin-vec2(0.,355.*l.scale),..l}}else{l};
            let difficulty=["Facile","Moyen","Difficile"][save.difficulty.min(2)as usize];let assist=match save.assists{0=>"Aucune",1=>"Départ automatique",2=>"Vitesses automatiques",_=>"Départ et vitesses automatiques"};
            txt(p,l,125.,600.,29.,"SESSION",GREEN,TextRole::Heavy);txt(p,l,125.,646.,22.,format!("{} · {} · Aides : {}",save.name,difficulty,assist),DIM,TextRole::Body);txt(p,l,125.,677.,18.,if save.meta{"Avec méta-progression · Réglages verrouillés"}else{"Sans méta-progression · Réglages verrouillés"},DIM,TextRole::Body);
            txt(p,l,125.,740.,20.,"Seed de la nouvelle tentative",WHITE,TextRole::Body);
            let r=l.rect(125.,776.,505.,51.);
            if self.pending_reset.is_none(){Self::field(ui,p,l,r,&mut self.reset_seed,10,"reset-seed");}
            else{p.rect_filled(r,2.*l.scale,DARK);txt(p,l,137.,791.,20.,&self.reset_seed,WHITE,TextRole::Strong);p.line_segment([r.left_bottom(),r.right_bottom()],Stroke::new(l.scale,Color32::from_rgb(106,133,138)));}
            if ui_style::copy_button(ui,p,l,l.rect(640.,776.,50.,50.),Id::new("copy-reset-seed"),self.copied>0.){ctx.copy_text(self.reset_seed.clone());self.copied=1.5;}
            let seed=self.reset_seed.parse::<u32>().ok();
            if garage_ui::small(ui,p,l,l.rect(125.,851.,565.,54.),"new-run","Lancer une nouvelle tentative",seed.is_some()&&de_f_status(1,0)==0,false){
                if let (Some(i),Some(seed))=(self.current,seed){self.starter_model=self.saves[i].starter_model;self.pending_reset=Some((i,seed));ctx.memory_mut(|m|{if let Some(id)=m.focused(){m.surrender_focus(id)}});ctx.request_repaint();}
            }
        }
        }
        if let Some((i,seed))=self.pending_reset{
            let panel=l.rect(420.,238.,1080.,610.);
            let danger=Color32::from_rgb(219,134,125);ui_style::modal(ctx,p,l,panel,danger,184);
            txt(p,l,470.,280.,32.,"RECOMMENCER LA RUN ?",WHITE,TextRole::Display);
            txt(p,l,470.,335.,22.,"La progression de cette tentative sera effacée.",DIM,TextRole::Body);
            txt(p,l,470.,370.,19.,format!("Nouvelle seed : {seed}"),WHITE,TextRole::Strong);
            txt(p,l,470.,402.,18.,if self.saves.get(i).is_some_and(|s|s.meta){"Réglages et XP pilote conservés."}else{"Réglages conservés · XP pilote réinitialisée."},DIM,TextRole::Body);
            let cancel=ui_style::button(ui,p,l,l.rect(1130.,740.,290.,64.),"reset-cancel","Annuler",ui_style::ControlSpec::new(ui_style::ButtonRole::Secondary).density(ui_style::ControlDensity::Standard));
            let close=ui_style::close_button(ui,p,l,panel,"reset-close");
            // Register Cancel first: keyboard/controller default is safe.
            if cancel||close{self.pending_reset=None;ctx.request_repaint();return;}
            txt(p,l,470.,446.,18.,"La voiture sera choisie à l'étape suivante.",GREEN,TextRole::Strong);
            if ui_style::button(ui,p,l,l.rect(800.,740.,290.,64.),"reset-confirm","Choisir une voiture",ui_style::ControlSpec::new(ui_style::ButtonRole::Danger).density(ui_style::ControlDensity::Standard)){
                if self.current==Some(i)&&de_f_status(1,0)==0&&!self.fixture{
                    self.open_starter(seed,starter_ui::Origin::Retry{slot:i,previous:Scene::Settings});
                }
            }
        }
    }
    fn save_journal(&mut self)->bool{
        if self.fixture{return true}
        if !self.journal.persist_with_archives(&self.saves,&self.archives){return false}
        self.pending_legacy_deletions.retain(|s|!profile::delete_legacy_slot(s));
        if !self.pending_legacy_deletions.is_empty(){self.journal.mark_write_failure();return false}
        true
    }
    fn store(&mut self,_frame:&mut eframe::Frame)->bool{self.save_journal()}
    fn prepare_migration(&mut self,index:usize){
        if !self.journal.writable(){return}
        let Some(archive)=self.archives.get(index)else{return};
        let Some(new)=archive.migration_fresh(random_seed())else{return};
        self.change(Scene::Create);
        self.name=new.name;self.seed=new.seed.to_string();self.difficulty=new.difficulty;self.assists=new.assists;
        self.meta=true;self.starter_model=new.starter_model;self.migration_from=Some(index);
    }
    fn create(&mut self,frame:&mut eframe::Frame) {
        if !self.journal.writable(){self.message="Sauvegardes inaccessibles; aucune modification.".into();return}
        let Ok(seed)=self.seed.parse::<u32>() else{self.message="Seed invalide (0–4294967295)".into();return};
        let name=self.name.trim();if name.is_empty() || name.chars().count()>32 {self.message="Nom requis (32 caractères maximum)".into();return}
        let mut s=Save::new_with_economy(name.into(),seed,self.difficulty,self.assists,profile::NEW_ECONOMY);s.meta=self.meta;
        if !s.select_new_starter(self.starter_model){self.message="Offre non disponible pour cette seed.".into();return}
        if let Some(i)=self.migration_from{
            let Some((xp,points,levels))=self.archives.get(i).and_then(Save::migration_bank)else{self.message="Acquis déjà transférés ou incompatibles.".into();return};
            if !s.meta||s.assists!=self.archives[i].assists{return}
            s.start_xp=xp;s.start_progression_points=points;s.start_progression_levels=levels;
        }
        if !s.restore_new_run(){if let Some(previous)=self.current.and_then(|i|self.saves.get(i)){let _=previous.restore();}self.message="Impossible de créer la sauvegarde".into();return}
        if let Some(i)=self.migration_from{
            self.saves.push(s);self.archives[i].migration_claimed=true;
            // One storage commit records both the new career and the consumed
            // carry. On failure restore the old in-memory state, never replay
            // the archive and never consume the bank on its own.
            if !self.store(frame){
                self.saves.pop();self.archives[i].migration_claimed=false;
                if let Some(previous)=self.current.and_then(|i|self.saves.get(i)){let _=previous.restore();}
                self.message="Transfert non enregistré. Réessayer.".into();return
            }
        }else{self.saves.push(s);if !self.store(frame){self.saves.pop();if let Some(previous)=self.current.and_then(|i|self.saves.get(i)){let _=previous.restore();}self.message="Sauvegarde non enregistrée. Réessayer.".into();return}}
        self.sound.vehicle(de_f_status(400,0),de_f_status(15,0));self.current=Some(self.saves.len()-1);self.garage_tab=0;self.starter.clear();self.change(Scene::Garage);
    }
    fn button(&mut self,ui:&mut Ui,p:&Painter,l:Layout,id:usize,r:Rect,label:&str,dt:f32,_keyboard:bool)->bool {
        self.button_enabled(ui,p,l,id,r,label,dt,true)
    }
    fn button_enabled(&mut self,ui:&mut Ui,p:&Painter,l:Layout,id:usize,r:Rect,label:&str,dt:f32,enabled:bool)->bool{
        let Some(c)=ui_style::control(ui,p,r,Id::new(("game-button",id)),ui_style::ControlSpec::new(ui_style::ButtonRole::Secondary).enabled(enabled))else{return false};
        let selected=c.state.hot;
        let m=&mut self.motion.entry(Id::new(("game-button",self.scene as u8,id))).or_default();
        let launch=self.scene==Scene::Create&&id==5;
        let kind=if launch{ui_style::Sweep::Launch}else if self.scene==Scene::Title{ui_style::Sweep::Gloss}else if self.scene==Scene::Slots{ui_style::Sweep::Momentum}else{ui_style::Sweep::Dialog};
        kind.advance(m,selected,dt);ui_style::sweep(p,r,l,m,kind);
        let k=smooth(m.value);let col=if enabled{if self.scene==Scene::Slots{mix(WHITE,Color32::from_rgb(238,245,221),k)}else if launch{DARK}else{mix(WHITE,DARK,k)}}else{DIM};
        if self.scene==Scene::Title{let style=ui_type::TypeStyle::MENU_ACTION;let g=ui_type::galley(p,l,label,style.size,style.role,style.tracking,col);let y=r.center().y-g.size().y/2.;p.galley(pos2(r.left()+20.*l.scale,y),g,col);}
        else{p.text(r.left_center()+vec2(20.*l.scale,0.),Align2::LEFT_CENTER,label,ui_type::font(l,if launch{15.2}else{16.},if launch{TextRole::Body}else{TextRole::Strong}),col);}
        if launch {ui_style::icon(p,Rect::from_center_size(r.right_center()-vec2(20.*l.scale,0.),Vec2::splat(18.*l.scale)),ui_style::Icon::Arrow,col);}
        c.clicked()
    }
    fn back(&mut self,ui:&mut Ui,p:&Painter,l:Layout)->bool{Self::back_at(ui,p,l,l.rect(125.,62.,44.,44.),true)}
    fn back_at(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,enabled:bool)->bool{
        let Some(control)=ui_style::control(ui,p,r,Id::new("back"),ui_style::ControlSpec::new(ui_style::ButtonRole::Navigation).enabled(enabled))else{return false};let b=&control.hit;
        let s=l.scale;
        // Preserve the approved legacy button's dark graduated face, inset
        // lower bevel, and precise 24-unit chevron-and-shaft vector.
        let (top,bottom,border)=if b.is_pointer_button_down_on(){
            (Color32::from_rgb(17,27,38),Color32::from_rgb(17,27,38),Color32::from_rgb(191,206,215))
        }else if b.hovered()||b.has_focus(){
            (Color32::from_rgb(53,73,90),Color32::from_rgb(25,39,54),Color32::from_rgb(191,206,215))
        }else{
            (Color32::from_rgb(39,56,70),Color32::from_rgb(17,27,38),Color32::from_rgb(132,154,168))
        };
        p.rect_filled(r,4.*s,bottom);
        gradient(p,r.shrink(2.*s),top,bottom,true);
        p.rect_stroke(r,4.*s,Stroke::new(s.max(1.),border),StrokeKind::Inside);
        p.line_segment([r.left_bottom()+vec2(3.,-2.)*s,r.right_bottom()+vec2(-3.,-2.)*s],Stroke::new(3.*s,Color32::from_rgb(77,99,116)));
        let q=r.center();
        let coords=[(2.,12.),(11.,3.),(14.2,6.2),(10.65,9.75),(22.,9.75),(22.,14.25),(10.65,14.25),(14.2,17.8),(11.,21.)];
        let mut mesh=Mesh::default();
        for (x,y) in coords {mesh.colored_vertex(q+vec2(x-12.,y-12.)*(1.35*r.height()/60.),WHITE);}
        for [a,b,c] in [[0,1,2],[0,2,3],[0,3,6],[0,6,7],[0,7,8],[3,4,5],[3,5,6]] {mesh.add_triangle(a,b,c);}
        p.add(Shape::mesh(mesh));
        control.clicked()
    }
    fn field(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,value:&mut String,limit:usize,id:&'static str){
        // The Rust text editor allocates the exact outer rectangle: its
        // cursor, selection, and text galley all share the centered line.
        p.rect_filled(r,2.*l.scale,DARK);
        let pad=(12.*l.scale).round().clamp(3.,120.) as i8;
        let response=ui.put(r,TextEdit::singleline(value).id(Id::new(id))
            .font(l.font(if id.starts_with("save-"){16.}else{20.},TextRole::Strong)).margin(Margin::symmetric(pad,0))
            .desired_width((r.width()-2.*f32::from(pad)).max(24.))
            .min_size(r.size()).vertical_align(Align::Center)
            .text_color(WHITE).char_limit(limit).frame(false));
        nav_ui::editor(&response);
        let stroke=if response.has_focus()||nav_ui::focused_rect(ui.ctx()).is_some_and(|v|v==response.rect){Stroke::new(2.*l.scale,GREEN)}
            else{Stroke::new(l.scale.max(1.),Color32::from_rgb(106,133,138))};
        p.line_segment([r.left_bottom(),r.right_bottom()],stroke);
    }
    fn car(&self,p:&Painter,l:Layout){
        let intro=1.-(1.-(self.time/1.42).clamp(0.,1.)).powi(3);
        let distance=(1.-intro)*2300.;
        let pose=|scene|if scene==Scene::Title{(1080.,765.,510.,255.)}else{(940.,865.,545.,189.)};
        let (w0,x0,y0,t0)=pose(self.front_from);let (w1,x1,y1,t1)=pose(self.scene);
        let k=if self.fixture{1.}else{1.-(1.-(self.scene_time/0.42).clamp(0.,1.)).powi(3)};
        let w=w0+(w1-w0)*k;let x=x0+(x1-x0)*k;let y=y0+(y1-y0)*k;let tone=t0+(t1-t0)*k;
        let r=l.rect(x-distance,y,w,w*357./963.);let tint=Color32::from_gray(tone.round() as u8);
        let shadow=Rect::from_center_size(r.center_bottom()+vec2(0.,-18.*l.scale),vec2(r.width()*0.89,38.*l.scale));
        for i in (0..10).rev(){p.add(Shape::ellipse_filled(shadow.center(),shadow.size()/2.+Vec2::splat(i as f32*l.scale*4.),Color32::from_black_alpha(12)));}
        self.art.paint(p,r,true,-distance/(w/963.*76.5),tint);
    }
    fn draw(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui) {
        let screen=ui.max_rect();
        #[cfg(target_os="android")]
        let r=android::safe_rect(ctx,screen);
        #[cfg(not(target_os="android"))]
        let r=screen;
        let l=if matches!(self.scene,Scene::Garage|Scene::Market|Scene::Map|Scene::Champ|Scene::Settings|Scene::Starter|Scene::Create){Layout::responsive(r)}else{Layout::new(r)};
        let p=ui.painter().with_clip_rect(if self.touch_enabled{screen}else{l.full()});
        let t=ctx.input(|i|i.time);let dt=if self.fixture{0.}else{self.last_time.map_or(0.,|previous|(t-previous).max(0.) as f32)};self.last_time=Some(t);self.time+=dt;self.scene_time+=dt;self.copied=(self.copied-dt).max(0.);
        let (mouse,moved,pressed,key_up,key_down,key_left,key_right,tab,back_tab,confirm_key,escape)=ctx.input(|i|(i.pointer.hover_pos(),i.pointer.any_pressed()||i.pointer.delta()!=Vec2::ZERO,i.pointer.any_pressed(),i.key_pressed(Key::ArrowUp),i.key_pressed(Key::ArrowDown),i.key_pressed(Key::ArrowLeft),i.key_pressed(Key::ArrowRight),i.key_pressed(Key::Tab),i.modifiers.shift,i.key_pressed(Key::Enter)||i.key_pressed(Key::Space),i.key_pressed(Key::Escape)));
        let pointer=moved||pressed||mouse!=self.last_mouse&&mouse.is_some();self.last_mouse=mouse;
        let editing=nav_ui::editing(ctx);let racing=self.scene==Scene::Race;
        let modal=if self.scene==Scene::Starter&&self.starter.confirm{11}else if self.pending_reset.is_some(){10}else if self.delete.is_some(){1}else if self.parts.has_modal(){2}else if self.paint.has_modal(){8}else if ui_style::dropdown_open(ctx){9}else if self.mystery_reveal{4}else if racing{self.race.nav_layer()}else{0};
        let menu_nav=!racing||matches!(modal,6|7);
        let mut direction=if menu_nav{self.pad_frame.direction}else{input::Direction::None};
        if direction==input::Direction::None{
            direction=if tab{if back_tab{input::Direction::Previous}else{input::Direction::Next}}
                else if !editing&&menu_nav{if key_up{input::Direction::Up}else if key_down{input::Direction::Down}else if key_left{input::Direction::Left}else if key_right{input::Direction::Right}else{input::Direction::None}}else{input::Direction::None};
        }
        if direction!=input::Direction::None&&(self.pad_frame.direction!=input::Direction::None||tab||!editing){ctx.memory_mut(|m|{if let Some(id)=m.focused(){m.surrender_focus(id)}});}

        let slot_scope=if self.scene==Scene::Slots{((self.slot_page as u64)*2+u64::from(self.slot_archives))<<32}else{0};
        let scope=slot_scope+self.scene as u64*1000+(if self.scene==Scene::Garage{self.garage_tab as u64*10}else if self.scene==Scene::Market{self.parts.view as u64*10}else{0})+modal;
        let enter=false; // activation is routed to the registered control only
        nav_ui::begin(ctx,scope,modal!=0,direction,!editing&&confirm_key&&(!racing||modal==5||modal==6||modal==7)||menu_nav&&self.pad_frame.a,pointer,self.scene!=Scene::Map);
        let esc=escape||self.pad_frame.b;
        p.rect_filled(if self.touch_enabled{screen}else{l.full()},0.,if self.touch_enabled&&self.scene==Scene::Map{Color32::from_rgb(11,19,29)}else{DARK});
        if matches!(self.scene,Scene::Title|Scene::Slots|Scene::Create) {
            background(&p,if self.touch_enabled{Layout::backdrop(screen)}else{l});
            if self.scene!=Scene::Create{self.car(&p,l);}
        }
        if esc&&self.scene!=Scene::Title&&!self.mystery_reveal{
            if self.parts.close_modal()||self.paint.close_modal()||ui_style::close_dropdown(ctx){return}
            if self.scene==Scene::Starter{self.starter_back();return}
            if self.pending_reset.take().is_some(){ctx.request_repaint();return}
            if self.delete.take().is_some(){return}
            if self.scene==Scene::Race&&self.race.result_or_finishing(){if escape{self.race.cancel_draft_block();}/* B/receipt handled by the race view. */}
            else if self.scene==Scene::Settings{self.change(self.settings_origin);}
            else if self.scene==Scene::Race{self.leave_race_ui(frame);}
            else if self.scene==Scene::Map{
                self.change(Scene::Garage);
            }else if matches!(self.scene,Scene::Champ|Scene::Market){self.session_back(Scene::Garage);}else{self.change(Scene::Title);}if self.scene!=Scene::Race||!self.race.result_or_finishing(){return;}
        }
        let scene_p=p.clone();
        match self.scene{
            Scene::Title=>{
                p.line_segment([l.pos(125.,328.),l.pos(145.,328.)],Stroke::new(2.*l.scale,GREEN));ui_type::TypeStyle::MENU_KICKER.paint(&p,l,l.pos(155.,316.),"QUART DE MILLE / SOLO",DIM);
                hero(&p,l,132.,282.,204.,"DRAG",DARK);hero(&p,l,125.,275.,204.,"DRAG",WHITE);
                hero(&p,l,132.,429.,204.,"ENGINE",DARK);hero(&p,l,125.,422.,204.,"ENGINE",GREEN);
                if self.button(ui,&p,l,0,l.stack(125.,660.,440.,57.,7.,0),"NOUVELLE SAUVEGARDE",dt,enter){self.change(Scene::Create);}
                if self.button(ui,&p,l,1,l.stack(125.,660.,440.,57.,7.,1),"CHARGER UNE SAUVEGARDE",dt,enter){self.change(Scene::Slots);}
                if self.current.is_some()&&self.button(ui,&p,l,2,l.stack(125.,660.,440.,57.,7.,2),"REPRENDRE LA SESSION",dt,enter){self.change(self.resume_scene);}
                let row=if self.current.is_some(){3}else{2};if self.button(ui,&p,l,3,l.stack(125.,660.,440.,57.,7.,row),"CLASSEMENTS / HISTORIQUE",dt,enter){self.history_view=Default::default();self.change(Scene::History);}
            }
            Scene::Starter=>self.starter_scene(ctx,frame,ui,&p,l),
            Scene::Create=>{
                if self.back(ui,&p,l){let back=if self.migration_from.is_some(){Scene::Slots}else{Scene::Title};self.change(back);return}
                txt(&p,l,181.,80.,11.2,"DRAG ENGINE / CARRIÈRE",DIM,TextRole::Kicker);
                txt(&p,l,125.,119.,81.6,"NOUVELLE",WHITE,TextRole::Display);txt(&p,l,125.,196.,81.6,"SAUVEGARDE",WHITE,TextRole::Display);
                txt(&p,l,125.,310.,16.,"Nom de la sauvegarde",WHITE,TextRole::Strong);
                Self::field(ui,&p,l,l.rect(125.,332.,520.,50.),&mut self.name,32,"save-name");
                txt(&p,l,125.,405.,16.,"Difficulté des rivaux",WHITE,TextRole::Strong);
                for (i,label) in ["Facile","Moyen","Difficile"].iter().enumerate(){
                    let r=l.stack(125.,441.,500.,43.,5.,i);
                    if ui_style::toggle(ui,&p,l,r,Id::new(("difficulty",i)),label,self.difficulty==i as u32,true){self.difficulty=i as u32;}
                }
                ui_layout::divider(&p,l,125.,860.,596.,Color32::from_rgb(55,73,84));
                txt(&p,l,125.,611.,16.,"Aides au pilotage",WHITE,TextRole::Strong);
                for(i,label)in ["Départ automatique","Changement de vitesse automatique"].iter().enumerate(){
                    let r=l.stack(125.,645.,540.,40.,5.,i);
                    if ui_style::toggle(ui,&p,l,r,Id::new(("assist",i)),label,self.assists&(1<<i)!=0,false)&&self.migration_from.is_none(){self.assists^=1<<i;}
                }
                txt(&p,l,650.,611.,16.,"Méta-progression",WHITE,TextRole::Strong);
                if ui_style::toggle(ui,&p,l,l.rect(650.,645.,210.,40.),Id::new("meta-progression"),"Conserver les acquis",self.meta,false)&&self.migration_from.is_none(){self.meta=!self.meta;}
                if self.migration_from.is_some(){txt(&p,l,125.,725.,12.,"Aides et méta-progression verrouillées",DIM,TextRole::Body);}
                ui_layout::divider(&p,l,125.,860.,742.,Color32::from_rgb(55,73,84));
                txt(&p,l,125.,754.,16.,"Seed du parcours",WHITE,TextRole::Strong);
                Self::field(ui,&p,l,l.rect(125.,786.,440.,50.),&mut self.seed,10,"save-seed");
                if ui_style::copy_button(ui,&p,l,l.rect(577.,786.,50.,50.),Id::new("copy-seed"),self.copied>0.){ctx.copy_text(self.seed.clone());self.copied=1.5;}
                txt(&p,l,960.,310.,22.,"PROCHAINE ÉTAPE",GREEN,TextRole::Heavy);
                txt(&p,l,960.,352.,35.,"Choisir une voiture",WHITE,TextRole::Display);
                txt(&p,l,960.,412.,21.,format!("Budget initial : {}",profile::NEW_ECONOMY.format(profile::NEW_ECONOMY.starter_budget())),WHITE,TextRole::Strong);
                txt(&p,l,960.,462.,20.,"Six offres déterminées par la seed.",DIM,TextRole::Body);
                txt(&p,l,960.,497.,20.,"L'argent restant pourra servir à la préparation.",DIM,TextRole::Body);
                let valid_seed=self.seed.parse::<u32>().ok();
                if self.starter.seed().is_some()&&self.starter.seed()!=valid_seed{self.starter.clear();}
                let valid=valid_seed.is_some()&&!self.name.trim().is_empty()&&self.name.trim().chars().count()<=32;
                if valid_seed.is_none(){txt(&p,l,650.,798.,16.,"Seed invalide (0–4294967295)",Color32::LIGHT_RED,TextRole::Strong);}
                else if !valid{txt(&p,l,125.,840.,16.,"Nom requis (32 caractères maximum)",Color32::LIGHT_RED,TextRole::Strong);}
                if self.button_enabled(ui,&p,l,5,l.rect(125.,862.,305.,44.),"Choisir ma voiture",dt,valid){
                    if let Some(seed)=valid_seed{self.open_starter(seed,starter_ui::Origin::Create);}
                }
                if self.migration_from.is_some(){txt(&p,l,125.,918.,15.,"Transfert unique : XP et points déjà enregistrés, aucun gain de la run active.",GREEN,TextRole::Body);}
                txt(&p,l,125.,950.,25.,&self.message,Color32::LIGHT_RED,TextRole::Body);
            }
            Scene::Slots=>{
                if self.back(ui,&p,l){self.change(Scene::Title);return}
                txt(&p,l,181.,80.,11.2,"DRAG ENGINE / CARRIÈRE",DIM,TextRole::Kicker);
                txt(&p,l,125.,151.,81.6,"SAUVEGARDES",WHITE,TextRole::Display);
                let modal=self.delete.is_some();
                if garage_ui::small(ui,&p,l,l.rect(125.,242.,300.,38.),"slots-active","Actives",!modal,!self.slot_archives){self.slot_archives=false;self.slot_page=0;}
                if garage_ui::small(ui,&p,l,l.rect(435.,242.,375.,38.),"slots-archives",&format!("Archives ({})",self.archives.len()),!modal,self.slot_archives){self.slot_archives=true;self.slot_page=0;}
                if self.slot_archives{
                    let offset=self.slot_page*8;let n=self.archives.len().saturating_sub(offset).min(8);
                    let mut restart=None;
                    for i in 0..n{
                        let a=&self.archives[offset+i];let y=285.+i as f32*67.;
                        txt(&p,l,143.,y+8.,16.,&a.name,DIM,TextRole::Strong);
                        let status=if a.migration_claimed{"acquis transférés"}else if a.migration_bank().is_some(){"acquis bancarisés transférables"}else{"non jouable"};
                        txt(&p,l,143.,y+31.,12.8,format!("Archivée · Règles v{} · {status}",a.rules_version),DIM,TextRole::Body);
                        if a.migration_bank().is_some()&&garage_ui::small(ui,&p,l,l.rect(605.,y+8.,205.,45.),("archive-fresh",offset+i),"Repartir v29",self.journal.writable(),false){restart=Some(offset+i);}
                        ui_layout::divider(&p,l,125.,810.,y+61.,Color32::from_rgb(61,82,91));
                    }
                    if n==0{txt(&p,l,143.,305.,19.,"Aucune sauvegarde archivée.",DIM,TextRole::Body);}
                    if self.slot_page>0&&self.button(ui,&p,l,40,l.rect(125.,830.,300.,50.),"← PRÉCÉDENT",dt,false){self.slot_page-=1;}
                    if offset+n<self.archives.len()&&self.button(ui,&p,l,41,l.rect(435.,830.,300.,50.),"SUIVANT →",dt,false){self.slot_page+=1;}
                    if let Some(index)=restart{self.prepare_migration(index);}
                }else{
                let offset=self.slot_page*8;let n=self.saves.len().saturating_sub(offset).min(8);self.refresh_slot_summaries(offset,n);
                let modal=self.delete.is_some();
                for i in 0..n {
                    let s=&self.saves[offset+i];let valid=s.valid();let name=s.name.clone();let difficulty=["Facile","Moyen","Difficile"][s.difficulty.min(2) as usize];let assist=match s.assists{0=>"aucune",1=>"départ",2=>"vitesses",_=>"départ + vitesses"};
                    let desc=if valid{format!("{difficulty} · Aides : {assist} · {}",if s.meta{"Méta"}else{"Run"})}else{"Ancienne version · incompatible".into()};
                    let y=285.+i as f32*67.;let r=l.rect(125.,y,610.,61.);let trash=l.rect(745.,y,66.,61.);
                    let row=nav_ui::interact(ui,r,Id::new(("save-row",offset+i)),if valid&&!modal{Sense::click()}else{Sense::hover()});let hot=valid&&!modal&&(row.hovered()||row.has_focus());
                    let m=&mut self.motion.entry(Id::new(("save-row",offset+i))).or_default();ui_style::Sweep::Momentum.advance(m,hot,dt);ui_style::sweep(&p,r,l,m,ui_style::Sweep::Momentum);
                    let k=smooth(m.value);let dx=7.*k;
                    txt(&p,l,143.+dx,y+9.,16.,&name,if valid{WHITE}else{DIM},TextRole::Strong);txt(&p,l,143.+dx,y+31.,12.8,desc,DIM,TextRole::Body);if let Some(summary)=self.slot_summaries.get(i).and_then(|s|s.as_deref()){p.text(l.pos(682.+dx,y+31.),Align2::RIGHT_TOP,summary,l.font(12.8,TextRole::Body),GREEN);}
                    if valid{ui_style::icon(&p,l.rect(703.+dx,y+25.,13.,13.),ui_style::Icon::Chevron,GREEN);}
                    p.line_segment([r.left_bottom(),trash.right_bottom()],Stroke::new(l.scale,Color32::from_rgb(61,82,91)));
                    if row.clicked()&&valid&&!modal{self.open(offset+i);return}
                    let del=nav_ui::interact(ui,trash,Id::new(("save-delete",offset+i)),if !modal{Sense::click()}else{Sense::hover()});let m=&mut self.motion.entry(Id::new(("save-delete",offset+i))).or_default();ui_style::Sweep::Delete.advance(m,!modal&&(del.hovered()||del.has_focus()),dt);ui_style::sweep(&p,trash,l,m,ui_style::Sweep::Delete);ui_style::icon(&p,l.rect(766.,y+19.,25.,25.),ui_style::Icon::Trash,mix(DIM,Color32::from_rgb(255,210,206),smooth(m.value)));if del.clicked()&&!modal{self.delete=Some(offset+i);}
                }
                if n==0{let rr=l.rect(125.,285.,610.,54.);if self.button(ui,&p,l,0,rr,"Nouvelle sauvegarde",dt,enter&&!modal)&&!modal{self.change(Scene::Create);return}ui_style::icon(&p,l.rect(703.,305.,13.,13.),ui_style::Icon::Chevron,GREEN);}
                if self.slot_page>0 && self.button(ui,&p,l,40,l.rect(125.,815.,300.,50.),"← PRÉCÉDENT",dt,false)&&!modal{self.slot_page-=1;self.nav=None;}
                if offset+n<self.saves.len() && self.button(ui,&p,l,41,l.rect(435.,815.,300.,50.),"SUIVANT →",dt,false)&&!modal{self.slot_page+=1;self.nav=None;}
                if !self.message.is_empty(){
                    p.text(l.pos(143.,900.),Align2::LEFT_TOP,&self.message,l.font(16.,TextRole::Strong),Color32::LIGHT_RED);
                }
                if let Some(i)=self.delete{
                    let panel=l.rect(590.,360.,740.,320.);ui_style::modal(ctx,&p,l,panel,Color32::from_rgb(219,134,125),184);
                    txt(&p,l,640.,410.,32.,"SUPPRIMER LA SAUVEGARDE ?",WHITE,TextRole::Display);txt(&p,l,640.,482.,25.,&self.saves[i].name,WHITE,TextRole::Body);txt(&p,l,640.,517.,18.,"Cette action est définitive.",DIM,TextRole::Body);
                    let cancel=ui_style::button(ui,&p,l,l.rect(970.,560.,290.,64.),"delete-cancel","Annuler",ui_style::ControlSpec::new(ui_style::ButtonRole::Secondary).density(ui_style::ControlDensity::Standard));
                    let close=ui_style::close_button(ui,&p,l,panel,"delete-close");
                    if cancel||close{self.delete=None;ctx.request_repaint();return;}
                    if ui_style::button(ui,&p,l,l.rect(640.,560.,290.,64.),"delete-confirm","Supprimer",ui_style::ControlSpec::new(ui_style::ButtonRole::Danger).density(ui_style::ControlDensity::Standard)){let removed=self.saves.remove(i);self.current=self.current.and_then(|cur|if cur==i{None}else if cur>i{Some(cur-1)}else{Some(cur)});self.slot_page=self.slot_page.min(self.saves.len().saturating_sub(1)/8);self.slot_summary_page=None;self.slot_summaries.clear();if removed.legacy_key.is_some(){self.pending_legacy_deletions.push(removed);}
                    else if !removed.history.is_empty()||removed.terminal.is_some(){
                        // Deletion-policy decision remains open: preserve
                        // existing records but never offer the deleted slot for play.
                        let mut archived=removed;archived.archive_only=true;archived.events.clear();self.archives.push(archived);
                    }self.store(frame);self.delete=None;self.nav=None;}
                }
            }
                }
            Scene::Garage=>self.garage(ctx,frame,ui,&p,l,dt),
            Scene::Map=>self.map(ctx,frame,ui,&p,l,dt),
            Scene::Race=>self.race_screen(ctx,frame,ui,&p,l,dt),
            Scene::Champ=>self.championship(ctx,frame,ui,&p,l),
            Scene::Market=>self.market_screen(ctx,frame,ui,&p,l),
            Scene::Settings=>self.sound_settings(ctx,frame,ui,&p,l),
            Scene::History=>self.history_screen(ctx,frame,ui,&p,l),
            Scene::UiKit=>ui_style::kit(ctx,ui,&p,l),
            Scene::UiKitVariants=>ui_style::kit_variants(ctx,ui,&p,l),
            Scene::UiKitDialogs=>ui_style::kit_dialogs(&p,l),
            Scene::RewardCatalog=>{if self.race_art.is_none(){self.race_art=Some(race_ui::RaceArt::new(ctx));}self.race_art.as_ref().unwrap().reward_catalog(&p,l);},
        }
        // Fade-in scene content, not a DOM transition. A consistent GPU overlay
        // eases away at every navigation and never changes the hitboxes.
        if self.scene_time<0.2 {scene_p.rect_filled(scene_p.clip_rect(),0.,Color32::from_black_alpha(((1.-smooth(self.scene_time/0.2))*110.) as u8));}
        if !self.fixture {if let Some(failure)=self.journal.failure(){
            let warning=l.rect(512.,94.,896.,43.);
            scene_p.rect_filled(warning,3.*l.scale,Color32::from_rgb(63,36,29));
            scene_p.rect_stroke(warning,3.*l.scale,Stroke::new(l.scale,Color32::from_rgb(227,157,111)),StrokeKind::Inside);
            scene_p.text(warning.center(),Align2::CENTER_CENTER,failure.message(),l.font(18.,TextRole::Strong),Color32::from_rgb(255,207,163));
        }}
        if self.time<1.42||self.scene_time<0.2||self.copied>0.||self.motion.values().any(|m|if m.selected{m.value<1.||m.shine<1.}else{m.value>0.}){ctx.request_repaint();}
    }
}
impl eframe::App for Runtime {
    fn update(&mut self,ctx:&Context,frame:&mut eframe::Frame){
        #[cfg(target_os="android")]
        if android::reset_required(ctx) {
            nav_ui::reset_touch(ctx);
            self.race.release();
            self.sound.silence();
            self.last_time=None;
        }
        #[cfg(target_os="android")]
        if !android::active() {
            self.sound.silence();
            return;
        }
        if !self.fixture&&ctx.input(|i|i.events.iter().any(|e|matches!(e,Event::Touch{..}))){self.touch_enabled=true;}
        #[cfg(target_arch="wasm32")]
        if self.touch_enabled{
            // Some mobile/browser-emulated ResizeObserver implementations
            // report CSS pixels for devicePixelContentBoxSize. Eframe then
            // divides the backing extent by DPR, while pointer positions
            // are still CSS coordinates. Correct the actual backing extent
            // so rendered hitboxes and touches share exactly one space.
            if let (Some(canvas),Some(window))=(&self.touch_canvas,web_sys::window()){
                let dpr=window.device_pixel_ratio();
                if dpr.is_finite()&&dpr>0.{
                    let w=(canvas.client_width()as f64*dpr).round()as u32;let h=(canvas.client_height()as f64*dpr).round()as u32;
                    if w>0&&h>0&&(canvas.width()!=w||canvas.height()!=h){
                        canvas.set_width(w);canvas.set_height(h);self.race.touch_reset();
                        ctx.request_repaint();
                    }
                }
            }
        }
        // Kittest interaction tests set fixture=false to exercise real journal
        // persistence. They still have no physical controller or audio device;
        // never enter XInput/WASAPI from concurrent synthetic test threads.
        // Production and compiled browser/Android entry points retain exactly
        // the existing platform-input/interaction unlock rules.
        let platform_devices=!self.fixture&&!cfg!(test);
        self.pad_frame=if platform_devices{self.pad.poll(self.scene==Scene::Race,ctx.input(|i|i.focused))}else{input::PadFrame::default()};
        if !self.fixture{ctx.request_repaint_after(std::time::Duration::from_millis(16));}
        if platform_devices&&(self.pad_frame.used()||ctx.input(|i|i.pointer.any_pressed()||i.events.iter().any(|e|matches!(e,Event::Key{pressed:true,..}|Event::Touch{phase:TouchPhase::Start,..})))){self.sound.unlock(if self.current.is_some(){de_f_status(400,0)}else{1},if self.current.is_some(){de_f_status(15,0)}else{0});}
        if !ctx.input(|i|i.focused){self.sound.silence();}
        CentralPanel::default().frame(Frame::NONE.fill(Color32::BLACK)).show(ctx,|ui|self.draw(ctx,frame,ui));nav_ui::finish(ctx);
        #[cfg(not(target_arch="wasm32"))]
        if let Some((path,frames))=self.capture.as_mut(){
            let image=ctx.input(|i|i.events.iter().find_map(|event|match event{
                Event::Screenshot{image,..}=>Some(image.clone()),_=>None
            }));
            if let Some(image)=image {
                if image.size!=[1920,1080]{eprintln!("Unexpected framebuffer size: {:?}",image.size);std::process::exit(2);}
                if let Err(error)=image::save_buffer(path,image.as_raw(),1920,1080,image::ColorType::Rgba8){eprintln!("{error}");std::process::exit(3);}
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }else{
                if *frames==3 {ctx.send_viewport_cmd(ViewportCommand::Screenshot(UserData::default()));}
                *frames=frames.saturating_add(1);
                ctx.request_repaint();
            }
        }

    }
    fn save(&mut self,s:&mut dyn eframe::Storage){if self.fixture{return} self.save_journal();self.sound.prefs.save(s);self.units.save(s);self.paint.save(s);}
}
#[cfg(target_arch="wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub async fn start(canvas:web_sys::HtmlCanvasElement, fixture:Option<String>,audio_module:Option<js_sys::WebAssembly::Module>)->Result<(),wasm_bindgen::JsValue>{
    // Eframe focuses on mouse-down, but its prevented touchstart default
    // does not focus the canvas. Acquire focus on an actual phone touch
    // before the normal Rust event bridge, not by simulating a mouse.
    use wasm_bindgen::{closure::Closure,JsCast};
    let touch_canvas=canvas.clone();
    let touch_focus=Closure::<dyn FnMut(web_sys::Event)>::new(move |_|{let _=touch_canvas.focus();});
    canvas.add_event_listener_with_callback_and_bool("touchstart",touch_focus.as_ref().unchecked_ref(),true)?;
    touch_focus.forget();
    let runner=eframe::WebRunner::new();
    let mut options=eframe::WebOptions::default();
    // Request only the limits supported by the selected adapter. WebGL2
    // devices can expose fewer color attachments than the default profile.
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup)=&mut options.wgpu_options.wgpu_setup {
        setup.device_descriptor=std::sync::Arc::new(|adapter|eframe::wgpu::DeviceDescriptor{
            label:Some("Drag Engine game renderer"),
            required_features:eframe::wgpu::Features::empty(),
            required_limits:adapter.limits(),
            memory_hints:eframe::wgpu::MemoryHints::default(),
        });
    }
    let runtime_canvas=canvas.clone();
    runner.start(canvas,options,Box::new(move |cc|{let mut runtime=match fixture.as_deref(){Some(name) if is_parity_scene(name)=>Runtime::fixture(cc,name),_=>Runtime::new(cc)};runtime.touch_canvas=Some(runtime_canvas);runtime.sound.module(audio_module);Ok(Box::new(runtime))})).await?;
    // The browser owns the long-lived event loop for this single game canvas.
    std::mem::forget(runner);Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn default_names_skip_collision(){let s=Save::new("Sauvegarde 2".into(),450,1,0);assert_eq!(default_name(&[s]),"Sauvegarde 3");}
    #[test]fn start_core_is_deterministic(){let s=Save::new("Test".into(),450,1,0);assert!(start_save(&s));let a=(de_f_status(18,0),de_f_status(3,0),de_f_status(35,0));assert!(start_save(&s));assert_eq!(a,(de_f_status(18,0),de_f_status(3,0),de_f_status(35,0)));}
    #[test]fn aspect_fit(){let l=Layout::new(Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.)));assert!((l.scale-2./3.).abs()<1e-6);assert_eq!(l.origin,Pos2::ZERO);}
    #[test]fn reversible_animation(){let mut m=Motion::default();m.step(true,0.315);assert_eq!(m.value,1.);m.step(false,0.235);assert_eq!(m.value,0.);}
}

#[cfg(all(test,not(target_arch="wasm32"),not(target_os="android")))]
mod mobile_reward_flow_tests{
    use super::*;
    use eframe::App;
    fn touch(phase:TouchPhase,pos:Pos2)->Event{
        Event::Touch{device_id:TouchDeviceId(0),id:TouchId(0),phase,pos,force:None}
    }
    fn frame(ctx:&Context,app:&mut Runtime,frame:&mut eframe::Frame,events:Vec<Event>,time:&mut f64){
        *time+=1./60.;
        let r=Rect::from_min_size(Pos2::ZERO,vec2(1560.,720.));
        let _=ctx.run(eframe::egui::RawInput{screen_rect:Some(r),time:Some(*time),focused:true,events,..Default::default()},|ctx|app.update(ctx,frame));
    }
    fn press(p:Pos2)->Vec<Event>{vec![touch(TouchPhase::Start,p),Event::PointerMoved(p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:true,modifiers:Modifiers::NONE}]}
    fn release(p:Pos2)->Vec<Event>{vec![touch(TouchPhase::End,p),Event::PointerButton{pos:p,button:PointerButton::Primary,pressed:false,modifiers:Modifiers::NONE},Event::PointerGone]}
    #[test]fn touch_scene_backgrounds_and_modal_scrims_cover_framebuffer(){
        let scenes=["title","slots","create","starter","starter-fiche","starter-compare","starter-confirm","delete-confirm","garage","vehicles","paint-picker","parts","market","market-confirm","settings","settings-reset-confirm","map","mystery-reveal","champ","history","race","receipt","draft","draft-block","loss"];
        for &(w,h) in &[(1560.,720.),(2048.,945.),(1600.,720.),(1280.,720.),(1024.,768.)]{
            let screen=Rect::from_min_size(Pos2::ZERO,vec2(w,h));
            for name in scenes{
                if w!=1560.&&!matches!(name,"title"|"create"|"starter"|"starter-confirm"|"race"|"receipt"|"draft"|"loss"){continue}
                let ctx=Context::default();let cc=eframe::CreationContext::_new_kittest(ctx.clone());
                let mut app=Runtime::fixture(&cc,name);app.touch_enabled=true;
                let mut f=eframe::Frame::_new_kittest();
                let mut full=false;
                let mut dimmed=false;
                for t in 0..2{
                    let out=ctx.run(eframe::egui::RawInput{screen_rect:Some(screen),time:Some(t as f64/60.),focused:true,..Default::default()},|ctx|app.update(ctx,&mut f));
                    for clipped in out.shapes{
                        if let Shape::Rect(r)=clipped.shape{
                            if r.rect.expand(0.01).contains_rect(screen)&&clipped.clip_rect.expand(0.01).contains_rect(screen){
                                full|=r.fill.a()==255&&r.fill!=Color32::BLACK;
                                dimmed|=r.fill.a()>0&&r.fill.a()<255;
                            }
                        }
                    }
                }
                assert!(full,"{name} {w}x{h} leaves non-covered drawable area");
                if matches!(name,"starter-confirm"|"delete-confirm"|"paint-picker"|"market-confirm"|"settings-reset-confirm"|"mystery-reveal"|"race"|"draft"|"draft-block"|"loss"){
                    assert!(dimmed,"{name} {w}x{h} has clipped scrim");
                }
            }
        }
    }
    #[test]fn s24_save_selection_loads_exact_row_and_replay_failure_is_visible(){
        let ctx=Context::default();let cc=eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app=Runtime::fixture(&cc,"slots-empty");app.touch_enabled=true;
        let first=Save::new("First valid".into(),450,1,0);
        let mut invalid=Save::new("Invalid journal".into(),450,1,0);
        // Well-formed metadata, impossible transaction: validation of a
        // save header must not falsely imply successful canonical replay.
        invalid.events.push(profile::Event::Ticks(1,0,0));
        assert!(invalid.valid());assert!(!invalid.restore());
        let second=Save::new("Second valid".into(),951,1,0);
        app.saves=vec![first,invalid,second];app.current=None;
        let mut f=eframe::Frame::_new_kittest();let mut time=0.;
        let l=Layout::new(Rect::from_min_size(Pos2::ZERO,vec2(1560.,720.)));
        let bad=l.pos(350.,377.);
        let good=l.pos(350.,444.);
        for _ in 0..3{frame(&ctx,&mut app,&mut f,vec![],&mut time);}
        frame(&ctx,&mut app,&mut f,press(bad),&mut time);
        frame(&ctx,&mut app,&mut f,release(bad),&mut time);
        assert!(app.scene==Scene::Slots);assert!(app.current.is_none());
        assert!(app.message.contains("impossible de rejouer"));
        frame(&ctx,&mut app,&mut f,press(good),&mut time);
        frame(&ctx,&mut app,&mut f,vec![touch(TouchPhase::Move,good+vec2(100.,0.)),Event::PointerMoved(good+vec2(100.,0.))],&mut time);
        frame(&ctx,&mut app,&mut f,release(good+vec2(100.,0.)),&mut time);
        assert!(app.current.is_none(),"drag may not load a slot");
        frame(&ctx,&mut app,&mut f,press(good),&mut time);
        frame(&ctx,&mut app,&mut f,release(good),&mut time);
        assert_eq!(app.current,Some(2));assert!(app.scene==Scene::Garage);assert_eq!(app.saves[2].seed,951);
        assert!(app.message.is_empty());
        assert!(app.saves[0].events.is_empty());assert!(app.saves[2].events.is_empty());
    }
    #[test]fn s24_reward_touch_select_then_confirm_persists_once(){
        let ctx=Context::default();let cc=eframe::CreationContext::_new_kittest(ctx.clone());
        let mut app=Runtime::fixture(&cc,"draft");app.fixture=false;app.touch_enabled=true;
        let directory=std::env::temp_dir().join(format!("drag-reward-test-{}",std::process::id()));
        let path=directory.join("runs.json");app.journal=journal_storage::JournalStore::isolated_test(path.clone());
        let mut f=eframe::Frame::_new_kittest();let mut time=0.;
        for _ in 0..8{frame(&ctx,&mut app,&mut f,vec![],&mut time);}
        assert!(app.scene==Scene::Race);
        let count=de_f_status(23,0);assert!(count>1);
        let ids:Vec<_>=(0..count).map(|i|de_f_status(24,i)).collect();
        let before=app.saves[0].events.len();
        let l=Layout::new(Rect::from_min_size(Pos2::ZERO,vec2(1560.,720.)));
        let i=count-1;let fan=i as f32-(count-1)as f32/2.;
        let card=l.pos(633.+fan*(212_f32).min(1070./count as f32),560.+fan.abs()*15.);
        let confirm=l.pos(633.,908.);
        // A cancelled card gesture or a drag never consumes the draft.
        frame(&ctx,&mut app,&mut f,press(card),&mut time);
        frame(&ctx,&mut app,&mut f,vec![touch(TouchPhase::Cancel,card),Event::PointerGone],&mut time);
        assert_eq!(app.saves[0].events.len(),before);
        frame(&ctx,&mut app,&mut f,press(card),&mut time);
        frame(&ctx,&mut app,&mut f,vec![touch(TouchPhase::Move,card+vec2(120.,0.)),Event::PointerMoved(card+vec2(120.,0.))],&mut time);
        frame(&ctx,&mut app,&mut f,release(card+vec2(120.,0.)),&mut time);
        assert_eq!(app.saves[0].events.len(),before);
        // Native/browser touch streams can emit PointerGone with the release.
        frame(&ctx,&mut app,&mut f,press(card),&mut time);
        frame(&ctx,&mut app,&mut f,release(card),&mut time);
        assert_eq!(de_f_status(23,0),count,"selecting must not consume the reward");
        assert_eq!(app.saves[0].events.len(),before);
        for _ in 0..8{frame(&ctx,&mut app,&mut f,vec![],&mut time);}
        frame(&ctx,&mut app,&mut f,press(confirm),&mut time);
        frame(&ctx,&mut app,&mut f,release(confirm),&mut time);
        assert!(app.scene==Scene::Map,"confirm should return to the canonical route");
        assert_eq!(app.saves[0].events.len(),before+1);
        assert!(matches!(app.saves[0].events.last(),Some(profile::Event::Action(8,id)) if *id==ids[i as usize]));
        assert_eq!(de_f_status(23,0),0);
        let persisted=profile::decode_slots(&std::fs::read_to_string(&path).unwrap());
        assert_eq!(persisted[0].events,app.saves[0].events);
        assert!(persisted[0].restore());assert_eq!(de_f_status(23,0),0);
        frame(&ctx,&mut app,&mut f,release(confirm),&mut time);
        assert_eq!(app.saves[0].events.len(),before+1,"second release must not duplicate reward");
        let _=std::fs::remove_dir_all(directory);
    }
}
