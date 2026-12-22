//! Result slip and card presentation. All offers, stats, and choices are
//! read from the canonical session; animation never draws new rewards.
use super::*;
use garage_ui::{small,status,rank};
use sprite::{svg,texture};
const NAMES:[&str;19]=["","Mise au point légère","Réglage fin","Optimisation moteur","Cartographie sport","Mise au point piste","Cartographie compétition","Préparation de pointe","Préparation maximale","Carto agressive","Haut régime","Rapports courts","Pneus départ","Pneus route","Gomme tendre","Plaquettes endurance","Plaquettes sprint","Disques ventilés","Kit secours"];
const AMBER:Color32=Color32::from_rgb(225,160,100);
fn number(v:f32,n:usize)->String{if v<0.||!v.is_finite(){"—".into()}else{format!("{v:.n$}").replace(".",",")}}
fn rarity(id:u32)->(&'static str,Color32){if matches!(id,7|8|9|14){("Épique · III",Color32::from_rgb(182,144,221))}else if matches!(id,1|2|13){("Commune · I",DIM)}else if id==3{("Commune · II",DIM)}else if id==6{("Rare · III",Color32::from_rgb(126,190,229))}else{("Rare · II",Color32::from_rgb(126,190,229))}}
fn runoff(units:display_prefs::Display)->String{let flags=status(126);let mut s=String::new();if status(133)==0{return s}if flags&8!=0{s=format!("Gravier : {} {}. Pneus −{} pts · châssis −{} pts.",number(units.speed(status(129)as f32/10.),0),units.speed_unit(),status(127),status(128));}else if flags&1!=0{s="Repère dépassé. Aucun dégât de sortie.".into();}if flags&4!=0{s.push_str(" Pédale spongieuse.");}else if flags&2!=0{s.push_str(" Freinage affaibli à chaud.");}s}
pub(super) fn receipt(ui:&mut Ui,p:&Painter,l:Layout,age:f32,edge:usize,units:display_prefs::Display)->bool{
    let y=104.;let x=1396.;let w=460.;let h=490.;
    let top=l.pos(x,y);
    let clip=p.with_clip_rect(l.rect(x-16.,y-9.,w+32.,(h+20.)*smooth(age/1.03)));
    let ink=Color32::from_rgb(39,40,34);let paper=Color32::from_rgb(228,215,174);
    let cuts:[&[(f32,f32)];4]=[&[],&[(100.,97.),(88.,98.),(74.,98.),(60.,99.),(44.,98.5),(32.,99.),(17.,99.),(0.,100.)],&[(100.,96.),(95.,98.7),(88.,100.),(66.,99.4),(49.,100.),(23.,99.2),(7.,100.),(0.,98.8)],&[(100.,99.),(90.,99.6),(83.,97.8),(74.,100.),(59.,98.3),(50.,99.8),(41.,98.8),(32.,100.),(20.,97.6),(12.,99.9),(5.,98.3),(0.,100.)]];
    // Triangulated strip, not convex polygon: irregular cuts remain intact.
    let cut:Vec<(f32,f32)>=if edge%4==0{(0..=34).rev().map(|i|(i as f32*100./34.,if i%2==0{100.}else{98.75})).collect()}else{cuts[edge%4].to_vec()};
    let mut mesh=Mesh::default();for &(cx,cy) in &cut{mesh.colored_vertex(top+vec2(w*cx/100.,0.)*l.scale,paper);mesh.colored_vertex(top+vec2(w*cx/100.,h*cy/100.)*l.scale,paper);}for i in 0..cut.len()-1{let i=i as u32*2;mesh.add_triangle(i,i+1,i+2);mesh.add_triangle(i+1,i+2,i+3);}clip.add(Shape::mesh(mesh));
    for k in 0..(h as i32/3){clip.line_segment([l.pos(x+2.,y+k as f32*3.),l.pos(x+w-2.,y+k as f32*3.)],Stroke::new(l.scale,Color32::from_black_alpha(6)));}
    let label=|xx,yy,size,s:&str|clip.text(l.pos(x+xx,y+yy),Align2::LEFT_TOP,s,FontId::monospace(size*l.scale),ink);
    label(20.,17.,13.,"DRAG ENGINE");clip.text(l.pos(x+w-20.,y+17.),Align2::RIGHT_TOP,"402,336 M",FontId::monospace(12.*l.scale),ink);
    label(20.,47.,34.,["PASSE TERMINÉE","PASSE GAGNÉE","PASSE PERDUE","PASSE INVALIDE","RIVAL BATTU"].get(status(8)as usize).copied().unwrap_or("RÉSULTAT"));
    label(20.,98.,12.,"Duel · 1/4 mille · 1 320 pi");
    let row=|yy:f32|clip.line_segment([l.pos(x+20.,y+yy),l.pos(x+w-20.,y+yy)],Stroke::new(l.scale,ink.gamma_multiply(0.65)));
    row(120.);label(20.,127.,13.,"MESURE");label(228.,127.,13.,"VOUS");label(335.,127.,13.,"RIVAL");row(151.);
    for(i,name)in ["Réaction","60 pi","330 pi","660 pi","1 000 pi","1 320 pi · E.T.","Trappe · 660 pi","Trappe · 1 320 pi","Total depuis le vert"].iter().enumerate(){let yy=157.+i as f32*29.;label(20.,yy,13.,name);for lane in 0..2{let v=de_f_slip(i as u32,lane);let s=if v<0.{"—".into()}else if i==6||i==7{format!("{} {}",number(units.speed(v),1),units.speed_unit())}else{format!("{} s",number(v,3))};clip.text(l.pos(x+302.+lane as f32*106.,y+yy),Align2::RIGHT_TOP,s,FontId::monospace(13.*l.scale),ink);}row(yy+24.);}
    label(20.,426.,10.,"E.T. : du faisceau de départ à l’arrivée.");
    label(20.,441.,10.,"Temps total : depuis le vert. Rival simulé.");
    let note=runoff(units);if !note.is_empty(){label(20.,457.,10.,&note);}
    if age>=0.83{small(ui,p,l,l.rect(1711.,y+h+15.,145.,43.),"result-continue",if status(8)==4{"Arbre suivant"}else{"Continuer"},true,true)}else{false}
}
const PATHS:[&str;4]=["M8 31a16 16 0 1 1 32 0H8z M15 27l-3-1 M18 18l-2-3 M24 16v-4 M30 26l7-8 M14 36h20","M24 6a18 18 0 1 0 0 36 18 18 0 0 0 0-36Zm0 10a8 8 0 1 0 0 16 8 8 0 0 0 0-16Z","M24 7a17 17 0 1 0 0 34 17 17 0 0 0 0-34Zm0 11a6 6 0 1 0 0 12 6 6 0 0 0 0-12ZM13 18h3m16-3h3m-3 20h3m-21-4h3","M6 16h36v23H6z M17 16v-6h14v6 M24 21v13m-6-6h12"];
pub(super) struct RewardArt([TextureHandle;4]);
impl RewardArt{pub fn new(ctx:&Context)->Self{Self(std::array::from_fn(|i|{let svg_str=format!("<svg xmlns='http://www.w3.org/2000/svg' width='48' height='48' viewBox='0 0 48 48'><path d='{}' fill='none' stroke='white' stroke-width='2.5' stroke-linecap='round' stroke-linejoin='round'/></svg>",PATHS[i]);texture(ctx,&format!("reward-icon-{i}"),svg(svg_str.as_bytes(),160,160))}))}}
fn index(id:u32)->usize{if id==18{3}else if id>=15{2}else if id>=12{1}else{0}}
fn quad(p:&Painter,pts:[Pos2;4],colors:[Color32;4],tex:Option<TextureId>){let mut m=tex.map_or_else(Mesh::default,Mesh::with_texture);for(i,(pos,color))in pts.into_iter().zip(colors).enumerate(){if tex.is_some(){m.vertices.push(eframe::egui::epaint::Vertex{pos,color,uv:[pos2(0.,0.),pos2(1.,0.),pos2(1.,1.),pos2(0.,1.)][i]})}else{m.colored_vertex(pos,color)}}m.add_triangle(0,1,2);m.add_triangle(0,2,3);p.add(Shape::mesh(m));}
fn card(p:&Painter,l:Layout,art:&RewardArt,id:u32,center:Pos2,angle:f32,scale:f32,opacity:f32){
    let (_,col)=rarity(id);let alpha=|c:Color32|c.gamma_multiply(opacity);let sc=l.scale*scale;
    let tr=|x:f32,y:f32|center+vec2(x*angle.cos()-y*angle.sin(),x*angle.sin()+y*angle.cos())*sc;
    let points=|x,y,w,h|[tr(x,y),tr(x+w,y),tr(x+w,y+h),tr(x,y+h)];
    let w=208.;let h=312.;let q=points(-w/2.,-h/2.,w,h);
    quad(p,q.map(|a|a+vec2(5.,8.)*sc),[alpha(Color32::from_black_alpha(120));4],None);
    let hi=mix(Color32::from_rgb(37,55,67),col,0.14);let lo=Color32::from_rgb(17,31,42);
    quad(p,q,[alpha(hi),alpha(hi),alpha(lo),alpha(lo)],None);p.add(Shape::closed_line(q.to_vec(),Stroke::new(1.7*sc,alpha(col))));
    let a=points(-89.,-119.,178.,211.);quad(p,a,[alpha(mix(hi,col,0.08)),alpha(hi),alpha(lo),alpha(lo)],None);p.add(Shape::closed_line(a.to_vec(),Stroke::new(sc,alpha(mix(hi,col,0.25)))));
    quad(p,points(-45.,-63.,90.,90.),[alpha(col);4],Some(art.0[index(id)].id()));
    let text_at=|x,y,s:&str,size:f32,color:Color32,width:f32|{let galley=p.layout(s.into(),l.font(size,false),alpha(color),width*sc/l.scale);p.add(eframe::egui::epaint::TextShape::new(tr(x,y),galley,alpha(color)).with_angle(angle));};
    text_at(-89.,-144.,rarity(id).0,13.*scale,col,180.);text_at(-89.,104.,NAMES.get(id as usize).copied().unwrap_or("Pièce"),19.*scale,WHITE,178.);
}
fn value(id:u32,k:u32)->f32{if k==11&&de_f_status(74,3)==0||k==12&&de_f_status(74,2)==0{-1.}else if k==17{de_f_vehicle_stat(id,5)*(1.-de_f_vehicle_stat(id,7)*((0.8_f32-0.32)/0.67).clamp(0.,1.))}else{de_f_vehicle_stat(id,k)}}
fn format_value(v:f32,k:u32)->String{if v<0.{return "—".into()}match k{0=>rank(v as u32).into(),1|15=>format!("{} % réf.",number(v,0)),2=>format!("{} tr/min",number(v,0)),3|11|12=>format!("{} %",number(v,0)),5|17=>format!("{} m/s²",number(v,2)),8=>format!("{} % réf.",number(v*100.,0)),16=>number(v,0),_=>format!("{} pts",number(v,0))}}
fn stats(p:&Painter,l:Layout,id:u32){
    p.rect_filled(l.rect(1266.,0.,654.,1080.),0.,Color32::from_rgb(17,28,37));p.line_segment([l.pos(1266.,0.),l.pos(1266.,1080.)],Stroke::new(l.scale,DIM.gamma_multiply(0.4)));
    txt(p,l,1298.,152.,13.,"MONTAGE",GREEN,true);txt(p,l,1298.,176.,34.,NAMES.get(id as usize).copied().unwrap_or("Récompense"),rarity(id).1,false);
    txt(p,l,1298.,232.,12.,"STATISTIQUE",DIM,true);p.text(l.pos(1710.,232.),Align2::RIGHT_TOP,"ACTUEL",l.font(12.,true),DIM);p.text(l.pos(1885.,232.),Align2::RIGHT_TOP,"APERÇU",l.font(12.,true),DIM);
    let groups:[(&str,&[(&str,u32,i32)]);6]=[("CLASSE",&[("Rang",0,0)]),("MOTEUR",&[("Couple",1,1),("Régime max.",2,0),("Rapports",15,0)]),("MOTRICITÉ",&[("Patinage",3,-1)]),("FREINAGE",&[("Freins froids",5,1),("Freins chauds",17,1),("Refroidissement",8,1)]),("USURE / PASSE",&[("Pneus",9,-1),("Embrayage",10,-1),("Moteur",13,-1),("Boîte",14,-1)]),("CONDITION",&[("Pneus",11,1),("Embrayage",12,1),("Kits secours",16,1)])];
    let mut y=248.;for (group,rows) in groups{p.rect_filled(l.rect(1298.,y,590.,26.),0.,Color32::from_rgb(31,47,57));txt(p,l,1303.,y+5.,12.,group,DIM,true);y+=26.;for &(name,k,dir) in rows{let a=value(0,k);let b=value(id,k);let aa=format_value(a,k);let bb=format_value(b,k);let c=if aa==bb{WHITE}else if dir==0{rarity(id).1}else if (b-a)*dir as f32>0.{GREEN}else{AMBER};txt(p,l,1300.,y+5.,15.,name,WHITE,false);p.text(l.pos(1710.,y+5.),Align2::RIGHT_TOP,aa,l.font(15.,false),WHITE);p.text(l.pos(1885.,y+5.),Align2::RIGHT_TOP,bb,l.font(15.,false),c);p.line_segment([l.pos(1298.,y+31.),l.pos(1888.,y+31.)],Stroke::new(l.scale,Color32::from_rgb(44,60,70)));y+=32.;}}
    txt(p,l,1298.,y+18.,12.,"Piste sèche · départ de référence",DIM,false);
}
#[derive(Default)]pub(super) struct Draft{pub selected:Option<u32>,pub block:bool,navigating:bool,last_mouse:Option<Pos2>,discard:Option<(u32,f32)>,positions:std::collections::BTreeMap<u32,f32>,scales:std::collections::BTreeMap<u32,f32>}
pub(super) enum Choice{None,Take(u32),Block(u32),Reroll}
impl Draft{
    pub fn fixture()->Self{let ids:Vec<u32>=(0..status(23)).map(|i|de_f_status(24,i)).collect();let selected=ids.first().copied();let scales=ids.iter().map(|&id|(id,if Some(id)==selected{1.095}else{1.})).collect();Self{selected,scales,..Self::default()}}
    pub fn cancel_block(&mut self){if self.discard.is_none(){self.block=false;}}
    pub fn draw(&mut self,ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,art:&RewardArt,dt:f32,pad:input::PadFrame)->Choice{
        let ids:Vec<u32>=(0..status(23)).map(|i|de_f_status(24,i)).collect();if ids.is_empty(){return Choice::None}
        if !self.selected.is_some_and(|id|ids.contains(&id)){self.selected=ids.first().copied();}
        let dt=dt.clamp(0.,0.1);let busy=self.discard.is_some();if let Some((id,age))=self.discard.as_mut(){*age+=dt;if *age>=0.335{let id=*id;self.discard=None;self.block=false;self.positions.remove(&id);self.scales.remove(&id);return Choice::Block(id);}}
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,Color32::from_black_alpha(165));p.text(l.pos(633.,265.),Align2::CENTER_TOP,"VICTOIRE",l.font(15.,true),GREEN);p.text(l.pos(633.,292.),Align2::CENTER_TOP,"Récompenses",l.font(52.,true),WHITE);
        let mouse=ctx.input(|i|i.pointer.hover_pos());if mouse!=self.last_mouse&&mouse.is_some(){self.navigating=false;}self.last_mouse=mouse;
        let prev=self.selected.unwrap_or(ids[0]);let key=if pad.race_left{-1}else if pad.race_right{1}else{ctx.input(|i|if i.key_pressed(Key::ArrowLeft){-1}else if i.key_pressed(Key::ArrowRight){1}else{0})};
        if key!=0||pad.a||pad.x||pad.y||pad.b{self.navigating=true;}
        if !busy&&key!=0{let at=ids.iter().position(|&id|id==prev).unwrap_or(0)as i32;self.selected=Some(ids[(at+key).rem_euclid(ids.len()as i32)as usize]);}
        let mut action=None;let width=208.;let spread=(212_f32).min(1070./ids.len()as f32);let mut drawings=Vec::new();
        for(i,&id)in ids.iter().enumerate(){let fan=i as f32-(ids.len()-1)as f32/2.;let target=633.+fan*spread;let xx=self.positions.entry(id).or_insert(target);*xx+= (target-*xx)*(dt*16.).min(1.);let x=*xx;let y=560.+fan.abs()*15.;
            let hit=ui.interact(l.rect(x-width/2.,y-156.,width,312.),Id::new(("reward-card",id)),if busy{Sense::hover()}else{Sense::click()});
            if !busy&&!self.navigating&&key==0&&(hit.hovered()||hit.has_focus())&&!pad.a{self.selected=Some(id);}if !busy&&hit.clicked_by(PointerButton::Primary){self.navigating=false;action=Some(id);}
            let sel=self.selected==Some(id);let s=self.scales.entry(id).or_insert(1.);*s+=((if sel{1.095}else{1.})-*s)*(dt*18.).min(1.);
            let (dy,rot,opacity)=if let Some((_,age))=self.discard.filter(|(a,_)|*a==id){let k=(age/0.335).clamp(0.,1.);(-1200.*k*k,-18.*k,1.-k)}else{(0.,0.,1.)};drawings.push((sel,id,l.pos(x,y+dy), (fan*7.+rot).to_radians(),*s,opacity));
        }
        drawings.sort_by_key(|x|x.0);for(_,id,c,a,s,o)in drawings{card(p,l,art,id,c,a,s,o);}
        stats(p,l,self.selected.unwrap_or(prev));
        if !busy&&(pad.a||ctx.input(|i|i.key_pressed(Key::Enter)||i.key_pressed(Key::Space))){action=self.selected;}
        if let Some(id)=action{if self.block{if status(25)>0&&ids.len()>1{self.discard=Some((id,0.));}}else{return Choice::Take(id)}}
        let base=457.;if small(ui,p,l,l.rect(base,773.,81.,35.),"reroll","Relancer",status(26)>0&&!self.block&&!busy,false)||pad.y&&status(26)>0&&!self.block&&!busy{return Choice::Reroll}
        if small(ui,p,l,l.rect(base+90.,773.,78.,35.),"block","Bloquer",status(25)>0&&ids.len()>1&&!busy,self.block)||pad.x&&status(25)>0&&ids.len()>1&&!busy{self.block=!self.block;}if pad.b&&!busy&&self.block{self.block=false;}
        txt(p,l,base+179.,781.,15.,format!("{} relance(s) · {} blocage(s)",status(26),status(25)),DIM,false);
        if self.block{p.text(l.pos(633.,825.),Align2::CENTER_TOP,"Choisis la carte à bloquer.",l.font(17.,false),GREEN);}
        ctx.request_repaint();Choice::None
    }
}
