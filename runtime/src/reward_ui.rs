//! Result slip and card presentation. All offers, stats, and choices are
//! read from the canonical session; animation never draws new rewards.
use super::*;
use garage_ui::{small,status,rank};
use sprite::texture;
const NAMES:[&str;19]=["","Mise au point légère","Réglage fin","Optimisation moteur","Cartographie sport","Mise au point piste","Cartographie compétition","Préparation de pointe","Préparation maximale","Carto agressive","Haut régime","Rapports courts","Pneus départ","Pneus route","Gomme tendre","Plaquettes endurance","Plaquettes sprint","Disques ventilés","Kit secours"];
const AMBER:Color32=Color32::from_rgb(225,160,100);
use display_prefs::{number,UNMEASURED};
fn rarity(id:u32)->(&'static str,Color32){if matches!(id,7|8|9|14){("Épique · III",Color32::from_rgb(182,144,221))}else if matches!(id,1|2|13){("Commune · I",DIM)}else if id==3{("Commune · II",DIM)}else if id==6{("Rare · III",Color32::from_rgb(126,190,229))}else{("Rare · II",Color32::from_rgb(126,190,229))}}
pub(super) fn runoff(units:display_prefs::Display)->String{let flags=status(126);let mut s=String::new();if status(133)==0{return s}if flags&8!=0{s=format!("Gravier : {} {}. Pneus −{} pts · châssis −{} pts.",number(units.speed(status(129)as f32/10.),0),units.speed_unit(),status(127),status(128));}else if flags&1!=0{s="Repère dépassé. Aucun dégât de sortie.".into();}if flags&4!=0{s.push_str(" Pédale spongieuse.");}else if flags&2!=0{s.push_str(" Freinage affaibli à chaud.");}s}
pub(super) fn receipt(ui:&mut Ui,p:&Painter,l:Layout,art:&RewardArt,age:f32,edge:usize,units:display_prefs::Display)->bool{
    let y=104.;let x=1378.;let w=480.;let h=471.;
    let angle=-0.65_f32.to_radians();
    let top=l.pos(x,y);
    let tr=|xx:f32,yy:f32|top+vec2(w/2.+(xx-w/2.)*angle.cos()-(yy-h/2.)*angle.sin(),h/2.+(xx-w/2.)*angle.sin()+(yy-h/2.)*angle.cos())*l.scale;
    // Preserve the strip scene while gently darkening the receipt side.
    let mut scrim=Mesh::default();
    for (pos,c) in [(l.pos(844.8,0.),Color32::TRANSPARENT),(l.pos(1920.,0.),Color32::from_rgba_unmultiplied(3,8,16,105)),(l.pos(1920.,1080.),Color32::from_rgba_unmultiplied(3,8,16,105)),(l.pos(844.8,1080.),Color32::TRANSPARENT)]{scrim.colored_vertex(pos,c);}
    scrim.add_triangle(0,1,2);scrim.add_triangle(0,2,3);p.add(Shape::mesh(scrim));
    let feed=h*smooth(age/1.03)*1.03;
    let clip=p.with_clip_rect(l.rect(x-16.,y-9.,w+32.,feed+9.));
    let ink=Color32::from_rgb(39,40,34);
    let cuts:[&[(f32,f32)];4]=[&[(100.,98.75),(97.,100.),(94.,98.75),(91.,100.),(88.,98.75),(85.,100.),(82.,98.75),(79.,100.),(76.,98.75),(73.,100.),(70.,98.75),(67.,100.),(64.,98.75),(61.,100.),(58.,98.75),(55.,100.),(52.,98.75),(49.,100.),(46.,98.75),(43.,100.),(40.,98.75),(37.,100.),(34.,98.75),(31.,100.),(28.,98.75),(25.,100.),(22.,98.75),(19.,100.),(16.,98.75),(13.,100.),(10.,98.75),(7.,100.),(4.,98.75),(0.,100.)],&[(100.,97.),(88.,98.),(74.,98.),(60.,99.),(44.,98.5),(32.,99.),(17.,99.),(0.,100.)],&[(100.,96.),(95.,98.7),(88.,100.),(66.,99.4),(49.,100.),(23.,99.2),(7.,100.),(0.,98.8)],&[(100.,99.),(90.,99.6),(83.,97.8),(74.,100.),(59.,98.3),(50.,99.8),(41.,98.8),(32.,100.),(20.,97.6),(12.,99.9),(5.,98.3),(0.,100.)]];
    let cut=cuts[edge%4];
    // Clip the textured sheet along its original irregular edge. Repeat
    // strip rows at the feed boundary so the last 2% fades, not a hard cut.
    let mut mesh=Mesh::with_texture(art.1.id());let fade=(feed-h*0.02).max(0.);
    for &(cx,cy) in cut{
        let bottom=h*cy/100.;
        for yy in [0.,bottom.min(fade),bottom.min(feed)]{
            let alpha=((feed-yy)/(h*0.02)).clamp(0.,1.);
            mesh.vertices.push(eframe::egui::epaint::Vertex{pos:tr(w*cx/100.,yy),uv:pos2(cx/100.,yy/h),color:Color32::from_white_alpha((alpha*255.)as u8)});
        }
    }
    for i in 0..cut.len()-1{for j in 0..2{let a=(i*3+j)as u32;let b=a+3;mesh.add_triangle(a,a+1,b);mesh.add_triangle(a+1,b+1,b);}}
    p.add(Shape::mesh(mesh));
    let label=|xx:f32,yy:f32,size:f32,s:&str,right:bool,color:Color32|{
        let galley=clip.layout_no_wrap(s.into(),FontId::monospace(size*l.scale),color);
        let origin=tr(xx-if right{galley.size().x/l.scale}else{0.},yy);
        clip.add(eframe::egui::epaint::TextShape::new(origin,galley,color).with_angle(angle));
    };
    let rule=|yy:f32|{for i in 0..87{let a=19.2+i as f32*5.;clip.line_segment([tr(a,yy),tr(a+3.,yy)],Stroke::new(l.scale,Color32::from_rgb(125,112,84)));}};
    let fine=Color32::from_rgb(75,76,64);
    label(19.2,16.,12.,"DRAG ENGINE",false,ink);label(w-19.2,16.,12.,&units.distance(402.336),true,ink);rule(38.);
    let title=["PASSE TERMINÉE","PASSE GAGNÉE","PASSE PERDUE","PASSE INVALIDE","RIVAL BATTU"].get(status(8)as usize).copied().unwrap_or("RÉSULTAT");
    let galley=clip.layout_no_wrap(title.into(),FontId::monospace(35.2*l.scale),ink);
    clip.add(eframe::egui::epaint::TextShape::new(tr(19.2,45.),galley,ink).with_angle(angle));
    label(19.2,91.,10.4,"Duel · rival simulé",false,fine);
    rule(114.);label(19.2,120.,12.,"MESURE",false,ink);label(337.,120.,12.,"VOUS",true,ink);label(w-19.2,120.,12.,"RIVAL",true,ink);rule(140.);
    for(i,name)in ["Réaction","60 pi","330 pi","660 pi","1 000 pi","1 320 pi · E.T.","Trappe · 660 pi","Trappe · 1 320 pi","Total depuis le vert"].iter().enumerate(){
        let yy=145.+i as f32*26.;
        if i==5{rule(yy-4.);rule(yy+20.);}
        label(19.2,yy,12.,name,false,ink);
        for lane in 0..2{let v=de_f_slip(i as u32,lane);let s=if v<0.{"—".into()}else if i==6||i==7{format!("{} {}",number(units.speed(v),1),units.speed_unit())}else{format!("{} s",number(v,3))};label(if lane==0{337.}else{w-19.2},yy,12.,&s,true,ink);}
    }
    label(19.2,386.,10.4,"E.T. : du faisceau de départ à l’arrivée. Temps total :",false,fine);
    label(19.2,400.,10.4,"depuis le vert.",false,fine);
    let mut notes=Vec::new();
    if status(8)==4{notes.push("Nouvel arbre disponible.".into());}
    if status(7)==1{notes.push("Récompense : 18 crédits de test.".into());}
    if status(7)==3{notes.push(format!("Défi réussi : {} crédits et une carte.",status(136)));}
    let note=runoff(units);
    if !note.trim().is_empty(){notes.push(note.trim().into());}
    if !notes.is_empty(){
        let galley=clip.layout(notes.join(" "),FontId::monospace(11.*l.scale),Color32::from_rgb(56,67,61),(w-38.4)*l.scale);
        clip.add(eframe::egui::epaint::TextShape::new(tr(19.2,414.),galley,ink).with_angle(angle));
    }
    if age>=0.83{let title=if status(8)==4{"Arbre suivant"}else{"Continuer"};
        let size=ui_layout::ButtonSize{min_width:145.,height:43.,..ui_layout::ButtonSize::NORMAL}.measure(l,p,title,ui_type::font(l,20.,ui_type::Role::Strong));
        small(ui,p,l,ui_layout::Box2::new(x,y+h+15.,w,size.y).bottom_right(size.x,size.y).screen(l),"result-continue",title,true,true)}else{false}
}
// One cel-shaded 3D model render for every known card ID. Historical
// point-tuning cards are kept distinct from current perks. No generic fallback.
const REWARD_ART: [&[u8];18] = [
    include_bytes!("../assets/rewards/tune-01.webp"),
    include_bytes!("../assets/rewards/tune-02.webp"),
    include_bytes!("../assets/rewards/tune-03.webp"),
    include_bytes!("../assets/rewards/tune-04.webp"),
    include_bytes!("../assets/rewards/tune-05.webp"),
    include_bytes!("../assets/rewards/tune-06.webp"),
    include_bytes!("../assets/rewards/tune-07.webp"),
    include_bytes!("../assets/rewards/tune-08.webp"),
    include_bytes!("../assets/rewards/tune-09.webp"),
    include_bytes!("../assets/rewards/tune-10.webp"),
    include_bytes!("../assets/rewards/tune-11.webp"),
    include_bytes!("../assets/rewards/tire-launch.webp"),
    include_bytes!("../assets/rewards/tire-road.webp"),
    include_bytes!("../assets/rewards/tire-soft.webp"),
    include_bytes!("../assets/rewards/brake-pads.webp"),
    include_bytes!("../assets/rewards/brake-pads-sprint.webp"),
    include_bytes!("../assets/rewards/brake-vented.webp"),
    include_bytes!("../assets/rewards/rescue-kit.webp"),
];
pub(super) struct RewardArt([TextureHandle;18],TextureHandle);
impl RewardArt{
    pub fn new(ctx:&Context)->Self{
        let icons=std::array::from_fn(|i|{
            let img=image::load_from_memory(REWARD_ART[i]).expect("bundled reward model render").into_rgba8();
            texture(ctx,&format!("reward-icon-{}",i+1),img)
        });
        // Original thermal paper colors and fine feed lines are one cached image;
        // receipt tear polygons sample this rather than drawing outside the edge.
        let paper=texture(ctx,"receipt-paper",image::RgbaImage::from_fn(460,490,|x,y|{
            let t=(0.64*x as f32/459.+0.36*y as f32/489.).clamp(0.,1.);
            let c=mix(Color32::from_rgb(242,231,202),Color32::from_rgb(223,206,163),t);
            let stripe=if y%4==0{8}else{0};
            image::Rgba([c.r().saturating_sub(stripe),c.g().saturating_sub(stripe),c.b().saturating_sub(stripe),255])
        }));
        Self(icons,paper)
    }
}
fn index(id:u32)->Option<usize>{id.checked_sub(1).filter(|&i|i<REWARD_ART.len()as u32).map(|i|i as usize)}
fn quad(p:&Painter,pts:[Pos2;4],colors:[Color32;4],tex:Option<TextureId>){let mut m=tex.map_or_else(Mesh::default,Mesh::with_texture);for(i,(pos,color))in pts.into_iter().zip(colors).enumerate(){if tex.is_some(){m.vertices.push(eframe::egui::epaint::Vertex{pos,color,uv:[pos2(0.,0.),pos2(1.,0.),pos2(1.,1.),pos2(0.,1.)][i]})}else{m.colored_vertex(pos,color)}}m.add_triangle(0,1,2);m.add_triangle(0,2,3);p.add(Shape::mesh(m));}
fn card(p:&Painter,l:Layout,art:&RewardArt,id:u32,center:Pos2,angle:f32,scale:f32,opacity:f32,selected:bool,blocking:bool){
    let (_,col)=rarity(id);let alpha=|c:Color32|c.gamma_multiply(opacity);let sc=l.scale*scale;
    let transform=ui_layout::TransformedRect{center,half:vec2(104.,156.),angle,scale:sc,corner:9.};let tr=|x:f32,y:f32|transform.to_screen(vec2(x,y));
    let points=|x,y,w,h|[tr(x,y),tr(x+w,y),tr(x+w,y+h),tr(x,y+h)];
    let w=208.;let h=312.;let radius=9.;
    let hi=mix(Color32::from_rgb(37,55,67),col,0.14);let lo=Color32::from_rgb(17,31,42);
    // Convex rounded outline, with a diagonal face gradient; corners stay
    // round during fan rotation and hover scale.
    let mut edge=Vec::new();for (cx,cy,start) in [(w/2.-radius,-h/2.+radius,-90f32),(w/2.-radius,h/2.-radius,0.),(-w/2.+radius,h/2.-radius,90.),(-w/2.+radius,-h/2.+radius,180.)]{
        for k in 0..=5{let a=(start+k as f32*18.).to_radians();edge.push((cx+a.cos()*radius,cy+a.sin()*radius));}
    }
    let pts:Vec<Pos2>=edge.iter().map(|&(x,y)|tr(x,y)).collect();
    p.add(Shape::convex_polygon(pts.iter().map(|&a|a+vec2(5.,8.)*sc).collect(),alpha(Color32::from_black_alpha(if selected{170}else{120})),Stroke::NONE));
    let mut mesh=Mesh::default();mesh.colored_vertex(center,alpha(mix(hi,lo,0.5)));
    for (&(x,y),&pos) in edge.iter().zip(&pts){mesh.colored_vertex(pos,alpha(mix(hi,lo,(0.2*(x/w+0.5)+0.8*(y/h+0.5)).clamp(0.,1.))));}
    for i in 0..pts.len(){mesh.add_triangle(0,1+i as u32,1+((i+1)%pts.len())as u32);}p.add(Shape::mesh(mesh));
    let border=if blocking&&selected{Color32::from_rgb(255,178,148)}else{col};
    p.add(Shape::closed_line(pts,Stroke::new(if selected{2.7*sc}else{1.7*sc},alpha(border))));
    let a=points(-89.,-119.,178.,211.);quad(p,a,[alpha(mix(hi,col,0.08)),alpha(hi),alpha(lo),alpha(lo)],None);p.add(Shape::closed_line(a.to_vec(),Stroke::new(sc,alpha(mix(hi,col,0.25)))));
    if let Some(art_index)=index(id){
        let side=165.;
        quad(p,points(-side/2.,-13.5-side/2.,side,side),[alpha(WHITE);4],Some(art.0[art_index].id()));
    }
    let text_at=|x,y,s:&str,size:f32,color:Color32,width:f32,role:TextRole|{let galley=p.layout(s.into(),l.font(size,role),alpha(color),width*sc/l.scale);p.add(eframe::egui::epaint::TextShape::new(tr(x,y),galley,alpha(color)).with_angle(angle));};
    text_at(-89.,-144.,rarity(id).0,12.*scale,col,180.,TextRole::Mono);text_at(-89.,104.,NAMES.get(id as usize).copied().unwrap_or("Pièce"),18.3*scale,WHITE,178.,TextRole::Strong);
}
fn value(id:u32,k:u32)->f32{if k==11&&de_f_status(74,3)==0||k==12&&de_f_status(74,2)==0{-1.}else if k==17{de_f_vehicle_stat(id,5)*(1.-de_f_vehicle_stat(id,7)*((0.8_f32-0.32)/0.67).clamp(0.,1.))}else{de_f_vehicle_stat(id,k)}}
fn format_value(v:f32,k:u32)->String{if v<0.{return if matches!(k,11|12){UNMEASURED.into()}else{"—".into()}}match k{0=>rank(v as u32).into(),1|15=>format!("{} % réf.",number(v,0)),2=>format!("{} tr/min",number(v,0)),3|11|12=>format!("{} %",number(v,0)),5|17=>format!("{} m/s²",number(v,2)),8=>format!("{} % réf.",number(v*100.,0)),16=>number(v,0),_=>format!("{} pts",number(v,0))}}
fn stats(p:&Painter,l:Layout,id:u32){
    p.rect_filled(l.rect(1266.,0.,654.,1080.),0.,Color32::from_rgb(17,28,37));p.line_segment([l.pos(1266.,0.),l.pos(1266.,1080.)],Stroke::new(l.scale,DIM.gamma_multiply(0.4)));
    txt(p,l,1298.,152.,13.,"MONTAGE",GREEN,TextRole::Kicker);txt(p,l,1298.,176.,34.,NAMES.get(id as usize).copied().unwrap_or("Récompense"),rarity(id).1,TextRole::Heavy);
    txt(p,l,1298.,232.,12.,"STATISTIQUE",DIM,TextRole::Kicker);p.text(l.pos(1710.,232.),Align2::RIGHT_TOP,"ACTUEL",l.font(12.,TextRole::Mono),DIM);p.text(l.pos(1885.,232.),Align2::RIGHT_TOP,"APERÇU",l.font(12.,TextRole::Mono),DIM);
    let groups:[(&str,&[(&str,u32,i32)]);6]=[("CLASSE",&[("Rang",0,0)]),("MOTEUR",&[("Couple",1,1),("Régime max.",2,0),("Rapports",15,0)]),("MOTRICITÉ",&[("Patinage",3,-1)]),("FREINAGE",&[("Freins froids",5,1),("Freins chauds",17,1),("Refroidissement",8,1)]),("USURE / PASSE",&[("Pneus",9,-1),("Embrayage",10,-1),("Moteur",13,-1),("Boîte",14,-1)]),("CONDITION",&[("Pneus",11,1),("Embrayage",12,1),("Kits secours",16,1)])];
    let mut y=248.;for (group,rows) in groups{p.rect_filled(l.rect(1298.,y,590.,26.),0.,Color32::from_rgb(31,47,57));txt(p,l,1303.,y+5.,12.,group,DIM,TextRole::Kicker);y+=26.;for &(name,k,dir) in rows{let a=value(0,k);let b=value(id,k);let aa=format_value(a,k);let bb=format_value(b,k);let c=if b<0.{DIM}else if aa==bb{WHITE}else if dir==0{rarity(id).1}else if (b-a)*dir as f32>0.{GREEN}else{AMBER};txt(p,l,1300.,y+5.,15.,name,WHITE,TextRole::Body);p.text(l.pos(1710.,y+5.),Align2::RIGHT_TOP,aa,l.font(15.,TextRole::Body),if a<0.{DIM}else{WHITE});p.text(l.pos(1885.,y+5.),Align2::RIGHT_TOP,bb,l.font(15.,TextRole::Body),c);p.line_segment([l.pos(1298.,y+31.),l.pos(1888.,y+31.)],Stroke::new(l.scale,Color32::from_rgb(44,60,70)));y+=32.;}}
    txt(p,l,1298.,y+18.,12.,"Estimations : piste sèche · départ de référence",DIM,TextRole::Body);
}
#[derive(Default)]pub(super) struct Draft{pub selected:Option<u32>,pub block:bool,navigating:bool,tool_focus:Option<u8>,last_mouse:Option<Pos2>,pointer_down_card:Option<u32>,discard:Option<(u32,f32)>,positions:std::collections::BTreeMap<u32,f32>,scales:std::collections::BTreeMap<u32,f32>}
pub(super) enum Choice{None,Take(u32),Block(u32),Reroll}
impl Draft{
    pub fn fixture()->Self{let ids:Vec<u32>=(0..status(23)).map(|i|de_f_status(24,i)).collect();let selected=ids.first().copied();let scales=ids.iter().map(|&id|(id,if Some(id)==selected{1.095}else{1.})).collect();Self{selected,scales,..Self::default()}}
    pub fn cancel_block(&mut self){if self.discard.is_none(){self.block=false;}}
    pub fn draw(&mut self,ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,art:&RewardArt,dt:f32,pad:input::PadFrame)->Choice{
        let ids:Vec<u32>=(0..status(23)).map(|i|de_f_status(24,i)).collect();if ids.is_empty(){return Choice::None}
        if !self.selected.is_some_and(|id|ids.contains(&id)){self.selected=ids.first().copied();}
        let dt=dt.clamp(0.,0.1);let busy=self.discard.is_some();if let Some((id,age))=self.discard.as_mut(){*age+=dt;if *age>=0.335{let id=*id;self.discard=None;self.block=false;self.positions.remove(&id);self.scales.remove(&id);return Choice::Block(id);}}
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,Color32::from_black_alpha(165));p.text(l.pos(633.,265.),Align2::CENTER_TOP,"VICTOIRE",l.font(12.2,TextRole::Mono),GREEN);let title=ui_type::galley(p,l,"Récompenses",54.4,TextRole::Strong,-0.045,WHITE);p.galley(l.pos(633.,292.)-vec2(title.size().x/2.,0.),title,WHITE);
        let mouse=ctx.input(|i|i.pointer.hover_pos());if mouse!=self.last_mouse&&mouse.is_some(){self.navigating=false;self.tool_focus=None;}self.last_mouse=mouse;
        let prev=self.selected.unwrap_or(ids[0]);
        let key=if pad.race_left||pad.direction==input::Direction::Left{-1}else if pad.race_right||pad.direction==input::Direction::Right{1}else{ctx.input(|i|if i.key_pressed(Key::ArrowLeft){-1}else if i.key_pressed(Key::ArrowRight){1}else{0})};
        let digit=ctx.input(|i|[Key::Num1,Key::Num2,Key::Num3,Key::Num4,Key::Num5,Key::Num6,Key::Num7,Key::Num8,Key::Num9].iter().position(|k|i.key_pressed(*k)));
        let up=pad.direction==input::Direction::Up||ctx.input(|i|i.key_pressed(Key::ArrowUp));
        let down=pad.direction==input::Direction::Down||ctx.input(|i|i.key_pressed(Key::ArrowDown));
        let tab=ctx.input(|i|if i.key_pressed(Key::Tab){if i.modifiers.shift{-1}else{1}}else{0});
        let relances=status(26);let blocages=status(25);
        let reroll_ready=relances>0&&!self.block&&!busy;
        let block_ready=blocages>0&&ids.len()>1&&!busy;
        let block_action_ready=!busy&&(self.block||block_ready);
        let tools:Vec<u8>=[(0,reroll_ready),(1,block_action_ready)].into_iter().filter_map(|(id,ok)|ok.then_some(id)).collect();
        if self.tool_focus.is_some_and(|id|!tools.contains(&id)){self.tool_focus=None;}
        if key!=0||digit.is_some()||up||down||tab!=0||pad.a||pad.x||pad.y||pad.b{self.navigating=true;}
        if !busy{
            if key!=0{self.tool_focus=None;let at=ids.iter().position(|&id|id==prev).unwrap_or(0)as i32;self.selected=Some(ids[(at+key).rem_euclid(ids.len()as i32)as usize]);}
            if let Some(i)=digit.filter(|i|*i<ids.len()){self.tool_focus=None;self.selected=Some(ids[i]);self.navigating=true;}
            if up{self.tool_focus=None;}else if down{self.tool_focus=tools.first().copied();}
            if tab!=0{let n=ids.len()+tools.len();let index=self.tool_focus.and_then(|id|tools.iter().position(|x|*x==id)).map_or_else(||ids.iter().position(|id|Some(*id)==self.selected).unwrap_or(0),|i|ids.len()+i);
                let next=(index as i32+tab).rem_euclid(n as i32)as usize;
                if next<ids.len(){self.selected=Some(ids[next]);self.tool_focus=None;}else{self.tool_focus=Some(tools[next-ids.len()]);}}
        }
        let mut action=None;let spread=(212_f32).min(1070./ids.len()as f32);let mut drawings=Vec::new();
        for(i,&id)in ids.iter().enumerate(){let fan=i as f32-(ids.len()-1)as f32/2.;let target=633.+fan*spread;let xx=self.positions.entry(id).or_insert(target);*xx+= (target-*xx)*(dt*16.).min(1.);let x=*xx;let y=560.+fan.abs()*15.;
            let sel=self.selected==Some(id);let s=self.scales.entry(id).or_insert(1.);*s+=((if sel{1.095}else{1.})-*s)*(dt*18.).min(1.);
            let (dy,rot,opacity)=if let Some((_,age))=self.discard.filter(|(a,_)|*a==id){let k=(age/0.335).clamp(0.,1.);(-1200.*k*k,-18.*k,1.-k)}else{(0.,0.,1.)};let lift=((*s-1.)/0.095).clamp(0.,1.);drawings.push((sel,id,l.pos(x,y+dy-15.*lift), (fan*7.*(1.-0.54*lift)+rot).to_radians(),*s,opacity));
        }
        drawings.sort_by_key(|x|x.0);
        // Draw order is also the picking order. The selected card is on top;
        // invert the actual rotation, lift and scale rather than testing a
        // stale axis-aligned layout rectangle. A click must start and end on
        // the same visible card. No clicks while the discard is animating.
        let hovered=mouse.and_then(|m|drawings.iter().rev().find(|(_,_,center,angle,scale,_)|{
            ui_layout::TransformedRect{center:*center,half:vec2(104.,156.),angle:*angle,scale:l.scale**scale,corner:9.}.contains(m)
        }).map(|v|v.1));
        if busy {self.pointer_down_card=None;}else{
            if !self.navigating&&key==0&&!pad.a{if let Some(id)=hovered{self.selected=Some(id);}}
            let (pressed,released)=ctx.input(|i|(i.pointer.button_pressed(PointerButton::Primary),i.pointer.button_released(PointerButton::Primary)));
            if pressed{self.pointer_down_card=hovered;if let Some(id)=hovered{self.navigating=false;self.tool_focus=None;self.selected=Some(id);}}
            if released{let start=self.pointer_down_card.take();if start.is_some()&&start==hovered{action=start;}}
        }
        for(sel,id,c,a,s,o)in drawings{card(p,l,art,id,c,a,s,o,sel,self.block);}
        stats(p,l,self.selected.unwrap_or(prev));
        if !busy&&(pad.a||ctx.input(|i|i.key_pressed(Key::Enter)||i.key_pressed(Key::Space))){
            match self.tool_focus{Some(0) if reroll_ready=>{self.tool_focus=None;return Choice::Reroll},Some(1) if block_action_ready=>{self.block=!self.block;self.tool_focus=None;},_=>action=self.selected}
        }
        let base=457.;
        let block_rect=l.rect(base+148.,773.,136.,39.);
        let relance_label=format!("Relancer · {relances}");
        let block_label=format!("Bloquer · {blocages}");
        let reroll_click=small(ui,p,l,l.rect(base,773.,136.,39.),"reroll",&relance_label,reroll_ready,self.tool_focus==Some(0));
        if reroll_ready&&(reroll_click||pad.y){return Choice::Reroll}
        let toggle_block=if self.block{
            let spec=ui_style::ControlSpec::new(ui_style::ButtonRole::Secondary).enabled(block_action_ready);
            if let Some(c)=ui_style::control(ui,p,block_rect,Id::new("block"),spec){
                let highlighted=c.state.hot||self.tool_focus==Some(1);
                let fill=if !block_action_ready{Color32::from_rgb(54,47,40)}else if highlighted{Color32::from_rgb(120,78,41)}else{Color32::from_rgb(93,57,29)};
                p.rect_filled(block_rect,3.*l.scale,fill);
                p.rect_stroke(block_rect,3.*l.scale,Stroke::new(if highlighted{2.*l.scale}else{l.scale},AMBER),StrokeKind::Inside);
                ui_style::control_text(p,l,block_rect,"Annuler",16.,TextRole::Strong,if block_action_ready{WHITE}else{DIM});
                c.clicked()
            }else{false}
        }else{small(ui,p,l,block_rect,"block",&block_label,block_ready,self.tool_focus==Some(1))};
        if block_action_ready&&(toggle_block||pad.x||self.block&&(pad.b||ctx.input(|i|i.key_pressed(Key::Escape)))){
            self.block=!self.block;
            self.tool_focus=None;
            self.pointer_down_card=None;
            action=None;
        }
        if let Some(id)=action{
            if self.block{if block_ready{self.discard=Some((id,0.));}}
            else{return Choice::Take(id)}
        }
        if self.block{
            let noun=if blocages==1{"restant"}else{"restants"};
            txt(p,l,base+302.,784.,16.,format!("Choisir · {blocages} {noun}"),AMBER,TextRole::Strong);
            p.text(l.pos(633.,825.),Align2::CENTER_TOP,"Choisis la carte à bloquer. Elle ne sera pas remplacée.",l.font(16.,TextRole::Body),AMBER);
        }
        ctx.request_repaint();Choice::None
    }
}


// Fixture-only gallery uses the exact card renderer; it does not touch
// progression, the journal, reward eligibility, or the random sequence.
pub(super) fn catalog(p:&Painter,l:Layout,art:&RewardArt){
    txt(p,l,68.,40.,18.,"DRAG ENGINE / ILLUSTRATIONS",GREEN,TextRole::Kicker);
    txt(p,l,68.,70.,55.,"Récompenses",WHITE,TextRole::Display);
    txt(p,l,68.,160.,25.,"Cartes actuelles",WHITE,TextRole::Strong);
    for id in 9..=18{card(p,l,art,id,l.pos(104.+190.*(id-9)as f32,350.),0.,0.82,1.,false,false);}
    txt(p,l,68.,552.,25.,"Anciennes cartes de mise au point",DIM,TextRole::Strong);
    for id in 1..=8{card(p,l,art,id,l.pos(160.+228.*(id-1)as f32,796.),0.,0.90,1.,false,false);}
}
#[cfg(test)] mod art_tests{
    use super::*;
    #[test]fn every_known_card_has_nonempty_unique_bundled_art(){
        let mut images=std::collections::HashSet::new();
        assert_eq!(REWARD_ART.len()+1,NAMES.len());
        assert_eq!(index(0),None);assert_eq!(index(19),None);
        for id in 1..=18{
            let img=image::load_from_memory(REWARD_ART[index(id).unwrap()]).expect("bundled reward model render").into_rgba8();
            assert_eq!(img.dimensions(),(512,512));
            assert_eq!(img.get_pixel(0,0)[3],0);
            assert!(img.pixels().filter(|p|p[3]>0).count()>1000,"empty art for {id}");
            assert!(images.insert(img.into_raw()),"duplicate art for {id}");
        }
    }
}
