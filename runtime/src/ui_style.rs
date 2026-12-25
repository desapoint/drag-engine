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
    fn label_role(self)->ui_type::Role{if matches!(self,Self::Primary|Self::Danger|Self::Navigation|Self::Tab){TextRole::Strong}else if matches!(self,Self::Rail){TextRole::Medium}else{TextRole::Body}}
}
/// Shared optical density presets. Geometry and action semantics remain
/// caller-authored; roles define colors, density defines legibility.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ControlDensity{Compact,Standard,Large}
impl ControlDensity{
    pub fn text(self)->f32{match self{Self::Compact=>15.2,Self::Standard=>17.,Self::Large=>18.}}
    pub fn height(self)->f32{match self{Self::Compact=>38.,Self::Standard=>44.,Self::Large=>48.}}
    pub fn toggle(self)->ToggleStyle{match self{
        Self::Compact=>ToggleStyle{marker:30.,text:14.4,inset:2.,gap:24.},
        Self::Standard=>ToggleStyle{marker:34.,text:17.,inset:2.,gap:20.},
        Self::Large=>ToggleStyle{marker:36.,text:25.,inset:2.,gap:20.},
    }}
}
#[derive(Clone,Copy,Debug)]
pub(super) struct ControlSpec{pub role:ButtonRole,pub enabled:bool,pub selected:bool,pub skin:ButtonSkin,pub density:ControlDensity}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum ButtonSkin{Default,Header,Underline,FlatSegment,ChoiceRow,Disclosure,Square}
impl ControlSpec{
    pub fn new(role:ButtonRole)->Self{Self{role,enabled:true,selected:false,density:ControlDensity::Compact,skin:match role{ButtonRole::Navigation=>ButtonSkin::Header,ButtonRole::Tab=>ButtonSkin::Underline,_=>ButtonSkin::Default}}}
    pub fn enabled(mut self,v:bool)->Self{self.enabled=v;self}
    pub fn skin(mut self,v:ButtonSkin)->Self{self.skin=v;self}
    pub fn density(mut self,v:ControlDensity)->Self{self.density=v;self}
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
    if spec.skin!=ButtonSkin::Default{
        let cold=Color32::from_rgb(23,38,48);let border=Color32::from_rgb(81,102,114);let focus=Color32::from_rgb(42,60,69);let active=Color32::from_rgb(48,68,60);
        let mut fill=Color32::TRANSPARENT;let mut edge=Color32::TRANSPARENT;let mut fg=if hot||selected{WHITE}else{DIM};
        match spec.skin{
            ButtonSkin::Header=>{if selected{fill=active;edge=Color32::from_rgb(104,128,108);fg=GREEN;}else if hot{fill=focus;}},
            ButtonSkin::Square=>{fill=if selected{active}else if hot{focus}else{cold};edge=if selected{Color32::from_rgb(104,128,108)}else{border};fg=if selected{GREEN}else if hot{WHITE}else{DIM};},
            ButtonSkin::Underline=>{if hot&&!selected{fill=Color32::from_rgba_unmultiplied(44,65,75,60);}fg=if selected||hot{WHITE}else{DIM};},
            ButtonSkin::FlatSegment=>{fill=if selected{active}else if hot{focus}else{cold};edge=Color32::from_rgb(55,73,86);fg=if selected{GREEN}else{WHITE};},
            ButtonSkin::ChoiceRow=>{fill=if selected{active}else if hot{focus}else{cold};edge=border;fg=WHITE;},
            ButtonSkin::Disclosure=>{fg=if hot{WHITE}else{DIM};},ButtonSkin::Default=>unreachable!()
        }
        if !state.enabled&&!selected{fg=DISABLED;}if state.pressed&&state.enabled&&fill!=Color32::TRANSPARENT{fill=mix(fill,DARK,0.16);}
        if fill!=Color32::TRANSPARENT{p.rect_filled(r,3.*l.scale,fill);}
        if edge!=Color32::TRANSPARENT{p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,edge),StrokeKind::Inside);}
        if spec.skin==ButtonSkin::Underline&&(selected||hot){p.line_segment([r.left_bottom()+vec2(1.*l.scale,-1.*l.scale),r.right_bottom()+vec2(-1.*l.scale,-1.*l.scale)],Stroke::new(2.*l.scale,if selected{GREEN}else{Color32::from_rgb(106,136,119)}));}
        if spec.skin==ButtonSkin::ChoiceRow{p.rect_filled(Rect::from_min_size(r.min,vec2(3.*l.scale,r.height())),0.,if selected{GREEN}else{DIM});}
        return fg
    }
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
    control_text(p,l,r,label,spec.density.text(),role,fg);c.clicked()
}
/// Composable label contents usable with any semantic action or selected skin.
#[derive(Clone,Copy)]
pub(super) struct ButtonContent<'a>{pub title:&'a str,pub subtitle:Option<&'a str>,pub icon:Option<Icon>,pub left:bool,pub size:f32}
impl<'a> ButtonContent<'a>{
    pub fn new(title:&'a str)->Self{Self{title,subtitle:None,icon:None,left:false,size:15.2}}
    pub fn icon(mut self,icon:Icon)->Self{self.icon=Some(icon);self}
    pub fn subtitle(mut self,sub:&'a str)->Self{self.subtitle=Some(sub);self.left=true;self}
    pub fn left(mut self)->Self{self.left=true;self}
    pub fn size(mut self,v:f32)->Self{self.size=v;self}
    pub fn density(mut self,v:ControlDensity)->Self{self.size=v.text();self}
    pub fn measure(self,p:&Painter,l:Layout,role:ButtonRole)->Vec2{
        let a=p.layout_no_wrap(self.title.into(),l.font(self.size,role.label_role()),WHITE).size()/l.scale;
        let b=self.subtitle.map_or(Vec2::ZERO,|v|p.layout_no_wrap(v.into(),l.font(12.8,TextRole::Body),DIM).size()/l.scale);
        vec2((a.x.max(b.x)+24.+if self.icon.is_some(){26.}else{0.}).max(48.),(a.y+b.y+if self.subtitle.is_some(){14.}else{12.}).max(38.))
    }
}
pub(super) fn paint_content(p:&Painter,l:Layout,r:Rect,content:ButtonContent<'_>,role:ButtonRole,fg:Color32){
    let text_role=if content.subtitle.is_some(){TextRole::Strong}else{role.label_role()};
    let measured=p.layout_no_wrap(content.title.into(),l.font(content.size,text_role),fg).size();
    let sub_width=content.subtitle.map_or(0.,|v|p.layout_no_wrap(v.into(),l.font(12.8,TextRole::Body),DIM).size().x);
    let icon_width=if content.icon.is_some(){26.*l.scale}else{0.};let total=(measured.x.max(sub_width)+icon_width).min((r.width()-20.*l.scale).max(1.));
    let start=if content.left{r.left()+12.*l.scale}else{r.center().x-total/2.};
    if let Some(glyph)=content.icon{icon(p,Rect::from_center_size(pos2(start+9.*l.scale,r.center().y),vec2(18.,18.)*l.scale),glyph,fg);}
    let x=start+icon_width;let available=(r.right()-12.*l.scale-x).max(1.);let size=content.size*(available/measured.x.max(1.)).min(1.);
    let clip=p.with_clip_rect(r.shrink(2.*l.scale));if let Some(sub)=content.subtitle{
        clip.text(pos2(x,r.center().y-10.*l.scale),Align2::LEFT_CENTER,content.title,l.font(size,text_role),fg);
        clip.text(pos2(x,r.center().y+11.*l.scale),Align2::LEFT_CENTER,sub,l.font(12.8,TextRole::Body),DIM);
    }else{clip.text(pos2(x,r.center().y),Align2::LEFT_CENTER,content.title,l.font(size,text_role),fg);}
}
pub(super) fn content_button(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,content:ButtonContent<'_>,spec:ControlSpec)->bool{
    let Some(c)=control(ui,p,r,Id::new(id),spec)else{return false};let fg=button_frame(p,l,r,spec,c.state);paint_content(p,l,r,content,spec.role,fg);c.clicked()
}
pub(super) fn pill(p:&Painter,l:Layout,r:Rect,text:&str,color:Color32){
    p.rect_filled(r,2.*l.scale,Color32::from_rgb(26,43,47));p.rect_stroke(r,2.*l.scale,Stroke::new(l.scale,color.gamma_multiply(0.6)),StrokeKind::Inside);control_text(p,l,r,text,12.,TextRole::Strong,color);
}
/// Engine-owned compact dropdown. Holds only presentation state in Context,
/// and returns a selected option; callers own the actual data/action.
fn dropdown_key()->Id{Id::new("active-dropdown")}
pub(super) fn dropdown_open(ctx:&Context)->bool{ctx.data(|d|d.get_temp::<Id>(dropdown_key()).is_some())}
pub(super) fn close_dropdown(ctx:&Context)->bool{let open=dropdown_open(ctx);ctx.data_mut(|d|d.remove::<Id>(dropdown_key()));open}
pub(super) fn dropdown(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:Id,options:&[&str],selected:usize,enabled:bool)->Option<usize>{
    if options.is_empty(){return None}let ctx=ui.ctx().clone();let open=ctx.data(|d|d.get_temp::<Id>(dropdown_key()))==Some(id);
    let spec=ControlSpec::new(ButtonRole::Secondary).enabled(enabled);
    if let Some(c)=control(ui,p,r,id,spec){let fg=button_frame(p,l,r,spec,c.state);paint_content(p,l,r,ButtonContent::new(options[selected.min(options.len()-1)]).left(),ButtonRole::Secondary,fg);
        let q=r.right_center()-vec2(14.*l.scale,0.);let a=vec2(5.,3.)*l.scale;p.line_segment([q-a,q+vec2(0.,a.y)],Stroke::new(1.5*l.scale,fg));p.line_segment([q+vec2(0.,a.y),q+vec2(a.x,-a.y)],Stroke::new(1.5*l.scale,fg));
        if c.clicked()&&!open{ctx.data_mut(|d|d.insert_temp(dropdown_key(),id));ctx.request_repaint();}
    }
    if !open{return None}if !enabled{close_dropdown(&ctx);return None}
    let row=34.*l.scale;let panel=Rect::from_min_size(pos2(r.left(),r.bottom()+3.*l.scale),vec2(r.width(),row*options.len() as f32));
    if ctx.input(|i|i.pointer.any_pressed()&&i.pointer.interact_pos().is_some_and(|q|!panel.contains(q)&&!r.contains(q))){close_dropdown(&ctx);return None}
    nav_ui::overlay(&ctx);let pop=p.with_clip_rect(panel);pop.rect_filled(panel,3.*l.scale,DARK);pop.rect_stroke(panel,3.*l.scale,Stroke::new(l.scale,DIM),StrokeKind::Inside);
    for(i,title)in options.iter().enumerate(){let cell=Rect::from_min_size(panel.min+vec2(0.,i as f32*row),vec2(panel.width(),row));if content_button(ui,&pop,l,cell,(id,i),ButtonContent::new(title).left(),ControlSpec::new(ButtonRole::Segment).skin(ButtonSkin::ChoiceRow).selected(i==selected)){close_dropdown(&ctx);return Some(i);}}
    None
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
pub(super) fn toggle(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:Id,label:&str,value:bool,radio:bool)->bool{toggle_enabled(ui,p,l,r,id,label,value,radio,true)}
#[derive(Clone,Copy)]pub(super) struct ToggleStyle{pub marker:f32,pub text:f32,pub inset:f32,pub gap:f32}
pub(super) fn toggle_enabled(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:Id,label:&str,value:bool,radio:bool,enabled:bool)->bool{
    toggle_sized(ui,p,l,r,id,label,value,radio,enabled,ControlDensity::Compact.toggle())
}
pub(super) fn toggle_sized(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:Id,label:&str,value:bool,radio:bool,enabled:bool,style:ToggleStyle)->bool{
    let spec=ControlSpec::new(ButtonRole::Segment).selected(value).enabled(enabled);
    let Some(c)=control(ui,p,r,id,spec)else{return false};
    let m=style.marker/30.;let center=r.left_center()+vec2((style.inset+style.marker/2.)*l.scale,0.);let edge=if !enabled{DISABLED}else if c.state.hot{GREEN}else{DIM};
    if radio{p.circle_filled(center,15.*m*l.scale,DARK);p.circle_stroke(center,15.*m*l.scale,Stroke::new(2.*m*l.scale,edge));if value{p.circle_filled(center,8.*m*l.scale,GREEN);}}
    else{let q=Rect::from_center_size(center,Vec2::splat(29.*m*l.scale));p.rect_filled(q,2.*m*l.scale,if value{GREEN}else{DARK});p.rect_stroke(q,2.*m*l.scale,Stroke::new(2.*m*l.scale,edge),StrokeKind::Inside);if value{p.line_segment([q.left_center()+vec2(5.,0.)*m*l.scale,q.center()+vec2(-1.,6.)*m*l.scale],Stroke::new(3.*m*l.scale,DARK));p.line_segment([q.center()+vec2(-1.,6.)*m*l.scale,q.right_top()+vec2(-5.,7.)*m*l.scale],Stroke::new(3.*m*l.scale,DARK));}}
    p.text(r.left_center()+vec2((style.inset+style.marker+style.gap)*l.scale,0.),Align2::LEFT_CENTER,label,ui_type::font(l,style.text,TextRole::Body),WHITE);c.clicked()
}
pub(super) fn stat_row(p:&Painter,l:Layout,x:f32,right:f32,y:f32,label:&str,value:&str,size:f32,col:Color32){
    p.text(l.pos(x,y),Align2::LEFT_CENTER,label,ui_type::font(l,size,TextRole::Strong),WHITE);
    p.text(l.pos(right,y),Align2::RIGHT_CENTER,value,ui_type::font(l,size,TextRole::Strong),col);
    ui_layout::divider(p,l,x,right+3.,y+19.,Color32::from_rgb(49,67,80));
}
/// Modal frame enforces focus isolation through the same nav layer.
pub(super) fn modal(ctx:&Context,p:&Painter,l:Layout,r:Rect,accent:Color32,scrim:u8){
    nav_ui::overlay(ctx);p.rect_filled(l.full(),0.,Color32::from_black_alpha(scrim));dialog_panel(p,l,r,accent);
}
/// Persistent information surface for touch. Opening it has no gameplay
/// action; optional confirmation is always a separate, labelled control.
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub(super) enum InfoChoice{None,Close,Confirm}
pub(super) fn info_dialog(ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,title:&str,subtitle:&str,rows:&[(&str,String,Color32)],hint:&str,confirm:Option<&str>)->InfoChoice{
    let panel=l.rect(260.,140.,1400.,800.);
    modal(ctx,p,l,panel,GREEN,185);
    // Size from logical *and* available screen points; never stretch the
    // inner type to match an ultrawide data column.
    let heading=44_f32.max(16./l.scale).min(68.);
    let body=31_f32.max(12./l.scale).min(48.);
    let small=25_f32.max(11./l.scale).min(44.);
    let fit=|text:&str,size:f32,role:TextRole,color:Color32,max:f32|{
        let g=p.layout_no_wrap(text.to_owned(),l.font(size,role),color);
        l.font(size*(max/g.size().x.max(1.)).min(1.),role)
    };
    p.text(l.pos(320.,190.),Align2::LEFT_TOP,title,fit(title,heading,TextRole::Strong,WHITE,l.rect(0.,0.,1280.,1.).width()),WHITE);
    p.text(l.pos(320.,275.),Align2::LEFT_TOP,subtitle,fit(subtitle,small,TextRole::Body,DIM,l.rect(0.,0.,1280.,1.).width()),DIM);
    ui_layout::divider(p,l,320.,1600.,337.,Color32::from_rgb(61,83,96));
    for (i,(label,value,color)) in rows.iter().enumerate(){
        let y=382.+i as f32*69.;
        p.text(l.pos(320.,y),Align2::LEFT_CENTER,*label,fit(label,body,TextRole::Body,DIM,l.rect(0.,0.,540.,1.).width()),DIM);
        p.text(l.pos(1600.,y),Align2::RIGHT_CENTER,value,fit(value,body,TextRole::Strong,*color,l.rect(0.,0.,700.,1.).width()),*color);
        ui_layout::divider(p,l,320.,1600.,y+33.,Color32::from_rgb(46,66,79));
    }
    // 44 logical device points where the viewport allows; at 4:3 landscape
    // this yields 176 authored units (larger than legacy tiny actions).
    let h=(44./l.scale).clamp(110.,176.);
    let y=900.-h;
    if !hint.is_empty(){
        let wrap=l.rect(0.,0.,1280.,1.).width();let available=((y-638.-12.)*l.scale).max(1.);
        let original=p.layout(hint.to_owned(),l.font(small,TextRole::Body),DIM,wrap);
        let size=small*(available/original.size().y.max(1.)).min(1.);
        let g=p.layout(hint.to_owned(),l.font(size,TextRole::Body),DIM,wrap);p.galley(l.pos(320.,638.),g,DIM);
    }
    let r=l.rect(320.,y,if confirm.is_some(){620.}else{1280.},h);
    let spec=ControlSpec::new(ButtonRole::Secondary).density(ControlDensity::Large);
    let close=if let Some(c)=control(ui,p,r,Id::new("touch-info-close"),spec){let fg=button_frame(p,l,r,spec,c.state);control_text(p,l,r,if confirm.is_some(){"Annuler"}else{"Fermer"},body,TextRole::Strong,fg);c.clicked()}else{false};
    if close{return InfoChoice::Close}
    if let Some(label)=confirm{
        let r=l.rect(980.,y,620.,h);let spec=ControlSpec::new(ButtonRole::Primary).density(ControlDensity::Large);
        let hit=if let Some(c)=control(ui,p,r,Id::new("touch-info-confirm"),spec){let fg=button_frame(p,l,r,spec,c.state);control_text(p,l,r,label,body,TextRole::Strong,fg);c.clicked()}else{false};
        if hit{return InfoChoice::Confirm}
    }
    InfoChoice::None
}
#[derive(Clone,Copy)]pub(super) enum Icon{Trash,Chevron,Map,Cup,Garage,Shop,Menu,Settings,Clock,Wrench,Triangle,Arrow,Copy,Check}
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
        Icon::Wrench=>{poly(&[(19.,3.),(15.,7.),(17.,10.),(21.,6.),(21.,12.),(16.,15.),(12.,14.),(5.,21.),(2.,18.),(9.,11.),(9.,7.),(13.,3.),(19.,3.)]);}
        Icon::Triangle=>{p.add(Shape::convex_polygon(vec![q(9.,5.),q(17.,12.),q(9.,19.)],c,Stroke::NONE));}
        Icon::Copy=>{box_at(8.,8.,12.,12.);poly(&[(16.,8.),(16.,4.),(4.,4.),(4.,16.),(8.,16.)]);}
        Icon::Check=>{poly(&[(4.,12.),(9.,17.),(20.,6.)]);}
        Icon::Arrow=>{line((3.,12.),(21.,12.));poly(&[(14.,5.),(21.,12.),(14.,19.)]);}
    }
}
/// A vector close icon: always the same cancellation affordance, never a
/// confirmation action. Callers must route its result through their cancel path.
pub(super) fn dialog_close_rect(l:Layout,panel:Rect)->Rect{
    let side=42.*l.scale;let right=panel.right()-18.*l.scale;
    Rect::from_min_size(pos2(right-side,panel.top()+15.*l.scale),vec2(side,side))
}
pub(super) fn close_button(ui:&mut Ui,p:&Painter,l:Layout,panel:Rect,id:impl std::hash::Hash)->bool{
    let r=dialog_close_rect(l,panel);
    let spec=ControlSpec::new(ButtonRole::Secondary).skin(ButtonSkin::Square);
    let Some(c)=control(ui,p,r,Id::new(id),spec)else{return false};let fg=button_frame(p,l,r,spec,c.state);
    paint_close_glyph(p,l,r,fg);c.clicked()
}
fn paint_close_glyph(p:&Painter,l:Layout,r:Rect,fg:Color32){
    let center=r.center();let v=Vec2::splat(8.*l.scale);let stroke=Stroke::new(2.8*l.scale,fg);
    p.line_segment([center-v,center+v],stroke);p.line_segment([center+vec2(-v.x,v.y),center+vec2(v.x,-v.y)],stroke);
}
/// Compact seed-copy action shares normal pointer/keyboard/controller interaction
/// while retaining the approved web square surface and exact copy glyph.
pub(super) fn copy_button(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:Id,copied:bool)->bool{
    let Some(c)=control(ui,p,r,id,ControlSpec::new(ButtonRole::Secondary))else{return false};
    let (fill,edge,fg)=if c.state.pressed{(Color32::from_rgb(82,110,65),Color32::from_rgb(165,198,138),WHITE)}
    else if copied{(Color32::from_rgb(159,223,167),Color32::from_rgb(217,255,210),DARK)}
    else if c.state.hot{(GREEN,Color32::from_rgb(238,249,214),DARK)}
    else{(Color32::from_rgb(26,44,58),Color32::from_rgb(112,132,139),Color32::from_rgb(183,201,208))};
    p.rect_filled(r,0.,fill);p.rect_stroke(r,0.,Stroke::new(l.scale,edge),StrokeKind::Inside);
    icon(p,Rect::from_center_size(r.center(),Vec2::splat(23.*l.scale)),if copied{Icon::Check}else{Icon::Copy},fg);c.clicked()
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
        Sweep::Launch=>(Color32::from_rgb(158,177,122),Color32::from_rgb(135,157,101),Color32::from_rgb(213,229,178),Color32::from_rgb(175,194,138),Color32::from_rgb(233,248,198)),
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
    let spec=ControlSpec::new(ButtonRole::Navigation).enabled(enabled).selected(active).skin(if label.is_empty(){ButtonSkin::Square}else{ButtonSkin::Header});
    let Some(c)=control(ui,p,r,Id::new(id),spec)else{return false};
    let fg=button_frame(p,l,r,spec,c.state);
    if let Some(glyph)=glyph{
        if label.is_empty(){icon(p,Rect::from_center_size(r.center(),Vec2::splat(25.*l.scale)),glyph,fg);}
        else{icon(p,Rect::from_center_size(r.left_center()+vec2(17.*l.scale,0.),Vec2::splat(21.*l.scale)),glyph,fg);
            let content=Rect::from_min_max(r.min+vec2(30.*l.scale,0.),r.max);
            control_text(p,l,content,label,ControlDensity::Standard.text(),TextRole::Strong,fg);}
    }else{control_text(p,l,r,label,15.2,TextRole::Body,fg);}
    c.clicked()
}

/// Session tabs use the same typography, focus treatment and underline.
pub(super) fn session_tab(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,label:&str,selected:bool)->bool{
    button(ui,p,l,r,id,label,ControlSpec::new(ButtonRole::Tab).density(ControlDensity::Standard).selected(selected))
}
pub(super) fn tab_rule(p:&Painter,l:Layout){p.line_segment([l.pos(68.,152.),l.pos(1852.,152.)],Stroke::new(l.scale,Color32::from_rgb(54,73,87)));}
impl Runtime{
    /// Single session masthead. Existing entry points and return semantics
    /// remain intact, including the race resume gate and modal focus block.
    pub(super) fn session_header(&mut self,ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,back:Option<Scene>)->bool{
        p.rect_filled(l.rect(0.,0.,1920.,98.),0.,Color32::from_rgb(16,26,36));
        let wide=l.compact();let x=if wide&&back.is_none(){52.}else{ui_layout::SESSION_LOGO_X};
        if let Some(dest)=back{if Self::back_at(ui,p,l,l.rect(ui_layout::HUD_GUTTER,26.,44.,44.),true){
            self.session_back(dest);return true
        }}
        txt(p,l,x,21.,10.72,"QUART DE MILLE / HORS LIGNE",GREEN,TextRole::Kicker);
        let at=l.pos(x,40.);let w=ui_type::title(p,l,at,"DRAG",39.,WHITE).x;ui_type::title(p,l,at+vec2(w+4.*l.scale,0.),"ENGINE",39.,GREEN);
        if !self.fixture{if let Some(save)=self.current.and_then(|i|self.saves.get(i)){
            txt(p,l,if wide{1375.}else{530.},35.,if wide{18.}else{23.},crate::run_history::clock_string(save.elapsed_ms()),WHITE,TextRole::Mono);
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }}
        let progress_selected=self.scene==Scene::Garage&&self.garage_tab==10;
        let enabled=self.current.is_some()&&!(self.scene==Scene::Map&&(self.drive.is_some()||self.mystery_reveal));
        let (py,ph)=if wide{(16.,66.)}else{(30.,42.)};
        if nav_button(ui,p,l,l.rect(if wide{420.}else{1020.},py,173.,ph),"progression-shortcut","Progression",enabled,progress_selected,Some(Icon::Wrench))&&!progress_selected{
            self.garage_tab=10;self.change(Scene::Garage);return true
        }
        let nav=if wide{
            [(Scene::Map,"Carte",601.,110.,Icon::Map),(Scene::Champ,"Championnat",719.,186.,Icon::Cup),(Scene::Garage,"Garage",913.,120.,Icon::Garage),(Scene::Market,"Marché",1041.,120.,Icon::Shop),(Scene::Title,"Menu",1169.,108.,Icon::Menu)]
        }else{
            [(Scene::Map,"Carte",1210.,88.,Icon::Map),(Scene::Champ,"Championnat",1305.,151.,Icon::Cup),(Scene::Garage,"Garage",1465.,105.,Icon::Garage),(Scene::Market,"Marché",1581.,101.,Icon::Shop),(Scene::Title,"Menu",1707.,96.,Icon::Menu)]
        };
        for (i,(dest,label,x,w,glyph)) in nav.into_iter().enumerate(){
            let selected=self.scene==dest&&!(dest==Scene::Garage&&progress_selected);
            if nav_button(ui,p,l,l.rect(x,py,w,ph),("nav",i),label,enabled,selected,Some(glyph))&&!selected{
                match dest {
                    Scene::Map=>{if garage_ui::status(1)!=0||garage_ui::status(23)!=0||garage_ui::status(0)==5{self.enter_race(ctx);}else{self.route=Some(std::sync::Arc::new(route_ui::Route::read()));self.change(Scene::Map);}}
                    Scene::Market=>{self.parts.clear_context();self.parts.reset(parts_ui::View::Market);self.change(dest);}
                    Scene::Garage if progress_selected=>{self.garage_tab=0;self.change(dest);}
                    Scene::Garage if self.scene==Scene::Market=>{if self.parts.return_to_inventory(){self.garage_tab=6;}else if self.garage_tab==6{self.parts.reset(parts_ui::View::Inventory);}self.change(dest);}
                    _=>self.change(dest)
                }
                return true
            }
        }
        let selected=self.scene==Scene::Settings;
        if nav_button(ui,p,l,l.rect(if wide{1285.}else{1825.},py,if wide{74.}else{44.},ph),"settings","",enabled,selected,Some(Icon::Settings))&&!selected{self.open_settings();return true}
        if wide{
            let day=garage_ui::status(30).max(1);let time=garage_ui::status(19);
            p.text(l.pos(1850.,31.),Align2::RIGHT_CENTER,format!("{} CR · {} PTS",garage_ui::status(18),garage_ui::status(159)),l.font(21.,TextRole::Strong),GREEN);
            p.text(l.pos(1850.,64.),Align2::RIGHT_CENTER,format!("Jour {} · {}/{}",1+time/day,time%day,day),l.font(18.,TextRole::Body),DIM);
        }
        p.line_segment([l.pos(0.,98.),l.pos(1920.,98.)],Stroke::new(l.scale,Color32::from_rgb(54,73,87)));
        false
    }
    pub(super) fn session_back(&mut self,dest:Scene){
        if self.scene==Scene::Market&&dest==Scene::Garage{if self.parts.return_to_inventory(){self.garage_tab=6;}else if self.garage_tab==6{self.parts.reset(parts_ui::View::Inventory);}}
        self.change(dest);
    }
    pub(super) fn session_budget(&self,p:&Painter,l:Layout,y:f32){
        if l.compact(){return}
        let day=garage_ui::status(30).max(1);let time=garage_ui::status(19);
        p.text(l.pos(1851.,y),Align2::RIGHT_CENTER,format!("{} crédits · {} pts · Jour {} · {}/{}",garage_ui::status(18),garage_ui::status(159),1+time/day,time%day,day),l.font(17.,TextRole::Body),GREEN);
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
    let _=Runtime::back_at(ui,p,l,l.rect(1400.,865.,44.,44.),true);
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

/// Authored dialog chrome variants share geometry, typography and control
/// input but preserve the unique semantic accent of a reward or loss.
#[derive(Clone,Copy)]
pub(super) enum DialogSkin{Standard,Loss,Mystery}
pub(super) fn dialog_skin(p:&Painter,l:Layout,r:Rect,skin:DialogSkin,accent:Color32){
    if matches!(skin,DialogSkin::Standard){dialog_panel(p,l,r,accent);return}
    let corners=match skin{
        DialogSkin::Loss=>[Color32::from_rgb(44,34,44),Color32::from_rgb(32,32,42),Color32::from_rgb(18,26,36),Color32::from_rgb(24,32,43)],
        DialogSkin::Mystery=>[Color32::from_rgb(40,34,58),Color32::from_rgb(32,29,48),Color32::from_rgb(17,26,38),Color32::from_rgb(23,29,44)],
        DialogSkin::Standard=>unreachable!()
    };
    if matches!(skin,DialogSkin::Loss){p.rect_filled(r.translate(vec2(0.,12.)*l.scale).expand(12.*l.scale),4.*l.scale,Color32::from_black_alpha(75));}
    let mut mesh=Mesh::default();for (pos,c)in [r.left_top(),r.right_top(),r.right_bottom(),r.left_bottom()].into_iter().zip(corners){mesh.colored_vertex(pos,c);}mesh.add_triangle(0,1,2);mesh.add_triangle(0,2,3);p.add(Shape::mesh(mesh));
    p.rect_stroke(r,4.*l.scale,Stroke::new(l.scale,if matches!(skin,DialogSkin::Mystery){Color32::from_rgb(142,118,181)}else{Color32::from_rgb(86,98,114)}),StrokeKind::Inside);
    p.rect_filled(Rect::from_min_size(r.min,vec2(r.width(),3.*l.scale)),0.,accent);
}
pub(super) fn kit_variants(ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout){
    txt(p,l,68.,40.,18.,"DRAG ENGINE / UI KIT",GREEN,TextRole::Kicker);txt(p,l,68.,70.,56.,"Control variants",WHITE,TextRole::Display);
    txt(p,l,68.,145.,20.,"Flexible icon, title, subtitle, skin and measurement",DIM,TextRole::Body);
    let rows=[(ButtonRole::Primary,ButtonSkin::Default,"Contract",Some(Icon::Wrench)),(ButtonRole::Secondary,ButtonSkin::Default,"Wait one day",Some(Icon::Clock)),(ButtonRole::Segment,ButtonSkin::FlatSegment,"Selected unit",None),(ButtonRole::Tab,ButtonSkin::Underline,"Active tab",None),(ButtonRole::Navigation,ButtonSkin::Header,"Garage",Some(Icon::Garage)),(ButtonRole::Rail,ButtonSkin::ChoiceRow,"Civic EK · D’origine",None),(ButtonRole::Secondary,ButtonSkin::Disclosure,"Statistiques détaillées",Some(Icon::Triangle))];
    for(i,(role,skin,label,ico))in rows.into_iter().enumerate(){
        let y=225.+i as f32*96.;let demo=ButtonContent{title:label,subtitle:(skin==ButtonSkin::ChoiceRow).then_some("Voiture active"),icon:ico,left:matches!(skin,ButtonSkin::ChoiceRow|ButtonSkin::Disclosure),size:15.2};
        txt(p,l,68.,y+7.,16.,format!("{:?}",skin),DIM,TextRole::Body);
        for (j,(hot,pressed,enabled))in [(false,false,true),(true,false,true),(true,true,true),(false,false,false)].into_iter().enumerate(){
            let rr=l.row(265.,y,250.,62.,25.,j);let spec=ControlSpec::new(role).skin(skin).selected(role.selectable()).enabled(enabled);let fg=button_frame(p,l,rr,spec,ControlState{enabled,hot,pressed,selected:spec.selected});paint_content(p,l,rr,demo,role,fg);
        }
    }
    txt(p,l,68.,900.,18.,"Density presets",WHITE,TextRole::Strong);
    for(i,(density,label))in [(ControlDensity::Compact,"Compact"),(ControlDensity::Standard,"Standard"),(ControlDensity::Large,"Large")].into_iter().enumerate(){
        let x=265.+i as f32*325.;let _=toggle_sized(ui,p,l,l.rect(x,930.,306.,46.),Id::new(("kit-density",i)),label,true,false,true,density.toggle());
    }
    let right=l.rect(1395.,225.,455.,740.);p.rect_stroke(right,4.*l.scale,Stroke::new(l.scale,DIM),StrokeKind::Inside);
    txt(p,l,1420.,245.,20.,"Auto width",WHITE,TextRole::Strong);let demo=ButtonContent::new("Contrat · +12 cr").icon(Icon::Wrench);let sz=demo.measure(p,l,ButtonRole::Primary);let _=content_button(ui,p,l,l.rect(1420.,281.,sz.x,sz.y),"kit-measured",demo,ControlSpec::new(ButtonRole::Primary));
    txt(p,l,1420.,344.,20.,"Dropdown",WHITE,TextRole::Strong);let _=dropdown(ui,p,l,l.rect(1420.,378.,255.,38.),Id::new("kit-drop"),&["Type origine","Moins étouffé"],0,true);
    for(i,(label,c))in [("Montage direct",GREEN),("Incompatible",Color32::from_rgb(235,174,112)),("Non mesuré",DIM)].into_iter().enumerate(){pill(p,l,l.rect(1420.,450.+i as f32*38.,175.,25.),label,c);}
    txt(p,l,1420.,590.,20.,"Scrollbar",WHITE,TextRole::Strong);
    let view=l.rect(1420.,627.,380.,200.);let mut offset=ctx.data(|d|d.get_temp::<f32>(Id::new("kit-scroll-value"))).unwrap_or(48.);
    let clip=p.with_clip_rect(view);for i in 0..12{txt(&clip,l,1430.,637.+i as f32*36.-offset,16.,format!("Table row {}",i+1),WHITE,TextRole::Body);}ui_layout::scrollbar(ctx,ui,p,l,view,&mut offset,432.,true,Id::new("kit-scroll"));ctx.data_mut(|d|d.insert_temp(Id::new("kit-scroll-value"),offset));
    let _=toggle(ui,p,l,l.rect(1420.,855.,280.,40.),Id::new("kit-check-variant"),"Checkbox",true,false);
    txt(p,l,1420.,914.,16.,"Copy / copied",DIM,TextRole::Body);let _=copy_button(ui,p,l,l.rect(1600.,904.,46.,46.),Id::new("kit-copy"),false);let _=copy_button(ui,p,l,l.rect(1660.,904.,46.,46.),Id::new("kit-copied"),true);
}
pub(super) fn kit_dialogs(p:&Painter,l:Layout){
    txt(p,l,68.,40.,18.,"DRAG ENGINE / UI KIT",GREEN,TextRole::Kicker);txt(p,l,68.,70.,56.,"Dialog treatments",WHITE,TextRole::Display);
    txt(p,l,68.,145.,20.,"Shared semantic surfaces, sizing and actions",DIM,TextRole::Body);
    let samples=[("Staging","PRÊT À TE PLACER ?","Engager / Lancer",DialogSkin::Standard,GREEN),("Run lost","RUN TERMINÉE","Recommencer",DialogSkin::Loss,Color32::from_rgb(239,119,119)),("Mystery reward","Kit secours complet","Continuer",DialogSkin::Mystery,Color32::from_rgb(239,201,126)),("Purchase","Acheter la pièce","Confirmer",DialogSkin::Standard,GREEN),("Delete","SUPPRIMER LA SAUVEGARDE ?","Supprimer",DialogSkin::Loss,Color32::from_rgb(239,119,119)),("Color editor","Couleur personnalisée","Appliquer",DialogSkin::Standard,GREEN)];
    for (i,(name,title,action,skin,accent)) in samples.into_iter().enumerate(){let x=68.+(i%3)as f32*602.;let y=225.+(i/3)as f32*390.;let r=l.rect(x,y,550.,315.);txt(p,l,x,y-25.,16.,name,DIM,TextRole::Strong);dialog_skin(p,l,r,skin,accent);txt(p,l,x+30.,y+30.,12.,"DRAG ENGINE",accent,TextRole::Kicker);txt(p,l,x+30.,y+62.,28.,title,WHITE,if i==1||i==4{TextRole::Display}else{TextRole::Strong});
        let spec=ControlSpec::new(if i==4{ButtonRole::Danger}else{ButtonRole::Primary});let b=l.rect(x+30.,y+238.,180.,40.);let fg=button_frame(p,l,b,spec,ControlState{enabled:true,hot:false,pressed:false,selected:false});paint_content(p,l,b,ButtonContent::new(action),spec.role,fg);
        if i==1||i==3||i==4||i==5{let b=l.rect(x+222.,y+238.,155.,40.);let spec=ControlSpec::new(ButtonRole::Secondary);let fg=button_frame(p,l,b,spec,ControlState{enabled:true,hot:false,pressed:false,selected:false});paint_content(p,l,b,ButtonContent::new(if i==1{"Menu principal"}else{"Annuler"}),spec.role,fg);}
        if i==3||i==4||i==5{let b=dialog_close_rect(l,r);let spec=ControlSpec::new(ButtonRole::Secondary).skin(ButtonSkin::Square);let fg=button_frame(p,l,b,spec,ControlState{enabled:true,hot:false,pressed:false,selected:false});paint_close_glyph(p,l,b,fg);}
    }
}
