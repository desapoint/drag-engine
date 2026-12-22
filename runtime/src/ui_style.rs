//! Shared visual controls. Coordinates are local to a normalized icon tile;
//! all drawing goes through the same Rust painter on native and WASM.
use super::*;
/// All authored controls share hit clipping, focus, disabled state and action
/// delivery. Render role is distinct from the persistent selected value.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ButtonRole{Primary,Secondary,Segment,Navigation,Tab,Rail,Danger}
impl ButtonRole{
    /// Actions are momentary, while these roles represent a persistent choice.
    pub(super) fn selectable(self)->bool{matches!(self,Self::Segment|Self::Navigation|Self::Tab|Self::Rail)}
    fn label_role(self)->ui_type::Role{if matches!(self,Self::Primary|Self::Danger|Self::Navigation|Self::Tab){TextRole::Heavy}else if matches!(self,Self::Rail){TextRole::Medium}else{TextRole::Body}}
}
#[derive(Clone,Copy,Debug)]
pub(super) struct ControlSpec{pub role:ButtonRole,pub enabled:bool,pub selected:bool}
impl ControlSpec{
    pub fn new(role:ButtonRole)->Self{Self{role,enabled:true,selected:false}}
    pub fn enabled(mut self,v:bool)->Self{self.enabled=v;self}
    pub fn selected(mut self,v:bool)->Self{self.selected=v&&self.role.selectable();self}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) struct ControlState{pub enabled:bool,pub hot:bool,pub pressed:bool,pub selected:bool}
pub(super) struct Control{pub hit:nav_ui::Hit,pub state:ControlState}
impl Control{pub fn clicked(&self)->bool{self.state.enabled&&self.hit.clicked()}}
pub(super) fn control(ui:&mut Ui,p:&Painter,r:Rect,id:Id,spec:ControlSpec)->Option<Control>{
    let visible=ui_layout::visible(r,p.clip_rect())?;
    let hit=nav_ui::interact(ui,visible,id,if spec.enabled{Sense::click()}else{Sense::hover()});
    let state=ControlState{enabled:spec.enabled,hot:spec.enabled&&(hit.hovered()||hit.has_focus()),pressed:spec.enabled&&hit.is_pointer_button_down_on(),selected:spec.selected};
    Some(Control{hit,state})
}
const DISABLED:Color32=Color32::from_rgb(95,110,122);
pub(super) fn button_frame(p:&Painter,l:Layout,r:Rect,spec:ControlSpec,state:ControlState)->Color32{
    let hot=state.enabled&&(state.hot||state.pressed);
    let selected=state.selected&&spec.role.selectable();
    // Hover/focus is a transient blue-green fill. Only an active choice
    // receives the permanent lime indicator; it survives hover elsewhere.
    let hover_fill=Color32::from_rgb(44,65,75);
    let selected_fill=if hot{Color32::from_rgb(81,104,73)}else{Color32::from_rgb(62,83,57)};
    let (fill,border,fg)=match spec.role{
        ButtonRole::Navigation=>(if selected{selected_fill}else if hot{hover_fill}else{Color32::TRANSPARENT},Color32::TRANSPARENT,if selected{GREEN}else if hot{WHITE}else{DIM}),
        ButtonRole::Tab=>(if selected{if hot{Color32::from_rgb(49,68,56)}else{Color32::from_rgb(31,46,42)}}else if hot{hover_fill}else{Color32::TRANSPARENT},Color32::TRANSPARENT,if selected{GREEN}else if hot{WHITE}else{DIM}),
        ButtonRole::Rail=>(if selected{selected_fill}else if hot{hover_fill}else{Color32::TRANSPARENT},Color32::TRANSPARENT,if selected{GREEN}else if hot{WHITE}else{DIM}),
        ButtonRole::Primary=>(if hot{mix(GREEN,WHITE,0.14)}else{GREEN},GREEN,DARK),
        ButtonRole::Danger=>(if hot{Color32::from_rgb(153,69,66)}else{Color32::from_rgb(112,51,51)},Color32::from_rgb(212,142,130),WHITE),
        ButtonRole::Segment=>(if selected{selected_fill}else if hot{hover_fill}else{Color32::from_rgb(21,35,45)},if selected{GREEN}else{Color32::from_rgb(67,88,100)},if selected{GREEN}else{WHITE}),
        ButtonRole::Secondary=>(if hot{hover_fill}else{Color32::from_rgb(21,35,45)},Color32::from_rgb(67,88,100),WHITE),
    };
    let fg=if state.enabled||selected{fg}else{DISABLED};
    let (fill,border)=if !state.enabled&&matches!(spec.role,ButtonRole::Primary|ButtonRole::Danger){(Color32::from_rgb(28,40,49),Color32::from_rgb(67,88,100))}else{(if state.enabled&&state.pressed&&fill!=Color32::TRANSPARENT{mix(fill,DARK,0.16)}else{fill},border)};
    if fill!=Color32::TRANSPARENT{
        if spec.role==ButtonRole::Rail{gradient(p,r,fill,if selected{Color32::from_rgb(35,53,40)}else{Color32::from_rgb(22,40,44)},false);}
        else{p.rect_filled(r,3.*l.scale,fill);if border!=Color32::TRANSPARENT{p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,border),StrokeKind::Inside);}}
    }
    if selected{
        match spec.role{
            ButtonRole::Rail|ButtonRole::Segment=>{p.rect_filled(Rect::from_min_size(r.min,vec2(4.*l.scale,r.height())),0.,GREEN);}
            ButtonRole::Tab|ButtonRole::Navigation=>{p.line_segment([r.left_bottom()+vec2(3.*l.scale,-2.*l.scale),r.right_bottom()+vec2(-3.*l.scale,-2.*l.scale)],Stroke::new(3.*l.scale,GREEN));}
            _=>{}
        }
    }
    fg
}
/// Measure text, then fit it to the authored rectangle (never overflow into
/// the adjacent control). A caller can use ButtonSize::measure for auto width.
pub(super) fn control_text(p:&Painter,l:Layout,r:Rect,label:&str,size:f32,role:ui_type::Role,fg:Color32){
    let mut size=size;let max=(r.width()-16.*l.scale).max(1.);
    let g=p.layout_no_wrap(label.to_owned(),ui_type::font(l,size,role),fg);
    if g.size().x>max{size*=max/g.size().x;}
    p.text(r.center(),Align2::CENTER_CENTER,label,ui_type::font(l,size,role),fg);
}
pub(super) fn button(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,label:&str,spec:ControlSpec)->bool{
    let Some(c)=control(ui,p,r,Id::new(id),spec)else{return false};
    let fg=button_frame(p,l,r,spec,c.state);
    let role=spec.role.label_role();
    control_text(p,l,r,label,if spec.role==ButtonRole::Tab{14.88}else{15.2},role,fg);c.clicked()
}
pub(super) fn slider(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:Id,value:f32,enabled:bool,step:f32,commit_on_release:bool)->Option<f32>{
    let visible=ui_layout::visible(r.expand(5.*l.scale),p.clip_rect())?;
    let hit=nav_ui::adjust(ui,visible,id,if enabled{Sense::click_and_drag()}else{Sense::hover()});
    let mut v=value.clamp(0.,1.);
    let pointer_change=if commit_on_release{hit.clicked()||hit.drag_stopped()}else{hit.dragged()||hit.clicked()};
    if enabled&&pointer_change&&hit.interact_pointer_pos().is_some(){v=((hit.interact_pointer_pos().unwrap().x-r.left())/r.width()).clamp(0.,1.);}
    if enabled&&hit.navigated(){let d=match nav_ui::direction(ui.ctx()){input::Direction::Left=>-step,input::Direction::Right=>step,_=>0.};v=(v+d).clamp(0.,1.);}
    let rail=Rect::from_center_size(r.center(),vec2(r.width(),8.*l.scale));
    p.rect_filled(rail,3.*l.scale,Color32::from_rgb(53,72,82));let end=rail.left()+rail.width()*v;
    p.rect_filled(Rect::from_min_max(rail.min,pos2(end,rail.bottom())),3.*l.scale,if enabled{GREEN}else{DIM});
    p.rect_filled(Rect::from_center_size(pos2(end,rail.center().y),vec2(16.,26.)*l.scale),3.*l.scale,if enabled{GREEN}else{DIM});
    (enabled&&(v-value).abs()>1e-6).then_some(v)
}
pub(super) fn toggle(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:Id,label:&str,value:bool,radio:bool)->bool{
    let spec=ControlSpec::new(ButtonRole::Segment).selected(value);
    let Some(c)=control(ui,p,r,id,spec)else{return false};
    let center=r.left_center()+vec2(17.*l.scale,0.);let edge=if c.state.hot{GREEN}else{DIM};
    if radio{p.circle_filled(center,15.*l.scale,DARK);p.circle_stroke(center,15.*l.scale,Stroke::new(2.*l.scale,edge));if value{p.circle_filled(center,8.*l.scale,GREEN);}}
    else{let q=Rect::from_center_size(center,Vec2::splat(29.*l.scale));p.rect_filled(q,2.*l.scale,if value{GREEN}else{DARK});p.rect_stroke(q,2.*l.scale,Stroke::new(2.*l.scale,edge),StrokeKind::Inside);if value{p.line_segment([q.left_center()+vec2(5.,0.)*l.scale,q.center()+vec2(-1.,6.)*l.scale],Stroke::new(3.*l.scale,DARK));p.line_segment([q.center()+vec2(-1.,6.)*l.scale,q.right_top()+vec2(-5.,7.)*l.scale],Stroke::new(3.*l.scale,DARK));}}
    p.text(r.left_center()+vec2(56.*l.scale,0.),Align2::LEFT_CENTER,label,ui_type::font(l,14.4,TextRole::Body),WHITE);c.clicked()
}
pub(super) fn stat_row(p:&Painter,l:Layout,x:f32,right:f32,y:f32,label:&str,value:&str,size:f32,col:Color32){
    p.text(l.pos(x,y),Align2::LEFT_CENTER,label,ui_type::font(l,size,ui_type::Role::Body),WHITE);
    p.text(l.pos(right,y),Align2::RIGHT_CENTER,value,ui_type::font(l,size,TextRole::Strong),col);
    ui_layout::divider(p,l,x,right+3.,y+19.,Color32::from_rgb(49,67,80));
}
/// Modal frame enforces focus isolation through the same nav layer.
pub(super) fn modal(ctx:&Context,p:&Painter,l:Layout,r:Rect,accent:Color32,scrim:u8){
    nav_ui::overlay(ctx);p.rect_filled(l.full(),0.,Color32::from_black_alpha(scrim));dialog_panel(p,l,r,accent);
}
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
impl Sweep{pub fn advance(self,m:&mut Motion,hot:bool,dt:f32){let (on,off,shine)=match self{
    Self::Momentum|Self::Delete=>(0.255,0.205,0.425),_=>(0.315,0.235,0.555)};
    m.timed(hot,dt,on,off,shine);
}}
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
    let spec=ControlSpec::new(ButtonRole::Navigation).enabled(enabled).selected(active);
    let Some(c)=control(ui,p,r,Id::new(id),spec)else{return false};
    let fg=button_frame(p,l,r,spec,c.state);
    if let Some(glyph)=glyph{
        if label.is_empty(){icon(p,Rect::from_center_size(r.center(),Vec2::splat(25.*l.scale)),glyph,fg);}
        else{icon(p,Rect::from_center_size(r.left_center()+vec2(17.*l.scale,0.),Vec2::splat(21.*l.scale)),glyph,fg);
            let content=Rect::from_min_max(r.min+vec2(30.*l.scale,0.),r.max);
            control_text(p,l,content,label,14.88,TextRole::Heavy,fg);}
    }else{control_text(p,l,r,label,15.2,TextRole::Body,fg);}
    c.clicked()
}

/// Session tabs use the same typography, focus treatment and underline.
pub(super) fn session_tab(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,label:&str,selected:bool)->bool{
    button(ui,p,l,r,id,label,ControlSpec::new(ButtonRole::Tab).selected(selected))
}
pub(super) fn tab_rule(p:&Painter,l:Layout){p.line_segment([l.pos(68.,152.),l.pos(1852.,152.)],Stroke::new(l.scale,Color32::from_rgb(54,73,87)));}
impl Runtime{
    /// Single session masthead. Existing entry points and return semantics
    /// remain intact, including the race resume gate and modal focus block.
    pub(super) fn session_header(&mut self,ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,back:Option<Scene>)->bool{
        p.rect_filled(l.rect(0.,0.,1920.,98.),0.,Color32::from_rgb(16,26,36));
        let x=if back.is_some(){126.}else{ui_layout::GUTTER};
        if let Some(dest)=back{if Self::back_at(ui,p,l,l.rect(ui_layout::HUD_GUTTER,18.,64.,52.),true){
            self.session_back(dest);return true
        }}
        txt(p,l,x,21.,10.72,"QUART DE MILLE / HORS LIGNE",GREEN,TextRole::Kicker);
        let at=l.pos(x,40.);let w=ui_type::title(p,l,at,"DRAG",39.,WHITE).x;ui_type::title(p,l,at+vec2(w+4.*l.scale,0.),"ENGINE",39.,GREEN);
        let nav=[(Scene::Map,"Carte",1210.,88.,Icon::Map),(Scene::Champ,"Championnat",1305.,151.,Icon::Cup),(Scene::Garage,"Garage",1465.,105.,Icon::Garage),(Scene::Market,"Marché",1581.,101.,Icon::Shop),(Scene::Title,"Menu",1707.,96.,Icon::Menu)];
        for (i,(dest,label,x,w,glyph)) in nav.into_iter().enumerate(){
            let selected=self.scene==dest;
            if nav_button(ui,p,l,l.rect(x,30.,w,42.),("nav",i),label,self.current.is_some(),selected,Some(glyph))&&!selected{
                match dest {
                    Scene::Map=>{if garage_ui::status(1)!=0||garage_ui::status(23)!=0||garage_ui::status(0)==5{self.enter_race(ctx);}else{self.route=Some(std::sync::Arc::new(route_ui::Route::read()));self.change(Scene::Map);}}
                    Scene::Market=>{self.parts.reset(parts_ui::View::Market);self.change(dest);}
                    _=>self.change(dest)
                }
                return true
            }
        }
        let selected=self.scene==Scene::Settings;
        if nav_button(ui,p,l,l.rect(1814.,30.,64.,42.),"settings","",self.current.is_some(),selected,Some(Icon::Settings))&&!selected{self.open_settings();return true}
        p.line_segment([l.pos(0.,98.),l.pos(1920.,98.)],Stroke::new(l.scale,Color32::from_rgb(54,73,87)));
        false
    }
    pub(super) fn session_back(&mut self,dest:Scene){
        if self.scene==Scene::Market&&dest==Scene::Garage{self.garage_tab=6;self.parts.reset(parts_ui::View::Inventory);}
        self.change(dest);
    }
    pub(super) fn session_budget(&self,p:&Painter,l:Layout,y:f32){
        let day=garage_ui::status(30).max(1);let time=garage_ui::status(19);
        p.text(l.pos(1851.,y),Align2::RIGHT_CENTER,format!("{} crédits · Jour {} · {}/{}",garage_ui::status(18),1+time/day,time%day,day),l.font(17.,TextRole::Body),GREEN);
    }
}

/// Shared game dialog chrome, with a clear edge and a restrained depth cue.
pub(super) fn dialog_panel(p:&Painter,l:Layout,r:Rect,accent:Color32){
    for i in (1..=5).rev(){p.rect_filled(r.translate(vec2(0.,8.*l.scale)).expand(i as f32*4.*l.scale),5.*l.scale,Color32::from_black_alpha(12));}
    p.rect_filled(r,4.*l.scale,Color32::from_rgb(16,25,34));
    gradient(p,r.shrink(1.*l.scale),Color32::from_rgb(35,48,59),Color32::from_rgb(16,24,34),false);
    p.rect_stroke(r,4.*l.scale,Stroke::new(l.scale,Color32::from_rgb(86,104,123)),StrokeKind::Inside);
    p.line_segment([r.left_top()+vec2(2.,1.)*l.scale,r.right_top()+vec2(-2.,1.)*l.scale],Stroke::new(2.*l.scale,accent));
}

/// Fixture-only component catalogue. Uses the same painter and specifications
/// as game screens, so authoring a new control does not require copying code.
pub(super) fn kit(ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout){
    txt(p,l,ui_layout::GUTTER,40.,18.,"DRAG ENGINE / UI KIT",GREEN,TextRole::Kicker);
    txt(p,l,ui_layout::GUTTER,70.,64.,"Interface components",WHITE,TextRole::Display);
    txt(p,l,ui_layout::GUTTER,165.,22.,"Same logical geometry · same bundled typography · native and Web",DIM,TextRole::Body);
    let roles=[(ButtonRole::Primary,"Primary"),(ButtonRole::Secondary,"Secondary"),(ButtonRole::Danger,"Danger"),(ButtonRole::Segment,"Segment"),(ButtonRole::Navigation,"Navigation"),(ButtonRole::Tab,"Tab"),(ButtonRole::Rail,"List / rail")];
    for (i,(role,label)) in roles.into_iter().enumerate(){
        let y=250.+i as f32*80.;
        txt(p,l,68.,y+10.,20.,label,WHITE,TextRole::Body);
        for (j,(enabled,hot,pressed,selected)) in [(true,false,false,false),(true,true,false,false),(true,true,true,false),(true,false,false,true),(true,true,false,true),(false,false,false,false)].into_iter().enumerate(){
            let r=l.row(315.,y,225.,52.,24.,j);
            if selected&&!role.selectable(){
                p.text(r.center(),Align2::CENTER_CENTER,"—",ui_type::font(l,19.,ui_type::Role::Body),DIM);
                continue;
            }
            let spec=ControlSpec::new(role).enabled(enabled).selected(selected);
            let fg=button_frame(p,l,r,spec,ControlState{enabled,hot,pressed,selected});
            control_text(p,l,r,label,if role==ButtonRole::Tab{14.88}else{15.2},role.label_role(),fg);
        }
    }
    for (j,label) in ["Neutral","Hover / focus","Pressed","Selected","Selected + focus","Disabled"].into_iter().enumerate(){p.text(l.row(315.,207.,225.,30.,24.,j).center(),Align2::CENTER_CENTER,label,ui_type::font(l,18.,ui_type::Role::Mono),DIM);}
    let demo=ui_layout::Box2::new(60.,817.,1800.,200.).inset(8.);p.rect_stroke(demo.screen(l),4.*l.scale,Stroke::new(l.scale,Color32::from_rgb(49,67,80)),StrokeKind::Inside);let r=l.centered(960.,920.,470.,52.);let measured=ui_layout::ButtonSize::NORMAL.measure(l,p,"Automatic width",ui_type::font(l,20.,ui_type::Role::Strong));
    let _=button(ui,p,l,l.rect(68.,865.,measured.x,measured.y),"kit-auto","Automatic width",ControlSpec::new(ButtonRole::Primary));
    let _=toggle(ui,p,l,l.rect(448.,865.,240.,43.),Id::new("kit-radio"),"Radio",true,true);
    let _=toggle(ui,p,l,l.rect(448.,922.,240.,43.),Id::new("kit-check"),"Checkbox",true,false);
    let _=slider(ui,p,l,r,Id::new("kit-slider"),0.65,true,0.01,false);
    let _=Runtime::back_at(ui,p,l,l.rect(1400.,865.,64.,52.),true);
    p.text(l.pos(1480.,890.),Align2::LEFT_CENTER,"Back icon",ui_type::font(l,20.,ui_type::Role::Body),DIM);
    let _=ctx;
}


#[cfg(test)]
mod role_tests{
    use super::*;
    #[test]fn selection_is_persistent_only_for_choice_roles(){
        for role in [ButtonRole::Primary,ButtonRole::Secondary,ButtonRole::Danger]{
            assert!(!ControlSpec::new(role).selected(true).selected);
        }
        for role in [ButtonRole::Segment,ButtonRole::Navigation,ButtonRole::Tab,ButtonRole::Rail]{
            assert!(ControlSpec::new(role).selected(true).selected);
            assert!(ControlSpec::new(role).enabled(false).selected(true).selected);
        }
    }
}
