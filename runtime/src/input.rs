//! Platform input only. The same normalizer supplies native XInput and standard
//! browser pads; throttle is quantized exactly like the old frontend journal.
//! It never changes core simulation, time step, assistance or race rules.
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub(super) struct Raw {pub connected:bool,pub a:bool,pub b:bool,pub x:bool,pub y:bool,pub rb:bool,pub lb:bool,pub left:bool,pub right:bool,pub up:bool,pub down:bool,pub axes:[f32;2],pub trigger:f32}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub(super) enum Direction {#[default] None,Left,Right,Up,Down,Next,Previous}
#[derive(Clone,Copy,Debug,Default)]
pub(super) struct PadFrame {pub direction:Direction,pub a:bool,pub b:bool,pub x:bool,pub y:bool,pub rb:bool,pub lb:bool,pub race_left:bool,pub race_right:bool,pub pedal:u32}
impl PadFrame{pub fn used(self)->bool{self.a||self.b||self.x||self.y||self.rb||self.lb||self.direction!=Direction::None||self.pedal!=0}}
#[derive(Default)]
pub(super) struct Pad {last:Raw,last_direction:Direction,neutral:bool,focused:bool}
impl Pad{
    pub fn poll(&mut self,racing:bool,focused:bool)->PadFrame {self.step(read(),racing,focused)}
    fn step(&mut self,raw:Raw,racing:bool,focused:bool)->PadFrame{
        if !focused||!raw.connected {
            self.last=raw;self.last_direction=Direction::None;self.neutral=false;self.focused=false;
            return PadFrame::default()
        }
        let axis=|v:f32|if v.is_finite(){v.clamp(-1.,1.)}else{0.};
        let (h,v)=(axis(raw.axes[0]),axis(raw.axes[1]));
        let direction=if raw.up||v< -0.55{Direction::Up}else if raw.down||v>0.55{Direction::Down}else if raw.left||h< -0.55{Direction::Left}else if raw.right||h>0.55{Direction::Right}else if h.abs()<0.3&&v.abs()<0.3{Direction::None}else{self.last_direction};
        let trigger=if raw.trigger.is_finite(){raw.trigger.clamp(0.,1.)}else{0.};
        // On entry/reconnect/focus recovery, require release if the pedal was
        // already held; match the legacy 6% dead zone/neutral gate.
        if !self.focused||!self.last.connected {self.neutral=false;}
        if !racing{self.neutral=trigger<0.06;}else if trigger<0.06{self.neutral=true;}
        let pedal=if racing&&self.neutral&&trigger>=0.06{(f64::from(trigger)*100.).round() as u32}else{0};
        let edge=|now:bool,old:bool|now&&!old;
        let f=if !self.focused||!self.last.connected{PadFrame::default()}else{PadFrame{
            direction:if direction!=self.last_direction{direction}else{Direction::None},
            a:edge(raw.a,self.last.a),b:edge(raw.b,self.last.b),x:edge(raw.x,self.last.x),y:edge(raw.y,self.last.y),rb:edge(raw.rb,self.last.rb),
            lb:raw.lb,race_left:edge(raw.left,self.last.left),race_right:edge(raw.right,self.last.right),pedal,
        }};
        self.last=raw;self.last_direction=direction;self.focused=true;f
    }
}
#[cfg(target_arch="wasm32")]
fn read()->Raw{
    use wasm_bindgen::JsCast;
    let Some(window)=web_sys::window()else{return Raw::default()};
    let Ok(pads)=window.navigator().get_gamepads()else{return Raw::default()};
    for value in pads.iter(){if value.is_null()||value.is_undefined(){continue}
        // getGamepads is the browser's typed Gamepad array; unchecked cast
        // also permits a standards-shaped fixture in browser integration tests.
        let gamepad:web_sys::Gamepad=value.unchecked_into();
        if !gamepad.connected()||gamepad.mapping()!=web_sys::GamepadMappingType::Standard{continue}
        let buttons=gamepad.buttons();let axes=gamepad.axes();
        let pressed=|i:u32|{let v=buttons.get(i);!v.is_null()&&!v.is_undefined()&&v.unchecked_into::<web_sys::GamepadButton>().pressed()};
        let trigger=buttons.get(7);let trigger=if trigger.is_undefined()||trigger.is_null(){0.}else{trigger.unchecked_into::<web_sys::GamepadButton>().value()as f32};
        return Raw{connected:true,a:pressed(0),b:pressed(1),x:pressed(2),y:pressed(3),rb:pressed(5),lb:pressed(4),up:pressed(12),down:pressed(13),left:pressed(14),right:pressed(15),axes:[axes.get(0).as_f64().unwrap_or(0.)as f32,axes.get(1).as_f64().unwrap_or(0.)as f32],trigger};
    }Raw::default()
}
#[cfg(target_os="windows")]
fn read()->Raw{
    // Windows 10/11 system XInput API. No DLL or vendor runtime is shipped.
    // repr(C) matches XINPUT_GAMEPAD and XINPUT_STATE from the Windows SDK.
    #[repr(C)]#[derive(Default)]struct Gamepad{buttons:u16,lt:u8,rt:u8,lx:i16,ly:i16,rx:i16,ry:i16}
    #[repr(C)]#[derive(Default)]struct State{packet:u32,pad:Gamepad}
    #[cfg_attr(target_env="msvc",link(name="xinput"))]
    #[cfg_attr(not(target_env="msvc"),link(name="xinput1_4"))]
    extern "system"{fn XInputGetState(index:u32,state:*mut State)->u32;}
    for i in 0..4{
        let mut s=State::default();
        // Safety: the Win32 function receives a valid, writable state struct
        // with the ABI's C layout, initialized before each call.
        if unsafe{XInputGetState(i,&mut s)}!=0{continue}
        let p=s.pad;let b=|mask|p.buttons&mask!=0;
        let axis=|a:i16|if a<0{f32::from(a)/32768.}else{f32::from(a)/32767.};
        return Raw{connected:true,a:b(0x1000),b:b(0x2000),x:b(0x4000),y:b(0x8000),rb:b(0x0200),lb:b(0x0100),up:b(1),down:b(2),left:b(4),right:b(8),axes:[axis(p.lx),-axis(p.ly)],trigger:f32::from(p.rt)/255.};
    }Raw::default()
}
#[cfg(not(any(target_os="windows",target_arch="wasm32")))]
fn read()->Raw{Raw::default()}
pub(super) fn combined_throttle(key_held:bool,key_pedal:u32,pad:u32)->u32{if key_held{100}else{key_pedal.max(pad).min(100)}}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn neutral_gate_and_quantized_trigger(){let mut p=Pad::default();let mut r=Raw{connected:true,trigger:0.73,..Default::default()};
        assert_eq!(p.step(r,false,true).pedal,0);assert_eq!(p.step(r,true,true).pedal,0);
        r.trigger=0.05;assert_eq!(p.step(r,true,true).pedal,0);r.trigger=0.734;assert_eq!(p.step(r,true,true).pedal,73);
        assert_eq!(p.step(r,true,false).pedal,0);assert_eq!(p.step(r,true,true).pedal,0);assert_eq!(p.step(r,true,true).pedal,0);
        r.trigger=0.;p.step(r,true,true);r.trigger=0.854;assert_eq!(p.step(r,true,true).pedal,85);
        assert_eq!(combined_throttle(false,40,85),85);assert_eq!(combined_throttle(true,0,85),100);assert_eq!(combined_throttle(false,90,85),90);
    }
    #[test]fn edges_and_dpad_hysteresis(){let mut p=Pad::default();let mut r=Raw{connected:true,..Default::default()};p.step(r,false,true);r.a=true;r.rb=true;r.axes=[0.,-0.8];let f=p.step(r,false,true);assert!(f.a&&f.rb);assert_eq!(f.direction,Direction::Up);assert!(!p.step(r,false,true).a);r.axes=[0.,-0.4];assert_eq!(p.step(r,false,true).direction,Direction::None);r.axes=[0.,0.];p.step(r,false,true);r.left=true;assert_eq!(p.step(r,false,true).direction,Direction::Left);r.b=true;assert!(p.step(r,true,true).b);}
}
