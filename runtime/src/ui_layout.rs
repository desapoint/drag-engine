//! Logical UI geometry, shared on all targets. Game worlds retain their own
//! projection; screens author bounds in 1920×1080 logical units.
use super::*;
pub(super) const GUTTER:f32=68.;
pub(super) const HUD_GUTTER:f32=40.;
pub(super) const SESSION_LOGO_X:f32=125.;
pub(super) const COMPACT_BACK_Y:f32=16.;
pub(super) const SPACE:f32=8.;
#[derive(Copy,Clone)]
pub(super) struct Layout { pub origin:Pos2,pub scale:f32,pub x_scale:f32,pub(super) touch:bool }
impl Layout {
    pub fn uniform(origin:Pos2,scale:f32)->Self{Self{origin,scale,x_scale:scale,touch:false}}
    pub fn new(r:Rect)->Self {let scale=(r.width()/DESIGN.x).min(r.height()/DESIGN.y).max(0.001);Self::uniform(r.center()-DESIGN*scale/2.,scale)}
    /// Session workspaces reallocate extra landscape width to data columns.
    /// Fonts, square icons and actual vehicle art retain a uniform scale.
    /// The accepted race projection and front menus retain their own fit.
    pub fn session(r:Rect,touch:bool)->Self{
        let mut l=Self::new(r);
        if r.width()/r.height().max(1.)>=1.90 {
            l.x_scale=(r.width()/DESIGN.x).min(l.scale*1.5);
            l.origin.x=r.center().x-DESIGN.x*l.x_scale/2.;
        }
        l.touch=touch;
        l
    }
    /// Race artwork remains uniformly scaled; instruments anchor at the top
    /// and tactile controls at the bottom of the safe landscape viewport.
    /// Unlike the former 1.6 cutoff, a 4:3 landscape tablet still has controls.
    pub fn race_touch(r:Rect)->Option<(Self,Self)>{
        if r.width()<r.height()||r.height()<=0. {return None}
        let scale=(r.width()/DESIGN.x).min(r.height()/850.);
        let hud=Self::uniform(pos2(r.center().x-960.*scale,r.top()),scale);
        let world=Self::uniform(pos2(hud.origin.x,r.bottom()-1080.*scale),scale);
        Some((world,hud))
    }
    /// Presentation/input and horizontal space are independent. A 16:9
    /// phone uses touch tabs; a 21:9 mouse display keeps desktop controls.
    pub fn compact(self)->bool{self.touch}
    #[cfg(test)] pub fn wide(self)->bool{self.x_scale>self.scale*1.05}
    pub fn remap_x(self,from:f32,to:f32,left:f32,right:f32)->Self{
        let x_scale=(self.pos(right,0.).x-self.pos(left,0.).x)/(to-from);
        Self{origin:pos2(self.pos(left,0.).x-from*x_scale,self.origin.y),scale:self.scale,x_scale,touch:self.touch}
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
/// Track logical surface and DPI separately from input. A live touch should
/// never be carried across a new mapping. The Android lifecycle independently
/// resets on focus loss even when dimensions do not change.
pub(super) fn viewport_changed(ctx:&Context)->bool{
    let signature=(ctx.screen_rect(),ctx.pixels_per_point());
    ctx.data_mut(|d|{let key=Id::new("ui-viewport-v1");let before=d.get_temp::<(Rect,f32)>(key);d.insert_temp(key,signature);before.is_some_and(|v|v!=signature)})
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
    p.rect_filled(l.full(),0.,Color32::from_rgb(19,31,43));
    gradient(p,l.rect(0.,153.,1240.,927.),Color32::from_rgb(26,43,55),Color32::from_rgb(19,31,43),true);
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
    if enabled&&l.compact(){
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
    let r=Rect::from_min_size(Pos2::ZERO,vec2(1560.,720.));let l=Layout::session(r,true);
    assert!(l.wide());assert!((l.full().width()-1560.).abs()<0.001);
    let car=l.art_rect(30.,100.,963.,357.);assert!((car.width()/car.height()-963./357.).abs()<0.001);
    let list=l.remap_x(365.,1235.,68.,1200.);assert!((list.pos(365.,0.).x-l.pos(68.,0.).x).abs()<0.001);
    assert!((list.pos(1235.,0.).x-l.pos(1200.,0.).x).abs()<0.001);
    let d=Layout::session(Rect::from_min_size(Pos2::ZERO,DESIGN),false);assert!(!d.wide());
 }
 #[test]fn viewport_matrix_separates_geometry_from_input(){
    // Logical points, not framebuffer pixels. A nonzero origin also tests
    // the contract expected from the host's safe-area inset.
    for (w,h) in [(1280.,720.),(780.,360.),(800.,360.),(840.,360.),(2560.,1080.),(1024.,768.)]{
        let safe=Rect::from_min_size(pos2(19.,11.),vec2(w,h));
        let mouse=Layout::session(safe,false);let touch=Layout::session(safe,true);
        assert!(!mouse.compact());assert!(touch.compact());
        assert_eq!(mouse.full(),touch.full());
        for l in [mouse,touch]{
            assert!(safe.expand(0.002).contains_rect(l.full()));
            assert!(l.full().center().distance(safe.center())<0.002);
            let car=l.art_rect(141.,505.,987.,987.*357./963.);
            assert!((car.width()/car.height()-963./357.).abs()<0.001);
            assert!(l.full().contains_rect(car));
            if w/h>=1.90&&w/h<=16./9.*1.5{assert!((l.full().width()-w).abs()<0.002);}
            assert_eq!(l.remap_x(365.,1235.,68.,1200.).compact(),l.compact());
            let (world,hud)=Layout::race_touch(safe).unwrap();
            let g=touch_race::Geometry::new(world);
            for target in [g.gas_hit,g.gear_hit,g.nitrous]{assert!(safe.expand(0.002).contains_rect(target));}
            assert_eq!(hud.origin.y,safe.top());
        }
    }
    assert!(Layout::race_touch(Rect::from_min_size(Pos2::ZERO,vec2(360.,780.))).is_none());
 }
 #[test]fn logical_viewport_reset_on_size_change_only(){
    let ctx=Context::default();
    for (w,h,expected) in [(780.,360.,false),(780.,360.,false),(640.,360.,true),(640.,360.,false)]{
        let _=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(w,h))),..Default::default()},|ctx|assert_eq!(viewport_changed(ctx),expected));
    }
 }
 #[test]fn rotated_card_hit_test_tracks_drawn_geometry(){let r=TransformedRect{center:pos2(300.,200.),half:vec2(104.,156.),angle:0.25,scale:1.095,corner:9.};assert!(r.contains(r.to_screen(vec2(101.,0.))));assert!(!r.contains(r.to_screen(vec2(105.,0.))));assert!(!r.contains(r.to_screen(vec2(104.,156.))));assert!(r.contains(r.center));}
 #[test]fn shared_panel_geometry(){let p=Box2::new(20.,20.,1000.,500.);let [left,right]=p.split_right(300.,20.);assert_eq!(left.w,680.);assert_eq!(right.x,720.);assert_eq!(right.inset(8.).w,284.);assert_eq!(left.row(2,40.,8.).y,116.);assert_eq!(p.bottom_right(100.,40.),Box2::new(920.,480.,100.,40.));}
 #[test]fn clipped_controls_only(){let a=Rect::from_min_size(pos2(0.,0.),vec2(10.,10.));let b=Rect::from_min_size(pos2(3.,4.),vec2(10.,10.));assert_eq!(visible(a,b).unwrap().size(),vec2(7.,6.));assert!(visible(a,b.translate(vec2(30.,0.))).is_none());}
}
