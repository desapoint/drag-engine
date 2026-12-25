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
    #[cfg(any(target_os="windows",target_os="android",target_arch="wasm32",test))]
    fn master_gain(self)->f32{if self.enabled{self.master as f32/100.}else{0.}}
    #[cfg(any(target_os="windows",target_os="android",target_arch="wasm32",test))]
    fn mix(self)->[f32;2]{[0.84*self.engine as f32/100.,0.83]}
}
/// Device availability only. No status ever changes the DSP, vehicle
/// simulation or player audio preferences.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]
pub(super) enum AudioStatus{
    Disabled,#[default] WaitingForInput,Initializing,Ready,
    NoDevice,ConfigUnavailable,UnsupportedFormat,StreamFailed,
    ContextFailed,ContextSuspended,WorkletFailed,CuesOnly,UnsupportedPlatform,
}
impl AudioStatus{
    pub fn is_failure(self)->bool{matches!(self,Self::NoDevice|Self::ConfigUnavailable|Self::UnsupportedFormat|Self::StreamFailed|Self::ContextFailed|Self::ContextSuspended|Self::WorkletFailed|Self::CuesOnly|Self::UnsupportedPlatform)}
    pub fn message(self)->&'static str{match self{
        Self::Disabled=>"Audio désactivé",
        Self::WaitingForInput=>"Audio en attente d’une interaction",
        Self::Initializing=>"Initialisation audio…",
        Self::Ready=>"Audio disponible",
        Self::NoDevice=>"Aucune sortie audio · réessayer après connexion",
        Self::ConfigUnavailable=>"Configuration audio indisponible · réessayer",
        Self::UnsupportedFormat=>"Format de sortie non pris en charge · réessayer",
        Self::StreamFailed=>"Sortie audio interrompue · réessayer",
        Self::ContextFailed=>"Contexte audio indisponible · réessayer",
        Self::ContextSuspended=>"Audio suspendu · réessayer",
        Self::WorkletFailed=>"Moteur audio indisponible · réessayer",
        Self::CuesOnly=>"Moteur audio indisponible · bips de départ disponibles",
        Self::UnsupportedPlatform=>"Sortie audio non prise en charge",
    }}
}
#[cfg(any(target_arch="wasm32",test))]
fn browser_status(context:Option<bool>,context_failed:bool,resume_failed:bool,worklet_failed:bool,busy:bool,node_ready:bool)->AudioStatus{
    // None = no live context; Some(true) = running; Some(false) = suspended.
    let Some(running)=context else{return if context_failed{AudioStatus::ContextFailed}else{AudioStatus::WaitingForInput}};
    if !running&&resume_failed{return AudioStatus::ContextSuspended}
    if worklet_failed{return if running{AudioStatus::CuesOnly}else{AudioStatus::WorkletFailed}}
    if busy{return AudioStatus::Initializing}
    if !running{return AudioStatus::ContextSuspended}
    if node_ready{AudioStatus::Ready}else{AudioStatus::Initializing}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub(super) struct Frame{pub rpm:f32,pub load:f32,pub slip:f32,pub on:bool,pub speed:f32,pub induction:u32,pub boost:f32,pub induction_mix:f32}
impl Frame{pub const SILENT:Self=Self{rpm:0.,load:0.,slip:0.,on:false,speed:0.,induction:0,boost:0.,induction_mix:1.};}
#[cfg(any(target_os="windows",target_os="android",test))]
mod native_dsp {
    use super::*;
    use drag_engine::audio::Audio;
    // The legacy start-light oscillator is reproduced at the output
    // sample rate; the engine/tire renderer itself is used unchanged.
    #[derive(Clone,Copy,Debug)]
    pub enum Cmd{Mix(Prefs),Vehicle(u32,u32),Update(Frame),Cue(bool)}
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
        pub fn new(sr:u32,prefs:Prefs,model:u32,exhaust:u32)->Self{
            let mut result=Self{dsp:Audio::new(sr,4),sr,prefs,gain:prefs.master_gain(),cues:Vec::new()};
            result.cmd(Cmd::Vehicle(model,exhaust));result
        }
        pub fn cmd(&mut self,cmd:Cmd){match cmd{
            Cmd::Mix(p)=>{self.prefs=p;let [engine,aux]=p.mix();self.dsp.set_mix(engine,aux);}
            Cmd::Vehicle(model,v)=>{self.dsp=Audio::for_model(self.sr,model,v);let [engine,aux]=self.prefs.mix();self.dsp.set_mix(engine,aux);}
            Cmd::Update(f)=>{self.dsp.set_induction(f.induction,f.boost);self.dsp.set_induction_mix(f.induction_mix);self.dsp.update_with_speed(f.rpm,f.load,f.slip,f.on,0,f.speed);},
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
        #[test]fn device_adapter_uses_unchanged_pcm(){let mut out=Output::new(48000,Prefs::default(),1,0);let mut reference=Audio::new(48000,4);reference.set_exhaust(drag_engine::civic::FACTORY_STYLE);reference.set_mix(0.84,0.83);
        let frame=Frame{rpm:4200.,load:0.9,slip:0.4,on:true,speed:14.,induction:0,boost:0.,induction_mix:1.};out.cmd(Cmd::Update(frame));reference.update_with_speed(4200.,0.9,0.4,true,0,14.);for _ in 0..8192{assert_eq!(out.sample().to_bits(),reference.sample().clamp(-1.,1.).to_bits());}
        out.cmd(Cmd::Mix(Prefs{enabled:false,..Prefs::default()}));for _ in 0..48000{out.sample();}assert!(out.sample().abs()<1e-5);
        }
        #[test]fn native_active_model_switch_uses_shared_dsp(){
            let mut out=Output::new(48000,Prefs::default(),1,0);
            let frame=Frame{rpm:3000.,load:0.8,slip:0.,on:true,speed:0.,induction:0,boost:0.,induction_mix:1.};
            out.cmd(Cmd::Update(frame));let first=(0..8192).map(|_|out.sample()).collect::<Vec<_>>();
            for model in [8,18,35,1]{
                out.cmd(Cmd::Vehicle(model,0));out.cmd(Cmd::Update(frame));
                let mut reference=Audio::for_model(48000,model,0);
                reference.set_mix(0.84,0.83);
                reference.update_with_speed(frame.rpm,frame.load,frame.slip,frame.on,0,frame.speed);
                let actual=(0..8192).map(|_|out.sample()).collect::<Vec<_>>();
                let expected=(0..8192).map(|_|reference.sample().clamp(-1.,1.)).collect::<Vec<_>>();
                assert_eq!(actual,expected);
                if model==1{assert_eq!(actual,first)}else{assert_ne!(actual,first);}
            }
        }
        #[test]fn cue_durations(){let mut out=Output::new(48000,Prefs::default(),1,0);out.cmd(Cmd::Cue(true));let _=out.sample();for green in [false,true]{let mut c=Cue{green,age:0};assert!(c.sample(48000.).is_some());c.age=if green{9500}else{6100};assert!(c.sample(48000.).is_none());}}
    }
}

#[cfg(any(target_os="windows",target_os="android"))]
mod platform{
    use super::*;
    use cpal::traits::{DeviceTrait,HostTrait,StreamTrait};
    use cpal::{FromSample,SizedSample};
    use std::sync::{mpsc::{self,Sender,Receiver},Arc,atomic::{AtomicBool,Ordering}};
    use native_dsp::{Cmd,Output};
    #[derive(Default)]pub struct Device{
        stream:Option<cpal::Stream>,tx:Option<Sender<Cmd>>,
        state:AudioStatus,failed:Arc<AtomicBool>,
    }
    fn stream<T>(dev:&cpal::Device,cfg:&cpal::StreamConfig,rx:Receiver<Cmd>,prefs:Prefs,model:u32,exhaust:u32,failed:Arc<AtomicBool>)->Result<cpal::Stream,cpal::BuildStreamError>
    where T:SizedSample+FromSample<f32>{
        let channels=usize::from(cfg.channels);let mut output=Output::new(cfg.sample_rate.0,prefs,model,exhaust);
        dev.build_output_stream(cfg,move |data:&mut[T],_|{for cmd in rx.try_iter(){output.cmd(cmd)}for frame in data.chunks_mut(channels){let sample=T::from_sample(output.sample());
            #[cfg(target_os="android")] let sample=if crate::android::active(){sample}else{T::from_sample(0.)};for channel in frame{*channel=sample;}}},move |err|{eprintln!("Audio device: {err}");failed.store(true,Ordering::Relaxed);},None)
    }
    impl Device{
        pub fn status(&self)->AudioStatus{if self.failed.load(Ordering::Relaxed){AudioStatus::StreamFailed}else{self.state}}
        pub fn unlock(&mut self,prefs:Prefs,model:u32,exhaust:u32){
            if !prefs.enabled||self.status()==AudioStatus::Ready{return}
            // A user interaction can recover from a changed device or failed
            // stream. Never retry continuously from the render/audio update.
            self.stream=None;self.tx=None;self.failed=Arc::new(AtomicBool::new(false));
            let Some(dev)=cpal::default_host().default_output_device()else{self.state=AudioStatus::NoDevice;return};
            let Ok(supported)=dev.default_output_config()else{self.state=AudioStatus::ConfigUnavailable;return};let cfg=supported.config();
            if cfg.channels==0||cfg.sample_rate.0==0{self.state=AudioStatus::ConfigUnavailable;return}
            let (tx,rx)=mpsc::channel();let failed=self.failed.clone();
            let result=match supported.sample_format(){cpal::SampleFormat::F32=>stream::<f32>(&dev,&cfg,rx,prefs,model,exhaust,failed),cpal::SampleFormat::I16=>stream::<i16>(&dev,&cfg,rx,prefs,model,exhaust,failed),cpal::SampleFormat::U16=>stream::<u16>(&dev,&cfg,rx,prefs,model,exhaust,failed),_=>{self.state=AudioStatus::UnsupportedFormat;return}};
            self.state=AudioStatus::StreamFailed;
            if let Ok(s)=result{if s.play().is_ok(){self.stream=Some(s);self.tx=Some(tx);self.state=AudioStatus::Ready;}}
        }
        fn send(&self,c:Cmd){if let Some(tx)=&self.tx{if tx.send(c).is_err(){self.failed.store(true,Ordering::Relaxed);}}}
        pub fn prefs(&self,p:Prefs){self.send(Cmd::Mix(p));}
        pub fn vehicle(&self,model:u32,v:u32){self.send(Cmd::Vehicle(model,v));}
        pub fn update(&self,f:Frame){self.send(Cmd::Update(f));}
        pub fn cue(&self,green:bool){self.send(Cmd::Cue(green));}
    }
}
#[cfg(target_arch="wasm32")]
mod platform{
    use super::*;
    use std::{cell::RefCell,rc::Rc};
    use wasm_bindgen::{JsValue,closure::Closure,JsCast};
    use wasm_bindgen_futures::{spawn_local,JsFuture};
    use js_sys::{Array,Object,Reflect,WebAssembly::Module};
    use web_sys::{AudioContext,AudioContextState,AudioWorkletNode,AudioWorkletNodeOptions,GainNode,OscillatorType};
    fn set(obj:&Object,key:&str,value:impl Into<JsValue>)->Result<(),JsValue>{Reflect::set(obj,&key.into(),&value.into()).map(|_|())}
    fn arr(values:&[f32])->Array{values.iter().map(|&v|JsValue::from_f64(v as f64)).collect()}
    #[derive(Default)]struct State{
        node:Option<AudioWorkletNode>,context:Option<AudioContext>,master:Option<GainNode>,
        busy:bool,registered:bool,context_failed:bool,resume_busy:bool,resume_failed:bool,worklet_failed:bool,
        processor_error:Option<Closure<dyn FnMut(JsValue)>>,
        prefs:Prefs,model:u32,exhaust:u32,frame:Option<Frame>,
    }
    #[derive(Default)]pub struct Device{state:Rc<RefCell<State>>,module:Option<Module>}
    impl Device{
        pub fn module(&mut self,module:Option<Module>){self.module=module;}
        pub fn status(&self)->AudioStatus{
            let s=self.state.borrow();
            let context=s.context.as_ref().map(|c|c.state());
            let closed=context==Some(AudioContextState::Closed);
            browser_status(context.filter(|_|!closed).map(|c|c==AudioContextState::Running),s.context_failed||closed,s.resume_failed,s.worklet_failed,s.busy||s.resume_busy,s.node.is_some())
        }
        pub fn unlock(&mut self,prefs:Prefs,model:u32,exhaust:u32){
            let mut s=self.state.borrow_mut();if !prefs.enabled{return}
            s.prefs=prefs;s.model=model;s.exhaust=exhaust;
            if s.context.as_ref().is_some_and(|c|c.state()==AudioContextState::Closed){
                // Don't replace shared context under an in-flight setup.
                if s.busy||s.resume_busy{return}
                s.context=None;s.master=None;s.node=None;s.registered=false;s.processor_error=None;
            }
            if s.context.is_none(){
                s.context_failed=true;
                let Ok(context)=AudioContext::new()else{return};
                let Ok(master)=context.create_gain()else{let _=context.close();return};
                master.gain().set_value(prefs.master_gain());
                if master.connect_with_audio_node(&context.destination()).is_err(){let _=context.close();return}
                s.master=Some(master);s.context=Some(context);s.context_failed=false;
            }
            let context=s.context.as_ref().unwrap().clone();
            if context.state()!=AudioContextState::Running&&!s.resume_busy{
                s.resume_failed=false;
                match context.resume(){
                    Ok(promise)=>{s.resume_busy=true;let state=self.state.clone();spawn_local(async move{
                        let resumed=JsFuture::from(promise).await.is_ok();
                        let mut s=state.borrow_mut();s.resume_busy=false;s.resume_failed=!resumed;
                    });}
                    Err(_)=>s.resume_failed=true,
                }
            }
            if s.worklet_failed&&!s.busy{
                if let Some(node)=s.node.take(){let _=node.disconnect();node.set_onprocessorerror(None);}
                s.processor_error=None;
            }
            if s.busy||s.node.is_some(){return}
            let Some(module)=self.module.clone()else{s.worklet_failed=true;return};
            s.worklet_failed=false;s.busy=true;let state=self.state.clone();let registered=s.registered;drop(s);
            spawn_local(async move {
                let setup=async{
                    if !registered{
                        let worklet=context.audio_worklet()?;
                        let encoded=web_sys::window().ok_or(JsValue::from_str("Window unavailable"))?.btoa(include_str!("../../web/audio-worklet.js"))?;
                        JsFuture::from(worklet.add_module(&format!("data:text/javascript;base64,{encoded}"))?).await?;
                        state.borrow_mut().registered=true;
                    }
                    let mut s=state.borrow_mut();let options=AudioWorkletNodeOptions::new();options.set_number_of_inputs(0);options.set_number_of_outputs(1);options.set_output_channel_count(&arr(&[1.]).into());
                    let processor=Object::new();set(&processor,"module",module)?;set(&processor,"civic",true)?;set(&processor,"model",s.model)?;set(&processor,"exhaust",s.exhaust)?;set(&processor,"mix",arr(&s.prefs.mix()))?;options.set_processor_options(Some(&processor));
                    let node=AudioWorkletNode::new_with_options(&context,"drag-dsp",&options)?;
                    // A thrown processor constructor may surface asynchronously
                    // even when AudioWorkletNode creation itself succeeds.
                    let weak=Rc::downgrade(&state);
                    let on_error=Closure::<dyn FnMut(JsValue)>::new(move |_|{if let Some(state)=weak.upgrade(){state.borrow_mut().worklet_failed=true;}});
                    node.set_onprocessorerror(Some(on_error.as_ref().unchecked_ref()));
                    if let Err(err)=node.connect_with_audio_node(s.master.as_ref().unwrap()){node.set_onprocessorerror(None);return Err(err)}
                    s.processor_error=Some(on_error);s.node=Some(node);if let Some(f)=s.frame{post_frame(&s,f);}Ok::<(),JsValue>(())
                }.await;
                let mut s=state.borrow_mut();s.busy=false;if setup.is_err(){s.worklet_failed=true;}
            });
        }
        pub fn prefs(&self,p:Prefs){let mut s=self.state.borrow_mut();s.prefs=p;if let (Some(g),Some(c))=(&s.master,&s.context){let _=g.gain().set_target_at_time(p.master_gain(),c.current_time(),0.012);}
            let o=Object::new();let _=set(&o,"mix",arr(&p.mix()));post(&s,&o);}
        pub fn vehicle(&self,model:u32,v:u32){let mut s=self.state.borrow_mut();s.model=model;s.exhaust=v;let o=Object::new();let _=set(&o,"model",model);let _=set(&o,"civicExhaust",v);post(&s,&o);}
        pub fn update(&self,f:Frame){let mut s=self.state.borrow_mut();s.frame=Some(f);post_frame(&s,f);}
        pub fn cue(&self,green:bool){
            let s=self.state.borrow();if !s.prefs.enabled{return}let (Some(c),Some(master))=(&s.context,&s.master)else{return};if c.state()!=AudioContextState::Running{return}
            let Ok(tone)=c.create_oscillator()else{return};let Ok(envelope)=c.create_gain()else{return};let t=c.current_time();let (freq,peak,duration)=if green{(980.,0.30,0.19)}else{(560.,0.23,0.12)};
            tone.set_type(OscillatorType::Triangle);tone.frequency().set_value(freq);let g=envelope.gain();let _=g.set_value_at_time(0.,t);let _=g.linear_ramp_to_value_at_time(peak,t+0.004);let _=g.exponential_ramp_to_value_at_time(0.001,t+duration);
            if tone.connect_with_audio_node(&envelope).is_err()||envelope.connect_with_audio_node(master).is_err(){return}let _=tone.start_with_when(t);let _=tone.stop_with_when(t+duration+0.005);
        }
    }
    fn post(s:&State,o:&Object){if s.worklet_failed{return}if let Some(node)=&s.node{if let Ok(port)=node.port(){let _=port.post_message(o);}}}
    fn post_frame(s:&State,f:Frame){let o=Object::new();if f==Frame::SILENT{let _=set(&o,"silence",true);}else{let _=set(&o,"frame",arr(&[f.rpm,f.load,f.slip,if f.on{1.}else{0.},0.,f.speed,f.induction as f32,f.boost,f.induction_mix]));}post(s,&o);}
}

#[cfg(not(any(target_os="windows",target_os="android",target_arch="wasm32")))]
mod platform{
    use super::*;
    // The alpha targets Windows and WASM. Linux cloud builds run the
    // unchanged DSP tests without claiming a device playback test.
    #[derive(Default)]pub struct Device;
    impl Device{pub fn status(&self)->AudioStatus{AudioStatus::UnsupportedPlatform}pub fn unlock(&mut self,_:Prefs,_:u32,_:u32){}pub fn prefs(&self,_:Prefs){}pub fn vehicle(&self,_:u32,_:u32){}pub fn update(&self,_:Frame){}pub fn cue(&self,_:bool){}}
}

#[derive(Default)]pub(super) struct Sound{pub prefs:Prefs,device:platform::Device,last_vehicle:Option<(u32,u32)>}
impl Sound{
    pub fn load(s:Option<&dyn eframe::Storage>)->Self{Self{prefs:Prefs::load(s),..Self::default()}}
    pub fn status(&self)->AudioStatus{if self.prefs.enabled{self.device.status()}else{AudioStatus::Disabled}}
    #[cfg(target_arch="wasm32")]pub fn module(&mut self,module:Option<js_sys::WebAssembly::Module>){self.device.module(module);}
    pub fn unlock(&mut self,model:u32,exhaust:u32){self.device.unlock(self.prefs,model,exhaust);self.vehicle(model,exhaust);}
    pub fn vehicle(&mut self,model:u32,exhaust:u32){if self.last_vehicle!=Some((model,exhaust)){self.last_vehicle=Some((model,exhaust));self.device.vehicle(model,exhaust);}}
    pub fn prefs_changed(&self){self.device.prefs(self.prefs);}
    pub fn update(&self,f:Frame){self.device.update(f);}
    pub fn cue(&self,green:bool){if self.prefs.enabled{self.device.cue(green);}}
    pub fn silence(&self){self.device.update(Frame::SILENT);}
}

#[cfg(test)]mod status_tests{
    use super::*;
    #[test]fn browser_context_and_worklet_failure_are_distinct(){
        assert_eq!(browser_status(None,false,false,false,false,false),AudioStatus::WaitingForInput);
        assert_eq!(browser_status(None,true,false,false,false,false),AudioStatus::ContextFailed);
        assert_eq!(browser_status(Some(false),false,true,false,false,false),AudioStatus::ContextSuspended);
        assert_eq!(browser_status(Some(false),false,false,true,false,false),AudioStatus::WorkletFailed);
        assert_eq!(browser_status(Some(true),false,false,true,false,false),AudioStatus::CuesOnly);
        assert_eq!(browser_status(Some(true),false,false,false,true,false),AudioStatus::Initializing);
        assert_eq!(browser_status(Some(true),false,false,false,false,true),AudioStatus::Ready);
    }
    #[test]fn explicit_failure_statuses_and_disabled_override(){
        for status in [AudioStatus::NoDevice,AudioStatus::ConfigUnavailable,AudioStatus::UnsupportedFormat,AudioStatus::StreamFailed,AudioStatus::ContextFailed,AudioStatus::ContextSuspended,AudioStatus::WorkletFailed,AudioStatus::CuesOnly,AudioStatus::UnsupportedPlatform]{
            assert!(status.is_failure());assert!(!status.message().is_empty());
        }
        for status in [AudioStatus::Disabled,AudioStatus::WaitingForInput,AudioStatus::Initializing,AudioStatus::Ready]{assert!(!status.is_failure());}
        assert!(AudioStatus::CuesOnly.message().contains("bips"));
        assert!(!AudioStatus::WorkletFailed.message().contains("bips"));
        let sound=Sound{prefs:Prefs{enabled:false,..Prefs::default()},..Sound::default()};
        assert_eq!(sound.status(),AudioStatus::Disabled);
    }
}
