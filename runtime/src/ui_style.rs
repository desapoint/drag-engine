//! Shared visual controls. Coordinates are local to a normalized icon tile;
//! all drawing goes through the same Rust painter on native and WASM.
use super::*;
#[derive(Clone,Copy)]pub(super) enum Icon{Trash,Chevron,Map,Cup,Garage,Shop,Menu,Settings,Clock}
pub(super) fn icon(p:&Painter,r:Rect,kind:Icon,c:Color32){
    let u=r.width().min(r.height())/24.;let o=r.center()-Vec2::splat(12.*u);
    let q=|x:f32,y:f32|o+vec2(x,y)*u;
    let stroke=Stroke::new((1.9*u).max(1.),c);
    let line=|a:(f32,f32),b:(f32,f32)|p.line_segment([q(a.0,a.1),q(b.0,b.1)],stroke);
    let poly=|xy:&[(f32,f32)]|p.add(Shape::line(xy.iter().map(|&(x,y)|q(x,y)).collect(),stroke));
    let box_at=|x:f32,y:f32,w:f32,h:f32|p.rect_stroke(Rect::from_min_max(q(x,y),q(x+w,y+h)),1.2*u,stroke,StrokeKind::Inside);
    match kind{
        Icon::Trash=>{poly(&[(5.,6.),(6.5,20.),(17.5,20.),(19.,6.)]);line((3.,6.),(21.,6.));poly(&[(9.,6.),(9.,3.),(15.,3.),(15.,6.)]);line((10.,9.),(10.,17.));line((14.,9.),(14.,17.));}
        Icon::Chevron=>{poly(&[(9.,4.),(16.,12.),(9.,20.)]);}
        Icon::Map=>{poly(&[(3.,6.),(9.,3.),(15.,6.),(21.,3.),(21.,19.),(15.,22.),(9.,19.),(3.,22.),(3.,6.)]);line((9.,3.),(9.,19.));line((15.,6.),(15.,22.));}
        Icon::Cup=>{poly(&[(7.,3.),(17.,3.),(17.,10.),(15.,14.),(12.,15.),(9.,14.),(7.,10.),(7.,3.)]);poly(&[(7.,5.),(3.,5.),(3.,10.),(5.,12.),(8.,12.)]);poly(&[(17.,5.),(21.,5.),(21.,10.),(19.,12.),(16.,12.)]);line((12.,15.),(12.,20.));line((7.,21.),(17.,21.));}
        Icon::Garage=>{poly(&[(2.,8.),(12.,3.),(22.,8.),(22.,21.),(2.,21.),(2.,8.)]);box_at(6.,11.,12.,10.);line((6.,15.),(18.,15.));line((6.,18.),(18.,18.));}
        Icon::Shop=>{poly(&[(3.,5.),(21.,5.),(19.,12.),(5.,12.),(3.,5.)]);poly(&[(5.,12.),(5.,21.),(19.,21.),(19.,12.)]);box_at(9.,15.,6.,6.);}
        Icon::Menu=>{for y in [6.,12.,18.]{line((4.,y),(20.,y));}}
        Icon::Settings=>{let pts=(0..=24).map(|i|{let a=i as f32*std::f32::consts::TAU/24.;let radius=if i%3==0{8.}else{10.};q(12.+radius*a.cos(),12.+radius*a.sin())}).collect();p.add(Shape::line(pts,stroke));p.circle_stroke(q(12.,12.),3.5*u,stroke);}
        Icon::Clock=>{p.circle_stroke(q(12.,12.),9.*u,stroke);poly(&[(12.,6.),(12.,12.),(16.,14.)]);}
    }
}
#[derive(Clone,Copy)]pub(super) enum Sweep{Gloss,Momentum,Launch,Delete,Dialog}
/// Layered fill, soft leading edge, and independent highlight after the
/// selected fill finishes. All states use existing focus, never OS outlines.
pub(super) fn sweep(p:&Painter,r:Rect,l:Layout,m:&Motion,kind:Sweep){
    let (base_a,base_b,fill_a,fill_b,lead)=match kind{
        Sweep::Momentum=>(Color32::from_rgb(24,40,51),Color32::from_rgba_unmultiplied(24,40,51,0),Color32::from_rgb(48,66,58),Color32::from_rgb(23,44,50),Color32::from_rgb(180,200,142)),
        Sweep::Delete=>(Color32::TRANSPARENT,Color32::TRANSPARENT,Color32::from_rgb(121,62,64),Color32::from_rgb(82,39,44),Color32::from_rgb(242,169,159)),
        Sweep::Launch=>(Color32::from_rgb(83,111,53),Color32::from_rgb(114,142,73),Color32::from_rgb(213,229,178),Color32::from_rgb(175,194,138),Color32::from_rgb(233,248,198)),
        Sweep::Dialog=>(Color32::from_rgb(18,29,38),Color32::from_rgb(35,50,56),GREEN,Color32::from_rgb(166,189,126),Color32::from_rgb(225,241,188)),
        Sweep::Gloss=>(Color32::from_rgba_unmultiplied(11,20,28,238),Color32::from_rgba_unmultiplied(23,32,38,5),Color32::from_rgb(213,229,178),Color32::from_rgb(175,194,138),Color32::from_rgb(228,243,188)),
    };
    gradient(p,r,base_a,base_b,false);
    let x=r.left()+r.width()*smooth(m.value)*1.2;
    if m.value>0.{
        let end=x.min(r.right());let solid=(x-r.width()*0.12).clamp(r.left(),r.right());
        if solid>r.left(){gradient(p,Rect::from_min_max(r.min,pos2(solid,r.bottom())),fill_a,fill_b,false);}
        if end>solid{let mid=solid+(end-solid)*0.48;gradient(p,Rect::from_min_max(pos2(solid,r.top()),pos2(mid,r.bottom())),fill_b,lead,false);gradient(p,Rect::from_min_max(pos2(mid,r.top()),pos2(end,r.bottom())),lead,Color32::TRANSPARENT,false);}
        // Reflection starts after the fill, tapers to zero at both ends.
        let progress=((m.shine-0.57)/0.43).clamp(0.,1.);
        if progress>0.&&progress<1.{
            let opacity=(progress*8.).min((1.-progress)*7.).min(1.);
            let center=r.left()+r.width()*(progress*1.65-0.32);
            let streak=r.width()*0.28;let clip=p.with_clip_rect(Rect::from_min_max(r.min,pos2(end,r.bottom())));
            let c=Color32::from_white_alpha((85.*opacity)as u8);
            gradient(&clip,Rect::from_min_max(pos2(center-streak,r.top()),pos2(center,r.bottom())),Color32::TRANSPARENT,c,false);
            gradient(&clip,Rect::from_min_max(pos2(center,r.top()),pos2(center+streak,r.bottom())),c,Color32::TRANSPARENT,false);
        }
    }
    if !matches!(kind,Sweep::Delete|Sweep::Momentum){p.rect_filled(Rect::from_min_size(r.min,vec2(2.*l.scale,r.height())),0.,DIM);}
}

/// Navigation and tab buttons use a restrained dark-selected treatment;
/// primary transactional actions retain their brighter semantic style.
pub(super) fn nav_button(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,label:&str,enabled:bool,active:bool,glyph:Option<Icon>)->bool{
    let hit=nav_ui::interact(ui,r,Id::new(id),if enabled{Sense::click()}else{Sense::hover()});
    let hot=enabled&&(hit.hovered()||hit.has_focus());
    let fg=if !enabled{Color32::from_rgb(95,110,122)}else if active||hot{GREEN}else{DIM};
    let fill=if hot{Color32::from_rgb(53,69,60)}else if active{Color32::from_rgb(45,61,48)}else{Color32::TRANSPARENT};
    if fill!=Color32::TRANSPARENT{p.rect_filled(r,3.*l.scale,fill);p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,if hot{GREEN}else{Color32::from_rgb(81,105,78)}),StrokeKind::Inside);}
    if let Some(glyph)=glyph{
        if label.is_empty(){icon(p,Rect::from_center_size(r.center(),Vec2::splat(25.*l.scale)),glyph,fg);}
        else{icon(p,Rect::from_center_size(r.left_center()+vec2(17.*l.scale,0.),Vec2::splat(21.*l.scale)),glyph,fg);p.text(r.left_center()+vec2(33.*l.scale,0.),Align2::LEFT_CENTER,label,l.font(17.,false),fg);}
    }else{p.text(r.center(),Align2::CENTER_CENTER,label,l.font(19.,false),fg);}
    enabled&&hit.clicked()
}
