//! Host-independent mono PCM renderer. Routes combustion/port pulses through
//! physical outlet paths. Lengths and losses are illustrative, not OEM data.

use std::f32::consts::TAU;

#[path = "audio_tire.rs"]
mod audio_tire;
use audio_tire::TireVoice;

const MAX_RATE: u32 = 192_000;
const RING: usize = 8192; // Covers the longest permitted reflected path at 192 kHz.
/// Physical cylinder layout used for pulse cadence and exhaust routing.
/// Existing legacy audio presets remain byte-for-byte independent of this.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineLayout { InlineFour, BoxerFour, EvenFireV6, CrossPlaneV8, InlineSix }
impl EngineLayout {
    pub const fn cylinders(self)->usize{match self{Self::InlineFour|Self::BoxerFour=>4,Self::EvenFireV6|Self::InlineSix=>6,Self::CrossPlaneV8=>8}}
    pub const fn pulses_per_rev(self)->f32{self.cylinders() as f32/2.}
    pub const fn banks(self)->usize{match self{Self::InlineFour|Self::InlineSix=>1,_=>2}}
}
/// Explicit cylinder order and routing must be supplied for each new engine.
/// Numbering follows the physical cylinders, not the event's sequence.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct EngineAcoustics {
    pub layout:EngineLayout,pub liters:f32,pub order:&'static [usize],pub banks:[usize;8],
    pub primary_m:[f32;8],pub collector_m:[f32;2],pub exhaust_m:f32,pub turbocharged:bool,
}
impl EngineAcoustics {
    pub fn valid(self)->bool{
        let n=self.layout.cylinders();
        self.order.len()==n&&self.liters.is_finite()&&(0.5..=10.).contains(&self.liters)&&
        self.order.iter().enumerate().all(|(i,&id)|id<n&&!self.order[..i].contains(&id))&&
        self.banks[..n].iter().all(|&b|b<self.layout.banks())&&
        (0..self.layout.banks()).all(|b|self.banks[..n].iter().filter(|&&x|x==b).count()==n/self.layout.banks())&&
        self.primary_m[..n].iter().chain(&self.collector_m[..self.layout.banks()]).all(|x|x.is_finite()&&(0.15..=2.5).contains(x))&&
        self.exhaust_m.is_finite()&&(0.2..=2.5).contains(&self.exhaust_m)
    }
}
const GEOMETRIES: [Geometry; 5] = [
    Geometry { order: &[0, 2, 3, 1], banks: [0; 8], runner: [0.46,0.57,0.52,0.50,0.5,0.5,0.5,0.5],
        collector: [0.36,0.36], per_rev: 2., turbo: true, liters: 2.0, port_angle: 0., front: 0.64 },
    Geometry { order: &[0, 4, 3, 7, 5, 2, 6, 1], banks: [0,0,0,0,1,1,1,1],
        runner: [0.62,0.79,0.66,0.78,0.51,0.73,0.60,0.84], collector: [0.43,0.61],
        per_rev: 4., turbo: false, liters: 5.0, port_angle: 0., front: 0.79 },
    Geometry { order: &[0, 1], banks: [0; 8], runner: [0.45,0.70,0.5,0.5,0.5,0.5,0.5,0.5],
        collector: [0.50,0.50], per_rev: 2., turbo: false, liters: 1.3, port_angle: 195., front: 0.53 },
    Geometry { order: &[0], banks: [0; 8], runner: [0.55; 8], collector: [0.54,0.54],
        per_rev: 1., turbo: false, liters: 0.25, port_angle: 90., front: 0.67 },
    // Naturally aspirated inline four for the EK fixture; dimensions are placeholders.
    Geometry { order: &[0, 2, 3, 1], banks: [0; 8], runner: [0.44,0.42,0.47,0.45,0.5,0.5,0.5,0.5],
        collector: [0.34,0.34], per_rev: 2., turbo: false, liters: 1.6, port_angle: 0., front: 0.65 },
];

/// Game-scale downstream acoustic parameters, not a manufacturer's geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Exhaust {
    pub length_m: f32,
    pub reflection: f32,
    pub attenuation_hz: f32,
    pub transmission: f32,
}

#[derive(Clone, Copy)]
struct Geometry {
    order: &'static [usize],
    banks: [usize; 8],
    runner: [f32; 8],
    collector: [f32; 2],
    per_rev: f32,
    turbo: bool,
    liters: f32,
    port_angle: f32,
    front: f32,
}

fn sane(v: f32, min: f32, max: f32) -> f32 {
    if v.is_finite() { v.clamp(min, max) } else { min }
}

// At the game-scale approximation of a 380–800 K exhaust, the speed of
// sound varies enough for temperature/load to affect arrivals, not firing.
fn wave_speed(load: f32) -> f32 { (1.34 * 287.0 * (380.0 + 420.0 * load)).sqrt() }

pub struct Audio {
    sr: f32,
    geom: Geometry,
    explicit_pressure:bool,
    exhaust: Option<Exhaust>,
    rpm: f32,
    load: f32,
    on: bool,
    rev_phase: f64,
    slot: usize,
    ring: [Vec<f32>; 2],
    head: usize,
    pressure: [f32; 2],
    low: [f32; 2],
    dc: f32,
    smooth: f32,
    boost: f32,
    induction: u32,
    induction_mix:f32,
    pressure_demand: f32,
    boost_phase: f32,
    air_lp: f32,
    starter: f32,
    starter_phase: f32,
    tone: f32,
    cue_level: f32,
    cue_phase: f32,
    shift: f32,
    tire: TireVoice,
    rng: u32,
    engine_mix: f32,
    aux_mix: f32,
    #[cfg(test)]
    firing_count: usize,
}

impl Audio {
    pub fn new(sample_rate: u32, kind: u32) -> Self {
        let geom = GEOMETRIES.get(kind as usize).copied().unwrap_or(GEOMETRIES[0]);
        Self::with_geometry(sample_rate,geom,false)
    }
    fn with_geometry(sample_rate:u32,geom:Geometry,explicit_pressure:bool)->Self{
        let sr = sample_rate.clamp(8_000, MAX_RATE) as f32;
        Self {
            sr, geom, explicit_pressure,exhaust: None, rpm: 0., load: 0., on: false, rev_phase: -(geom.port_angle as f64 * geom.per_rev as f64 / 360.), slot: 0,
            ring: [vec![0.; RING], vec![0.; RING]], head: 0, pressure: [0.; 2], low: [0.; 2],
            dc: 0., smooth: 1. - (-1. / (sr * 0.028)).exp(),
            boost: 0., induction:0,induction_mix:1.,pressure_demand:0., boost_phase: 0., air_lp: 0., starter: 0., starter_phase: 0.,
            tone: 0., cue_level: 0., cue_phase: 0., shift: 0., tire: TireVoice::new(sr), rng: 0x91ca5a31,
            engine_mix: 0.84, aux_mix: 0.64,
            #[cfg(test)]
            firing_count: 0,
        }
    }

    /// Dedicated constructor for real model sound, shared by native and WASM.
    /// Historic fiction/legacy IDs use the identical existing Civic voice.
    pub fn for_model(sample_rate:u32,model:u32,variant:u32)->Self{
        let profile=u16::try_from(model).ok().and_then(crate::vehicle_platform::ModelId::from_id).and_then(|m|m.engine_acoustics());
        if let Some(p)=profile.and_then(|p|Self::for_engine(sample_rate,p,variant)){
            return p
        }
        let mut a=Self::new(sample_rate,4);
        a.set_exhaust(if variant==1{crate::civic::FREER_FLOW}else{crate::civic::FACTORY_STYLE});
        a
    }
    /// Manufacturer layout/order are explicit; primary/collector/line dimensions
    /// can be estimated until validated acoustic measurements are available.
    /// No synthetic pitch scaling is performed: RPM and firing cadence drive it.
    pub fn for_engine(sample_rate:u32,p:EngineAcoustics,variant:u32)->Option<Self>{
        if !p.valid(){return None}
        let geom=Geometry{order:p.order,banks:p.banks,runner:p.primary_m,collector:p.collector_m,
            per_rev:p.layout.pulses_per_rev(),turbo:p.turbocharged,liters:p.liters,port_angle:0.,front:0.65};
        let mut a=Self::with_geometry(sample_rate,geom,true);
        let reference=if variant==1{crate::civic::FREER_FLOW}else{crate::civic::FACTORY_STYLE};
        a.set_exhaust(Exhaust{length_m:p.exhaust_m,
            attenuation_hz:if p.turbocharged{reference.attenuation_hz*0.83}else{reference.attenuation_hz},
            ..reference});
        Some(a)
    }

    /// The simulation supplies mechanical input at its own fixed tick rate.
    /// Slip is normalized, not a relative speed. Discrete events should be sent once, not repeated on subsequent ticks.
    pub fn set_induction(&mut self,kind:u32,pressure_psi:f32){self.induction=kind.min(2);self.pressure_demand=if pressure_psi.is_finite(){(pressure_psi/14.7).clamp(0.,if self.explicit_pressure{30./14.7}else{1.3})}else{0.};}
    pub fn set_induction_mix(&mut self,gain:f32){self.induction_mix=if gain.is_finite(){gain.clamp(1.,2.)}else{1.};}
    pub fn update(&mut self, rpm: f32, load: f32, slip: f32, engine_on: bool, event: u32) {
        self.update_with_speed(rpm, load, slip, engine_on, event, 0.);
    }

    /// Update the tire acoustics with road speed without changing the race.
    pub fn update_with_speed(&mut self, rpm: f32, load: f32, slip: f32, engine_on: bool, event: u32, road_mps: f32) {
        self.rpm = sane(rpm, 0., 18_000.);
        self.load = sane(load, 0., 1.);
        self.tire.update(sane(slip, 0., 1.), sane(road_mps, 0., 180.));
        self.on = engine_on;
        match event {
            1 => { self.starter = 1.; self.shift = 0.20; }
            2 => { self.tone = 910.; self.cue_level = 0.24; self.cue_phase = 0.; }
            3 => { self.shift = 0.22; }
            4 => { self.shift = 0.32; }
            5 => { self.tone = 1230.; self.cue_level = 0.15; self.cue_phase = 0.; }
            6 => { self.tone = 248.; self.cue_level = 0.25; self.cue_phase = 0.; }
            _ => {}
        }
    }

    pub fn set_mix(&mut self, engine: f32, aux: f32) {
        self.engine_mix = sane(engine, 0., 1.);
        self.aux_mix = sane(aux, 0., 1.);
    }

    /// Assign a primary length in metres by one-based physical cylinder ID
    /// or rotor number, never by the position within the firing order.
    pub fn set_runner(&mut self, id: u32, len: f32) -> bool {
        if id == 0 || id as usize > self.geom.order.len() || !len.is_finite() || !(0.15..=2.5).contains(&len) {
            return false;
        }
        self.geom.runner[id as usize - 1] = len;
        true
    }

    /// Install an exhaust before rendering. These parts change the acoustic
    /// path only; combustion cadence and vehicle physics remain independent.
    pub fn set_exhaust(&mut self, part: Exhaust) -> bool {
        if !(0.2..=2.5).contains(&part.length_m)
            || !(-0.65..=0.65).contains(&part.reflection)
            || !(200.0..=6500.0).contains(&part.attenuation_hz)
            || !(0.0..=1.0).contains(&part.transmission)
        {
            return false;
        }
        self.exhaust = Some(part);
        true
    }

    fn inject(&mut self, bank: usize, delay: f32, value: f32) {
        let n = delay as usize;
        let frac = delay - n as f32;
        let i = (self.head + n) & (RING - 1);
        self.ring[bank][i] += value * (1. - frac);
        self.ring[bank][(i + 1) & (RING - 1)] += value * frac;
    }

    fn release(&mut self, residual: f32) {
        let id = self.geom.order[self.slot];
        self.slot = (self.slot + 1) % self.geom.order.len();
        #[cfg(test)]
        { self.firing_count += 1; }
        let bank = self.geom.banks[id];
        let length = self.geom.runner[id] + self.geom.collector[bank];
        let air = wave_speed(self.load);
        // The port phase offsets the event; the delay line only represents gas transit.
        let delay = ((length / air) * self.sr - residual).clamp(0., RING as f32 - 770.);
        let opening = if self.geom.port_angle > 0. { 17. } else { 10. };
        let rise = (opening / (6. * self.rpm.max(150.))).clamp(0.00015, 0.0038);
        let size = (self.geom.liters / self.geom.order.len() as f32).sqrt();
        let p = (0.19 + 0.70 * self.load) * size / (1. + 0.30 * length);
        let front = self.geom.front + 0.08 * self.load;
        if let Some(part) = self.exhaust {
            let transit = part.length_m / air * self.sr;
            let direct = delay + transit;
            let reflected = direct + 2. * transit;
            let p = p * part.transmission;
            for (t, gain) in [(direct, 1.), (reflected, part.reflection)] {
                self.inject(bank, t, p * gain * front);
                self.inject(bank, t + rise * self.sr, p * gain * (1. - front));
            }
        } else {
            self.inject(bank, delay, p * front);
            self.inject(bank, delay + rise * self.sr, p * (1. - front));
        }
    }

    pub fn sample(&mut self) -> f32 {
        if self.on && self.rpm > 0. {
            let inc = self.rpm as f64 * self.geom.per_rev as f64 / (60.0 * self.sr as f64);
            self.rev_phase += inc;
            if self.rev_phase >= 1.0 {
                self.rev_phase -= 1.0;
                self.release((self.rev_phase / inc) as f32);
            }
        }

        let dt = 1. / self.sr;
        let mut motor = 0.;
        for bank in 0..2 {
            let incoming = self.ring[bank][self.head];
            self.ring[bank][self.head] = 0.;
            let damping = self.exhaust.map_or(
                if self.geom.turbo { 1200. } else { 1800. },
                |p| p.attenuation_hz,
            );
            self.pressure[bank] += incoming - self.pressure[bank] * (TAU * 105. * dt);
            self.low[bank] += (self.pressure[bank] - self.low[bank]) * (TAU * damping * dt).min(0.85);
            let w = if bank == 0 { 1. } else { 0.82 };
            motor += w * if self.exhaust.is_some() { self.low[bank] }
                else { 0.7 * self.low[bank] + 0.3 * self.pressure[bank] };
        }
        self.head = (self.head + 1) & (RING - 1);
        self.dc += (motor - self.dc) * (TAU * 19. * dt);
        motor -= self.dc;
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let noise = self.rng as f32 * (2. / u32::MAX as f32) - 1.;
        self.air_lp += 0.13 * (noise - self.air_lp);
        let demand = if self.on&&self.induction!=0 {self.pressure_demand} else if self.on && self.geom.turbo && !self.explicit_pressure {
            self.load * ((self.rpm - 900.) / 4500.).clamp(0., 1.)
        } else { 0. };
        self.boost += self.smooth * (demand - self.boost);
        self.boost_phase = (self.boost_phase + dt * if self.induction==2{self.rpm*0.11+80.}else{410.+self.boost*1950.}) % 1.;
        let turbo = if self.induction==2 {
            // Positive-displacement blower: speed-related rotor orders, amplitude
            // follows measured boost, while the existing native/wasm DSP stays shared.
            self.boost*(0.022*(self.boost_phase*TAU).sin()+0.009*(self.boost_phase*TAU*2.).sin())
        }else{self.boost * self.boost * (0.019 * (self.boost_phase * TAU).sin() + 0.049 * self.air_lp)*if self.induction==1{self.induction_mix}else{1.}};

        let starter_speed = if self.rpm > 0. { 95. + self.rpm.min(600.) * 0.28 } else { 120. };
        self.starter_phase = (self.starter_phase + dt * starter_speed) % 1.;
        self.starter = (self.starter - dt / 0.35).max(0.);
        let starter = self.starter * (0.09 * (self.starter_phase * TAU).sin() + 0.031 * self.air_lp);
        self.shift = (self.shift - 4.8 * dt).max(0.);
        let click = self.shift * self.shift * 0.45 * (noise - self.air_lp);
        self.cue_level = (self.cue_level - dt).max(0.);
        self.cue_phase = (self.cue_phase + dt * self.tone) % 1.;
        let cue = self.cue_level * (self.cue_phase * TAU).sin();
        let tire = self.tire.sample();
        let out = (motor * 0.90 + turbo) * self.engine_mix + (starter + click + cue + tire) * self.aux_mix;
        out / (1. + out.abs())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn model_audio_preserves_legacy_and_uses_explicit_mechanical_inputs(){
        use crate::vehicle_platform::ModelId;
        let render=|a:&mut Audio|{a.set_mix(0.84,0.83);a.update(3000.,0.8,0.,true,0);(0..24000).map(|_|a.sample()).collect::<Vec<_>>()};
        for variant in 0..=1{
            let mut old=Audio::new(24000,4);old.set_exhaust(if variant==1{crate::civic::FREER_FLOW}else{crate::civic::FACTORY_STYLE});
            let reference=render(&mut old);
            for id in 1..=7{assert_eq!(reference,render(&mut Audio::for_model(24000,id,variant)));}
        }
        for id in ModelId::ALL.into_iter().skip(7){
            let p=id.engine_acoustics().unwrap();assert!(p.valid());
            assert_eq!(p.liters,id.identity().unwrap().displacement_cc as f32/1000.);
            let mut a=Audio::for_model(24000,id as u32,0);assert_eq!(a.geom.per_rev,p.layout.pulses_per_rev());
            let expected=(p.layout.pulses_per_rev()*50.) as usize;let _=render(&mut a);assert!((expected-1..=expected+1).contains(&a.firing_count));
            assert_eq!(a.boost,0.); // even stock turbo receives no fake demand
            a.set_induction(1,25.);assert!((a.pressure_demand-25./14.7).abs()<1e-6);
        }
        let mut mazda=Audio::for_model(24000,ModelId::Mazda3Gx as u32,0);
        let mut civic=Audio::for_model(24000,ModelId::CivicLxB as u32,0);
        assert_ne!(render(&mut mazda),render(&mut civic));
        assert_eq!(mazda.firing_count,civic.firing_count);
    }
    #[test]
    fn explicit_layout_pulses_and_banks_are_validated(){
        let make=|layout,liters,order,banks|EngineAcoustics{layout,liters,order,banks,primary_m:[0.55;8],collector_m:[0.40,0.55],exhaust_m:1.6,turbocharged:false};
        let boxer=make(EngineLayout::BoxerFour,2.0,&[0,2,1,3],[0,1,0,1,0,0,0,0]);
        let v6=make(EngineLayout::EvenFireV6,3.5,&[0,3,1,4,2,5],[0,0,0,1,1,1,0,0]);
        let v8=make(EngineLayout::CrossPlaneV8,5.0,&[0,4,3,7,5,2,6,1],[0,0,0,0,1,1,1,1]);
        for (profile,expected) in [(boxer,100),(v6,150),(v8,200)]{
            let mut a=Audio::for_engine(24000,profile,0).unwrap();
            a.update(3000.,0.8,0.,true,0);
            let sound=(0..24000).map(|_|a.sample()).collect::<Vec<_>>();
            assert!(sound.iter().all(|s|s.is_finite()&&s.abs()<1.));
            assert!((expected-1..=expected+1).contains(&a.firing_count));assert!(a.pressure[0].abs()+a.pressure[1].abs()>0.);
        }
        let mut malformed=v6;malformed.order=&[0,0,1,2,3,4];assert!(Audio::for_engine(24000,malformed,0).is_none());
        let mut malformed=boxer;malformed.banks=[0;8];assert!(Audio::for_engine(24000,malformed,0).is_none());
    }
    #[test]
    fn pressure_driven_induction_changes_audio_without_replacing_engine(){
        let render=|kind,pressure|{
            let mut a=Audio::new(48_000,4);a.set_induction(kind,pressure);
            a.update(4000.,0.85,0.,true,0);
            (0..16000).map(|_|a.sample()).collect::<Vec<_>>()
        };
        let na=render(0,0.);let turbo=render(1,7.);let blower=render(2,5.);
        assert_eq!(na,render(1,0.));assert_eq!(na,render(2,0.));
        assert!(turbo.iter().chain(&blower).all(|s|s.is_finite()));
        assert!(na.iter().zip(&turbo).any(|(a,b)|(a-b).abs()>0.0001));
        assert!(turbo.iter().zip(&blower).any(|(a,b)|(a-b).abs()>0.0001));
        assert_eq!(turbo,render(1,7.));
    }
    fn sample(kind: u32, rpm: f32, length: Option<f32>) -> (Vec<f32>, usize) {
        let mut a = Audio::new(24_000, kind);
        if let Some(l) = length { assert!(a.set_runner(1, l)); }
        a.update(rpm, 0.6, 0., true, 0);
        let sound = (0..48_000).map(|_| a.sample()).collect();
        (sound, a.firing_count)
    }
    fn magnitude(s: &[f32], hz: f32) -> f32 {
        let (r, i) = s.iter().enumerate().fold((0.,0.), |(r,i),(ix,s)| {
            let theta = TAU * hz * ix as f32 / 24_000.;
            (r + s * theta.cos(), i + s * theta.sin())
        });
        (r*r+i*i).sqrt()
    }
    #[test]
    fn equal_firing_rate_is_not_equal_sound() {
        let (i4, i_n) = sample(0, 3000., None);
        let (v8, v_n) = sample(1, 1500., None);
        assert_eq!(i_n, v_n);
        assert!((199..=201).contains(&i_n));
        let x = &i4[24_000..]; let y = &v8[24_000..];
        assert!(magnitude(x, 100.) > 1. && magnitude(y, 100.) > 1.);
        assert!((magnitude(x, 37.5) / magnitude(x, 100.) - magnitude(y, 37.5) / magnitude(y, 100.)).abs() > 0.05);
    }
    #[test]
    fn geometry_alters_waveform_but_not_timing_and_is_repeatable() {
        for (kind, rpm) in [(0,3000.), (1,1500.), (2,3000.), (3,6000.)] {
            let (x,n) = sample(kind,rpm,None);
            let (y,m) = sample(kind,rpm,Some(1.3));
            assert_eq!(n,m);
            assert_ne!(x,y);
            assert_eq!((y,m),sample(kind,rpm,Some(1.3)));
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 1.));
        }
    }
    #[test]
    fn dry_tire_squeals_only_on_slip_and_releases_cleanly() {
        for sr in [8000, 44100, 48000, 192000] {
            let mut a = Audio::new(sr, 4);
            a.set_mix(0., 1.);
            a.update(6000., 1., 0., true, 0);
            assert!((0..256).all(|_| a.sample() == 0.));
            a.update(6000., 1., 0.16, true, 0);
            let segment: Vec<_> = (0..sr / 5).map(|_| a.sample()).collect();
            assert!(segment.iter().all(|v| v.is_finite() && v.abs() < 0.4));
            let energy: f32 = segment.iter().map(|v| v * v).sum();
            let deltas: f32 = segment.windows(2).map(|p| (p[1] - p[0]).powi(2)).sum();
            assert!(energy / segment.len() as f32 > 0.0001);
            if sr >= 44100 {
                // Broad high-pass noise has far more sample-to-sample energy.
                assert!(deltas < 0.14 * energy);
            }
            a.update(6000., 0., 0., true, 0);
            let peak = (0..sr / 500).map(|_| a.sample().abs()).fold(0., f32::max);
            assert!(peak > 0.002, "release must not click off");
            for _ in 0..sr / 8 { a.sample(); }
            assert!((0..sr / 50).any(|_| a.sample().abs() > 0.0005), "Unity-style release still audible at 125 ms");
            for _ in 0..sr { a.sample(); }
            assert!((0..sr / 20).all(|_| a.sample().abs() < 0.0001));
            a.set_mix(0., 0.);
            a.update(6000., 1., 0.16, true, 0);
            assert!((0..512).all(|_| a.sample() == 0.));
        }
    }

    #[test]
    fn road_speed_changes_tire_timbre_at_fixed_slip() {
        let mut a = Audio::new(48_000, 4);
        let mut b = Audio::new(48_000, 4);
        for p in [&mut a, &mut b] { p.set_mix(0., 1.); }
        a.update_with_speed(6000., 1., 0.16, true, 0, 0.);
        b.update_with_speed(6000., 1., 0.16, true, 0, 8.);
        assert!((0..24_000).filter(|_| (a.sample() - b.sample()).abs() > 0.005).count() > 1_000);
    }

    #[test]
    fn wheelspin_does_not_alter_the_engine_voice() {
        let mut grip = Audio::new(48_000, 0);
        let mut spin = Audio::new(48_000, 0);
        for a in [&mut grip, &mut spin] { a.set_mix(0.84, 0.); }
        grip.update(6200., 0.8, 0., true, 0);
        spin.update(6200., 0.8, 0.2, true, 0);
        assert!((0..24_000).all(|_| grip.sample() == spin.sample()));
    }
    #[test]
    fn idle_stationary_is_silent_until_simulation_commands_a_source() {
        let mut a = Audio::new(48_000, 0);
        a.update(f32::NAN, f32::INFINITY, f32::NAN, false, 0);
        assert!((0..4800).all(|_| a.sample() == 0.));
        a.update(150., 0., 0., false, 1);
        assert!((0..4800).map(|_| a.sample()).any(|x| x.abs() > 0.01));
        a.set_mix(0.,0.);
        assert!((0..4800).all(|_| a.sample() == 0.));
    }
}
