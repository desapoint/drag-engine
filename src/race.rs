//! Fixed-step, deterministic arcade quarter-mile simulation.
//! SI inputs and outputs, other than indicated RPM and tick count.
pub const TICK_HZ: u32 = 120;
pub const QUARTER_MILE: f32 = 402.336;
const DT: f32 = 1.0 / TICK_HZ as f32;
const CAPS: [f32; 7] = [0., 15., 24., 35., 47., 62., 79.];
const PULL: [f32; 7] = [0., 10.5, 9.9, 9.3, 8.4, 7.1, 5.9];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub redline: f32,
    pub drive: f32,
    pub grip: f32,
    pub spread: f32,
    pub shift_lag: f32,
    pub power: f32,
    pub launch: f32,
    pub shift_window: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { None, Stage, Launch, Shift }

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Ready = 0, Staged = 1, Racing = 2, Finished = 3 }

/// Foul: 0 none, 1 red light, 2 missed launch, 3 pass timed out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResultSlip {
    pub won: bool,
    pub et: f32,
    pub rival_et: f32,
    pub reaction: f32,
    pub trap: f32,
    pub clean_shifts: u32,
    pub foul: u32,
}

/// Event: 0 none, 1 starter, 2 green, 3 launch, 4 shift,
/// 5 finish, 6 foul. Shift grade: -1 early, 0 clean, 1 late.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub tick: u32,
    pub phase: Phase,
    pub green: bool,
    pub rpm: f32,
    pub load: f32,
    pub speed: f32,
    pub distance: f32,
    pub rival_distance: f32,
    pub shift_low: f32,
    pub shift_high: f32,
    pub elapsed: f32,
    pub reaction: f32,
    pub slip: f32,
    pub gear: u32,
    pub result: Option<ResultSlip>,
    pub engine_on: bool,
    pub event: u32,
    pub shift_grade: i32,
}

fn finite(v: f32, fallback: f32, min: f32, max: f32) -> f32 {
    if v.is_finite() { v.clamp(min, max) } else { fallback }
}

/// Its state depends only on construction parameters and one action per tick.
pub struct Race {
    car: CarSpec,
    rival_et: f32,
    rival_reaction: f32,
    grip: f32,
    tick: u32,
    phase: Phase,
    stage_tick: u32,
    green_after: u32,
    launch_tick: u32,
    rollout: f32,
    throttle: f32,
    reaction: f32,
    launch: f32,
    gear: usize,
    speed: f32,
    distance: f32,
    cut: u32,
    penalty: u32,
    clean_shifts: u32,
    slip: f32,
    event: u32,
    shift_grade: i32,
    result: Option<ResultSlip>,
}

impl Race {
    pub fn new(seed: u32, mut car: CarSpec, rival_et: f32, grip: f32) -> Self {
        car.redline = finite(car.redline, 6500., 1200., 15_000.);
        car.drive = finite(car.drive, 0.67, 0.2, 3.);
        car.grip = finite(car.grip, 0., -0.35, 0.75);
        car.spread = finite(car.spread, 0.85, 0.5, 1.8);
        car.shift_lag = finite(car.shift_lag, 0.03, -0.12, 0.5);
        car.power = finite(car.power, 0., -0.4, 1.8);
        car.launch = finite(car.launch, 0., 0., 0.85);
        car.shift_window = finite(car.shift_window, 0., 0., car.redline * 0.25);
        let mut rng = seed ^ 0x9e37_79b9;
        if rng == 0 { rng = 1; }
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        Self { car, rival_et: finite(rival_et, 15., 4., 60.), rival_reaction: 0.13,
            grip: finite(grip, 1., 0.4, 1.4), tick: 0, phase: Phase::Ready,
            stage_tick: 0, green_after: 340 + rng % 63, launch_tick: 0, rollout: 0., throttle: 1.,
            reaction: -1., launch: 0., gear: 0, speed: 0., distance: 0.,
            cut: 0, penalty: 0, clean_shifts: 0, slip: 0., event: 0,
            shift_grade: 0, result: None }
    }

    pub fn set_rival_reaction(&mut self, seconds: f32) { self.rival_reaction=finite(seconds,0.13,0.01,1.); }

    /// Amber count for the start tree, derived from the simulation clock.
    pub fn start_ambers(&self) -> u32 {
        if self.phase != Phase::Staged {return 0;}
        match self.green_after.saturating_sub(self.staged_ticks()) {
            121..=180=>1,61..=120=>2,1..=60=>3,_=>0,
        }
    }

    fn staged_ticks(&self) -> u32 { self.tick.saturating_sub(self.stage_tick) }

    fn elapsed(&self) -> f32 {
        if let Some(result) = self.result {
            if result.et >= 0. { return result.et; }
        }
        if self.phase == Phase::Ready { return 0.; }
        self.staged_ticks().saturating_sub(self.green_after) as f32 * DT
    }

    fn rpm(&self) -> f32 {
        if self.phase == Phase::Staged {
            let elapsed = self.staged_ticks() as f32 * DT;
            return if elapsed < 0.22 { 100. + 700. * (elapsed / 0.22) }
            else { 850. + (self.car.redline * 0.19 - 850.) * ((elapsed - 0.22) / 0.3).clamp(0., 1.) };
        }
        if self.gear == 0 { return 0.; }
        self.car.redline * (0.28 + 0.72 * self.speed / (CAPS[self.gear] * self.car.spread)).clamp(0., 1.)
    }

    fn band(&self) -> (f32, f32) {
        (self.car.redline * 0.793 - self.car.shift_window,
         (self.car.redline * 0.924 + self.car.shift_window).min(self.car.redline - 80.))
    }

    fn foul(&mut self, reason: u32) {
        self.phase = Phase::Finished;
        self.result = Some(ResultSlip { won: false, et: -1., rival_et: self.rival_et,
            reaction: -1., trap: 0., clean_shifts: 0, foul: reason });
        self.event = 6;
    }

    pub fn step(&mut self, action: Action) -> Frame { self.step_inner(action, None) }

    /// User input path: selecting first gear is not crossing the starting beam.
    pub fn step_controlled(&mut self, action: Action, throttle: f32) -> Frame {
        self.step_inner(action, Some(finite(throttle, 0., 0., 1.)))
    }

    fn step_inner(&mut self, action: Action, throttle: Option<f32>) -> Frame {
        self.throttle = throttle.unwrap_or(1.);
        self.event = 0;
        if self.phase == Phase::Finished { return self.frame(); }
        self.tick = self.tick.saturating_add(1);
        match self.phase {
            Phase::Ready => if action == Action::Stage {
                self.stage_tick = self.tick;
                self.phase = Phase::Staged;
                self.event = 1;
            },
            Phase::Staged => {
                let since = self.staged_ticks();
                if since == self.green_after { self.event = 2; }
                if since > self.green_after + 276 { self.foul(2); }
                else {
                    let crossed = if let Some(pedal) = throttle {
                        if action == Action::Launch { self.gear = 1; }
                        if self.gear == 1 { self.rollout += 0.55 * pedal * DT; }
                        self.rollout >= 0.25
                    } else { action == Action::Launch };
                    if crossed {
                        if since < self.green_after { self.foul(1); }
                        else {
                            self.phase = Phase::Racing;
                            self.launch_tick = self.tick;
                            let rt = since - self.green_after;
                            self.reaction = rt as f32 * DT;
                            self.launch = (if rt <= 30 { 1. } else if rt <= 68 { 0.78 } else { 0.51 })
                                + self.car.launch;
                            self.gear = 1;
                            self.event = 3;
                        }
                    }
                }
            },
            Phase::Racing => {
                if self.tick.saturating_sub(self.launch_tick) > 90 * TICK_HZ {
                    self.foul(3);
                    return self.frame();
                }
                if action == Action::Shift && self.gear < CAPS.len() - 1 && self.cut == 0 {
                    let rpm = self.rpm();
                    let (low, high) = self.band();
                    self.shift_grade = if rpm < low { -1 } else if rpm > high { 1 } else { 0 };
                    if self.shift_grade == 0 { self.clean_shifts += 1; }
                    self.gear += 1;
                    let extra = if self.shift_grade < 0 { 0.23 } else if self.shift_grade > 0 { 0.13 } else { 0. };
                    self.cut = (((0.17 + self.car.shift_lag).max(0.05) + extra) * TICK_HZ as f32).round() as u32;
                    self.penalty = (if self.shift_grade < 0 { 0.65 } else if self.shift_grade > 0 { 0.28 } else { 0. }
                        * TICK_HZ as f32).round() as u32;
                    self.event = 4;
                }
                self.integrate();
            },
            Phase::Finished => {}
        }
        self.frame()
    }

    fn integrate(&mut self) {
        let limit = CAPS[self.gear] * self.car.spread;
        let ratio = self.speed / limit;
        let torque = if ratio < 0.51 { 0.78 + ratio * 0.35 } else if ratio > 0.91 { 0.77 } else { 1. };
        let load = if self.cut > 0 { 0.12 } else if self.penalty > 0 { 0.71 } else { 1. };
        let pull = PULL[self.gear] * 0.78 * self.car.drive * (1. + self.car.power / (1. + self.car.power * 0.85));
        let launch = if self.gear == 1 && self.speed < 10. { self.launch } else { 1. };
        let grip = if self.gear <= 2 { (self.grip + self.car.grip).clamp(0.20, 1.68) } else { 1. };
        // A game-scale normalized contact-slip signal (not a tire solver).
        self.slip = if self.gear <= 2 {
            ((pull * launch / (6.5 * grip) - 0.65).max(0.) * (1. - ratio.clamp(0., 1.)) * load).clamp(0., 1.)
        } else { 0. };
        self.speed = (self.speed + (pull * grip * launch * torque * load * self.throttle - 0.27 - self.speed * 0.011) * DT)
            .clamp(0., limit);
        let step_distance = self.speed * DT;
        if self.distance + step_distance >= QUARTER_MILE {
            let partial = (QUARTER_MILE - self.distance) / step_distance;
            let race_ticks = self.tick.saturating_sub(self.launch_tick);
            let et = self.reaction + (race_ticks.saturating_sub(1) as f32 + partial) * DT;
            self.distance = QUARTER_MILE;
            self.phase = Phase::Finished;
            self.result = Some(ResultSlip { won: et <= self.rival_et, et, rival_et: self.rival_et,
                reaction: self.reaction, trap: self.speed, clean_shifts: self.clean_shifts, foul: 0 });
            self.event = 5;
        } else { self.distance += step_distance; }
        self.cut = self.cut.saturating_sub(1);
        self.penalty = self.penalty.saturating_sub(1);
    }

    pub fn frame(&self) -> Frame {
        let elapsed = self.elapsed();
        let (shift_low, shift_high) = self.band();
        let phase = self.phase;
        let p = ((elapsed - self.rival_reaction) / (self.rival_et - self.rival_reaction)).clamp(0., 1.);
        Frame { tick: self.tick, phase,
            green: phase != Phase::Ready && self.staged_ticks() >= self.green_after
                && self.result.map_or(true, |r| r.foul == 0),
            rpm: self.rpm(), load: match phase { Phase::Staged => 0.19,
                Phase::Racing if self.cut > 0 => 0.12,
                Phase::Racing if self.penalty > 0 => 0.71,
                Phase::Racing => self.throttle, _ => 0. },
            speed: self.speed, distance: self.distance, rival_distance: QUARTER_MILE * p * p.sqrt(),
            shift_low, shift_high, elapsed, reaction: self.reaction, slip: self.slip,
            gear: self.gear as u32, result: self.result,
            engine_on: matches!(phase, Phase::Staged | Phase::Racing),
            event: self.event, shift_grade: self.shift_grade }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CAR: CarSpec = CarSpec { id: "stock", name: "Stock", redline: 6500., drive: 0.66, grip: -0.04,
        spread: 0.84, shift_lag: 0.034, power: 0., launch: 0., shift_window: 0. };
    fn play(car: CarSpec, delay: u32, shift: f32) -> (Vec<Action>, Vec<Frame>, ResultSlip) {
        let mut race = Race::new(7, car, 15., 1.);
        let mut trace = Vec::new();
        let mut inputs = Vec::new();
        let mut green = 0;
        for _ in 0..6000 {
            let f = race.frame();
            if f.event == 2 { green = f.tick; }
            let action = match f.phase {
                Phase::Ready => Action::Stage,
                Phase::Staged if f.green && f.tick - green >= delay-1 => Action::Launch,
                Phase::Racing if f.gear < 6 && f.rpm >= car.redline * shift => Action::Shift,
                _ => Action::None,
            };
            inputs.push(action);
            let next = race.step(action);
            trace.push(next);
            if let Some(result) = next.result { return (inputs, trace, result); }
        }
        panic!("test pass did not finish");
    }
    #[test]
    fn stock_clean_pass_beats_opener_and_replays_exactly() {
        let (inputs, trace, slip) = play(CAR, 16, 0.858);
        assert!(slip.won, "{slip:?}");
        assert!((14.6..15.).contains(&slip.et));
        assert_eq!(slip.clean_shifts, 5);
        let mut b = Race::new(7, CAR, 15., 1.);
        for (action, expected) in inputs.into_iter().zip(trace) { assert_eq!(b.step(action), expected); }
        assert_eq!(b.frame().distance, QUARTER_MILE);
    }
    #[test]
    fn timing_and_build_improve_or_penalize_the_pass() {
        let (_, _, clean) = play(CAR, 16, 0.858);
        let (_, _, slow) = play(CAR, 58, 0.858);
        let (_, _, early) = play(CAR, 16, 0.72);
        let (_, _, tuned) = play(CarSpec { power: 0.12, launch: 0.08, ..CAR }, 16, 0.858);
        assert!(slow.et > clean.et + 0.5 && !slow.won);
        assert!(early.et > clean.et + 0.8 && early.clean_shifts == 0);
        assert!(tuned.et < clean.et - 0.15);
    }
    #[test]
    fn no_host_platform_clock_and_bad_input_stays_finite() {
        let mut a = Race::new(9, CarSpec { drive: f32::NAN, redline: f32::INFINITY, ..CAR }, f32::NAN, f32::NEG_INFINITY);
        let init = a.frame();
        assert_eq!(a.frame(), init);
        assert_eq!(a.step(Action::Stage).tick, 1);
        let f = a.frame();
        assert!(f.rpm.is_finite() && f.shift_high.is_finite());
        assert_eq!(f.distance, 0.);
        assert_eq!(f.rival_distance, 0.);
    }
    #[test]
    fn early_or_missing_launch_fouls_once() {
        let mut a = Race::new(3, CAR, 15., 1.);
        assert_eq!(a.step(Action::Stage).event, 1);
        assert_eq!(a.step(Action::Launch).result.unwrap().foul, 1);
        assert_eq!(a.step(Action::Launch).event, 0);
        let mut b = Race::new(3, CAR, 15., 1.);
        b.step(Action::Stage);
        for _ in 0..1000 { b.step(Action::None); }
        assert_eq!(b.frame().result.unwrap().foul, 2);
    }
}
