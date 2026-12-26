//! Logical UI geometry, shared on all targets. Game worlds retain their own
//! projection; screens author bounds in 1920×1080 logical units.
use super::*;
pub(super) const GUTTER:f32=68.;
pub(super) const HUD_GUTTER:f32=40.;
pub(super) const SESSION_LOGO_X:f32=125.;
pub(super) const COMPACT_BACK_Y:f32=16.;
pub(super) const SPACE:f32=8.;
#[derive(Copy,Clone)]
pub(super) struct Layout { pub origin:Pos2,pub scale:f32,pub x_scale:f32 }
impl Layout {
    pub fn uniform(origin:Pos2,scale:f32)->Self{Self{origin,scale,x_scale:scale}}
    pub fn new(r:Rect)->Self {let scale=(r.width()/DESIGN.x).min(r.height()/DESIGN.y).max(0.001);Self::uniform(r.center()-DESIGN*scale/2.,scale)}
    /// Session workspaces reallocate extra landscape width to data columns.
    /// Fonts, square icons and actual vehicle art retain a uniform scale.
    /// The accepted race projection and front menus retain their own fit.
    pub fn responsive(r:Rect)->Self{
        let mut l=Self::new(r);
        if r.width()/r.height().max(1.)>=1.90 {
            l.x_scale=(r.width()/DESIGN.x).min(l.scale*1.5);
            l.origin.x=r.center().x-DESIGN.x*l.x_scale/2.;
        }
        l
    }
    /// Background-only map: fill every drawable pixel without distorting authored art.
    pub fn backdrop(r:Rect)->Self{Self{origin:r.min,scale:r.height()/DESIGN.y,x_scale:r.width()/DESIGN.x}}
    /// Insets are logical points converted from Android's physical cutout pixels.
    pub fn safe(r:Rect,insets:[f32;4])->Rect{
        let [left,top,right,bottom]=insets.map(|v|if v.is_finite(){v.max(0.)}else{0.});
        let safe=Rect::from_min_max(r.min+vec2(left,top),r.max-vec2(right,bottom));
        if safe.width()>r.width()*0.5&&safe.height()>r.height()*0.5{safe}else{r}
    }
    pub fn wide(self)->bool{self.x_scale>self.scale*1.05}
    pub fn remap_x(self,from:f32,to:f32,left:f32,right:f32)->Self{
        let x_scale=(self.pos(right,0.).x-self.pos(left,0.).x)/(to-from);
        Self{origin:pos2(self.pos(left,0.).x-from*x_scale,self.origin.y),scale:self.scale,x_scale}
    }
    pub fn art_rect(self,x:f32,y:f32,w:f32,h:f32)->Rect{
        let r=self.rect(x,y,w,h);
        Rect::from_center_size(r.center(),vec2(w,h)*self.scale)
    }
    pub fn pos(self,x:f32,y:f32)->Pos2{self.origin+vec2(x*self.x_scale,y*self.scale)}
    pub fn rect(self,x:f32,y:f32,w:f32,h:f32)->Rect{Rect::from_min_size(self.pos(x,y),vec2(w*self.x_scale,h*self.scale))}
    pub fn font(self,size:f32,role:TextRole)->FontId{ui_type::font(self,size,role)}
    pub fn full(self)->Rect{self.rect(0.,0.,DESIGN.x,DESIGN.y)}
    pub fn row(self,x:f32,y:f32,w:f32,h:f32,gap:f32,index:usize)->Rect{self.rect(x+(w+gap)*index as f32,y,w,h)}
    pub fn stack(self,x:f32,y:f32,w:f32,h:f32,gap:f32,index:usize)->Rect{self.rect(x,y+(h+gap)*index as f32,w,h)}
    pub fn centered(self,cx:f32,cy:f32,w:f32,h:f32)->Rect{Rect::from_center_size(self.pos(cx,cy),vec2(w,h)*self.scale)}
}
/// Reusable logical rectangle authoring primitives. These contain no GPU
/// state, can be data-driven in the future, and compose without a per-screen
/// pixel calculation.
#[derive(Clone,Copy,Debug,PartialEq)]
pub(super) struct Box2{pub x:f32,pub y:f32,pub w:f32,pub h:f32}
impl Box2{
    pub const fn new(x:f32,y:f32,w:f32,h:f32)->Self{Self{x,y,w,h}}
    pub fn screen(self,l:Layout)->Rect{l.rect(self.x,self.y,self.w,self.h)}
    pub fn inset(self,pad:f32)->Self{Self::new(self.x+pad,self.y+pad,(self.w-2.*pad).max(0.),(self.h-2.*pad).max(0.))}
    pub fn split_right(self,right:f32,gap:f32)->[Self;2]{let r=right.clamp(0.,self.w);let left=(self.w-r-gap).max(0.);[Self::new(self.x,self.y,left,self.h),Self::new(self.x+left+gap,self.y,r,self.h)]}
    pub fn row(self,index:usize,height:f32,gap:f32)->Self{Self::new(self.x,self.y+index as f32*(height+gap),self.w,height)}
    pub fn bottom_right(self,width:f32,height:f32)->Self{Self::new(self.x+self.w-width,self.y+self.h-height,width,height)}
}
/// Same fullscreen workshop base for every garage, market and delivery view.
pub(super) fn workshop_background(p:&Painter,l:Layout){
    p.rect_filled(p.clip_rect(),0.,Color32::from_rgb(19,31,43));
    let backdrop=if p.clip_rect()!=l.full(){Layout::backdrop(p.clip_rect())}else{l};
    gradient(p,backdrop.rect(0.,153.,1240.,927.),Color32::from_rgb(26,43,55),Color32::from_rgb(19,31,43),true);
}
pub(super) fn workshop_divider(p:&Painter,l:Layout){
    p.line_segment([l.pos(1242.,185.),l.pos(1242.,1040.)],Stroke::new(l.scale,Color32::from_rgb(52,69,81)));
}
/// Reference shell bounds and artwork/scroll separation. One edit changes
/// every garage tab or market/inventory/delivery view consistently.
pub(super) const GARAGE_CONTENT:Box2=Box2::new(68.,184.,1790.,854.);
pub(super) fn garage_right()->Box2{GARAGE_CONTENT.split_right(600.,16.)[1]}
pub(super) const PARTS_RAIL:Box2=Box2::new(52.,175.,290.,872.);
pub(super) const PARTS_LIST:Box2=Box2::new(365.,415.,870.,562.);
pub(super) const PARTS_DETAIL:Box2=Box2::new(1264.,175.,615.,872.);
pub(super) const PARTS_ART:Box2=Box2::new(1283.,350.,578.,250.);
pub(super) const PARTS_INFO:Box2=Box2::new(1283.,606.,578.,436.);
/// Common measurement contract for freely laid-out buttons. Fixed-size variants
/// (e.g. a card or a rank icon) still pass their authored rectangle.
#[derive(Copy,Clone)]
pub(super) struct ButtonSize{pub min_width:f32,pub height:f32,pub padding:f32,pub gap:f32,pub icon:f32}
impl ButtonSize{
    pub const NORMAL:Self=Self{min_width:96.,height:48.,padding:2.*SPACE,gap:SPACE,icon:0.};
    pub fn measure(self,l:Layout,p:&Painter,label:&str,font:FontId)->Vec2{
        let text=p.layout_no_wrap(label.to_owned(),font,WHITE).size()/l.scale;
        let width=(text.x+2.*self.padding+if self.icon>0.{self.icon+self.gap}else{0.}).max(self.min_width);
        vec2(width,self.height.max(text.y+12.))
    }
}
pub(super) fn visible(r:Rect,clip:Rect)->Option<Rect>{let r=r.intersect(clip);r.is_positive().then_some(r)}
/// One scrolling rule, with mouse only inside its viewport and deterministic
/// bounds. Keyboard/controller can request the same bounded scroll.
pub(super) fn scroll(ctx:&Context,ui:&Ui,l:Layout,view:Rect,offset:&mut f32,content:f32,enabled:bool){
    let max=(content-view.height()/l.scale).max(0.);
    if enabled&&ui.rect_contains_pointer(view){*offset-=ctx.input(|i|i.smooth_scroll_delta.y)/l.scale;}
    // Touch pan over a bounded pane, never over another column. A move is
    // distinguished from a tap by egui's click threshold and uses real deltas.
    let raw_touch=ctx.input(|i|i.any_touches());
    // Width is not a proxy for touch capability. Retain desktop-wide
    // behavior, but permit a genuine touch drag at any landscape ratio.
    // A touch captured as a potential button tap must cross nav tap slop
    // before moving content; an unclaimed pane remains directly pannable.
    if enabled&&(l.wide()||raw_touch)&&(!raw_touch||!nav_ui::tap_pending(ctx)){
        let drag=ctx.input(|i|i.pointer.press_origin().filter(|q|view.contains(*q)).filter(|_|i.pointer.is_decidedly_dragging()).map(|_|i.pointer.delta().y).unwrap_or(0.));
        *offset-=drag/l.scale;
    }
    *offset=offset.clamp(0.,max);
}
/// Reusable scrollbar with logical content units, wheel, thumb dragging
/// and click-to-seek. Nothing registers if the content fits.
pub(super) fn scrollbar(ctx:&Context,ui:&mut Ui,p:&Painter,l:Layout,view:Rect,offset:&mut f32,content:f32,enabled:bool,id:Id){
    scroll(ctx,ui,l,view,offset,content,enabled);
    let max=(content-view.height()/l.scale).max(0.);if max<=0.||view.height()<=2.*l.scale{return}
    let track=Rect::from_min_max(pos2(view.right()-9.*l.scale,view.top()+1.*l.scale),pos2(view.right()-2.*l.scale,view.bottom()-1.*l.scale));
    let h=(track.height()*view.height()/(content*l.scale)).clamp((24.*l.scale).min(track.height()),track.height());let travel=(track.height()-h).max(1.);
    let r=Rect::from_min_size(pos2(track.left(),track.top()+(*offset/max)*travel),vec2(track.width(),h));
    let hit=ui.interact(track.expand(3.*l.scale),id,if enabled{Sense::click_and_drag()}else{Sense::hover()});
    if enabled&&(hit.drag_started()||hit.clicked()) {if let Some(q)=hit.interact_pointer_pos(){if !r.contains(q){*offset=((q.y-track.top()-h/2.)/travel*max).clamp(0.,max);}}}
    if enabled&&hit.dragged(){*offset=(*offset+hit.drag_delta().y/travel*max).clamp(0.,max);}
    p.rect_filled(track,3.*l.scale,Color32::from_rgb(31,47,57));let thumb=Rect::from_min_size(pos2(track.left(),track.top()+(*offset/max)*travel),vec2(track.width(),h));
    p.rect_filled(thumb,3.*l.scale,if hit.hovered()||hit.dragged(){Color32::from_rgb(140,160,168)}else{Color32::from_rgb(101,122,136)});
}
pub(super) fn divider(p:&Painter,l:Layout,x0:f32,x1:f32,y:f32,col:Color32){p.line_segment([l.pos(x0,y),l.pos(x1,y)],Stroke::new(l.scale,col));}
/// The local card transform is exactly the one used by the painter.
#[derive(Clone,Copy,Debug)]
pub(super) struct TransformedRect{pub center:Pos2,pub half:Vec2,pub angle:f32,pub scale:f32,pub corner:f32}
impl TransformedRect{
    pub fn to_screen(self,v:Vec2)->Pos2{let (s,c)=self.angle.sin_cos();self.center+vec2(v.x*c-v.y*s,v.x*s+v.y*c)*self.scale}
    pub fn contains(self,p:Pos2)->bool{
        if self.scale<=0.{return false}
        let q=(p-self.center)/self.scale;let (s,c)=self.angle.sin_cos();
        let v=vec2(q.x*c+q.y*s,-q.x*s+q.y*c).abs();
        if v.x>self.half.x||v.y>self.half.y{return false}
        let d=(v-(self.half-Vec2::splat(self.corner))).max(Vec2::ZERO);
        d.length_sq()<=self.corner*self.corner+1e-4
    }
}
#[cfg(test)] mod tests{
 use super::*;
 #[test]fn geometry_at_reference_and_letterboxed(){let l=Layout::new(Rect::from_min_size(Pos2::ZERO,vec2(1920.,1080.)));assert_eq!(l.scale,1.);assert_eq!(l.row(10.,20.,100.,40.,8.,2).min,pos2(226.,20.));assert_eq!(l.stack(10.,20.,100.,40.,8.,2).min,pos2(10.,116.));let wide=Layout::new(Rect::from_min_size(Pos2::ZERO,vec2(2560.,1080.)));assert_eq!(wide.origin,pos2(320.,0.));assert_eq!(wide.centered(960.,540.,80.,40.).center(),pos2(1280.,540.));}
 #[test]fn responsive_landscape_fills_s24_and_preserves_art_aspect(){
    let r=Rect::from_min_size(Pos2::ZERO,vec2(1560.,720.));let l=Layout::responsive(r);
    assert!(l.wide());assert!((l.full().width()-1560.).abs()<0.001);
    let car=l.art_rect(30.,100.,963.,357.);assert!((car.width()/car.height()-963./357.).abs()<0.001);
    let list=l.remap_x(365.,1235.,68.,1200.);assert!((list.pos(365.,0.).x-l.pos(68.,0.).x).abs()<0.001);
    assert!((list.pos(1235.,0.).x-l.pos(1200.,0.).x).abs()<0.001);
    let d=Layout::responsive(Rect::from_min_size(Pos2::ZERO,DESIGN));assert!(!d.wide());
 }
 #[test]fn edge_backdrop_and_cutout_safe_rects(){
    for (w,h) in [(2048.,945.),(1560.,720.),(1920.,1080.),(1600.,720.),(1024.,768.)]{
        let r=Rect::from_min_size(Pos2::ZERO,vec2(w,h));
        assert!((Layout::backdrop(r).full().max-r.max).length()<0.001);
        let safe=Layout::safe(r,[84.,0.,0.,0.]);
        assert_eq!(safe.min.x,84.);assert_eq!(safe.max,r.max);
        let l=Layout::responsive(safe);assert!(safe.expand(0.001).contains_rect(l.full()));
        let mirrored=Layout::safe(r,[0.,0.,84.,0.]);assert_eq!(mirrored.max.x,w-84.);
        assert_eq!(Layout::safe(r,[w,0.,0.,0.]),r);
    }
 }
 #[test]fn rotated_card_hit_test_tracks_drawn_geometry(){let r=TransformedRect{center:pos2(300.,200.),half:vec2(104.,156.),angle:0.25,scale:1.095,corner:9.};assert!(r.contains(r.to_screen(vec2(101.,0.))));assert!(!r.contains(r.to_screen(vec2(105.,0.))));assert!(!r.contains(r.to_screen(vec2(104.,156.))));assert!(r.contains(r.center));}
 #[test]fn shared_panel_geometry(){let p=Box2::new(20.,20.,1000.,500.);let [left,right]=p.split_right(300.,20.);assert_eq!(left.w,680.);assert_eq!(right.x,720.);assert_eq!(right.inset(8.).w,284.);assert_eq!(left.row(2,40.,8.).y,116.);assert_eq!(p.bottom_right(100.,40.),Box2::new(920.,480.,100.,40.));}
 #[test]fn raw_touch_pan_works_at_all_ratios_without_changing_mouse_drag(){
    for (w,h) in [(1280.,720.),(1024.,768.),(1560.,720.),(2048.,945.)]{
        let screen=Rect::from_min_size(Pos2::ZERO,vec2(w,h));
        let l=Layout::responsive(screen);
        let view=l.rect(100.,100.,600.,650.);
        for (touch,inside,enabled) in [(true,true,true),(true,false,true),(true,true,false),(false,true,true)]{
            let ctx=Context::default();let mut offset=0.;
            let from=if inside{view.center()}else{pos2(view.left()-20.,view.center().y)};
            let to=from-vec2(0.,80.);
            let pointer=|pos,pressed|Event::PointerButton{pos,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
            let finger=|phase,pos|Event::Touch{device_id:TouchDeviceId(0),id:TouchId(1),phase,pos,force:None};
            let mut down=vec![Event::PointerMoved(from),pointer(from,true)];
            let mut moved=vec![Event::PointerMoved(to)];
            let mut up=vec![pointer(to,false),Event::PointerGone];
            if touch{down.insert(0,finger(TouchPhase::Start,from));moved.insert(0,finger(TouchPhase::Move,to));up.insert(0,finger(TouchPhase::End,to));}
            for (i,events) in [vec![],down,moved,up].into_iter().enumerate(){
                let _=ctx.run(RawInput{screen_rect:Some(screen),time:Some(i as f64*0.05),focused:true,events,..Default::default()},|ctx|{
                    CentralPanel::default().frame(Frame::NONE).show(ctx,|ui|scroll(ctx,ui,l,view,&mut offset,2000.,enabled));
                });
            }
            let expected=inside&&enabled&&(touch||l.wide());
            assert_eq!(offset>0.,expected,"{w}x{h}, touch={touch}, inside={inside}, enabled={enabled}, actual={offset}");
        }
    }
 }
 #[test]fn raw_touch_pan_respects_registered_tap_slop(){
    let screen=Rect::from_min_size(Pos2::ZERO,vec2(1280.,720.));
    let l=Layout::responsive(screen);let view=l.rect(100.,100.,600.,650.);
    let row=view.shrink2(vec2(20.,80.));let from=row.center();
    let ctx=Context::default();let mut offset=0.;let mut clicks=0;let mut time=0.;
    let pointer=|pos,pressed|Event::PointerButton{pos,button:PointerButton::Primary,pressed,modifiers:Modifiers::NONE};
    let finger=|phase,pos|Event::Touch{device_id:TouchDeviceId(0),id:TouchId(1),phase,pos,force:None};
    let mut frame=|events:Vec<Event>|{
        time+=0.05;
        let _=ctx.run(RawInput{screen_rect:Some(screen),time:Some(time),focused:true,events,..Default::default()},|ctx|{
            nav_ui::begin(ctx,1,false,input::Direction::None,false,true,true);
            CentralPanel::default().frame(Frame::NONE).show(ctx,|ui|{
                scroll(ctx,ui,l,view,&mut offset,2000.,true);
                let visible=row.translate(vec2(0.,-offset*l.scale)).intersect(view);
                if nav_ui::interact(ui,visible,Id::new("pan-row"),Sense::click()).clicked(){clicks+=1;}
            });
            nav_ui::finish(ctx);
        });
        (offset,clicks)
    };
    let down=||vec![finger(TouchPhase::Start,from),Event::PointerMoved(from),pointer(from,true)];
    let move_to=|pos|vec![finger(TouchPhase::Move,pos),Event::PointerMoved(pos)];
    let up=|pos|vec![finger(TouchPhase::End,pos),pointer(pos,false),Event::PointerGone];
    frame(vec![]);frame(down());
    let jitter=from-vec2(0.,8.);
    assert_eq!(frame(move_to(jitter)),(0.,0));
    assert_eq!(frame(up(jitter)),(0.,1));
    frame(vec![]);frame(down());
    let dragged=from-vec2(0.,80.);
    assert!(frame(move_to(dragged)).0>0.);
    let (scroll,clicks)=frame(up(dragged));assert!(scroll>0.);assert_eq!(clicks,1);
 }
 #[test]fn clipped_controls_only(){let a=Rect::from_min_size(pos2(0.,0.),vec2(10.,10.));let b=Rect::from_min_size(pos2(3.,4.),vec2(10.,10.));assert_eq!(visible(a,b).unwrap().size(),vec2(7.,6.));assert!(visible(a,b.translate(vec2(30.,0.))).is_none());}
}
