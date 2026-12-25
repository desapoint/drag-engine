//! Shared presentation-side directional focus, not a simulation input.
//! Register real visible enabled controls; arrow and pad focus use geometry
//! and never activate hidden controls. Pointer leaves no persistent highlight.
use super::*;
use input::Direction;
#[derive(Clone,Copy,Debug,PartialEq)]
struct Target {id:Id, rect:Rect, editor:bool, adjust:bool,preferred:bool}
// A browser touch can emit PointerGone alongside the release before egui
// resolves its mouse click. Keep a real touch identity and registered hitbox
// instead of relying on synthesized mouse semantics.
#[derive(Clone,Copy)]struct TouchTap{device:TouchDeviceId,finger:TouchId,target:Id,start:Pos2}
// The first frame after a modal closes or scene/layout changes has no
// registered previous controls. Keep that *new* raw tap until the current
// frame registers its actual target; never carry a pre-transition release.
#[derive(Clone,Copy)]struct FreshTap{device:TouchDeviceId,finger:TouchId,start:Pos2,end:Option<Pos2>}
#[derive(Clone,Default)]
struct Nav {scope:u64,viewport:Option<(Rect,f32)>, previous:Vec<Target>, next:Vec<Target>,selected:Option<Id>,confirm:bool,pointer:bool,blocked:bool,overlay:bool,dir:Direction,wrap:bool,touch:Option<TouchTap>,fresh:Option<FreshTap>,tapped:Option<(Id,Pos2)>,touch_frame:bool}
const NAV:&str="drag-runtime:nav-v1";
fn key()->Id{Id::new(NAV)}
fn choose(targets:&[Target],selected:Option<Id>,dir:Direction,wrap:bool)->Option<Id>{
    let first=targets.iter().find(|x|x.preferred).or_else(||targets.iter().find(|x|x.id!=Id::new("back"))).or(targets.first())?;
    let Some(index)=selected.and_then(|id|targets.iter().position(|t|t.id==id))else{return Some(first.id)};
    if matches!(dir,Direction::Next|Direction::Previous){let i=if dir==Direction::Next{(index+1)%targets.len()}else{(index+targets.len()-1)%targets.len()};return Some(targets[i].id)}
    let vector=match dir{Direction::Left=>vec2(-1.,0.),Direction::Right=>vec2(1.,0.),Direction::Up=>vec2(0.,-1.),Direction::Down=>vec2(0.,1.),_=>return selected};
    let at=targets[index].rect.center();
    let score=|t:&Target|{let d=t.rect.center()-at;let along=d.dot(vector);let cross=(d-along*vector).length();(along>1.).then_some(along+cross*2.2)};
    targets.iter().filter_map(|t|score(t).map(|s|(s,t.id))).min_by(|a,b|a.0.total_cmp(&b.0)).map(|v|v.1)
        .or_else(||{if !wrap{return None}targets.iter().filter(|t|t.id!=targets[index].id).min_by(|a,b|{let score=|t:&Target|{let d=t.rect.center()-at;d.dot(vector)+((d-d.dot(vector)*vector).length())*1.6};score(a).total_cmp(&score(b))}).map(|t|t.id)}).or(selected)
}
pub(super) fn begin(ctx:&Context,scope:u64,blocking:bool,dir:Direction,confirm:bool,pointer:bool,wrap:bool){
    let mut n=ctx.data(|d|d.get_temp::<Nav>(key()).unwrap_or_default());
    let viewport=(ctx.screen_rect(),ctx.pixels_per_point());
    let changed=n.scope!=scope||n.viewport!=Some(viewport);n.viewport=Some(viewport);
    if changed{n.previous.clear();n.selected=None;n.touch=None;n.scope=scope;}
    n.tapped=None;n.fresh=None;
    n.touch_frame=n.touch.is_some();
    ctx.input(|i|{
        if !i.focused{n.touch=None;n.fresh=None;return}
        for event in &i.events{
            let Event::Touch{device_id,id,phase,pos,..}=*event else{continue};
            n.touch_frame=true;
            match phase{
                TouchPhase::Start=>{if n.touch.is_none()&&n.fresh.is_none(){if let Some(t)=n.previous.iter().rev().find(|t|t.rect.contains(pos)){n.touch=Some(TouchTap{device:device_id,finger:id,target:t.id,start:pos});n.pointer=true;n.selected=None;}else if n.previous.is_empty(){n.fresh=Some(FreshTap{device:device_id,finger:id,start:pos,end:None});n.pointer=true;n.selected=None;}}}
                TouchPhase::Move=>{if n.touch.is_some_and(|t|t.device==device_id&&t.finger==id&&(pos-t.start).length()>12.){n.touch=None;}if n.fresh.is_some_and(|t|t.device==device_id&&t.finger==id&&(pos-t.start).length()>12.){n.fresh=None;}}
                TouchPhase::End=>{if let Some(t)=n.touch.filter(|t|t.device==device_id&&t.finger==id){n.touch=None;if (pos-t.start).length()<=12.&&n.previous.iter().any(|r|r.id==t.target&&r.rect.contains(pos)){n.tapped=Some((t.target,pos));}}if let Some(t)=n.fresh.as_mut().filter(|t|t.device==device_id&&t.finger==id){if (pos-t.start).length()<=12.{t.end=Some(pos);}else{n.fresh=None;}}}
                TouchPhase::Cancel=>{if n.touch.is_some_and(|t|t.device==device_id&&t.finger==id){n.touch=None;}if n.fresh.is_some_and(|t|t.device==device_id&&t.finger==id){n.fresh=None;}}
            }
        }
    });
    n.next.clear();n.blocked=blocking;n.overlay=false;n.dir=dir;n.wrap=wrap;
    if pointer{n.selected=None;n.pointer=true;}
    if dir!=Direction::None{n.pointer=false;let adjust=matches!(dir,Direction::Left|Direction::Right)&&n.previous.iter().any(|t|Some(t.id)==n.selected&&t.adjust);if !adjust{n.selected=choose(&n.previous,n.selected,dir,wrap);}}
    if confirm{n.pointer=false;if n.selected.is_none(){n.selected=choose(&n.previous,None,Direction::None,n.wrap);}}
    if dir!=Direction::None||confirm{ctx.request_repaint();}
    n.confirm=confirm;
    ctx.data_mut(|d|d.insert_temp(key(),n));
}
pub(super) fn overlay(ctx:&Context){
    ctx.data_mut(|d|{let mut n=d.get_temp::<Nav>(key()).unwrap_or_default();n.next.clear();if !n.blocked{n.fresh=None;}n.blocked=false;n.overlay=true;d.insert_temp(key(),n);});
}
pub(super) fn finish(ctx:&Context){
    ctx.data_mut(|d|{let mut n=d.get_temp::<Nav>(key()).unwrap_or_default();n.previous=std::mem::take(&mut n.next);if n.selected.is_some_and(|id|!n.previous.iter().any(|t|t.id==id)){n.selected=if n.pointer{None}else{choose(&n.previous,None,Direction::None,n.wrap)};}
        // A direction on the first frame establishes focus but must not
        // activate an unrelated control after changing scene.
        if n.selected.is_none()&&!n.pointer&&(n.dir!=Direction::None||n.confirm){n.selected=choose(&n.previous,None,Direction::None,n.wrap);}n.confirm=false;d.insert_temp(key(),n);});
}
pub(super) fn direction(ctx:&Context)->Direction{ctx.data(|d|d.get_temp::<Nav>(key()).map_or(Direction::None,|n|n.dir))}
pub(super) fn editing(ctx:&Context)->bool{let focused=ctx.memory(|m|m.focused());ctx.data(|d|d.get_temp::<Nav>(key()).is_some_and(|n|n.previous.iter().any(|t|t.editor&&Some(t.id)==focused)))}
fn register(ctx:&Context,id:Id,rect:Rect,editor:bool,adjust:bool,preferred:bool)->(bool,bool){
    ctx.data_mut(|d|{let mut n=d.get_temp::<Nav>(key()).unwrap_or_default();if !n.blocked&&!n.next.iter().any(|t|t.id==id){n.next.push(Target{id,rect,editor,adjust,preferred});}
        if !n.blocked&&n.touch.is_none(){
            if let Some(t)=n.fresh.filter(|t|rect.contains(t.start)&&t.end.is_none_or(|q|rect.contains(q))){
                n.fresh=None;
                if let Some(end)=t.end{n.tapped=Some((id,end));}else{n.touch=Some(TouchTap{device:t.device,finger:t.finger,target:id,start:t.start});}
            }
        }
        let selected=!n.pointer&&!n.blocked&&n.selected==Some(id);
        let touch=!n.blocked&&n.tapped.is_some_and(|(target,pos)|target==id&&rect.contains(pos));if touch{n.tapped=None;}let activated=(selected&&n.confirm)||touch;if selected&&n.confirm{n.confirm=false;}d.insert_temp(key(),n);(selected,activated)})
}
pub(super) struct Hit{inner:Response,selected:bool,activated:bool,blocked:bool,pointer:bool,touch_frame:bool,touch_at:Option<Pos2>}
impl std::ops::Deref for Hit {type Target=Response;fn deref(&self)->&Response{&self.inner}}
impl Hit{
    pub fn clicked(&self)->bool{!self.blocked&&(self.activated||!self.touch_frame&&(self.inner.clicked_by(PointerButton::Primary)||self.pointer&&self.inner.clicked()))}
    pub fn hovered(&self)->bool{!self.blocked&&(self.selected||self.pointer&&self.inner.hovered())}
    pub fn has_focus(&self)->bool{!self.blocked&&(self.selected||self.pointer&&self.inner.has_focus())}
    pub fn navigated(&self)->bool{self.selected}
    pub fn activation_pos(&self)->Option<Pos2>{if self.clicked(){self.touch_at.or_else(||self.inner.interact_pointer_pos())}else{None}}
}
pub(super) fn interact(ui:&mut Ui,r:Rect,id:Id,sense:Sense)->Hit{interact_kind(ui,r,id,sense,false,false)}
pub(super) fn adjust(ui:&mut Ui,r:Rect,id:Id,sense:Sense)->Hit{interact_kind(ui,r,id,sense,true,false)}
pub(super) fn preferred(ui:&mut Ui,r:Rect,id:Id,sense:Sense)->Hit{interact_kind(ui,r,id,sense,false,true)}
fn interact_kind(ui:&mut Ui,r:Rect,id:Id,sense:Sense,adjust:bool,preferred:bool)->Hit{
    let (blocked,pointer,touch_frame)=ui.ctx().data(|d|d.get_temp::<Nav>(key()).map_or((false,true,false),|n|(n.blocked,n.pointer,n.touch_frame)));
    let clipped=r.intersect(ui.clip_rect());
    let available=clipped.is_positive();
    let touch_at=ui.ctx().data(|d|d.get_temp::<Nav>(key()).and_then(|n|
        n.tapped.and_then(|(target,pos)|(target==id&&clipped.contains(pos)).then_some(pos))
            .or_else(||n.fresh.filter(|t|clipped.contains(t.start)).and_then(|t|t.end.filter(|pos|clipped.contains(*pos))))));
    let (selected,activated)=if sense.senses_click()&&!blocked&&available{register(ui.ctx(),id,clipped,false,adjust,preferred)}else{(false,false)};
    let hit_rect=if available{clipped}else{Rect::from_min_size(ui.clip_rect().min,Vec2::ZERO)};
    let inner=ui.interact(hit_rect,id,if blocked||!available{Sense::hover()}else{sense});
    Hit{inner,selected,activated,blocked:blocked||!available,pointer,touch_frame,touch_at}
}
pub(super) fn editor(response:&Response){let (_selected,activate)=register(&response.ctx,response.id,response.rect,true,false,false);if activate{response.request_focus();}}
pub(super) fn focused_rect(ctx:&Context)->Option<Rect>{ctx.data(|d|{let n=d.get_temp::<Nav>(key())?;n.previous.iter().find(|t|Some(t.id)==n.selected).map(|t|t.rect)})}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn raw_touch_tap_and_cancel_use_registered_target(){
        let ctx=Context::default();let id=Id::new("tap-target");let r=Rect::from_min_size(pos2(10.,10.),vec2(100.,60.));
        let touch=|phase,pos|Event::Touch{device_id:TouchDeviceId(0),id:TouchId(1),phase,pos,force:None};
        let frame=|events:Vec<Event>,scope,expected|{let _=ctx.run(RawInput{events,focused:true,..Default::default()},|ctx|{
            begin(ctx,scope,false,Direction::None,false,false,true);let (_,activated)=register(ctx,id,r,false,false,false);assert_eq!(activated,expected);finish(ctx);
        });};
        frame(vec![],1,false);
        frame(vec![touch(TouchPhase::Start,pos2(20.,20.)),touch(TouchPhase::End,pos2(20.,20.))],1,true);
        frame(vec![touch(TouchPhase::Start,pos2(20.,20.)),touch(TouchPhase::Move,pos2(80.,40.)),touch(TouchPhase::End,pos2(80.,40.))],1,false);
        frame(vec![touch(TouchPhase::Start,pos2(20.,20.))],1,false);
        frame(vec![touch(TouchPhase::End,pos2(20.,20.))],2,false);
    }
    #[test]fn touch_release_must_match_current_rect_and_viewport(){
        let ctx=Context::default();let id=Id::new("moving-target");
        let old=Rect::from_min_size(pos2(10.,10.),vec2(100.,60.));
        let shifted=old.translate(vec2(120.,0.));
        let touch=|phase,pos|Event::Touch{device_id:TouchDeviceId(0),id:TouchId(1),phase,pos,force:None};
        let frame=|events:Vec<Event>,width:f32,rect:Rect,expected:bool|{let _=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(width,400.))),events,focused:true,..Default::default()},|ctx|{
            begin(ctx,1,false,Direction::None,false,false,true);let (_,activated)=register(ctx,id,rect,false,false,false);assert_eq!(activated,expected);finish(ctx);
        });};
        let point=pos2(20.,20.);
        frame(vec![],800.,old,false);
        frame(vec![touch(TouchPhase::Start,point)],800.,old,false);
        // The data pane reflows in the release frame; same ID, wrong bounds.
        frame(vec![touch(TouchPhase::End,point)],800.,shifted,false);
        frame(vec![],800.,old,false);
        frame(vec![touch(TouchPhase::Start,point)],800.,old,false);
        frame(vec![touch(TouchPhase::End,point)],640.,old,false);
        frame(vec![touch(TouchPhase::Start,point),touch(TouchPhase::End,point)],640.,old,true);
    }
    #[test]fn clipped_hit_targets_are_not_registered_outside_the_viewport(){
        let ctx=Context::default();let id=Id::new("clipped");let outside=Id::new("offscreen");
        let _=ctx.run(RawInput{screen_rect:Some(Rect::from_min_size(Pos2::ZERO,vec2(100.,100.))),..Default::default()},|ctx|{
            begin(ctx,1,false,Direction::None,false,false,true);
            CentralPanel::default().frame(Frame::NONE).show(ctx,|ui|{
                let r=Rect::from_min_size(pos2(80.,20.),vec2(60.,40.));
                interact(ui,r,id,Sense::click());
                interact(ui,r.translate(vec2(100.,0.)),outside,Sense::click());
            });
            finish(ctx);
            ctx.data(|d|{let n=d.get_temp::<Nav>(key()).unwrap();let t=n.previous.iter().find(|t|t.id==id).unwrap();assert!(t.rect.right()<=100.);assert!(n.previous.iter().all(|t|t.id!=outside));});
        });
    }
    #[test]fn fresh_tap_after_scope_change_uses_current_rect_once(){
        let ctx=Context::default();let target=Id::new("new-frame");let other=Id::new("other");
        let r=Rect::from_min_size(pos2(10.,10.),vec2(100.,60.));let point=pos2(30.,30.);
        let touch=|phase|Event::Touch{device_id:TouchDeviceId(0),id:TouchId(1),phase,pos:point,force:None};
        let frame=|events:Vec<Event>,scope,expected|{let _=ctx.run(RawInput{events,focused:true,..Default::default()},|ctx|{
            begin(ctx,scope,false,Direction::None,false,false,true);
            assert_eq!(register(ctx,target,r,false,false,false).1,expected);
            assert!(!register(ctx,other,r,false,false,false).1,"raw tap may not activate twice");finish(ctx);
        });};
        frame(vec![],1,false);
        frame(vec![touch(TouchPhase::Start),touch(TouchPhase::End)],2,true);
        frame(vec![touch(TouchPhase::Start)],2,false);
        frame(vec![touch(TouchPhase::End)],3,false);
    }
    #[test]fn directional_geometry_and_disabled_controls(){let ids:[Id;3]=std::array::from_fn(Id::new);let t=[Target{id:ids[0],rect:Rect::from_min_size(pos2(0.,0.),vec2(10.,10.)),editor:false,adjust:false,preferred:false},Target{id:ids[1],rect:Rect::from_min_size(pos2(80.,0.),vec2(10.,10.)),editor:false,adjust:false,preferred:false},Target{id:ids[2],rect:Rect::from_min_size(pos2(0.,80.),vec2(10.,10.)),editor:false,adjust:false,preferred:false}];assert_eq!(choose(&t,Some(ids[0]),Direction::Right,true),Some(ids[1]));assert_eq!(choose(&t,Some(ids[0]),Direction::Down,true),Some(ids[2]));assert_eq!(choose(&t,Some(ids[2]),Direction::Next,true),Some(ids[0]));}
}
