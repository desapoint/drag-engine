//! Result slip and card presentation. All offers, stats, and choices are
//! read from the canonical session; animation never draws new rewards.
use super::*;
use garage_ui::{small,status,rank};
use sprite::texture;
use drag_engine::card_rewards::{self,Rarity,Requirement};
pub(super)fn card_name(id:u32)->&'static str{card_rewards::definition(id as u16).map_or("—",|c|c.name)}
fn card_rarity(id:u32)->Rarity{
    let next=de_f_status(155,id);
    let current=de_f_status(152,id);
    Rarity::from_id(if next>0{next as u8}else if current>0{current as u8}else{card_rewards::definition(id as u16).map_or(1,|d|d.rarity as u8)})
}
fn rarity(id:u32)->(&'static str,Color32){let r=card_rarity(id);(r.name(),match r{Rarity::Common=>DIM,Rarity::Rare=>Color32::from_rgb(126,190,229),Rarity::Epic=>Color32::from_rgb(182,144,221),Rarity::Legendary=>Color32::from_rgb(237,186,103)})}
const AMBER:Color32=Color32::from_rgb(225,160,100);
use display_prefs::{number,UNMEASURED};
pub(super) fn runoff(units:display_prefs::Display)->String{let flags=status(126);let mut s=String::new();if status(133)==0{return s}if flags&8!=0{s=format!("Gravier : {} {}. Pneus −{} pts · châssis −{} pts.",number(units.speed(status(129)as f32/10.),0),units.speed_unit(),status(127),status(128));}else if flags&1!=0{s="Repère dépassé. Aucun dégât de sortie.".into();}if flags&4!=0{s.push_str(" Pédale spongieuse.");}else if flags&2!=0{s.push_str(" Freinage affaibli à chaud.");}s}
// Four cutter signatures: fine factory serrations, a long skew tear, a
// pulled corner, and a broken tear. Each is a single open bottom contour,
// measured in logical pixels (x, distance up from the bottom of the sheet).
const PAPER_W: f32 = 480.;
const PAPER_H: f32 = 471.;
const CUT_ENDS: [&[(f32, f32)]; 4] = [
    &[(0.,3.),(9.,4.7),(19.,2.4),(31.,5.6),(43.,2.9),(51.,4.4),(63.,0.8),
      (78.,4.1),(88.,2.1),(99.,5.2),(114.,2.3),(128.,4.5),(138.,1.9),
      (151.,4.9),(159.,3.2),(173.,6.4),(186.,2.9),(202.,4.3),(216.,1.2),
      (225.,3.4),(241.,2.7),(250.,5.8),(263.,1.1),(275.,3.9),(288.,2.2),
      (302.,5.4),(315.,2.8),(326.,4.7),(342.,1.3),(351.,3.3),(364.,2.1),
      (377.,4.9),(390.,3.5),(405.,5.8),(419.,2.4),(427.,4.5),(443.,1.4),
      (453.,3.7),(465.,2.4),(480.,4.7)],
    &[(0.,4.1),(15.,3.8),(33.,2.7),(45.,3.7),(69.,2.8),(86.,4.1),
      (102.,3.4),(122.,4.7),(141.,4.4),(156.,6.3),(177.,5.4),(203.,7.),
      (219.,6.4),(237.,7.6),(252.,7.3),(270.,9.4),(286.,8.6),(311.,10.3),
      (328.,9.9),(351.,11.8),(368.,10.8),(381.,12.9),(404.,13.4),
      (419.,14.8),(437.,14.),(453.,16.5),(469.,15.8),(480.,18.2)],
    &[(0.,7.),(11.,5.5),(24.,5.),(37.,3.6),(51.,4.2),(72.,2.3),
      (93.,3.4),(119.,2.7),(132.,4.3),(151.,3.3),(166.,4.9),(186.,3.1),
      (211.,4.8),(234.,2.3),(260.,3.7),(283.,2.1),(306.,3.6),(325.,2.9),
      (350.,4.6),(373.,3.3),(393.,4.2),(412.,3.),(430.,4.5),(446.,6.6),
      (459.,12.8),(468.,13.3),(480.,22.)],
    &[(0.,8.),(9.,9.6),(20.,6.3),(36.,4.1),(54.,4.7),(73.,7.),(87.,6.2),
      (100.,10.9),(113.,7.1),(145.,5.7),(159.,7.2),(181.,4.8),(193.,5.4),
      (208.,9.3),(221.,7.6),(237.,11.1),(252.,5.8),(273.,6.5),(290.,3.9),
      (304.,4.6),(321.,8.7),(334.,8.),(353.,4.3),(369.,5.4),(389.,3.2),
      (407.,7.6),(419.,6.8),(433.,10.2),(446.,5.7),(457.,6.6),(468.,4.3),
      (480.,6.7)],
];

// Fixture-only feed position crosses the middle of every individual cutter
// contour, rather than choosing an arbitrary age that misses some tear shapes.
pub(super) fn fixture_partial_age(edge:usize)->f32{
    let cut=CUT_ENDS[edge%CUT_ENDS.len()];
    let lo=cut.iter().map(|p|p.1).fold(f32::INFINITY,f32::min);
    let hi=cut.iter().map(|p|p.1).fold(0.,f32::max);
    let target=PAPER_H-(lo+hi)*0.5;
    let(mut a,mut b)=(0.,1.03);
    for _ in 0..24{let m=(a+b)*0.5;if PAPER_H*smooth(m/1.03)*1.03<target{a=m}else{b=m}}
    (a+b)*0.5
}

fn paper_mesh(edge: usize, feed:f32, texture: TextureId, tr: impl Fn(f32,f32)->Pos2) -> Mesh {
    let cut=CUT_ENDS[edge%CUT_ENDS.len()];
    let feather=PAPER_H*0.02;
    let fade=(feed-feather).max(0.);
    // Split the contour at both feed-band intersections. Then every adjacent
    // strip shares its columns: neither row stretches the texture to a
    // moving edge, and the same affine UVs meet at every shared vertex.
    let mut columns=Vec::with_capacity(cut.len()+4);
    for pair in cut.windows(2){
        let (x0,d0)=pair[0];
        let (x1,d1)=pair[1];
        let (y0,y1)=(PAPER_H-d0,PAPER_H-d1);
        columns.push((x0,y0));
        let (a,b)=if y1>y0{(fade,feed)}else{(feed,fade)};
        for y in [a,b]{
            if y>y0.min(y1)&&y<y0.max(y1){
                columns.push((x0+(x1-x0)*(y-y0)/(y1-y0),y));
            }
        }
    }
    columns.push((PAPER_W,PAPER_H-cut.last().unwrap().1));
    let mut mesh=Mesh::with_texture(texture);
    for &(x,bottom) in &columns{
        for y in [0.,bottom.min(fade),bottom.min(feed)]{
            let alpha=((feed-y)/feather).clamp(0.,1.);
            mesh.vertices.push(eframe::egui::epaint::Vertex{
                pos:tr(x,y),uv:pos2(x/PAPER_W,y/PAPER_H),
                color:Color32::from_white_alpha((alpha*255.).round() as u8),
            });
        }
    }
    for i in 0..columns.len()-1{
        for j in 0..2{
            let a=(i*3+j)as u32;
            let b=a+3;
            mesh.add_triangle(a,b,a+1);
            mesh.add_triangle(a+1,b,b+1);
        }
    }
    mesh
}

// The shadow follows the actual fed silhouette (including the torn edge)
// rather than the full rectangle. Several small, low-opacity offsets soften
// the contact shadow without altering the paper mesh or its texture UVs.
const PAPER_SHADOW_SAMPLES: [(f32,f32,u8); 7] = [
    (2.,3.,31),(4.,6.,28),(7.,9.,21),(10.,13.,14),
    (5.,12.,13),(11.,7.,11),(14.,16.,8),
];
fn paper_shadow(mesh:&Mesh,scale:f32,dx:f32,dy:f32,opacity:u8)->Mesh{
    let mut shadow=Mesh::default();
    shadow.indices=mesh.indices.clone();
    for v in &mesh.vertices{
        let alpha=((u16::from(v.color.a())*u16::from(opacity)+127)/255)as u8;
        shadow.colored_vertex(v.pos+vec2(dx,dy)*scale,Color32::from_black_alpha(alpha));
    }
    shadow
}

// A mild light-catching curl at the advancing edge. Clamp each band to the
// same visible contour as the underlying sheet, so the curl cannot draw over
// a serration or leave a separate seam when the paper is fully extended.
fn paper_curl(sheet:&Mesh, feed:f32, tr:impl Fn(f32,f32)->Pos2)->Mesh {
    let mut curl=Mesh::default();
    let settle=1.-smooth((feed-(PAPER_H-18.))/30.);
    let fade_in=smooth(feed/20.);
    let opacity=(settle*fade_in).clamp(0.,1.);
    for col in sheet.vertices.chunks_exact(3){
        let x=col[2].uv.x*PAPER_W;
        let bottom=col[2].uv.y*PAPER_H;
        for (behind,alpha,white) in [(22.,0.,true),(14.,15.,true),(7.,33.,true),(3.,9.,false),(0.,0.,false)]{
            let y=(feed-behind).clamp(0.,bottom);
            // Degenerate rows beyond an already exposed portion of the cut
            // carry no extra area, keeping all four signatures continuous.
            let a=(alpha*opacity*((feed-y)/(PAPER_H*0.02)).clamp(0.,1.)).round() as u8;
            let color=if white{Color32::from_white_alpha(a)}else{Color32::from_black_alpha(a)};
            curl.colored_vertex(tr(x,y),color);
        }
    }
    for i in 0..sheet.vertices.len()/3-1{
        for j in 0..4{
            let a=(i*5+j)as u32;let b=a+5;
            curl.add_triangle(a,b,a+1);curl.add_triangle(a+1,b,b+1);
        }
    }
    curl
}

fn paper_pixel(x:u32,y:u32)->image::Rgba<u8>{
    let u=x as f32/479.;
    let v=y as f32/470.;
    let warm=(0.65*u+0.35*v).clamp(0.,1.);
    let c=mix(Color32::from_rgb(243,234,212),Color32::from_rgb(228,213,180),warm);
    // Low-amplitude pulp grain and broad mottling, not repeating feed bands.
    let mut hash=x.wrapping_mul(0x9e37_79b9)^y.wrapping_mul(0x85eb_ca6b);
    hash=(hash^(hash>>16)).wrapping_mul(0x7feb_352d);
    hash=(hash^(hash>>15)).wrapping_mul(0x846c_a68b);
    let grain=((hash^(hash>>16))%7) as i16-3;
    let tone=(1.4*(u*17.+v*7.).sin()+0.8*(v*29.-u*13.).cos()
        +0.7*(u*33.+v*37.).sin()).round() as i16;
    let shade=|value:u8|(i16::from(value)+grain+tone).clamp(0,255)as u8;
    image::Rgba([shade(c.r()),shade(c.g()),shade(c.b()),255])
}

fn receipt_scrim(clip:Rect,l:Layout)->Mesh{
    let start=l.pos(844.8,0.).x;
    let right=clip.right().max(l.pos(1920.,0.).x);
    let top=clip.top().min(l.pos(0.,0.).y);
    let bottom=clip.bottom().max(l.pos(0.,1080.).y);
    let shade=Color32::from_rgba_unmultiplied(3,8,16,105);
    let mut mesh=Mesh::default();
    for (pos,c) in [(pos2(start,top),Color32::TRANSPARENT),(pos2(right,top),shade),
        (pos2(right,bottom),shade),(pos2(start,bottom),Color32::TRANSPARENT)]{mesh.colored_vertex(pos,c);}
    mesh.add_triangle(0,1,2);mesh.add_triangle(0,2,3);mesh
}

pub(super) fn receipt(ui:&mut Ui,p:&Painter,l:Layout,art:&RewardArt,age:f32,edge:usize,units:display_prefs::Display)->bool{
    let y=104.;let x=1378.;let w=PAPER_W;let h=PAPER_H;
    let angle=-0.65_f32.to_radians();
    let top=l.pos(x,y);
    let tr=|xx:f32,yy:f32|top+vec2(w/2.+(xx-w/2.)*angle.cos()-(yy-h/2.)*angle.sin(),h/2.+(xx-w/2.)*angle.sin()+(yy-h/2.)*angle.cos())*l.scale;
    // The receipt uses safe-fit logical coordinates, but its translucent
    // background scrim must reach the *physical painter edge*. On wide
    // landscape screens the safe-fit rect is narrower than the race world.
    p.add(Shape::mesh(receipt_scrim(p.clip_rect(),l)));
    let feed=h*smooth(age/1.03)*1.03;
    let clip=p.with_clip_rect(l.rect(x-16.,y-9.,w+32.,feed+9.));
    let ink=Color32::from_rgb(39,40,34);
    let sheet=paper_mesh(edge,feed,art.1.id(),tr);
    for &(dx,dy,alpha) in &PAPER_SHADOW_SAMPLES{
        p.add(Shape::mesh(paper_shadow(&sheet,l.scale,dx,dy,alpha)));
    }
    let curl=paper_curl(&sheet,feed,tr);
    p.add(Shape::mesh(sheet));
    let label=|xx:f32,yy:f32,size:f32,s:&str,right:bool,color:Color32|{
        let galley=clip.layout_no_wrap(s.into(),FontId::monospace(size*l.scale),color);
        let origin=tr(xx-if right{galley.size().x/l.scale}else{0.},yy);
        clip.add(eframe::egui::epaint::TextShape::new(origin,galley,color).with_angle(angle));
    };
    let rule=|yy:f32|{for i in 0..87{let a=19.2+i as f32*5.;clip.line_segment([tr(a,yy),tr(a+3.,yy)],Stroke::new(l.scale,Color32::from_rgb(125,112,84)));}};
    let fine=Color32::from_rgb(75,76,64);
    label(19.2,16.,12.,"DRAG ENGINE",false,ink);label(w-19.2,16.,12.,&units.distance(402.336),true,ink);rule(38.);
    let title=if drag_engine::session::de_f_frame(13)==4.{"ABANDON MÉCANIQUE"}else{["PASSE TERMINÉE","PASSE GAGNÉE","PASSE PERDUE","PASSE INVALIDE","RIVAL BATTU"].get(status(8)as usize).copied().unwrap_or("RÉSULTAT")};
    let galley=clip.layout_no_wrap(title.into(),FontId::monospace(35.2*l.scale),ink);
    clip.add(eframe::egui::epaint::TextShape::new(tr(19.2,45.),galley,ink).with_angle(angle));
    label(19.2,91.,10.4,"Duel · rival simulé",false,fine);
    rule(114.);label(19.2,120.,12.,"MESURE",false,ink);label(337.,120.,12.,"VOUS",true,ink);label(w-19.2,120.,12.,"RIVAL",true,ink);rule(140.);
    for(i,name)in ["Réaction","60 pi","330 pi","660 pi","1 000 pi","1 320 pi · E.T.","Vitesse · 660 pi","Vitesse · 1 320 pi","Total depuis le vert"].iter().enumerate(){
        let yy=145.+i as f32*26.;
        if i==5{rule(yy-4.);rule(yy+20.);}
        label(19.2,yy,12.,name,false,ink);
        for lane in 0..2{let v=de_f_slip(i as u32,lane);let s=if v<0.{"—".into()}else if i==6||i==7{format!("{} {}",number(units.speed(v),1),units.speed_unit())}else{format!("{} s",number(v,3))};label(if lane==0{337.}else{w-19.2},yy,12.,&s,true,ink);}
    }
    label(19.2,386.,10.4,"E.T. : du faisceau de départ à l’arrivée. Temps total :",false,fine);
    label(19.2,400.,10.4,"depuis le vert.",false,fine);
    let mut notes=Vec::new();
    if status(8)==4{notes.push("Nouvel arbre disponible.".into());}
    if garage_ui::economy()==drag_engine::economy::EconomyVersion::DollarV1{
        let cash=status(150);
        if status(8)==4&&cash>0{notes.push(format!("Prime du rival : {}.",garage_ui::cash_long(cash)));}
        else if status(7)==1{notes.push(format!("Récompense : {}.",garage_ui::cash_long(cash)));}
        else if status(7)==2&&cash>0{notes.push(format!("Récompense : {} et une carte.",garage_ui::cash_long(cash)));}
        else if status(7)==3{notes.push(format!("Défi réussi : {} et une carte.",garage_ui::cash_long(cash)));}
    }else{
        if status(7)==1{notes.push(format!("Récompense : {}.",garage_ui::cash_long(status(150))));}
        if status(7)==3{notes.push(format!("Défi réussi : {} et une carte.",garage_ui::cash_long(status(136))));}
    }
    let note=runoff(units);
    if !note.trim().is_empty(){notes.push(note.trim().into());}
    if !notes.is_empty(){
        let galley=clip.layout(notes.join(" "),FontId::monospace(11.*l.scale),Color32::from_rgb(56,67,61),(w-38.4)*l.scale);
        clip.add(eframe::egui::epaint::TextShape::new(tr(19.2,414.),galley,ink).with_angle(angle));
    }
    p.add(Shape::mesh(curl));
    if age>=0.83{let xp=(0..4).map(|i|de_f_driver_last(i)).sum::<u32>();let pts=status(164);let mut gains=Vec::new();if xp>0{gains.push(format!("+{xp} XP pilote"));}if pts>0{gains.push(format!("+{pts} pts progression"));}if !gains.is_empty(){txt(p,l,x,y+h+26.,16.,gains.join(" · "),GREEN,TextRole::Strong);}let title=if status(8)==4{"Arbre suivant"}else{"Continuer"};
        let size=ui_layout::ButtonSize{min_width:145.,height:43.,..ui_layout::ButtonSize::NORMAL}.measure(l,p,title,ui_type::font(l,20.,ui_type::Role::Strong));
        small(ui,p,l,ui_layout::Box2::new(x,y+h+15.,w,size.y).bottom_right(size.x,size.y).screen(l),"result-continue",title,true,true)}else{false}
}
// One cel-shaded 3D model render for every known card ID. Historical
// point-tuning cards are kept distinct from current perks. No generic fallback.
const REWARD_ART: [&[u8];20] = [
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
    include_bytes!("../assets/rewards/turbo.webp"),
    include_bytes!("../assets/rewards/supercharger.webp"),
];
#[derive(Clone, Copy, Debug)]
struct IconFrame{side:f32,offset:Vec2}
fn normalize_icon(img:&mut image::RgbaImage)->IconFrame{
    let (w,h)=img.dimensions();
    let (mut left,mut top,mut right,mut bottom)=(w,h,0,0);
    let (mut solid,mut mass,mut lum)=(0u32,0f32,0f32);
    for (x,y,p) in img.enumerate_pixels(){
        let a=f32::from(p[3])/255.;
        if p[3]>30{
            left=left.min(x);top=top.min(y);right=right.max(x+1);bottom=bottom.max(y+1);
        }
        if p[3]>=128{solid+=1;}
        mass+=a;lum+=a*(0.213*p[0]as f32+0.715*p[1]as f32+0.072*p[2]as f32);
    }
    let span=(right-left).max(bottom-top) as f32;
    debug_assert!(span>0.&&w==h);
    let density=solid as f32/span.powi(2);
    // A slightly larger optical footprint for sparse gears, tools and
    // brake silhouettes, without stretching their original proportions.
    let target=158.-14.*((density-0.15)/0.60).clamp(0.,1.);
    let side=target*w as f32/span;
    let center=vec2((left+right)as f32/(2.*w as f32),(top+bottom)as f32/(2.*h as f32));
    // Dark rubber needs more readable midtones against the slate card. Keep
    // alpha, black outlines, specular highlights and relative material hues.
    let mean=lum/mass;
    let gamma=1.-0.25*((108.-mean)/30.).clamp(0.,1.);
    if gamma<0.999{
        for p in img.pixels_mut().filter(|p|p[3]>0){
            for i in 0..3{p[i]=(255.*(p[i]as f32/255.).powf(gamma)).round()as u8;}
        }
    }
    IconFrame{side,offset:(vec2(0.5,0.5)-center)*side}
}
pub(super) struct RewardArt([(TextureHandle,IconFrame);20],TextureHandle);
impl RewardArt{
    pub fn new(ctx:&Context)->Self{
        let icons=std::array::from_fn(|i|{
            let mut img=image::load_from_memory(REWARD_ART[i]).expect("bundled reward model render").into_rgba8();
            let frame=normalize_icon(&mut img);
            (texture(ctx,&format!("reward-icon-{}",i+1),img),frame)
        });
        let paper=texture(ctx,"receipt-paper",image::RgbaImage::from_fn(
            PAPER_W as u32,PAPER_H as u32,paper_pixel,
        ));
        Self(icons,paper)
    }
}
fn index(id:u32)->Option<usize>{u32::from(card_rewards::base_id(id as u16)).checked_sub(1).filter(|&i|i<REWARD_ART.len()as u32).map(|i|i as usize)}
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
        let (tex,frame)=&art.0[art_index];
        let side=frame.side;
        quad(p,points(-side/2.+frame.offset.x,-13.5-side/2.+frame.offset.y,side,side),[alpha(WHITE);4],Some(tex.id()));
    }
    let text_at=|x,y,s:&str,size:f32,color:Color32,width:f32,role:TextRole|{let galley=p.layout(s.into(),l.font(size,role),alpha(color),width*sc/l.scale);p.add(eframe::egui::epaint::TextShape::new(tr(x,y),galley,alpha(color)).with_angle(angle));};
    let level=de_f_status(154,id).max(1);
    let badge=if card_rewards::base_id(id as u16)==card_rewards::KIT{rarity(id).0.into()}else if card_rewards::promotion(id as u16){format!("{} · Rareté +",rarity(id).0)}else{format!("{} · Niv. {level}",rarity(id).0)};
    text_at(-89.,-144.,&badge,12.*scale,col,180.,TextRole::Mono);
    if let Some(d)=card_rewards::definition(id as u16){
        if d.requirement!=Requirement::None{
            let active=de_f_status(153,id)==1;
            text_at(-89.,84.,d.requirement.label(),10.5*scale,if active{GREEN}else{AMBER},178.,TextRole::Strong);
        }
    }
    text_at(-89.,104.,card_name(id),18.3*scale,WHITE,178.,TextRole::Strong);
}
fn value(id:u32,k:u32)->f32{if k==11&&de_f_status(74,3)==0||k==12&&de_f_status(74,2)==0{-1.}else if k==17{de_f_vehicle_stat(id,5)*(1.-de_f_vehicle_stat(id,7)*((0.8_f32-0.32)/0.67).clamp(0.,1.))}else{de_f_vehicle_stat(id,k)}}
fn format_value(v:f32,k:u32,units:display_prefs::Display)->String{if v<0.&&!matches!(k,18|21){return if matches!(k,11|12){UNMEASURED.into()}else{"—".into()}}match k{0=>rank(v as u32).into(),1|15=>format!("{} % réf.",number(v,0)),2=>format!("{} tr/min",number(v,0)),3|11|12|24=>format!("{} %",number(v,0)),45=>format!("{} s",number(v,3)),5|17=>format!("{} m/s²",number(v,2)),8=>format!("{} % réf.",number(v*100.,0)),16=>number(v,0),18=>format!("{} ms",number(v*1000.,0)),22=>{let (scale,unit)=units.boost();display_prefs::value_unit64(v as f64*scale,if unit=="kPa"{0}else{1},unit)},19|21=>format!("{} pts",number(v*100.,1)),_=>format!("{} pts",number(v,0))}}
fn stats(p:&Painter,l:Layout,id:u32,units:display_prefs::Display){
    p.rect_filled(l.rect(1266.,0.,654.,1080.),0.,Color32::from_rgb(17,28,37));p.line_segment([l.pos(1266.,0.),l.pos(1266.,1080.)],Stroke::new(l.scale,DIM.gamma_multiply(0.4)));
    txt(p,l,1298.,139.,13.,"BONUS DE RUN",GREEN,TextRole::Kicker);txt(p,l,1298.,161.,31.,card_name(id),rarity(id).1,TextRole::Heavy);
    if let Some(d)=card_rewards::definition(id as u16){
        let status=de_f_status(153,id);
        let label=if id==10&&de_f_status(231,0)!=0{"Puissance + · Usure moteur + · Limiteur réglé par ECU".into()}else if status==0{d.description.to_string()}else{format!("{} · {}",d.requirement.label(),if status==1{"Actif"}else{"Inactif"})};
        txt(p,l,1298.,206.,15.,label,if status==2{AMBER}else{DIM},TextRole::Body);
    }
    txt(p,l,1298.,232.,12.,"STATISTIQUE",DIM,TextRole::Kicker);p.text(l.pos(1710.,232.),Align2::RIGHT_TOP,"ACTUEL",l.font(12.,TextRole::Mono),DIM);p.text(l.pos(1885.,232.),Align2::RIGHT_TOP,"APERÇU",l.font(12.,TextRole::Mono),DIM);
    let groups:[(&str,&[(&str,u32,i32)]);6]=[("CLASSE",&[("Rang",0,0),("¼ mile estimé",45,-1)]),("MOTEUR",&[("Couple",1,1),("Régime max.",2,0),("Boost",22,1),("Débit",24,1),("Passage",18,-1),("Départ",19,1)]),("MOTRICITÉ",&[("Patinage",3,-1),("Adhérence",21,1)]),("FREINAGE",&[("Freins froids",5,1),("Freins chauds",17,1),("Refroidissement",8,1)]),("USURE / PASSE",&[("Pneus",9,-1),("Embrayage",10,-1),("Moteur",13,-1),("Boîte",14,-1),("Fluides",20,-1)]),("CONDITION",&[("Pneus",11,1),("Embrayage",12,1),("Kits secours",16,1)])];
    let mut y=248.;for (group,rows) in groups{p.rect_filled(l.rect(1298.,y,590.,26.),0.,Color32::from_rgb(31,47,57));txt(p,l,1303.,y+5.,12.,group,DIM,TextRole::Kicker);y+=26.;for &(name,k,dir) in rows{if k==22&&value(0,22)<=0.{continue}if k==24&&value(0,22)<=0.&&value(0,24)>=99.9&&value(id,24)>=99.9{continue}let a=value(0,k);let b=value(id,k);let aa=format_value(a,k,units);let bb=format_value(b,k,units);let changed=aa!=bb;let c=if b<0.&&!matches!(k,18|21){DIM}else if aa==bb{WHITE}else if dir==0{rarity(id).1}else if (b-a)*dir as f32>0.{GREEN}else{AMBER};txt(p,l,1300.,y+5.,15.,name,WHITE,TextRole::Body);p.text(l.pos(1710.,y+5.),Align2::RIGHT_TOP,aa,l.font(15.,TextRole::Body),if a<0.&&!matches!(k,18|21){DIM}else{WHITE});let preview=p.text(l.pos(1885.,y+5.),Align2::RIGHT_TOP,&bb,l.font(15.,TextRole::Body),c);if changed{p.line_segment([pos2(preview.min.x,preview.max.y+1.8*l.scale),pos2(preview.max.x,preview.max.y+1.8*l.scale)],Stroke::new(1.5*l.scale,c));}p.line_segment([l.pos(1298.,y+29.),l.pos(1888.,y+29.)],Stroke::new(l.scale,Color32::from_rgb(44,60,70)));y+=30.;}}
    if y<1030.{txt(p,l,1298.,y+10.,12.,"Usure de service · chaleur et surcharge en plus",DIM,TextRole::Body);}
}

#[derive(Clone,Copy)]
struct CardTouch{device:TouchDeviceId,finger:TouchId,card:u32,start:Pos2}
#[derive(Default)]pub(super) struct Draft{pub selected:Option<u32>,pub block:bool,navigating:bool,tool_focus:Option<u8>,last_mouse:Option<Pos2>,pointer_down_card:Option<u32>,card_touch:Option<CardTouch>,discard:Option<(u32,f32)>,positions:std::collections::BTreeMap<u32,f32>,scales:std::collections::BTreeMap<u32,f32>}
pub(super) enum Choice{None,Take(u32),Block(u32),Reroll}
impl Draft{
    pub fn fixture()->Self{let ids:Vec<u32>=(0..status(23)).map(|i|de_f_status(24,i)).collect();let selected=ids.first().copied();let scales=ids.iter().map(|&id|(id,if Some(id)==selected{1.095}else{1.})).collect();Self{selected,scales,..Self::default()}}
    pub fn cancel_block(&mut self){if self.discard.is_none(){self.block=false;}}
    pub fn draw(&mut self,ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,art:&RewardArt,dt:f32,pad:input::PadFrame,units:display_prefs::Display,mobile:bool)->Choice{
        let ids:Vec<u32>=(0..status(23)).map(|i|de_f_status(24,i)).collect();if ids.is_empty(){return Choice::None}
        if !self.selected.is_some_and(|id|ids.contains(&id)){self.selected=ids.first().copied();}
        let dt=dt.clamp(0.,0.1);let busy=self.discard.is_some();if let Some((id,age))=self.discard.as_mut(){*age+=dt;if *age>=0.335{let id=*id;self.discard=None;self.block=false;self.positions.remove(&id);self.scales.remove(&id);return Choice::Block(id);}}
        p.rect_filled(p.clip_rect(),0.,Color32::from_black_alpha(165));p.text(l.pos(633.,265.),Align2::CENTER_TOP,"VICTOIRE",l.font(12.2,TextRole::Mono),GREEN);let title=ui_type::galley(p,l,"Récompenses",54.4,TextRole::Strong,-0.045,WHITE);p.galley(l.pos(633.,292.)-vec2(title.size().x/2.,0.),title,WHITE);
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
        let mut touch_activity=false;let mut card_selected_this_frame=false;
        if mobile{
            // Actual Touch End carries its position even when the platform
            // emits PointerGone alongside it. Select only; a separate button
            // commits the offered card. A drag/cancel never selects.
            let pick=|m|drawings.iter().rev().find(|(_,_,center,angle,scale,_)|{
                ui_layout::TransformedRect{center:*center,half:vec2(104.,156.),angle:*angle,scale:l.scale**scale,corner:9.}.contains(m)
            }).map(|v|v.1);
            ctx.input(|i|{
                if !i.focused||busy{self.card_touch=None;return}
                for e in &i.events{
                    let Event::Touch{device_id,id,phase,pos,..}=*e else{continue};
                    touch_activity=true;
                    match phase{
                        TouchPhase::Start=>{
                            if self.card_touch.is_none(){if let Some(card)=pick(pos){self.card_touch=Some(CardTouch{device:device_id,finger:id,card,start:pos});}}
                        }
                        TouchPhase::Move=>{
                            if self.card_touch.is_some_and(|t|t.device==device_id&&t.finger==id&&(pos-t.start).length()>12.){self.card_touch=None;}
                        }
                        TouchPhase::End=>{
                            if let Some(t)=self.card_touch.filter(|t|t.device==device_id&&t.finger==id){
                                self.card_touch=None;
                                if (pos-t.start).length()<=12.&&pick(pos)==Some(t.card){self.selected=Some(t.card);self.tool_focus=None;self.navigating=false;card_selected_this_frame=true;}
                            }
                        }
                        TouchPhase::Cancel=>{
                            if self.card_touch.is_some_and(|t|t.device==device_id&&t.finger==id){self.card_touch=None;}
                        }
                    }
                }
            });
        }
        if busy {self.pointer_down_card=None;}else if mobile{
            // A mouse on a touch-capable device is also selection-only.
            let (pressed,released)=ctx.input(|i|(i.pointer.button_pressed(PointerButton::Primary),i.pointer.button_released(PointerButton::Primary)));
            if touch_activity||self.card_touch.is_some(){self.pointer_down_card=None;}else{
                if pressed{self.pointer_down_card=hovered;}
                if released{let start=self.pointer_down_card.take();if start.is_some()&&start==hovered{self.selected=start;self.tool_focus=None;card_selected_this_frame=true;}}
            }
        }else{
            if !self.navigating&&key==0&&!pad.a{if let Some(id)=hovered{self.selected=Some(id);}}
            let (pressed,released)=ctx.input(|i|(i.pointer.button_pressed(PointerButton::Primary),i.pointer.button_released(PointerButton::Primary)));
            if pressed{self.pointer_down_card=hovered;if let Some(id)=hovered{self.navigating=false;self.tool_focus=None;self.selected=Some(id);}}
            if released{let start=self.pointer_down_card.take();if start.is_some()&&start==hovered{action=start;}}
        }
        for(sel,id,c,a,s,o)in drawings{card(p,l,art,id,c,a,s,o,sel,self.block);}
        stats(p,l,self.selected.unwrap_or(prev),units);
        if !busy&&(pad.a||ctx.input(|i|i.key_pressed(Key::Enter)||i.key_pressed(Key::Space))){
            match self.tool_focus{Some(0) if reroll_ready=>{self.tool_focus=None;return Choice::Reroll},Some(1) if block_action_ready=>{self.block=!self.block;self.tool_focus=None;},_=>action=self.selected}
        }
        let base=457.;
        let (reroll_rect,block_rect)=if mobile{(l.rect(381.,790.,244.,62.),l.rect(641.,790.,244.,62.))}else{(l.rect(base,773.,136.,39.),l.rect(base+148.,773.,136.,39.))};
        let relance_label=format!("Relancer · {relances}");
        let block_label=format!("Bloquer · {blocages}");
        let reroll_click=small(ui,p,l,reroll_rect,"reroll",&relance_label,reroll_ready,self.tool_focus==Some(0));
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
            self.pointer_down_card=None;self.card_touch=None;
            action=None;
        }
        if mobile{
            let label=if self.block{"Bloquer la carte"}else{"Valider la carte"};
            let ready=!busy&&self.selected.is_some()&&(!self.block||block_ready);
            let confirmed=small(ui,p,l,l.rect(381.,870.,504.,76.),"reward-confirm",label,ready,true);
            p.text(l.pos(633.,963.),Align2::CENTER_TOP,
                if self.block{"Sélectionne la carte à bloquer."}else{"Sélectionne une carte, puis valide ton choix."},
                l.font(20.,TextRole::Strong),if self.block{AMBER}else{DIM});
            if confirmed&&ready&&self.card_touch.is_none()&&!card_selected_this_frame{action=self.selected;}
        }
        if let Some(id)=action{
            if self.block{if block_ready{self.discard=Some((id,0.));}}
            else{return Choice::Take(id)}
        }
        if self.block&&!mobile{
            let noun=if blocages==1{"restant"}else{"restants"};
            txt(p,l,base+302.,784.,16.,format!("Choisir · {blocages} {noun}"),AMBER,TextRole::Strong);
            p.text(l.pos(633.,825.),Align2::CENTER_TOP,"Choisis la carte à bloquer. Elle ne sera pas remplacée.",l.font(16.,TextRole::Body),AMBER);
        }
        ctx.request_repaint();Choice::None
    }
}


// Fixture-only gallery uses the exact card renderer; it does not touch
// progression, the journal, reward eligibility, or the random sequence.
pub(super) fn mystery_art(ctx:&Context,p:&Painter,c:Pos2,s:f32,id:u32){
    let Some(i)=index(id)else{return};
    let key=Id::new(("mystery-card",i));
    let tex=ctx.data(|d|d.get_temp::<TextureHandle>(key)).unwrap_or_else(||{
        let img=image::load_from_memory(REWARD_ART[i]).expect("bundled card artwork").into_rgba8();
        let tex=texture(ctx,&format!("mystery-card-{i}"),img);
        ctx.data_mut(|d|d.insert_temp(key,tex.clone()));tex
    });
    p.image(tex.id(),Rect::from_center_size(c,vec2(132.,132.)*s),Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),WHITE);
}
pub(super) fn catalog(p:&Painter,l:Layout,art:&RewardArt){
    txt(p,l,68.,40.,18.,"DRAG ENGINE / ILLUSTRATIONS",GREEN,TextRole::Kicker);
    txt(p,l,68.,70.,55.,"Récompenses",WHITE,TextRole::Display);
    txt(p,l,68.,160.,25.,"Cartes actuelles",WHITE,TextRole::Strong);
    for id in 9..=18{card(p,l,art,id,l.pos(104.+190.*(id-9)as f32,350.),0.,0.82,1.,false,false);}
    txt(p,l,68.,552.,25.,"Autres bonus de run",DIM,TextRole::Strong);
    for (i,id) in (1..=8).chain(19..=20).enumerate(){card(p,l,art,id,l.pos(104.+190.*i as f32,796.),0.,0.82,1.,false,false);}
}
#[cfg(test)] mod art_tests{
    use super::*;
    #[test]fn every_known_card_has_nonempty_unique_bundled_art(){
        let mut images=std::collections::HashSet::new();
        assert_eq!(REWARD_ART.len(),card_rewards::MAX_CARD as usize);
        assert_eq!(index(0),None);assert_eq!(index(21),None);
        for id in 1..=20{
            let img=image::load_from_memory(REWARD_ART[index(id).unwrap()]).expect("bundled reward model render").into_rgba8();
            assert_eq!(img.dimensions(),(512,512));
            assert_eq!(img.get_pixel(0,0)[3],0);
            assert!(img.pixels().filter(|p|p[3]>0).count()>1000,"empty art for {id}");
            assert!(images.insert(img.into_raw()),"duplicate art for {id}");
        }
    }
    #[test]fn normalized_art_is_centered_preserves_alpha_and_corrects_dark_tires(){
        for id in 1..=20{
            let mut img=image::load_from_memory(REWARD_ART[index(id).unwrap()]).unwrap().into_rgba8();
            let original=img.clone();
            let frame=normalize_icon(&mut img);
            let mut lo=vec2(f32::MAX,f32::MAX);let mut hi=vec2(f32::MIN,f32::MIN);
            let(mut before,mut after)=(0u64,0u64);
            for ((x,y,p),q) in img.enumerate_pixels().zip(original.pixels()){
                assert_eq!(p[3],q[3]);
                if p[3]>30{
                    let position=vec2(x as f32-255.5,y as f32-255.5)*frame.side/512.+frame.offset;
                    lo=lo.min(position);hi=hi.max(position);
                    before+=u64::from(q[3])*(u64::from(q[0])+u64::from(q[1])+u64::from(q[2]));
                    after+=u64::from(p[3])*(u64::from(p[0])+u64::from(p[1])+u64::from(p[2]));
                }
            }
            assert!((lo+hi).length()<0.001,"icon {id} is not centered");
            let longest=(hi-lo).x.max((hi-lo).y);
            assert!((141.0..159.0).contains(&longest),"icon {id} footprint {longest}");
            if (12..=14).contains(&id){assert!(after>before*12/10,"tires need readable midtones");}
            assert!(after>=before);
        }
    }

}

#[cfg(test)]
mod receipt_tests {
    use super::*;

    #[test]
    fn cutter_variants_keep_a_clean_top_and_distinct_bottoms() {
        assert_eq!(CUT_ENDS.len(), 4);
        for (variant, cut) in CUT_ENDS.iter().enumerate() {
            assert_eq!(cut[0].0, 0.);
            assert_eq!(cut.last().unwrap().0, PAPER_W);
            assert!(cut.windows(2).all(|p| p[0].0 < p[1].0));
            assert!(cut.iter().all(|&(_, depth)| (0.5..24.).contains(&depth)));
            assert!(!CUT_ENDS[..variant].contains(cut));
            let mesh = paper_mesh(variant, PAPER_H * 1.03, TextureId::User(1), pos2);
            for (col, &(x, depth)) in mesh.vertices.chunks_exact(3).zip(*cut) {
                assert_eq!(col[0].pos, pos2(x, 0.));
                assert_eq!(col[2].pos, pos2(x, PAPER_H - depth));
                assert_eq!(col[2].color.a(), 255);
            }
        }
    }


    #[test]
    fn shadow_and_curl_follow_feed_and_cut_without_moving_paper_vertices(){
        for variant in 0..4{
            for step in 0..=500{
                let feed=PAPER_H*1.03*step as f32/500.;
                let sheet=paper_mesh(variant,feed,TextureId::User(1),pos2);
                for &(dx,dy,alpha) in &PAPER_SHADOW_SAMPLES{
                    let shadow=paper_shadow(&sheet,1.,dx,dy,alpha);
                    assert_eq!(shadow.indices,sheet.indices);
                    for (source,cast) in sheet.vertices.iter().zip(&shadow.vertices){
                        assert!(cast.pos.distance(source.pos+vec2(dx,dy))<0.00001);
                        assert!(cast.color.a()<=source.color.a());
                    }
                }
                let curl=paper_curl(&sheet,feed,pos2);
                for (source,band) in sheet.vertices.chunks_exact(3).zip(curl.vertices.chunks_exact(5)){
                    assert!(band.windows(2).all(|p|p[0].pos.y<=p[1].pos.y));
                    for point in band{
                        assert!((point.pos.x-source[2].pos.x).abs()<0.001);
                        assert!(point.pos.y<=source[2].pos.y+0.001);
                        if step==0||step==500{assert_eq!(point.color.a(),0);}
                    }
                }
            }
        }
    }

    #[test]
    fn animated_paper_has_one_continuous_uv_and_no_missing_or_overlapping_area() {
        let feather = PAPER_H * 0.02;
        let t = |x, y| pos2(x * 0.8 + y * 0.02 + 34., y * 0.8 - x * 0.02 + 12.);
        let tex = TextureId::User(1);
        for (variant, cut) in CUT_ENDS.iter().enumerate() {
            let bottom_at = |x: f32| {
                let pair = cut.windows(2).find(|pair| x <= pair[1].0 + 0.0001).unwrap();
                let (x0, d0) = pair[0];
                let (x1, d1) = pair[1];
                PAPER_H - (d0 + (d1 - d0) * ((x - x0) / (x1 - x0)))
            };
            // Move through every part of the feed, including the transition
            // across the variable bottom and when the page is completely out.
            for step in 0..=500 {
                let feed = PAPER_H * 1.03 * step as f32 / 500.;
                let mesh = paper_mesh(variant, feed, tex, t);
                assert_eq!(mesh.texture_id, tex);
                let yx = |uv: Pos2| (uv.x * PAPER_W, uv.y * PAPER_H);
                let columns: Vec<_> = mesh.vertices.chunks_exact(3).collect();
                assert!(columns.windows(2).all(|c| c[0][0].uv.x < c[1][0].uv.x));
                for col in &columns {
                    let (x, end) = yx(col[2].uv);
                    assert!((end - bottom_at(x).min(feed)).abs() < 0.001);
                    for v in *col {
                        let (x, y) = yx(v.uv);
                        assert!(v.pos.distance(t(x, y)) < 0.001);
                        let alpha = ((feed - y) / feather).clamp(0., 1.) * 255.;
                        assert!((f32::from(v.color.a()) - alpha).abs() < 0.51);
                    }
                }
                let covered: f32 = mesh.indices.chunks_exact(3).map(|tri| {
                    let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[i as usize].uv);
                    ((b.x-a.x)*(c.y-a.y)-(b.y-a.y)*(c.x-a.x))*0.5
                }).sum();
                // An independently sampled integral of the expected outline
                // catches missing wedges at intersections and overlapping bands.
                let target = (0..480).map(|x| bottom_at(x as f32 + 0.5).min(feed)/PAPER_H)
                    .sum::<f32>()/PAPER_W;
                assert!((covered - target).abs() < 0.00002, "variant {variant} step {step}");
            }
        }
    }
}

#[cfg(test)]mod receipt_scrim_tests{
    use super::*;
    #[test]fn receipt_scrim_reaches_physical_edges_including_cutouts(){
        for (w,h,insets) in [(2048.,945.,[84.,0.,0.,0.]),(2048.,945.,[0.,0.,84.,0.]),(1560.,720.,[0.,0.,0.,0.]),(1920.,1080.,[0.,0.,0.,0.])]{
            let screen=Rect::from_min_size(Pos2::ZERO,vec2(w,h));
            let l=Layout::new(Layout::safe(screen,insets));let m=receipt_scrim(screen,l);
            assert_eq!(m.vertices[1].pos.x,screen.right());assert_eq!(m.vertices[2].pos.x,screen.right());
            assert_eq!(m.vertices[1].pos.y,screen.top());assert_eq!(m.vertices[2].pos.y,screen.bottom());
            assert_eq!(m.vertices[0].color,Color32::TRANSPARENT);
            assert_eq!(m.vertices[1].color,Color32::from_rgba_unmultiplied(3,8,16,105));
        }
    }
}
