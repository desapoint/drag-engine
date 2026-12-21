//! Dry tire audio adapted from DragLab Unity's TireSoundSynth (dd99b10).
//! The current race does not solve individual tire contact. The adapter
//! distributes audio-only estimated sliding work over two driven tires.
use std::f64::consts::TAU;

const TIRE_MIX: f64 = 0.42; // Keep in-game launch volume near the previous voice.

#[derive(Default)]
struct Resonance {
    b: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Resonance {
    fn tune(&mut self, sr: f64, hz: f64, q: f64) {
        let (sin, cos) = (TAU * hz.min(sr * 0.43) / sr).sin_cos();
        let a = sin / (2. * q);
        self.b = a / (1. + a);
        self.a1 = -2. * cos / (1. + a);
        self.a2 = (1. - a) / (1. + a);
    }

    fn sample(&mut self, x: f64) -> f64 {
        let y = self.b * x + self.z1;
        self.z1 = -self.a1 * y + self.z2;
        self.z2 = -self.b * x - self.a2 * y;
        y
    }
}

#[derive(Default)]
struct ContactVoice {
    rng: u32,
    level: f64,
    squeal: f64,
    floor: f64,
    body: [f64; 2],
    edge: [f64; 2],
    texture: f64,
    lower: Resonance,
    upper: Resonance,
}

struct Envelope {
    attack: f64,
    release: f64,
    floor: f64,
    body: f64,
    edge: f64,
    texture: f64,
}

impl Envelope {
    fn follow(&self, previous: f64, target: f64) -> f64 {
        previous + (target - previous) * if target > previous { self.attack } else { self.release }
    }
}

impl ContactVoice {
    fn sample(&mut self, rates: &Envelope, demand: f64, squeal: f64) -> f64 {
        self.level = rates.follow(self.level, demand);
        self.squeal = rates.follow(self.squeal, squeal);
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let noise = self.rng as f64 / u32::MAX as f64 * 2. - 1.;
        self.floor += (noise - self.floor) * rates.floor;
        self.body[0] += (noise - self.body[0]) * rates.body;
        self.body[1] += (self.body[0] - self.body[1]) * rates.body;
        self.edge[0] += (noise - self.edge[0]) * rates.edge;
        self.edge[1] += (self.edge[0] - self.edge[1]) * rates.edge;
        self.texture += (noise - self.texture) * rates.texture;
        let rubber = (self.body[1] - self.floor) * 0.12;
        let squeal = (5.5 * self.lower.sample(self.edge[1])
            + 1.9 * self.upper.sample(self.edge[1])) * self.squeal;
        (rubber + squeal) * (1. + self.texture * 0.8) * 0.24 * self.level
    }
}

pub(super) struct TireVoice {
    wheels: [ContactVoice; 2],
    sr: f64,
    env: Envelope,
    demand: f64,
    squeal: f64,
}

fn gate(x: f64, lo: f64, hi: f64) -> f64 {
    ((x - lo) / (hi - lo)).clamp(0., 1.)
}

impl TireVoice {
    pub(super) fn new(sr: f32) -> Self {
        let sr = sr as f64;
        let pole = |hz: f64| 1. - (-TAU * hz / sr).exp();
        let mut voice = Self {
            wheels: [ContactVoice { rng: 0x28a7c5, ..ContactVoice::default() },
                     ContactVoice { rng: 0x37ac51, ..ContactVoice::default() }],
            sr,
            env: Envelope {
                attack: 1. - (-1. / (sr * 0.035)).exp(),
                release: 1. - (-1. / (sr * 0.16)).exp(),
                floor: pole(65.), body: pole(500.), edge: pole(3400.), texture: pole(22.),
            },
            demand: 0.,
            squeal: 0.,
        };
        voice.update(0., 0.);
        voice
    }

    pub(super) fn update(&mut self, slip: f32, road_mps: f32) {
        let slip = slip as f64;
        let road = road_mps as f64;
        // Same fixture mapping used to compare with the Unity C# renderer.
        let relative = 44. * (slip * 1.9).clamp(0., 1.);
        let work_per_tire = (slip * 145_000.).min(160_000.) * 0.5;
        let ratio = relative / (road + relative).max(4.);
        let force = if relative > 0. { work_per_tire / relative } else { 0. };
        self.demand = if force < 40. { 0. } else {
            gate(ratio, 0.045, 0.145) * gate(relative, 0.3, 1.5)
                * (work_per_tire / 24_000.).sqrt().min(1.)
        };
        self.squeal = ((self.demand - 0.06) / 0.5).clamp(0., 1.);
        // Dry street tire reference: profile grip, width, radius and load
        // multipliers are neutral until the game has per-corner telemetry.
        let center = 1150. + (road / 22.).clamp(0., 1.) * 420. + (relative * 6.).min(170.);
        for wheel in &mut self.wheels {
            wheel.lower.tune(self.sr, center, 9.);
            wheel.upper.tune(self.sr, center * 1.8, 4.5);
        }
    }

    pub(super) fn sample(&mut self) -> f32 {
        let left = self.wheels[0].sample(&self.env, self.demand, self.squeal);
        let right = self.wheels[1].sample(&self.env, self.demand, self.squeal);
        // The Unity voice's left/right pan sums back to these contacts in mono.
        let sum = left + right;
        (TIRE_MIX * sum / (1. + sum.abs())) as f32
    }
}
