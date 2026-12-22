//! Output-device adapters for the existing Drag Engine Rust DSP.
//! No changes to acoustic synthesis, vehicle state, or physics.
use serde::{Deserialize,Serialize};
const PREF_KEY:&str="drag-runtime-audio-v1";
#[derive(Clone,Copy,Debug,Deserialize,Serialize)]
pub(super) struct Prefs{pub enabled:bool,pub master:u32,pub engine:u32}
impl Default for Prefs{fn default()->Self{Self{enabled:true,master:100,engine:100}}}
impl Prefs{
    pub fn load(storage:Option<&dyn eframe::Storage>)->Self{storage.and_then(|s|s.get_string(PREF_KEY)).and_then(|s|serde_json::from_str::<Self>(&s).ok()).filter(|p|p.master<=100&&p.engine<=100).unwrap_or_default()}
    pub fn save(self,storage:&mut dyn eframe::Storage){storage.set_string(PREF_KEY,serde_json::to_string(&self).unwrap());}
    #[cfg(any(target_os="windows",target_arch="wasm32",test))]
    fn master_gain(self)->f32{if self.enabled{self.master as f32/100.}else{0.}}
    #[cfg(any(target_os="windows",target_arch="wasm32",test))]
    fn mix(self)->[f32;2]{[0.84*self.engine as f32/100.,0.83]}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub(super) struct Frame{pub rpm:f32,pub load:f32,pub slip:f32,pub on:bool,pub speed:f32}
impl Frame{pub const SILENT:Self=Self{rpm:0.,load:0.,slip:0.,on:false,speed:0.};}
#[cfg(any(target_os="windows",test))]
mod native_dsp {
    use super::*;
    use drag_engine::audio::Audio;
    // The legacy start-light oscillator is reproduced at the output
    // sample rate; the engine/tire renderer itself is used unchanged.
    #[derive(Clone,Copy,Debug)]
    pub enum Cmd{Mix(Prefs),Exhaust(u32),Update(Frame),Cue(bool)}
    struct Cue{green:bool,age:u32}
    impl Cue{
        fn sample(&self,sr:f32)->Option<f32>{
            let t=self.age as f32/sr;let (freq,peak,duration)=if self.green{(980.,0.30,0.19)}else{(560.,0.23,0.12)};
            if t>duration+0.005{return None}
            let gain=if t<=0.004{peak*t/0.004}else if t<duration{peak*(0.001_f32/peak).powf((t-0.004)/(duration-0.004))}else{0.001};
            let phase=(t*freq).fract();let triangle=1.-4.*(phase-0.25).abs().min(1.-(phase-0.25).abs());
            Some(triangle*gain)
        }
    }
    pub struct Output{dsp:Audio,sr:u32,prefs:Prefs,gain:f32,cues:Vec<Cue>}
    impl Output{
        pub fn new(sr:u32,prefs:Prefs,exhaust:u32)->Self{
            let mut result=Self{dsp:Audio::new(sr,4),sr,prefs,gain:prefs.master_gain(),cues:Vec::new()};
            result.cmd(Cmd::Exhaust(exhaust));result
        }
        pub fn cmd(&mut self,cmd:Cmd){match cmd{
            Cmd::Mix(p)=>{self.prefs=p;let [engine,aux]=p.mix();self.dsp.set_mix(engine,aux);}
            Cmd::Exhaust(v)=>{self.dsp=Audio::new(self.sr,4);self.dsp.set_exhaust(if v==1{drag_engine::civic::FREER_FLOW}else{drag_engine::civic::FACTORY_STYLE});let [engine,aux]=self.prefs.mix();self.dsp.set_mix(engine,aux);}
            Cmd::Update(f)=>self.dsp.update_with_speed(f.rpm,f.load,f.slip,f.on,0,f.speed),
            Cmd::Cue(green)=>{if self.prefs.enabled{self.cues.push(Cue{green,age:0});}}
        }}
        pub fn sample(&mut self)->f32{
            // Same 12 ms master gain time constant as WebAudio setTargetAtTime.
            self.gain+=(self.prefs.master_gain()-self.gain)*-(-1./(0.012*self.sr as f32)).exp_m1();
            let mut sample=self.dsp.sample();
            self.cues.retain_mut(|cue|{if let Some(v)=cue.sample(self.sr as f32){sample+=v;cue.age+=1;true}else{false}});
            (sample*self.gain).clamp(-1.,1.)
        }
    }
    #[cfg(test)]mod tests{
        use super::*;
        #[test]fn device_adapter_uses_unchanged_pcm(){let mut out=Output::new(48000,Prefs::default(),0);let mut reference=Audio::new(48000,4);reference.set_exhaust(drag_engine::civic::FACTORY_STYLE);reference.set_mix(0.84,0.83);
        let frame=Frame{rpm:4200.,load:0.9,slip:0.4,on:true,speed:14.};out.cmd(Cmd::Update(frame));reference.update_with_speed(4200.,0.9,0.4,true,0,14.);for _ in 0..8192{assert_eq!(out.sample().to_bits(),reference.sample().clamp(-1.,1.).to_bits());}
        out.cmd(Cmd::Mix(Prefs{enabled:false,..Prefs::default()}));for _ in 0..48000{out.sample();}assert!(out.sample().abs()<1e-5);
        }
        #[test]fn cue_durations(){let mut out=Output::new(48000,Prefs::default(),0);out.cmd(Cmd::Cue(true));let _=out.sample();for green in [false,true]{let mut c=Cue{green,age:0};assert!(c.sample(48000.).is_some());c.age=if green{9500}else{6100};assert!(c.sample(48000.).is_none());}}
    }
}

#[cfg(target_os="windows")]
mod platform{
    use super::*;
    use cpal::traits::{DeviceTrait,HostTrait,StreamTrait};
    use cpal::{FromSample,SizedSample};
    use std::sync::mpsc::{self,Sender,Receiver};
    use native_dsp::{Cmd,Output};
    #[derive(Default)]pub struct Device{stream:Option<cpal::Stream>,tx:Option<Sender<Cmd>>,attempted:bool}
    fn stream<T>(dev:&cpal::Device,cfg:&cpal::StreamConfig,rx:Receiver<Cmd>,prefs:Prefs,exhaust:u32)->Result<cpal::Stream,cpal::BuildStreamError>
    where T:SizedSample+FromSample<f32>{
        let channels=usize::from(cfg.channels);let mut output=Output::new(cfg.sample_rate.0,prefs,exhaust);
        dev.build_output_stream(cfg,move |data:&mut[T],_|{for cmd in rx.try_iter(){output.cmd(cmd)}for frame in data.chunks_mut(channels){let sample=T::from_sample(output.sample());for channel in frame{*channel=sample;}}},|err|eprintln!("Audio device: {err}"),None)
    }
    impl Device{
        pub fn unlock(&mut self,prefs:Prefs,exhaust:u32){
            if self.attempted||!prefs.enabled{return}self.attempted=true;
            let Some(dev)=cpal::default_host().default_output_device()else{return};
            let Ok(supported)=dev.default_output_config()else{return};let cfg=supported.config();let (tx,rx)=mpsc::channel();
            let result=match supported.sample_format(){cpal::SampleFormat::F32=>stream::<f32>(&dev,&cfg,rx,prefs,exhaust),cpal::SampleFormat::I16=>stream::<i16>(&dev,&cfg,rx,prefs,exhaust),cpal::SampleFormat::U16=>stream::<u16>(&dev,&cfg,rx,prefs,exhaust),_=>return};
            if let Ok(s)=result{if s.play().is_ok(){self.stream=Some(s);self.tx=Some(tx);}}
        }
        fn send(&self,c:Cmd){if let Some(tx)=&self.tx{let _=tx.send(c);}}
        pub fn prefs(&self,p:Prefs){self.send(Cmd::Mix(p));}
        pub fn exhaust(&self,v:u32){self.send(Cmd::Exhaust(v));}
        pub fn update(&self,f:Frame){self.send(Cmd::Update(f));}
        pub fn cue(&self,green:bool){self.send(Cmd::Cue(green));}
    }
}
#[cfg(target_arch="wasm32")]
mod platform{
    use super::*;
    use std::{cell::RefCell,rc::Rc};
    use wasm_bindgen::JsValue;
    use wasm_bindgen_futures::{spawn_local,JsFuture};
    use js_sys::{Array,Object,Reflect,WebAssembly::Module};
    use web_sys::{AudioContext,AudioContextState,AudioWorkletNode,AudioWorkletNodeOptions,GainNode,OscillatorType};
    fn set(obj:&Object,key:&str,value:impl Into<JsValue>)->Result<(),JsValue>{Reflect::set(obj,&key.into(),&value.into()).map(|_|())}
    fn arr(values:&[f32])->Array{values.iter().map(|&v|JsValue::from_f64(v as f64)).collect()}
    #[derive(Default)]struct State{node:Option<AudioWorkletNode>,context:Option<AudioContext>,master:Option<GainNode>,busy:bool,prefs:Prefs,exhaust:u32,frame:Option<Frame>}
    #[derive(Default)]pub struct Device{state:Rc<RefCell<State>>,module:Option<Module>}
    impl Device{
        pub fn module(&mut self,module:Option<Module>){self.module=module;}
        pub fn unlock(&mut self,prefs:Prefs,exhaust:u32){
            let mut s=self.state.borrow_mut();if !prefs.enabled{return}
            s.prefs=prefs;s.exhaust=exhaust;
            if s.context.is_none(){let Ok(context)=AudioContext::new()else{return};let Ok(master)=context.create_gain()else{return};master.gain().set_value(prefs.master_gain());if master.connect_with_audio_node(&context.destination()).is_err(){return}s.master=Some(master);s.context=Some(context);}
            let context=s.context.as_ref().unwrap().clone();if context.state()!=AudioContextState::Running{let _=context.resume();}
            if s.busy||s.node.is_some(){return}
            let Some(module)=self.module.clone()else{return};s.busy=true;let state=self.state.clone();drop(s);
            spawn_local(async move {
                let setup=async{
                    let worklet=context.audio_worklet()?;
                    let encoded=web_sys::window().ok_or(JsValue::from_str("Window unavailable"))?.btoa(include_str!("../../web/audio-worklet.js"))?;
                    JsFuture::from(worklet.add_module(&format!("data:text/javascript;base64,{encoded}"))?).await?;
                    let mut s=state.borrow_mut();let options=AudioWorkletNodeOptions::new();options.set_number_of_inputs(0);options.set_number_of_outputs(1);options.set_output_channel_count(&arr(&[1.]).into());
                    let processor=Object::new();set(&processor,"module",module)?;set(&processor,"civic",true)?;set(&processor,"exhaust",s.exhaust)?;set(&processor,"mix",arr(&s.prefs.mix()))?;options.set_processor_options(Some(&processor));
                    let node=AudioWorkletNode::new_with_options(&context,"drag-dsp",&options)?;node.connect_with_audio_node(s.master.as_ref().unwrap())?;s.node=Some(node);if let Some(f)=s.frame{post_frame(&s,f);}Ok::<(),JsValue>(())
                }.await;
                state.borrow_mut().busy=false;if setup.is_err(){/* The start cues remain available even if engine worklet fails. */}
            });
        }
        pub fn prefs(&self,p:Prefs){let mut s=self.state.borrow_mut();s.prefs=p;if let (Some(g),Some(c))=(&s.master,&s.context){let _=g.gain().set_target_at_time(p.master_gain(),c.current_time(),0.012);}
            let o=Object::new();let _=set(&o,"mix",arr(&p.mix()));post(&s,&o);}
        pub fn exhaust(&self,v:u32){let mut s=self.state.borrow_mut();s.exhaust=v;let o=Object::new();let _=set(&o,"civicExhaust",v);post(&s,&o);}
        pub fn update(&self,f:Frame){let mut s=self.state.borrow_mut();s.frame=Some(f);post_frame(&s,f);}
        pub fn cue(&self,green:bool){
            let s=self.state.borrow();if !s.prefs.enabled{return}let (Some(c),Some(master))=(&s.context,&s.master)else{return};if c.state()!=AudioContextState::Running{return}
            let Ok(tone)=c.create_oscillator()else{return};let Ok(envelope)=c.create_gain()else{return};let t=c.current_time();let (freq,peak,duration)=if green{(980.,0.30,0.19)}else{(560.,0.23,0.12)};
            tone.set_type(OscillatorType::Triangle);tone.frequency().set_value(freq);let g=envelope.gain();let _=g.set_value_at_time(0.,t);let _=g.linear_ramp_to_value_at_time(peak,t+0.004);let _=g.exponential_ramp_to_value_at_time(0.001,t+duration);
            if tone.connect_with_audio_node(&envelope).is_err()||envelope.connect_with_audio_node(master).is_err(){return}let _=tone.start_with_when(t);let _=tone.stop_with_when(t+duration+0.005);
        }
    }
    fn post(s:&State,o:&Object){if let Some(node)=&s.node{if let Ok(port)=node.port(){let _=port.post_message(o);}}}
    fn post_frame(s:&State,f:Frame){let o=Object::new();if f==Frame::SILENT{let _=set(&o,"silence",true);}else{let _=set(&o,"frame",arr(&[f.rpm,f.load,f.slip,if f.on{1.}else{0.},0.,f.speed]));}post(s,&o);}
}

#[cfg(not(any(target_os="windows",target_arch="wasm32")))]
mod platform{
    use super::*;
    // The alpha targets Windows and WASM. Linux cloud builds run the
    // unchanged DSP tests without claiming a device playback test.
    #[derive(Default)]pub struct Device;
    impl Device{pub fn unlock(&mut self,_:Prefs,_:u32){}pub fn prefs(&self,_:Prefs){}pub fn exhaust(&self,_:u32){}pub fn update(&self,_:Frame){}pub fn cue(&self,_:bool){}}
}

#[derive(Default)]pub(super) struct Sound{pub prefs:Prefs,device:platform::Device,last_exhaust:Option<u32>}
impl Sound{
    pub fn load(s:Option<&dyn eframe::Storage>)->Self{Self{prefs:Prefs::load(s),..Self::default()}}
    #[cfg(target_arch="wasm32")]pub fn module(&mut self,module:Option<js_sys::WebAssembly::Module>){self.device.module(module);}
    pub fn unlock(&mut self,exhaust:u32){self.device.unlock(self.prefs,exhaust);self.vehicle(exhaust);}
    pub fn vehicle(&mut self,exhaust:u32){if self.last_exhaust!=Some(exhaust){self.last_exhaust=Some(exhaust);self.device.exhaust(exhaust);}}
    pub fn prefs_changed(&self){self.device.prefs(self.prefs);}
    pub fn update(&self,f:Frame){self.device.update(f);}
    pub fn cue(&self,green:bool){if self.prefs.enabled{self.device.cue(green);}}
    pub fn silence(&self){self.device.update(Frame::SILENT);}
}
