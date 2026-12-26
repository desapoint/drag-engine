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
#[derive(Clone,Default)]
struct Nav {scope:u64, previous:Vec<Target>, next:Vec<Target>,selected:Option<Id>,confirm:bool,pointer:bool,blocked:bool,overlay:bool,dir:Direction,wrap:bool,touch:Option<TouchTap>,tapped:Option<(Id,Pos2)>,touch_frame:bool,touch_mode:bool,bounds:Option<Rect>}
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
pub(super) fn reset_touch(ctx:&Context){
    ctx.data_mut(|d|{let mut n=d.get_temp::<Nav>(key()).unwrap_or_default();n.touch=None;n.tapped=None;n.previous.clear();d.insert_temp(key(),n);});
}
pub(super) fn begin(ctx:&Context,scope:u64,blocking:bool,dir:Direction,confirm:bool,pointer:bool,wrap:bool){
    let mut n=ctx.data(|d|d.get_temp::<Nav>(key()).unwrap_or_default());
    let bounds=ctx.screen_rect();let changed=n.scope!=scope||n.bounds!=Some(bounds);n.bounds=Some(bounds);
    if changed{n.previous.clear();n.selected=None;n.touch=None;n.scope=scope;}
    n.tapped=None;
    n.touch_frame=n.touch.is_some();
    ctx.input(|i|{
        if !i.focused{n.touch=None;return}
        for event in &i.events{
            let Event::Touch{device_id,id,phase,pos,..}=*event else{continue};
            n.touch_frame=true;n.touch_mode=true;
            match phase{
                TouchPhase::Start=>{n.pointer=true;n.selected=None;if n.touch.is_none(){if let Some(t)=n.previous.iter().rev().find(|t|t.rect.contains(pos)){n.touch=Some(TouchTap{device:device_id,finger:id,target:t.id,start:pos});}}}
                TouchPhase::Move=>{if n.touch.is_some_and(|t|t.device==device_id&&t.finger==id&&(pos-t.start).length()>12.){n.touch=None;}}
                TouchPhase::End=>{if let Some(t)=n.touch.filter(|t|t.device==device_id&&t.finger==id){n.touch=None;if (pos-t.start).length()<=12.&&n.previous.iter().any(|r|r.id==t.target&&r.rect.contains(pos)){n.tapped=Some((t.target,pos));}}}
                TouchPhase::Cancel=>{if n.touch.is_some_and(|t|t.device==device_id&&t.finger==id){n.touch=None;}}
            }
        }
    });
    n.next.clear();n.blocked=blocking;n.overlay=false;n.dir=dir;n.wrap=wrap;
    if pointer{n.selected=None;n.pointer=true;if !n.touch_frame{n.touch_mode=false;}}
    if dir!=Direction::None{n.pointer=false;n.touch_mode=false;let adjust=matches!(dir,Direction::Left|Direction::Right)&&n.previous.iter().any(|t|Some(t.id)==n.selected&&t.adjust);if !adjust{n.selected=choose(&n.previous,n.selected,dir,wrap);}}
    if confirm{n.pointer=false;n.touch_mode=false;if n.selected.is_none(){n.selected=choose(&n.previous,None,Direction::None,n.wrap);}}
    if dir!=Direction::None||confirm{ctx.request_repaint();}
    n.confirm=confirm;
    ctx.data_mut(|d|d.insert_temp(key(),n));
}
pub(super) fn overlay(ctx:&Context){
    ctx.data_mut(|d|{let mut n=d.get_temp::<Nav>(key()).unwrap_or_default();n.next.clear();n.blocked=false;n.overlay=true;d.insert_temp(key(),n);});
}
/// Preserve the already registered popup options, but keep later content
/// from stealing their touch hitboxes or accepting clicks through the popup.
pub(super) fn block_underlay(ctx:&Context){ctx.data_mut(|d|{let mut n=d.get_temp::<Nav>(key()).unwrap_or_default();n.blocked=true;d.insert_temp(key(),n);});}
pub(super) fn finish(ctx:&Context){
    ctx.data_mut(|d|{let mut n=d.get_temp::<Nav>(key()).unwrap_or_default();n.previous=std::mem::take(&mut n.next);if n.selected.is_some_and(|id|!n.previous.iter().any(|t|t.id==id)){n.selected=if n.pointer{None}else{choose(&n.previous,None,Direction::None,n.wrap)};}
        // A direction on the first frame establishes focus but must not
        // activate an unrelated control after changing scene.
        if n.selected.is_none()&&!n.pointer&&(n.dir!=Direction::None||n.confirm){n.selected=choose(&n.previous,None,Direction::None,n.wrap);}n.confirm=false;d.insert_temp(key(),n);});
}
/// A registered tap owns its finger until release or the gesture crosses tap slop.
pub(super) fn tap_pending(ctx:&Context)->bool{ctx.data(|d|d.get_temp::<Nav>(key()).is_some_and(|n|n.touch.is_some()))}
pub(super) fn direction(ctx:&Context)->Direction{ctx.data(|d|d.get_temp::<Nav>(key()).map_or(Direction::None,|n|n.dir))}
pub(super) fn editing(ctx:&Context)->bool{let focused=ctx.memory(|m|m.focused());ctx.data(|d|d.get_temp::<Nav>(key()).is_some_and(|n|n.previous.iter().any(|t|t.editor&&Some(t.id)==focused)))}
fn register(ctx:&Context,id:Id,rect:Rect,editor:bool,adjust:bool,preferred:bool)->(bool,bool){
    ctx.data_mut(|d|{let mut n=d.get_temp::<Nav>(key()).unwrap_or_default();if !n.blocked&&!n.next.iter().any(|t|t.id==id){n.next.push(Target{id,rect,editor,adjust,preferred});}
        let selected=!n.pointer&&!n.blocked&&n.selected==Some(id);
        let touch=!n.blocked&&n.tapped.is_some_and(|(target,pos)|target==id&&rect.contains(pos));if touch{n.tapped=None;}let activated=(selected&&n.confirm)||touch;if selected&&n.confirm{n.confirm=false;}d.insert_temp(key(),n);(selected,activated)})
}
pub(super) struct Hit{inner:Response,selected:bool,activated:bool,blocked:bool,pointer:bool,touch_frame:bool,touch_mode:bool,touching:bool}
impl std::ops::Deref for Hit {type Target=Response;fn deref(&self)->&Response{&self.inner}}
impl Hit{
    pub fn clicked(&self)->bool{!self.blocked&&(self.activated||!self.touch_frame&&!self.touch_mode&&(self.inner.clicked_by(PointerButton::Primary)||self.pointer&&self.inner.clicked()))}
    pub fn hovered(&self)->bool{!self.blocked&&(self.selected||self.touching||!self.touch_mode&&self.pointer&&self.inner.hovered())}
    pub fn has_focus(&self)->bool{!self.blocked&&(self.selected||!self.touch_mode&&self.pointer&&self.inner.has_focus())}
    pub fn navigated(&self)->bool{self.selected}
}
pub(super) fn interact(ui:&mut Ui,r:Rect,id:Id,sense:Sense)->Hit{interact_kind(ui,r,id,sense,false,false)}
pub(super) fn adjust(ui:&mut Ui,r:Rect,id:Id,sense:Sense)->Hit{interact_kind(ui,r,id,sense,true,false)}
pub(super) fn preferred(ui:&mut Ui,r:Rect,id:Id,sense:Sense)->Hit{interact_kind(ui,r,id,sense,false,true)}
fn interact_kind(ui:&mut Ui,r:Rect,id:Id,sense:Sense,adjust:bool,preferred:bool)->Hit{
    let (blocked,pointer,touch_frame,touch_mode,touching)=ui.ctx().data(|d|d.get_temp::<Nav>(key()).map_or((false,true,false,false,false),|n|(n.blocked,n.pointer,n.touch_frame,n.touch_mode,n.touch.is_some_and(|t|t.target==id))));
    let (selected,activated)=if sense.senses_click()&&!blocked{register(ui.ctx(),id,r,false,adjust,preferred)}else{(false,false)};
    let inner=ui.interact(r,id,if blocked{Sense::hover()}else{sense});
    Hit{inner,selected,activated,blocked,pointer,touch_frame,touch_mode,touching}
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
    #[test]fn tap_requires_same_visible_current_target_and_fresh_geometry(){
        let ctx=Context::default();let id=Id::new("slot");let old=Rect::from_min_size(pos2(10.,10.),vec2(100.,60.));let new=old.translate(vec2(200.,0.));
        let ev=|phase|Event::Touch{device_id:TouchDeviceId(0),id:TouchId(1),phase,pos:pos2(20.,20.),force:None};
        let frame=|events:Vec<Event>,rect:Rect,screen:Rect,expected|{
            let _=ctx.run(RawInput{events,focused:true,screen_rect:Some(screen),..Default::default()},|ctx|{
                begin(ctx,1,false,Direction::None,false,false,true);
                assert_eq!(register(ctx,id,rect,false,false,false).1,expected);finish(ctx);
            });
        };
        let screen=Rect::from_min_size(Pos2::ZERO,vec2(780.,360.));
        frame(vec![],old,screen,false);
        frame(vec![ev(TouchPhase::Start)],old,screen,false);
        frame(vec![ev(TouchPhase::End)],new,screen,false); // moved under finger
        frame(vec![],old,screen,false);
        frame(vec![ev(TouchPhase::Start)],old,screen,false);
        frame(vec![ev(TouchPhase::End)],old,screen.expand(10.),false); // rotation/resize
        frame(vec![],old,screen,false);
        frame(vec![ev(TouchPhase::Start)],old,screen,false);
        reset_touch(&ctx);
        frame(vec![ev(TouchPhase::End)],old,screen,false); // Android lifecycle
        frame(vec![],old,screen,false);
        frame(vec![ev(TouchPhase::Start),ev(TouchPhase::End)],old,screen,true);
    }
    #[test]fn popup_touch_cannot_activate_overlapping_later_control(){
        let ctx=Context::default();let popup=Id::new("popup");let behind=Id::new("behind");
        let r=Rect::from_min_size(pos2(10.,10.),vec2(100.,60.));
        let event=|phase|Event::Touch{device_id:TouchDeviceId(0),id:TouchId(1),phase,pos:pos2(30.,30.),force:None};
        for (events,expected) in [(vec![],false),(vec![event(TouchPhase::Start),event(TouchPhase::End)],true)]{
            let _=ctx.run(RawInput{events,focused:true,..Default::default()},|ctx|{
                begin(ctx,1,false,Direction::None,false,false,true);
                overlay(ctx);assert_eq!(register(ctx,popup,r,false,false,false).1,expected);
                block_underlay(ctx);assert!(!register(ctx,behind,r,false,false,false).1);finish(ctx);
            });
        }
    }
    #[test]fn directional_geometry_and_disabled_controls(){let ids:[Id;3]=std::array::from_fn(Id::new);let t=[Target{id:ids[0],rect:Rect::from_min_size(pos2(0.,0.),vec2(10.,10.)),editor:false,adjust:false,preferred:false},Target{id:ids[1],rect:Rect::from_min_size(pos2(80.,0.),vec2(10.,10.)),editor:false,adjust:false,preferred:false},Target{id:ids[2],rect:Rect::from_min_size(pos2(0.,80.),vec2(10.,10.)),editor:false,adjust:false,preferred:false}];assert_eq!(choose(&t,Some(ids[0]),Direction::Right,true),Some(ids[1]));assert_eq!(choose(&t,Some(ids[0]),Direction::Down,true),Some(ids[2]));assert_eq!(choose(&t,Some(ids[2]),Direction::Next,true),Some(ids[0]));}
}
