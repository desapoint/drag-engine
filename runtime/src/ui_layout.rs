//! Logical UI geometry, shared on all targets. Game worlds retain their own
//! projection; screens author bounds in 1920×1080 logical units.
use super::*;
pub(super) const GUTTER:f32=68.;
pub(super) const HUD_GUTTER:f32=40.;
pub(super) const SPACE:f32=8.;
#[derive(Copy,Clone)]
pub(super) struct Layout { pub origin:Pos2,pub scale:f32 }
impl Layout {
    pub fn new(r:Rect)->Self {let scale=(r.width()/DESIGN.x).min(r.height()/DESIGN.y).max(0.001);Self{origin:r.center()-DESIGN*scale/2.,scale}}
    pub fn pos(self,x:f32,y:f32)->Pos2{self.origin+vec2(x,y)*self.scale}
    pub fn rect(self,x:f32,y:f32,w:f32,h:f32)->Rect{Rect::from_min_size(self.pos(x,y),vec2(w,h)*self.scale)}
    pub fn font(self,size:f32,bold:bool)->FontId{ui_type::font(self,size,if bold{if size>=28.{ui_type::Role::Display}else{ui_type::Role::Strong}}else{ui_type::Role::Body})}
    pub fn full(self)->Rect{self.rect(0.,0.,DESIGN.x,DESIGN.y)}
    pub fn row(self,x:f32,y:f32,w:f32,h:f32,gap:f32,index:usize)->Rect{self.rect(x+(w+gap)*index as f32,y,w,h)}
    pub fn stack(self,x:f32,y:f32,w:f32,h:f32,gap:f32,index:usize)->Rect{self.rect(x,y+(h+gap)*index as f32,w,h)}
    pub fn centered(self,cx:f32,cy:f32,w:f32,h:f32)->Rect{Rect::from_center_size(self.pos(cx,cy),vec2(w,h)*self.scale)}
}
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
    *offset=offset.clamp(0.,max);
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
 #[test]fn rotated_card_hit_test_tracks_drawn_geometry(){let r=TransformedRect{center:pos2(300.,200.),half:vec2(104.,156.),angle:0.25,scale:1.095,corner:9.};assert!(r.contains(r.to_screen(vec2(101.,0.))));assert!(!r.contains(r.to_screen(vec2(105.,0.))));assert!(!r.contains(r.to_screen(vec2(104.,156.))));assert!(r.contains(r.center));}
 #[test]fn clipped_controls_only(){let a=Rect::from_min_size(pos2(0.,0.),vec2(10.,10.));let b=Rect::from_min_size(pos2(3.,4.),vec2(10.,10.));assert_eq!(visible(a,b).unwrap().size(),vec2(7.,6.));assert!(visible(a,b.translate(vec2(30.,0.))).is_none());}
}
