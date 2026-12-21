//! Dry street-tire voice adapted from DragLab Engine Sound Lab v9.30.
//! The race core supplies a normalized traction-loss proxy, not measured tread
//! speed or patch power. These mappings affect sound only.
use std::f32::consts::TAU;

#[derive(Default)]
struct Band {
    b: f32,
    c: f32,
    d: f32,
    x: [f32; 2],
    y: [f32; 2],
}

impl Band {
    fn tune(&mut self, sr: f32, hz: f32, q: f32) {
        let (sin, cos) = (TAU * hz.min(sr * 0.43) / sr).sin_cos();
        let a = sin / (2. * q);
        self.b = a / (1. + a);
        self.c = 2. * cos / (1. + a);
        self.d = (a - 1.) / (1. + a);
    }

    fn tick(&mut self, x: f32) -> f32 {
        let y = self.b * (x - self.x[1]) + self.c * self.y[0] + self.d * self.y[1];
        self.x = [x, self.x[0]];
        self.y = [y, self.y[0]];
        y
    }
}

pub(super) struct TireVoice {
    bands: [Band; 4],
    env: f32,
    drift: f32,
    phase: f64,
    rng: u32,
    sr: f32,
    attack: f32,
    release: f32,
    drift_rate: f32,
    tune_samples: u32,
    until_tune: u32,
    speed: f32,
    target: f32,
    chirp: f32,
}

fn gate(x: f32, lo: f32, hi: f32) -> f32 {
    ((x - lo) / (hi - lo)).clamp(0., 1.)
}

impl TireVoice {
    pub(super) fn new(sr: f32) -> Self {
        let mut bands: [Band; 4] = Default::default();
        bands[2].tune(sr, 535., 1.1);
        bands[3].tune(sr, 2300., 0.85);
        Self {
            bands, env: 0., drift: 0., phase: 0., rng: 0x7d6349a5, sr,
            attack: 1. - 0.9986_f32.powf(48_000. / sr),
            release: 1. - 0.99885_f32.powf(48_000. / sr),
            drift_rate: 1. - (-1. / (sr * 0.009)).exp(),
            tune_samples: (128. * sr / 48_000.).round() as u32,
            until_tune: 0, speed: 0., target: 0., chirp: 0.,
        }
    }

    pub(super) fn update(&mut self, slip: f32) {
        // Scale the game's ordinary strong launch to an illustrative dry
        // street tire; higher-slip builds retain room to shift the pitch.
        let speed = 44. * (slip * 1.9).clamp(0., 1.);
        let work = (slip * 145_000.).clamp(0., 160_000.);
        self.target = gate(work, 400., 16_000.) * gate(speed, 0.45, 3.5);
        if self.target > 0. {
            self.speed = speed;
            self.chirp = gate(work, 850., 14_100.);
        }
    }

    pub(super) fn sample(&mut self) -> f32 {
        if self.target == 0. && self.env == 0. { return 0.; }
        let rate = if self.target > self.env { self.attack } else { self.release };
        self.env += (self.target - self.env) * rate;
        if self.target == 0. && self.env < 0.00001 {
            self.env = 0.;
            self.until_tune = 0;
            for band in &mut self.bands { band.x = [0.; 2]; band.y = [0.; 2]; }
            return 0.;
        }
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let noise = self.rng as f32 * (2. / u32::MAX as f32) - 1.;
        self.drift += self.drift_rate * (noise - self.drift);
        // Period of all three phases (21 Hz + slip modulation, with
        // 2.17x and 6.3x partials) is 100 cycles.
        self.phase = (self.phase + ((21. + self.speed.min(34.) * 1.23) / self.sr) as f64) % 100.;
        let p = self.phase as f32 * TAU;
        let stick = 0.71 + 0.24 * (p + self.drift * 6.).sin() + 0.05 * (p * 2.17).sin();
        if self.until_tune == 0 {
            let center = 930. + 23. * self.speed + self.drift * 224.;
            self.bands[0].tune(self.sr, center, 11.5);
            self.bands[1].tune(self.sr, center * 1.46, 10.7);
            self.until_tune = self.tune_samples;
        }
        self.until_tune -= 1;
        let excitation = noise * (0.16 + 0.84 * stick) + 0.09 * (p * 6.3).sin() * stick;
        self.env * (self.chirp * (0.52 * self.bands[0].tick(excitation)
            + 0.23 * self.bands[1].tick(excitation))
            + 0.15 * self.bands[2].tick(noise) * (1. - 0.62 * self.chirp)
            + 0.012 * self.bands[3].tick(noise))
    }
}
