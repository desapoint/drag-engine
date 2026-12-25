//! Fixed-step, deterministic arcade quarter-mile simulation.
//! SI inputs and outputs, other than indicated RPM and tick count.
pub const TICK_HZ: u32 = 120;
pub const QUARTER_MILE: f32 = 402.336;
const TIMING_METRES: [f32; 6] = [18.288,100.584,201.168,304.8,181.0512,382.2192];
const DT: f32 = 1.0 / TICK_HZ as f32;
const STAGING_BEAM_M: f32 = 0.25;
const CAPS: [f32; 7] = [0., 15., 24., 35., 47., 62., 79.];
const PULL: [f32; 7] = [0., 10.5, 9.9, 9.3, 8.4, 7.1, 5.9];
const SHIFT_REENGAGE_START: f32 = 0.38;
const SHIFT_COAST_BASE_RPM_S: f32 = 1_100.;
const SHIFT_COAST_RPM_FACTOR: f32 = 0.45;

#[derive(Clone, Copy)]
struct ShiftSync {
    from_rpm: f32,
    ticks: u32,
    actual_rpm:f32,
}

impl ShiftSync {
    fn rpm(self, remaining: u32, coupled_rpm: f32) -> f32 {
        let elapsed = (self.ticks - remaining) as f32;
        let progress = elapsed / self.ticks as f32;
        let coast_rate = SHIFT_COAST_BASE_RPM_S + SHIFT_COAST_RPM_FACTOR * self.from_rpm;
        // During the existing torque cut the free engine sheds revs. The
        // clutch then draws it to the new gear's speed without a second snap.
        let coast = (self.from_rpm - coast_rate * elapsed * DT).max(coupled_rpm);
        let catch = ((progress - SHIFT_REENGAGE_START) / (1. - SHIFT_REENGAGE_START)).clamp(0., 1.);
        let lock = catch * catch * (3. - 2. * catch);
        coast + (coupled_rpm - coast) * lock
    }
}

/// Two manufacturer full-load anchors with a deliberately approximate
/// interpolation. Stock output targets crank torque, not wheel-dyno HP.
/// No complete measured torque curve or exact boost pressure is implied.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineMap{
    pub peak_nm:f32,pub peak_rpm:f32,pub peak_end_rpm:f32,pub rated_hp:f32,pub power_rpm:f32,
    pub reference_redline:f32,pub stock_boost_psi:f32,
}
impl EngineMap{
    pub const fn drive(self)->f32{
        // Same reference used by crank_torque, normalized to the rated peak.
        self.peak_nm/(9.3*0.78*1040.*(35.*0.82)/(6900.*std::f32::consts::TAU/60.))
    }
    fn normalized(self,rpm:f32)->f32{
        let power_nm=self.rated_hp*745.7/(self.power_rpm*std::f32::consts::TAU/60.);
        let high=(power_nm/self.peak_nm).clamp(0.,1.);
        let linear=|x:f32,a:f32,b:f32|((x-a)/(b-a).max(1.)).clamp(0.,1.);
        let stock=if rpm<=self.peak_rpm{
            let u=linear(rpm,700.,self.peak_rpm);
            0.52+0.48*u.powf(0.72)
        }else if rpm<=self.peak_end_rpm{1.}
        else if rpm<=self.power_rpm{
            1.+(high-1.)*linear(rpm,self.peak_end_rpm,self.power_rpm)
        }else{
            high*(1.-0.21*linear(rpm,self.power_rpm,self.reference_redline))
        };
        // Interpolating torque linearly can create more *power* than the
        // published maximum, particularly near the limiter of engines with
        // broad torque plateaus. Keep the factory curve inside both measured
        // anchors. The ceiling is on the reference naturally settled curve,
        // not on actual tuned torque: boost, wear and hardware changes still
        // act after this normalization.
        let power_limit=power_nm*self.power_rpm/(self.peak_nm*rpm.max(1.));
        let stock=stock.min(power_limit);
        // Separate the rated boosted output from the actual air-path model;
        // stock settled boost must not be counted a second time. Reduced boost
        // or later turbo lag still reduces torque, while tuning may add torque.
        let pressure=self.stock_boost_psi*boost_envelope(rpm/self.reference_redline,1,0.,true);
        stock/(1.+0.52*pressure/14.7)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub redline: f32,
    pub drive: f32,
    pub engine_map: Option<EngineMap>,
    pub grip: f32,
    pub spread: f32,
    pub shift_lag: f32,
    pub power: f32,
    pub launch: f32,
    pub shift_window: f32,
    pub induction_kind:u8,
    pub boost_psi:f32,
    pub fuel_pump:f32,
    pub fuel_injectors:f32,
    pub fuel_demand_scale:f32,
    pub cooling:crate::powertrain_thermal::Hardware,
    pub heat:crate::powertrain_thermal::State,
    pub clutch:crate::powertrain_clutch::Hardware,
    pub gears:crate::powertrain_gears::Hardware,
    pub wheels:crate::powertrain_wheels::Hardware,
    pub internals:crate::powertrain_internals::Hardware,
    pub ecu:crate::powertrain_ecu::Calibration,
}

impl CarSpec {
    pub fn maximum_boost_psi(self)->f32 {
        self.engine_map.map_or(18.,|m|if m.stock_boost_psi>=16. { (m.stock_boost_psi+5.).clamp(18.,30.) }else{18.})
    }
}

// Shared settled drivetrain output. The dyno uses the same pull and RPM band
// as the race, dimensionalized with the fixture mass and rolling tire radius.
/// Smooth normalized naturally aspirated I4 torque envelope. It is an alpha
/// fixture (not a measured OEM curve); the peak is around 70% of redline and
/// torque gradually tapers toward the limiter.
fn smooth_torque(rpm_fraction:f32)->f32{
    let u=rpm_fraction.clamp(0.,1.);
    let peak=0.70;
    if u<=peak{
        let t=((u-0.16)/(peak-0.16)).clamp(0.,1.);
        0.67+0.31*(1.-(1.-t).powf(1.55))
    }else{
        let t=(u-peak)/(1.-peak);
        0.98-0.17*t.powf(1.65)
    }
}
/// Shared alpha boost envelope: turbo has delayed spool; belt-driven blower
/// builds earlier but absorbs power. Pressure is gauge psi at full load.
pub(crate) fn boost_at(car:CarSpec,rpm:f32)->f32{
    let u=(rpm/car.ecu.reference(car.redline)).clamp(0.,1.);
    car.internals.boost_control.pressure_cap(car.boost_psi,car.induction_kind)*boost_envelope(u,car.induction_kind,car.internals.airpath.spool_offset(),car.engine_map.is_some_and(|m|m.stock_boost_psi>0.))
}
fn boost_envelope(u:f32,kind:u8,offset:f32,early_factory_turbo:bool)->f32{
    let ramp=|a:f32,b:f32|{let t=((u-a)/(b-a)).clamp(0.,1.);t*t*(3.-2.*t)};
    let (start,finish)=if early_factory_turbo{(0.13,0.34)}else{(0.30,0.68)};
    match kind{1=>ramp(start+offset,finish+offset)*(1.-0.12*ramp(0.85,1.)),2=>ramp(0.08,0.30),_=>0.}
}
/// Realistic direction of a fuel-flow bottleneck, simplified as safe torque
/// derating; no invented rail pressure, AFR or hardware damage.
pub(crate) fn fuel_delivery(car:CarSpec,rpm_fraction:f32,boost:f32,load:f32)->(f32,f32,f32){
    fuel_delivery_nitrous(car,rpm_fraction,boost,load,0.)
}
pub(crate) fn fuel_delivery_nitrous(car:CarSpec,rpm_fraction:f32,boost:f32,load:f32,nitrous:f32)->(f32,f32,f32){
    // Boosted operation also needs richer mixture under load; this fixture
    // models enrichment as an extra flow demand rather than changing AFR.
    let physical_fraction=if car.ecu.enabled{rpm_fraction*car.redline/car.ecu.reference(car.redline)}else{rpm_fraction};
    let requested=car.ecu.fuel_scale()*car.fuel_demand_scale*car.internals.displacement()*car.internals.breathing(rpm_fraction*car.redline)*(0.20+0.80*physical_fraction.clamp(0.,if car.ecu.enabled{1.5}else{1.}))*(1.+1.55*boost.max(0.)/14.7)*(1.+nitrous)*load.clamp(0.,1.);
    let thermal=car.heat.derate(boost);
    // Fuel-flow ceiling at unrestricted request preserves the v21 pressure
    // coupling. The ECU combines this and temperature protection as limits
    // on the same requested combustion load, not independent multipliers.
    // Lowering permitted demand cannot paradoxically create more torque.
    let pump=if requested>0.{(car.fuel_pump/requested).clamp(0.,1.)}else{1.};
    let fuel_limit=if requested>0.{(car.fuel_injectors*pump/requested).min(pump).clamp(0.,1.)}else{1.};
    let demand=requested*thermal;
    let pump_fraction=if demand>0.{(car.fuel_pump/demand).clamp(0.,1.)}else{1.};
    let pressure=pump_fraction*pump_fraction;
    let ratio=(fuel_limit/thermal.max(0.01)).clamp(0.,1.);(demand,ratio,pressure)
}
fn pressure_factor(car:CarSpec,boost:f32,rpm_fraction:f32,load:f32)->f32{
    pressure_factor_nitrous(car,boost,rpm_fraction,load,0.)
}
fn pressure_factor_nitrous(car:CarSpec,boost:f32,rpm_fraction:f32,load:f32,nitrous:f32)->f32{
    let (_,delivery,_)=fuel_delivery_nitrous(car,rpm_fraction,boost,load,nitrous);
    (1.+0.52*boost/14.7 - if car.induction_kind==2&&car.boost_psi>0.{0.035*(boost/car.boost_psi)}else{0.})*(1.+nitrous)*delivery*car.ecu.efficiency(boost)*car.heat.derate(boost)*car.internals.sealing()*car.internals.displacement()*car.internals.breathing(rpm_fraction*car.redline)*car.internals.ignition_efficiency(rpm_fraction*car.redline,boost+nitrous*14.7,load)
}
fn mapped_torque(car:CarSpec,rpm:f32)->f32{
    let physical=rpm/car.ecu.reference(car.redline);
    car.engine_map.map_or_else(||smooth_torque(physical),|m|m.normalized(rpm))*if car.ecu.enabled{1./(1.+0.55*(physical-1.).max(0.))}else{1.}
}
fn torque_envelope(car:CarSpec,fraction:f32)->f32{
    (if car.ecu.enabled||car.engine_map.is_some(){mapped_torque(car,fraction*car.redline)}else{smooth_torque(fraction)})*pressure_factor(car,boost_at(car,fraction*car.redline),fraction,1.)
}
fn reference_pull(car:CarSpec, gear:usize)->f32 {
    PULL[gear] * 0.78 * car.drive * (1. + car.power / (1. + car.power * 0.85))
}
fn driven_pull(car:CarSpec,gear:usize)->f32{
    if let Some(q)=car.gears.exact_gearset.and_then(|g|g.axle_ratio(gear)){
        let reference=6900.*std::f32::consts::TAU/60.*0.285/CAPS[3];
        return reference_pull(car,3)*q/reference;
    }
    if car.wheels.enabled{reference_pull(car,3)*CAPS[3]/CAPS[gear]*car.gears.multiplier(gear)}
    else{reference_pull(car,gear)*car.gears.multiplier(gear)}
}
fn crank_torque(car:CarSpec,torque_factor:f32)->f32{
    let reference_reduction=6900.*std::f32::consts::TAU/60.*0.285/(CAPS[3]*0.82);
    reference_pull(car,3)*torque_factor*1040.*0.285/reference_reduction
}
pub(crate) fn gear_limit(car:CarSpec,gear:usize)->f32{
    if let Some(q)=car.gears.exact_gearset.and_then(|g|g.axle_ratio(gear)){
        return car.redline*std::f32::consts::TAU/60.*car.wheels.radius_m/q;
    }
    CAPS[gear]*car.spread/car.gears.multiplier(gear)*if car.wheels.enabled{car.redline/6900.*(car.wheels.radius_m/0.285)}else{1.}}
pub(crate) fn axle_reduction(car:CarSpec,gear:usize)->f32{
    if let Some(q)=car.gears.exact_gearset.and_then(|g|g.axle_ratio(gear)){return q}
    car.redline*if car.wheels.enabled{1.}else{0.72}*std::f32::consts::TAU/60.*car.wheels.radius_m/gear_limit(car,gear)}
pub(crate) fn dyno_third(car:CarSpec,rpm:f32)->(f32,f32){dyno_third_loaded(car,rpm,1.)}
pub(crate) fn dyno_third_loaded(car:CarSpec,rpm:f32,load:f32)->(f32,f32){
    let (raw,ratio)=dyno_third_uncapped(car,rpm,load);
    let capacity=if car.gears.transmission.electronically_controlled(){car.gears.transmission.steady_capacity(car.gears.transmission.converter.temperature)}else{car.clutch.capacity(car.clutch.temperature)};let limit=capacity*ratio/load.clamp(0.001,1.);
    (raw.min(limit)*if car.wheels.enabled{car.gears.total_efficiency(car.wheels.layout)}else{car.gears.relative_efficiency()},ratio)
}
pub(crate) fn dyno_third_uncapped(car:CarSpec,rpm:f32,load:f32)->(f32,f32){dyno_third_uncapped_nitrous(car,rpm,load,0.)}
pub(crate) fn dyno_third_uncapped_nitrous(car:CarSpec,rpm:f32,load:f32,nitrous:f32)->(f32,f32){
    const FIXTURE_MASS_KG:f32=1040.;
    const TIRE_RADIUS_M:f32=0.285;
    let reduction=if car.gears.transmission.family==crate::driveline::GearboxFamily::Cvt{let(lo,hi)=car.gears.transmission.variator.limits(car.gears.final_scale);(lo*hi).sqrt()}else{axle_reduction(car,3)};
    let torque=mapped_torque(car,rpm)*pressure_factor_nitrous(car,boost_at(car,rpm)*load,rpm/car.redline,load,nitrous);
    (if car.wheels.enabled{crank_torque(car,torque)*reduction}else{driven_pull(car,3)*torque*FIXTURE_MASS_KG*TIRE_RADIUS_M},reduction)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action { None, Stage, Launch, Shift }

#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase { Ready = 0, Staged = 1, Racing = 2, Finished = 3 }

/// No-time reason: 0 none, 1 red light, 2 missed launch, 3 timed out, 4 mechanical interruption.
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
    boost: f32,
    boost_target:f32,
    nitrous_request:bool, fuel_used_l:f32,fuel_initial:crate::powertrain_wheels::Hardware,
    revised_launch: bool,
    strict_launch_motion: bool,
    traction_feedback: bool,
    engine_rpm: f32,
    launch_rpm: f32,
    two_step_rpm: f32,
    limiter_cut: bool,
    reaction: f32,
    launch: f32,
    gear: usize,
    speed: f32,
    distance: f32,
    cut: u32,
    shift_sync: Option<ShiftSync>,
    penalty: u32,
    clean_shifts: u32,
    slip: f32,
    event: u32,
    shift_grade: i32,
    result: Option<ResultSlip>,
    timing: [f32;6],
    peak_heat:crate::powertrain_thermal::State,
    clutch:crate::powertrain_clutch::State,
    previous_coupled_rpm:f32,
    crank_demand_nm:f32, transmitted_nm:f32,
    gears:crate::powertrain_gears::State, contact_asymmetry:f32, axle_contact:[f32;2],
    internals:crate::powertrain_internals::State, wheels:crate::powertrain_wheels::State, launch_engage:f32,engine_load:f32,transmission:crate::powertrain_transmission::State,shift_assist:bool,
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
        car.boost_psi=finite(car.boost_psi,0.,0.,car.maximum_boost_psi());
        car.fuel_pump=finite(car.fuel_pump,1.34,0.01,6.);
        car.fuel_injectors=finite(car.fuel_injectors,1.29,0.01,6.);
        car.fuel_demand_scale=finite(car.fuel_demand_scale,1.,0.3,3.);
        car.internals=car.internals.finite();car.wheels=car.wheels.finite();car.gears=car.gears.finite();if car.wheels.layout!=crate::driveline::DriveLayout::Front&&car.gears.prop.rating_nm<100_000.{car.wheels.mass_kg=(car.wheels.mass_kg+car.gears.prop.mass_kg-crate::driveline::PropShaft::STOCK.mass_kg).max(500.);}if car.gears.transmission.electronically_controlled(){car.wheels.enabled=true;}car.clutch=car.clutch.finite();car.cooling=car.cooling.finite();car.heat=car.heat.finite().prepared();
        car.shift_window = finite(car.shift_window, 0., 0., car.redline * 0.25);
        let mut rng = seed ^ 0x9e37_79b9;
        if rng == 0 { rng = 1; }
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        Self { car, rival_et: finite(rival_et, 15., 4., 60.), rival_reaction: 0.13,
            grip: finite(grip, 1., 0.4, 1.4), tick: 0, phase: Phase::Ready,
            stage_tick: 0, green_after: 340 + rng % 63, launch_tick: 0, rollout: 0., throttle: 1., boost:0.,boost_target:0.,nitrous_request:false,fuel_used_l:0.,fuel_initial:car.wheels,
            revised_launch:false, strict_launch_motion:false, traction_feedback:false, engine_rpm:car.redline.mul_add(0.12,0.).clamp(600.,900.), launch_rpm:0.,
            two_step_rpm:0., limiter_cut:false,
            reaction: -1., launch: 0., gear: 0, speed: 0., distance: 0.,
            cut: 0, shift_sync: None, penalty: 0, clean_shifts: 0, slip: 0., event: 0,
            shift_grade: 0, result: None, timing:[0.;6],peak_heat:car.heat,clutch:crate::powertrain_clutch::State::new(car.clutch),previous_coupled_rpm:0.,crank_demand_nm:0.,transmitted_nm:0.,gears:crate::powertrain_gears::State::new(car.gears),contact_asymmetry:0.04+(rng%11)as f32*0.012,axle_contact:[0.;2],internals:Default::default(),wheels:crate::powertrain_wheels::State::new(car.wheels,car.redline.mul_add(0.12,0.).clamp(600.,900.)),launch_engage:0.,engine_load:0.,transmission:crate::powertrain_transmission::State::new(car.gears.transmission),shift_assist:false }
    }

    /// The browser selects the new control physics. Old input logs can still
    /// replay against the original staging and rollout model.
    pub fn configure_launch(&mut self, revised: bool, target: u32) {
        if self.phase != Phase::Ready || self.gear != 0 { return; }
        self.revised_launch=revised;
        self.two_step_rpm=(target as f32).min(self.car.redline);
    }

    /// Keep old recorded runs on their original beam-only start rule.
    pub fn configure_strict_launch_motion(&mut self,strict:bool){
        if self.phase==Phase::Ready{self.strict_launch_motion=strict;}
    }

    pub fn set_nitrous_request(&mut self,requested:bool){self.nitrous_request=requested;}
    fn nitrous_step(&mut self,rpm:f32,load:f32,dt:f32)->f32{if self.internals.boost_damage[2]>=100.*self.car.internals.boost_control.health[2]{self.internals.nitrous_fraction=0.;return 0.}let (fraction,used)=self.car.internals.boost_control.shot_fraction(self.internals.nitrous_used,rpm,self.gear,load,self.nitrous_request,dt);self.internals.nitrous_used+=used;self.internals.nitrous_fraction=fraction;fraction}
    pub fn configure_traction_feedback(&mut self) { self.traction_feedback=true; }
    /// This is a driver assistance choice, distinct from tuning the physical
    /// transmission controller. Existing session assistance remains intact.
    pub fn configure_shift_assist(&mut self,enabled:bool){if self.phase==Phase::Ready{self.shift_assist=enabled;}}
    pub fn transmission_state(&self)->crate::powertrain_transmission::State{self.transmission}


    pub fn rollout_metres(&self) -> f32 {
        if self.revised_launch { self.rollout.min(STAGING_BEAM_M) } else { 0. }
    }

    fn idle_rpm(&self)->f32 { (self.car.redline*0.12).clamp(600.,900.) }

    fn neutral_step(&mut self) {
        let idle=self.idle_rpm();
        let cap=self.car.redline;
        let u=((self.engine_rpm-idle)/(cap-idle)).clamp(0.,1.);
        if self.two_step_rpm>0. {
            if self.engine_rpm>=self.two_step_rpm {self.limiter_cut=true;}
            if self.engine_rpm<self.two_step_rpm-85. {self.limiter_cut=false;}
        }
        let combustion=if self.limiter_cut {0.} else {self.throttle*(11_500.-2_300.*u)};
        let drag=340.+4_300.*u+1_100.*u*u;
        self.engine_rpm=(self.engine_rpm+(combustion-drag)*DT*0.27/self.car.clutch.inertia).clamp(idle,cap);
    }

    fn couple_launch_rpm(&mut self) {
        if self.gear!=1||self.car.wheels.enabled {return;}
        let coupled=self.driveline_rpm().max(self.idle_rpm());
        let clutch_slip=(1.-self.speed/7.5).clamp(0.,1.);
        let target=coupled+(self.launch_rpm-coupled).max(0.)*clutch_slip*self.throttle;
        self.engine_rpm+=(target-self.engine_rpm)*(0.085*0.27/self.car.clutch.inertia).min(1.);
    }

    fn leave_beam(&mut self,since:u32,release_model:bool) {
        if since<self.green_after {self.foul(1);return;}
        self.phase=Phase::Racing;
        self.launch_tick=self.tick;
        let rt=since-self.green_after;
        self.reaction=rt as f32*DT;
        if !release_model {
            self.launch=(if rt<=30 {1.} else if rt<=68 {0.78} else {0.51})+self.car.launch;
        } else {
            self.distance=(self.rollout-STAGING_BEAM_M).max(0.);
        }
        self.gear=1;
        self.event=3;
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

    fn driveline_rpm(&self)->f32 {
        if self.gear==0 {return 0.;}
        if self.car.wheels.enabled{return self.wheels.shaft_omega(if self.car.gears.transmission.family==crate::driveline::GearboxFamily::Cvt{self.transmission.variator_ratio}else{axle_reduction(self.car,self.gear)})/crate::powertrain_clutch::RPM_TO_RAD;}
        self.car.redline*(0.28+0.72*self.speed/(gear_limit(self.car,self.gear))).clamp(0.,1.)
    }

    fn rpm(&self) -> f32 {
        if self.car.wheels.enabled{return self.engine_rpm;}
        let base=self.base_rpm();
        if self.gear>0&&self.cut==0{(base+self.clutch.excess_rpm).min(self.car.redline)}else{base}
    }
    fn base_rpm(&self) -> f32 {
        if let Some(sync) = self.shift_sync.filter(|_| self.cut > 0) {
            return if self.car.clutch.nominal_nm<100_000.{sync.actual_rpm}else{sync.rpm(self.cut, self.driveline_rpm())};
        }
        if self.revised_launch {
            return match (self.phase,self.gear) {
                (Phase::Ready|Phase::Staged,_) | (Phase::Racing,1)=>self.engine_rpm,
                _=>self.driveline_rpm(),
            };
        }
        if self.phase == Phase::Staged {
            let elapsed = self.staged_ticks() as f32 * DT;
            return if elapsed < 0.22 { 100. + 700. * (elapsed / 0.22) }
            else { 850. + (self.car.redline * 0.19 - 850.) * ((elapsed - 0.22) / 0.3).clamp(0., 1.) };
        }
        self.driveline_rpm()
    }

    /// Flared RPM (converter or dry clutch slip, or wheelspin) is not
    /// evidence that the current gear has accelerated the vehicle to the
    /// scheduled upshift. Manual inputs remain legal; the reference assist
    /// checks mechanically coupled road speed for modern transmissions.
    pub(crate) fn assisted_shift_ready(&self,target:f32)->bool{
        use crate::driveline::GearboxFamily;
        let family=self.car.gears.transmission.family;
        if family!=GearboxFamily::DualClutch&&!(family==GearboxFamily::ConverterAutomatic&&self.car.engine_map.is_some()){return true}
        let ratio=axle_reduction(self.car,self.gear);
        let coupled=if family==GearboxFamily::ConverterAutomatic{self.transmission.turbine_omega}else{self.wheels.shaft_omega(ratio)}/crate::powertrain_clutch::RPM_TO_RAD;
        let road_rpm=self.speed.max(0.)/self.car.wheels.radius_m*ratio/crate::powertrain_clutch::RPM_TO_RAD;
        // Torque converters normally retain some slip under full load.
        // Do not demand complete lockup before allowing a legitimate shift.
        let threshold=if family==GearboxFamily::ConverterAutomatic{0.85}else{0.90};
        coupled.min(road_rpm)>=target*threshold
    }
    // Optimum within the existing game-model clean shift window: first
    // crossover of settled tractive pull, or latest clean RPM if no crossover
    // occurs. This is a fixture-model target, not an OEM dyno measurement.
    pub(crate) fn driver_shift_optimum(&self,gear:usize)->f32{
        let (low,high)=self.band();
        // Leave a small margin against crossing the clean upper bound
        // between samples at the fixed 120 Hz tick rate.
        let high=(high-80.).max(low);
        if gear==0||gear>=self.car.gears.transmission.forward_gears{return high;}
        let next_ratio=gear_limit(self.car,gear)/gear_limit(self.car,gear+1);
        let current=driven_pull(self.car,gear);
        let next=driven_pull(self.car,gear+1);
        for i in 0..=64{
            let rpm=low+(high-low)*i as f32/64.;
            let fraction=rpm/self.car.redline;
            let next_fraction=if self.car.wheels.enabled{fraction*next_ratio}else{0.28+(fraction-0.28)*next_ratio};
            if next*torque_envelope(self.car,next_fraction)>=current*torque_envelope(self.car,fraction){return rpm;}
        }
        high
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

    fn mechanical_abort(&mut self){
        self.phase=Phase::Finished;
        self.result=Some(ResultSlip{won:false,et:-1.,rival_et:self.rival_et,reaction:self.reaction,trap:self.speed,clean_shifts:self.clean_shifts,foul:4});
        self.event=6;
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
        let release_model=self.revised_launch&&throttle.is_some();
        if release_model&&self.gear==0&&matches!(self.phase,Phase::Ready|Phase::Staged) {
            self.neutral_step();
        }
        match self.phase {
            Phase::Ready => if action == Action::Stage {
                self.stage_tick = self.tick;
                self.phase = Phase::Staged;
                self.event = 1;
            },
            Phase::Staged => {
                let since=self.staged_ticks();
                if since==self.green_after {self.event=2;}
                if since>self.green_after+276 {self.foul(2);}
                else if release_model {
                    if action==Action::Launch&&self.gear==0 {
                        self.gear=1;
                        self.launch_rpm=self.engine_rpm;
                        let u=((self.launch_rpm-self.idle_rpm())/(self.car.redline-self.idle_rpm())).clamp(0.,1.);
                        let hit=0.84+0.46*u+self.car.launch;
                        let traction=(self.grip+self.car.grip).clamp(0.2,1.68);
                        // Excess hit spins away some of its advantage rather than
                        // behaving like an unconditional launch boost.
                        let surplus=(hit-(0.92+0.29*traction)).max(0.);
                        self.launch=(hit-0.75*surplus).max(0.4);
                        self.limiter_cut=false;
                    }
                    if self.gear==1 {
                        self.advance_car();
                        if self.strict_launch_motion && since < self.green_after && self.speed > 0. {
                            self.foul(1);
                        } else {
                            self.rollout+=self.speed*DT;
                            self.couple_launch_rpm();
                            if self.rollout>=STAGING_BEAM_M { self.leave_beam(since,true); }
                        }
                    }
                } else {
                    let crossed=if let Some(pedal)=throttle {
                        if action==Action::Launch {self.gear=1;}
                        if self.gear==1 {self.rollout+=0.55*pedal*DT;}
                        self.rollout>=STAGING_BEAM_M
                    } else {action==Action::Launch};
                    if crossed {self.leave_beam(since,false);}
                }
            },
            Phase::Racing => {
                if self.tick.saturating_sub(self.launch_tick) > 90 * TICK_HZ {
                    self.foul(3);
                    return self.frame();
                }
                let hardware=self.car.gears.transmission;
                let assisted=self.shift_assist&&self.gear>0&&self.gear<hardware.forward_gears&&{let target=self.driver_shift_optimum(self.gear);self.rpm()>=target&&self.assisted_shift_ready(target)};
                if (action == Action::Shift||assisted) && self.gear < hardware.forward_gears && self.cut == 0 {
                    let rpm = self.rpm();
                    let (low, high) = self.band();
                    self.shift_grade = if rpm < low { -1 } else if rpm > high { 1 } else { 0 };
                    if self.shift_grade == 0 { self.clean_shifts += 1; }
                    self.transmission.old_ratio=axle_reduction(self.car,self.gear);self.gear += 1;
                    let extra = if self.shift_grade < 0 { 0.23 } else if self.shift_grade > 0 { 0.13 } else { 0. };
                    self.cut = if hardware.supports_converter(){(hardware.controller.shift_seconds()*TICK_HZ as f32).round().max(1.)as u32}
                    else if hardware.family==crate::driveline::GearboxFamily::DualClutch{(hardware.controller.shift_seconds()*0.55*TICK_HZ as f32).round().max(1.)as u32}
                    else if hardware.family==crate::driveline::GearboxFamily::Sequential{(((0.08+self.car.shift_lag).max(0.04)+extra)*TICK_HZ as f32).round()as u32}
                    else{(((0.17 + self.car.shift_lag).max(0.05) + extra) * TICK_HZ as f32).round() as u32};
                    self.shift_sync = Some(ShiftSync { from_rpm: rpm, ticks: self.cut, actual_rpm:rpm });
                    self.clutch.excess_rpm=0.;
                    self.penalty = (if hardware.electronically_controlled(){0.}else if self.shift_grade < 0 { 0.65 } else if self.shift_grade > 0 { 0.28 } else { 0. }
                        * TICK_HZ as f32).round() as u32;
                    self.event = 4;
                }
                self.integrate();
                if release_model {self.couple_launch_rpm();}
            },
            Phase::Finished => {}
        }
        self.frame()
    }

    pub fn car_id(&self)->&'static str{self.car.id}
    pub fn fuel_used_l(&self)->f32{self.fuel_used_l}
    fn advance_wheels(&mut self){
        let fixed_ratio=axle_reduction(self.car,self.gear);
        // 4 fixed substeps; deterministic coupled impulses, no artificial
        // acceleration cap or forced wheel speed. Engine curve is evaluated
        // from actual RPM, and clutch torque/shaft RPM feed gearbox losses.
        let dt=DT/4.;
        if self.launch_engage==0.{self.wheels.engine_omega=self.engine_rpm*crate::powertrain_clutch::RPM_TO_RAD;}
        self.launch_engage=(self.launch_engage+DT/(0.36/(1.+self.car.launch.max(0.)))).min(1.);
        let grip=(self.grip+self.car.grip).clamp(0.2,2.0);
        let grip=[grip*(1.-self.contact_asymmetry),grip*(1.+self.contact_asymmetry)];
        let clutch=self.car.clutch;let hardware=self.car.gears.transmission;let auto=hardware.supports_converter();
        let dct=hardware.family==crate::driveline::GearboxFamily::DualClutch;let cvt=hardware.family==crate::driveline::GearboxFamily::Cvt;
        for _ in 0..4{
            let ratio=if cvt{self.transmission.cvt_ratio(hardware,self.car.gears.final_scale,self.wheels.shaft_omega(1.),self.car.redline,self.throttle,dt)}else{fixed_ratio};
            let rpm=self.wheels.engine_omega/crate::powertrain_clutch::RPM_TO_RAD;
            self.engine_rpm=rpm;
            if rpm>=self.car.redline{self.limiter_cut=true;}
            else if rpm<self.car.redline-110.{self.limiter_cut=false;}
            let shift_engage=self.shift_sync.map_or(1.,|sync|((1.-self.cut as f32/sync.ticks as f32-SHIFT_REENGAGE_START)/(1.-SHIFT_REENGAGE_START)).clamp(0.,1.));
            let load=if self.cut>0{if auto||dct{self.throttle*(1.-hardware.controller.torque_reduction())}else{0.0}}else if self.penalty>0{self.throttle*0.71}else{self.throttle};
            let combustible=if self.limiter_cut||self.car.wheels.fuel_l==0.{0.}else{load};self.engine_load=combustible;
            let wanted=boost_at(self.car,rpm)*combustible;self.boost_target=wanted;
            let tau=if self.car.induction_kind==1{if wanted>self.boost{0.38}else{self.car.internals.boost_control.release_tau()}}else{0.055};
            self.boost+=(wanted-self.boost)*(dt/tau).min(1.);
            let nitrous=self.nitrous_step(rpm,combustible,dt);
            self.car.internals.boost_control.wear(&mut self.internals.boost_damage,self.boost,wanted,self.car.induction_kind,nitrous,dt);
            let factor=pressure_factor_nitrous(self.car,self.boost,rpm/self.car.redline,combustible,nitrous);
            let demand=crank_torque(self.car,mapped_torque(self.car,rpm)*factor)*combustible;
            if self.car.wheels.fuel_l>=0.{
                // Representative gasoline BSFC: 0.32 kg/kWh plus idle 0.6 L/h.
                let kw=(demand*rpm*crate::powertrain_clutch::RPM_TO_RAD/1000.).max(0.);
                let used=((0.32*kw/crate::chassis::FUEL_KG_L+0.6)*dt/3600.).min(self.car.wheels.fuel_l);
                self.fuel_used_l=(self.fuel_used_l+used).min(self.fuel_initial.fuel_l);self.car.wheels.fuel_l=(self.fuel_initial.fuel_l-self.fuel_used_l).max(0.);
                let h=&mut self.car.wheels;let removed=self.fuel_used_l*crate::chassis::FUEL_KG_L;let initial=self.fuel_initial;
                let mass=initial.mass_kg-removed;
                h.front_weight=(initial.mass_kg*initial.front_weight-removed*h.fuel_position)/mass;
                h.cg_height_m=(initial.mass_kg*initial.cg_height_m-removed*0.30)/mass;h.mass_kg=mass;
            }
            let drag=(5.+20.*(rpm/self.car.redline).clamp(0.,1.))*(1.-combustible);
            // Default automatic clutch release avoids the implicit stall of
            // a no-clutch-control game; no free combustion at redline.
            let idle_support=if self.car.wheels.fuel_l==0.{0.}else{((self.idle_rpm()-rpm).max(0.)*0.2).min(25.)};
            let stall_release=((rpm-self.idle_rpm()*0.70)/(self.idle_rpm()*0.30)).clamp(0.,1.);
            let cap=clutch.capacity(self.clutch.temperature);
            if demand>cap{self.clutch.overload_seconds+=dt;}
            let speed_before=self.speed;let mut launch_work=0.;
            if auto {
                // Converter pump and turbine are different physical speeds.
                // Only the turbine drives the gearset and wheel constraint.
                let (mut engine,turbine_torque)=self.transmission.converter_exchange(hardware,self.wheels.engine_omega,clutch.inertia,demand-drag+idle_support,self.gear,self.cut>0,dt);
                self.wheels.engine_omega=self.transmission.turbine_omega;
                let shift_capacity=if self.cut>0{0.2+0.8*shift_engage}else{1.};
                self.wheels.step_driveline(self.car.wheels,ratio,self.car.gears,hardware.converter.turbine_inertia,turbine_torque,hardware.internal_capacity(self.transmission.internal_temp)*self.launch_engage*shift_capacity,0.88,grip,dt);
                self.transmission.turbine_omega=self.wheels.engine_omega;
                self.transmission.internal_step(hardware,self.wheels.clutch_nm,self.wheels.clutch_work_j,dt);
                // Idle controller only supports engine speed, not fluid torque
                // directly; the pump reaction is already included above.
                engine=engine.max(0.);self.wheels.engine_omega=engine;
            }else if dct{
                let current=(self.gear-1)%2;let previous=1-current;
                let progress=self.shift_sync.filter(|_|self.cut>0).map_or(1.,|sync|(1.-self.cut as f32/sync.ticks as f32).clamp(0.,1.));
                let incoming=hardware.dual.capacity(current,self.transmission.dual_temperature[current],hardware.controller)*progress*self.launch_engage*if self.gear==1{stall_release}else{1.};
                let outgoing=hardware.dual.capacity(previous,self.transmission.dual_temperature[previous],hardware.controller)*(1.-progress);
                let older=self.shift_sync.filter(|_|self.cut>0).map(|_|(self.transmission.old_ratio,outgoing));
                self.wheels.step_four_dual(self.car.wheels,ratio,self.car.gears,clutch.inertia,demand-drag+idle_support,incoming,0.87,older,[grip[0],grip[1],grip[0],grip[1]],dt);
                let mut torque=[0.;2];let mut work=[0.;2];torque[current]=self.wheels.primary_clutch_nm;torque[previous]=self.wheels.secondary_clutch_nm;work[current]=self.wheels.primary_work_j;work[previous]=self.wheels.secondary_work_j;
                self.transmission.dual_step(hardware,torque,work,dt);
            }else if cvt{
                // Launch clutch and pulley belt are serial, independently
                // solved friction constraints with distinct rotational state.
                let (engine,input_nm,work)=self.transmission.cvt_launch(hardware,self.wheels.engine_omega,clutch.inertia,demand-drag+idle_support,cap*self.launch_engage*stall_release,dt);
                launch_work=work;self.wheels.engine_omega=self.transmission.variator_omega;
                self.wheels.step_four(self.car.wheels,ratio,self.car.gears,hardware.variator.primary_inertia,input_nm,hardware.variator.capacity(self.transmission.variator_temperature,hardware.controller),0.90,[grip[0],grip[1],grip[0],grip[1]],dt);
                self.transmission.variator_omega=self.wheels.engine_omega;
                self.transmission.variator_step(hardware,self.wheels.clutch_nm,self.wheels.clutch_work_j,self.wheels.shaft_omega(ratio),dt);
                self.wheels.engine_omega=engine;
            }else{
                self.wheels.step_driveline(self.car.wheels,ratio,self.car.gears,
                    clutch.inertia,demand-drag+idle_support,cap*self.launch_engage*shift_engage*stall_release,clutch.kinetic_ratio,grip,dt);
            }
            self.engine_rpm=self.wheels.engine_omega/crate::powertrain_clutch::RPM_TO_RAD;
            self.speed=self.wheels.speed;
            self.crank_demand_nm=demand;self.transmitted_nm=self.wheels.clutch_nm;
            self.internals.step(self.car.internals,demand,rpm,self.car.heat.oil,dt);
            self.internals.ignition_step(self.car.internals,rpm,self.boost+nitrous*14.7,combustible,dt);
            self.internals.service_step(self.car.internals,rpm,self.boost,combustible,(self.speed-speed_before)/(dt*9.81),self.car.heat.oil,self.car.heat.coolant,dt);
            self.internals.intake_step(self.car.internals,self.boost,combustible,dt);
            self.internals.combustion_stress(self.car.internals,self.car.ecu.stress(self.boost+nitrous*14.7,self.car.heat.intake,combustible),dt);
            let shaft=self.wheels.shaft_omega(ratio);
            self.clutch.excess_rpm=(self.engine_rpm-if auto{self.transmission.turbine_omega/crate::powertrain_clutch::RPM_TO_RAD}else if cvt{self.transmission.variator_omega/crate::powertrain_clutch::RPM_TO_RAD}else{shaft/crate::powertrain_clutch::RPM_TO_RAD}).max(0.);
            self.clutch.peak_rpm=self.clutch.peak_rpm.max(self.clutch.excess_rpm);
            // Work is computed from the joint impulse/relative speed, not an
            // independent overload or launch estimate.
            if cvt{self.clutch.add_heat(clutch,1.,launch_work/dt,dt);}else if !auto&&!dct{self.clutch.add_heat(clutch,1.,self.wheels.clutch_work_j/dt,dt);}
            let stress_input=if dct{self.wheels.primary_clutch_nm.abs()+self.wheels.secondary_clutch_nm.abs()}else{self.transmitted_nm};
            self.gears.step_topology(self.car.gears,self.wheels,stress_input,if auto{self.transmission.turbine_omega.abs()/crate::powertrain_clutch::RPM_TO_RAD}else if cvt{self.transmission.variator_omega.abs()/crate::powertrain_clutch::RPM_TO_RAD}else if dct{rpm}else{shaft.abs()/crate::powertrain_clutch::RPM_TO_RAD},ratio,dt);
            let supply=fuel_delivery_nitrous(self.car,rpm/self.car.redline,self.boost,combustible,nitrous).1;
            self.car.heat.step_with_service(self.car.cooling,(self.car.drive/0.51).sqrt()*self.car.ecu.fuel_scale()*self.car.fuel_demand_scale*self.car.internals.displacement(),rpm/self.car.ecu.reference(self.car.redline),combustible*supply*self.car.heat.derate(self.boost),self.boost+nitrous*14.7/1.25,self.speed,dt,self.car.internals.airpath.inlet_delta(),self.car.internals.service);
            self.peak_heat.coolant=self.peak_heat.coolant.max(self.car.heat.coolant);self.peak_heat.oil=self.peak_heat.oil.max(self.car.heat.oil);self.peak_heat.intake=self.peak_heat.intake.max(self.car.heat.intake);
        }
        self.slip=self.wheels.smoke(self.car.wheels);
        self.axle_contact=match self.car.wheels.layout{
            crate::driveline::DriveLayout::Front=>self.wheels.driven.map(|w|w.force_n*self.car.wheels.radius_m),
            crate::driveline::DriveLayout::Rear=>self.wheels.rear.map(|w|w.force_n*self.car.wheels.radius_m),
            crate::driveline::DriveLayout::AllWheel=>std::array::from_fn(|i|(self.wheels.driven[i].force_n+self.wheels.rear[i].force_n)*self.car.wheels.radius_m),
        };
    }
    fn advance_car(&mut self) {
        if self.car.wheels.enabled{self.advance_wheels();return;}
        let speed_before=self.speed;
        let limit = gear_limit(self.car,self.gear);
        let ratio = self.speed / limit;
        let base=self.base_rpm();
        if self.cut==0&&self.clutch.excess_rpm>0.01&&self.previous_coupled_rpm>0.{self.clutch.excess_rpm=(self.clutch.excess_rpm-(base-self.previous_coupled_rpm)).max(0.).min((self.car.redline-base).max(0.));}
        self.previous_coupled_rpm=base;
        let rpm=self.rpm();
        // Inertia in the race only: the dyno curve measures settled output.
        let demand=boost_at(self.car,rpm)*self.throttle*if self.cut>0{0.12}else{1.};self.boost_target=demand;
        let tau=if self.car.induction_kind==1{if demand>self.boost{0.38}else{self.car.internals.boost_control.release_tau()}}else{0.055};
        self.boost+=(demand-self.boost)*(DT/tau).min(1.);
        let effective_load=self.throttle*if self.cut>0{0.12}else{1.};
        let nitrous=self.nitrous_step(rpm,if self.cut>0{0.}else{effective_load},DT);
        self.car.internals.boost_control.wear(&mut self.internals.boost_damage,self.boost,demand,self.car.induction_kind,nitrous,DT);
        let supply=fuel_delivery_nitrous(self.car,rpm/self.car.redline,self.boost,effective_load,nitrous).1;
        self.car.heat.step_with_service(self.car.cooling,(self.car.drive/0.51).sqrt()*self.car.fuel_demand_scale*self.car.internals.displacement(),rpm/self.car.redline,effective_load*supply*self.car.heat.derate(self.boost),self.boost+nitrous*14.7/1.25,self.speed,DT,self.car.internals.airpath.inlet_delta(),self.car.internals.service);
        self.peak_heat.coolant=self.peak_heat.coolant.max(self.car.heat.coolant);self.peak_heat.oil=self.peak_heat.oil.max(self.car.heat.oil);self.peak_heat.intake=self.peak_heat.intake.max(self.car.heat.intake);
        let factor=pressure_factor_nitrous(self.car,self.boost,rpm/self.car.redline,effective_load,nitrous);
        let torque = mapped_torque(self.car,rpm)*factor;
        let engagement=self.shift_sync.map_or(1.,|sync|((1.-self.cut as f32/sync.ticks as f32-SHIFT_REENGAGE_START)/(1.-SHIFT_REENGAGE_START)).clamp(0.,1.));
        let load = if self.cut > 0 { 0.12*if self.car.clutch.nominal_nm<100_000.{engagement}else{1.} } else if self.penalty > 0 { 0.71 } else { 1. };
        let pull = driven_pull(self.car,self.gear);
        let launch = if self.gear == 1 && self.speed < 10. { self.launch } else { 1. };
        let reference_reduction=self.car.redline*0.72*std::f32::consts::TAU/60.*0.285/(CAPS[3]*self.car.spread);
        let raw_crank=reference_pull(self.car,3)*torque*1040.*0.285/reference_reduction;
        let demand=raw_crank*launch*load*self.throttle;
        let capacity=self.car.clutch;
        let transmitted=if self.cut>0 {self.clutch.cool(DT);demand.min(capacity.capacity(self.clutch.temperature))}else{self.clutch.step(capacity,demand,self.base_rpm(),self.car.redline,DT)};
        // Apply the transmitted fraction to the existing tractive envelope.
        // The alpha envelope has no explicit wheel-side inertia, so do not
        // separately credit released flywheel energy as bonus tractive power.
        self.crank_demand_nm=demand;self.transmitted_nm=transmitted.min(demand);
        self.internals.step(self.car.internals,demand,rpm,self.car.heat.oil,DT);
        let clutch_factor=if demand>0. {self.transmitted_nm/demand}else{1.};
        let drive_torque=torque*load*self.throttle*launch*clutch_factor*self.car.gears.relative_efficiency();
        self.gears.step(self.car.gears,self.transmitted_nm,self.speed*self.car.redline*0.72/limit,axle_reduction(self.car,self.gear),DT);
        // Existing launch and shift RPM coupling also dissipates friction
        // energy at the clutch, separate from additional overload slip.
        if capacity.nominal_nm<100_000.&&self.cut==0&&self.gear==1{let launch_slip=(self.base_rpm()-self.driveline_rpm()).max(0.);self.clutch.add_heat(capacity,transmitted,launch_slip*crate::powertrain_clutch::RPM_TO_RAD,DT);}
        let grip = if self.gear <= 2 { (self.grip + self.car.grip).clamp(0.20, 1.68) } else { 1. };
        // A game-scale normalized contact-slip signal (not a tire solver).
        self.slip = if self.gear <= 2 {
            ((pull * factor * launch * clutch_factor / (6.5 * grip) - 0.65).max(0.) * (1. - ratio.clamp(0., 1.)) * load).clamp(0., 1.)
        } else { 0. };
        // In the new reward rules excess wheelspin wastes delivered force.
        let contact=if self.traction_feedback {(1.-0.62*(self.slip*self.throttle-0.12).max(0.)).max(0.45)}else{1.};
        let requested=(pull*grip*drive_torque).max(0.);
        // Legacy contact loss is the open-differential reference. Only recover
        // part of this loss when unequal contact capacities limit delivery.
        // No bonus at equal traction or below the traction ceiling.
        let weak=requested*contact*0.5;
        let strong=weak*(1.+self.contact_asymmetry*2.);
        let moment=1040.*0.285;
        let (left,right)=if self.car.gears.locked{crate::powertrain_gears::axle_contact_locked(requested*moment,weak*moment,strong*moment)}else{crate::powertrain_gears::axle_contact_with_preload(requested*moment,weak*moment,strong*moment,self.car.gears.bias,self.car.gears.preload_nm)};
        self.axle_contact=[left,right];
        let axle_nm=self.transmitted_nm*axle_reduction(self.car,self.gear)*self.car.gears.mesh_eff*self.car.gears.axle_eff;
        let split=if left+right>0.{left/(left+right)}else{0.5};
        self.gears.shaft_step(self.car.gears,[axle_nm*split,axle_nm*(1.-split)],DT);
        let improved_contact=if requested>0.&&self.traction_feedback&&self.car.gears.bias>1.{((left+right)/(requested*moment)).max(contact).min(1.)}else{contact};
        if contact<0.999&&improved_contact>contact{self.slip*=1.-((improved_contact-contact)/(1.-contact)).clamp(0.,1.);}
        let contact=improved_contact;
        // The existing acceleration envelope was calibrated at stock inertia.
        // Reflect engine-side inertia through the actual gear's speed/RPM
        // slope while coupled; no artificial torque multiplier or static HP.
        let slope=self.car.redline*0.72*crate::powertrain_clutch::RPM_TO_RAD/limit;
        let coupling=if self.cut>0{0.}else{(1.-(self.rpm()-self.driveline_rpm()).abs()/250.).clamp(0.,1.)};
        let inertia_ratio=(1040.+0.27*slope*slope*coupling)/(1040.+self.car.clutch.inertia*slope*slope*coupling);
        self.speed = (self.speed + (pull * grip * drive_torque * contact - 0.27 - self.speed * 0.011) * DT*inertia_ratio)
            .clamp(0., limit);
        self.internals.service_step(self.car.internals,rpm,self.boost,effective_load,(self.speed-speed_before)/(DT*9.81),self.car.heat.oil,self.car.heat.coolant,DT);
    }

    fn integrate(&mut self) {
        self.advance_car();
        // Rear lift outside the planar solver domain invalidates this pass.
        if self.wheels.wheelie.beyond_model{self.mechanical_abort();return;}
        if self.gears.broken(self.car.gears)||self.transmission.broken(self.car.gears.transmission)||self.internals.broken(self.car.internals)||self.car.internals.boost_control.broken(self.internals.boost_damage,self.car.induction_kind==1){self.mechanical_abort();return;}
        let step_distance = self.speed * DT;
        if step_distance>0. {
            let tick_start=self.tick.saturating_sub(self.launch_tick).saturating_sub(1) as f32;
            for (i,metres) in TIMING_METRES.iter().copied().enumerate() {
                if self.distance<metres && self.distance+step_distance>=metres {
                    self.timing[i]=(tick_start+(metres-self.distance)/step_distance)*DT;
                }
            }
        }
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
        if let Some(mut sync)=self.shift_sync {
            if !self.car.wheels.enabled&&self.car.clutch.nominal_nm<100_000.{
                let target=sync.rpm(self.cut,self.driveline_rpm());
                let ease=((1.-self.cut as f32/sync.ticks as f32-SHIFT_REENGAGE_START)/(1.-SHIFT_REENGAGE_START)).clamp(0.,1.);
                let free_drag=SHIFT_COAST_BASE_RPM_S+SHIFT_COAST_RPM_FACTOR*sync.from_rpm;
                let friction=self.car.clutch.capacity(self.clutch.temperature)*self.car.clutch.kinetic_ratio*ease;
                let sync_inertia=0.12*self.car.clutch.inertia/0.27;
                let max_drop=(free_drag*0.27/self.car.clutch.inertia+friction/sync_inertia/crate::powertrain_clutch::RPM_TO_RAD)*DT;
                let next=sync.actual_rpm+(target-sync.actual_rpm).clamp(-max_drop,max_drop);
                let shaft=self.driveline_rpm();
                let actual_friction=((sync.actual_rpm-next).max(0.)/DT-free_drag*0.27/self.car.clutch.inertia).max(0.)*sync_inertia*crate::powertrain_clutch::RPM_TO_RAD;
                self.clutch.add_heat(self.car.clutch,actual_friction.min(friction),((sync.actual_rpm+next)*0.5-shaft).max(0.)*crate::powertrain_clutch::RPM_TO_RAD,DT);
                sync.actual_rpm=next;
                if self.cut==0{self.clutch.excess_rpm=(next-shaft).max(0.);self.previous_coupled_rpm=shaft;}
            }
            self.shift_sync=if self.cut==0{None}else{Some(sync)};
        }
        self.penalty = self.penalty.saturating_sub(1);
    }

    /// Timing readouts from crossed beams. Player times are relative to the
    /// staging beam, unlike the green-to-finish time used by the game rules.
    pub fn timing_value(&self, key: u32, rival: bool) -> f32 {
        let Some(result)=self.result else {return -1.};
        if rival {return self.rival_timing_value(key);}
        if result.foul!=0 {return -1.;}
        self.timing_readout(key,result.et,result.reaction,false)
    }

    /// The rival's existing authored timing profile is independent of the
    /// player's result. The presentation publishes it at the rival's beam.
    pub fn rival_timing_value(&self,key:u32)->f32 {
        self.timing_readout(key,self.rival_et,self.rival_reaction,true)
    }

    fn timing_readout(&self,key:u32,total:f32,rt:f32,rival:bool)->f32 {
        if key==0 {return rt;}
        let et=total-rt;
        let checkpoint=|i:usize| {
            if rival {et*(TIMING_METRES[i]/QUARTER_MILE).powf(2./3.)}
            else {self.timing[i]}
        };
        let trap=|end:f32,start:f32| if start>0. && end>start {20.1168/(end-start)}else{-1.};
        match key {1..=4=>checkpoint((key-1) as usize),5=>et,
            6=>trap(checkpoint(2),checkpoint(4)),7=>trap(et,checkpoint(5)),8=>total,_=>-1.}
    }

    /// Coupling target from the existing alpha gear-speed relation.
    pub fn coupling_target_rpm(&self)->f32{self.driveline_rpm()}
    pub fn clutch_torque(&self)->(f32,f32){(self.crank_demand_nm,self.transmitted_nm)}
    pub fn wheel_state(&self)->crate::powertrain_wheels::State{self.wheels}
    pub fn physical_wheels(&self)->bool{self.car.wheels.enabled}
    pub fn wheel_hardware(&self)->crate::powertrain_wheels::Hardware{self.car.wheels}
    pub fn wheel_asymmetry(&self)->f32{self.contact_asymmetry}
    pub fn coast_engine(&self)->crate::f_shutdown::CoastEngine{crate::f_shutdown::CoastEngine{inertia:self.car.clutch.inertia,idle_rpm:self.idle_rpm(),redline:self.car.redline}}
    pub fn wheel_wear(&self)->u8{self.wheels.wear(self.car.wheels)}
    pub fn internal_state(&self)->crate::powertrain_internals::State{self.internals}
    pub fn gear_state(&self)->crate::powertrain_gears::State{self.gears}
    pub fn axle_contact(&self)->[f32;2]{self.axle_contact}
    pub fn clutch_state(&self)->crate::powertrain_clutch::State{self.clutch}
    pub fn peak_temperatures(&self)->crate::powertrain_thermal::State{self.peak_heat}
    pub fn temperatures(&self)->crate::powertrain_thermal::State{self.car.heat}
    pub fn induction_voice_gain(&self)->f32{
        self.car.internals.boost_control.voice_gain(self.live_boost(),self.boost_target,self.car.boost_psi,self.car.induction_kind)
    }
    pub fn live_boost(&self)->f32{
        if self.phase==Phase::Racing||(self.car.wheels.enabled&&self.gear>0&&self.phase==Phase::Staged){self.boost}else{0.}
    }
    pub fn frame(&self) -> Frame {
        let elapsed = self.elapsed();
        let (shift_low, shift_high) = self.band();
        let phase = self.phase;
        let p = ((elapsed - self.rival_reaction) / (self.rival_et - self.rival_reaction)).clamp(0., 1.);
        Frame { tick: self.tick, phase,
            green: phase != Phase::Ready && self.staged_ticks() >= self.green_after
                && self.result.map_or(true, |r| r.foul == 0),
            rpm: self.rpm(), load: if self.car.wheels.enabled&&self.gear>0&&matches!(phase,Phase::Staged|Phase::Racing){self.engine_load}else{match phase {
                Phase::Ready|Phase::Staged if self.revised_launch&&self.gear==0 =>
                    if self.limiter_cut {0.05} else {0.12+0.78*self.throttle},
                Phase::Staged if self.revised_launch => self.throttle,
                Phase::Staged => 0.19,
                Phase::Racing if self.cut > 0 => 0.12,
                Phase::Racing if self.penalty > 0 => 0.71,
                Phase::Racing => self.throttle, _ => 0. }},
            speed: self.speed, distance: self.distance, rival_distance: QUARTER_MILE * p * p.sqrt(),
            shift_low, shift_high, elapsed, reaction: self.reaction, slip: self.slip,
            gear: self.gear as u32, result: self.result,
            engine_on: matches!(phase, Phase::Staged | Phase::Racing) || self.revised_launch&&phase==Phase::Ready,
            event: self.event, shift_grade: self.shift_grade }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CAR: CarSpec = CarSpec { id: "stock", name: "Stock", redline: 6500., drive: 0.66, engine_map:None, grip: -0.04,
        spread: 0.84, shift_lag: 0.034, power: 0., launch: 0., shift_window: 0., induction_kind:0, boost_psi:0., fuel_pump:1.34, fuel_injectors:1.29, fuel_demand_scale:1., cooling:crate::powertrain_thermal::Hardware::STOCK, heat:crate::powertrain_thermal::State::WARM, clutch:crate::powertrain_clutch::Hardware::UNLIMITED, gears:crate::powertrain_gears::Hardware::REFERENCE,internals:crate::powertrain_internals::Hardware::LEGACY,ecu:crate::powertrain_ecu::Calibration::LEGACY,wheels:crate::powertrain_wheels::Hardware::LEGACY };
    #[test]
    fn high_pressure_factory_engines_survive_race_card_and_ecu_bounds(){
        use crate::vehicle_platform::ModelId;
        for id in [ModelId::Accord18LxManual,ModelId::Accord18Sport20Manual,ModelId::CivicSi]{
            let car=id.model().factory_spec();
            let r=Race::new(13,car,50.,1.);
            assert_eq!(r.car.boost_psi,car.boost_psi);
            let card=crate::card_rewards::Effects{boost_multiplier:0.10,..Default::default()}.apply(car);
            assert!(card.boost_psi>car.boost_psi);
            let tuned=crate::powertrain_ecu::Calibration{enabled:true,tune:crate::powertrain_ecu::Tune{boost:120,..crate::powertrain_ecu::Tune::STOCK}}.apply(car);
            assert!(tuned.boost_psi>car.boost_psi);
            assert_eq!(Race::new(13,tuned,50.,1.).car.boost_psi,tuned.boost_psi);
            let bad=CarSpec{boost_psi:1000.,..car};
            assert_eq!(Race::new(13,bad,50.,1.).car.boost_psi,car.maximum_boost_psi());
        }
        let legacy=CarSpec{boost_psi:25.,..CAR};
        assert_eq!(Race::new(13,legacy,50.,1.).car.boost_psi,18.);
        assert_eq!(crate::card_rewards::Effects::default().apply(legacy).boost_psi,18.);
    }
    #[test]
    fn overloaded_gearbox_interrupts_a_pass_without_fake_clutch_slip(){
        let spec=CarSpec{gears:crate::powertrain_gears::Hardware{gearbox_nm:55.,gearbox_health:0.1,..CAR.gears},..CAR};
        let mut r=Race::new(7,spec,50.,1.);r.phase=Phase::Racing;r.gear=2;r.speed=12.;r.throttle=1.;
        for _ in 0..2400{r.integrate();if r.result.is_some(){break}}
        let result=r.result.expect("mechanical interruption");assert_eq!(result.foul,4);assert!(result.trap>0.);assert!(!result.won);assert_eq!(r.clutch.excess_rpm,0.);
    }
    #[test]
    fn gearing_changes_rpm_and_wheel_torque_but_not_engine_torque(){
        let short=CarSpec{gears:crate::powertrain_gears::Hardware{final_scale:1.12,..CAR.gears},..CAR};
        let (before,r0)=dyno_third_uncapped(CAR,4500.,1.);
        let (after,r1)=dyno_third_uncapped(short,4500.,1.);
        assert!((r1/r0-1.12).abs()<0.00001);assert!((before/r0-after/r1).abs()<0.001);
        let lossy=CarSpec{gears:crate::powertrain_gears::Hardware{mesh_eff:0.90,..CAR.gears},..CAR};
        assert!(dyno_third(lossy,4500.).0<dyno_third(CAR,4500.).0);
        let mut a=Race::new(7,CAR,50.,1.);a.gear=3;a.speed=15.;
        let mut b=Race::new(7,short,50.,1.);b.gear=3;b.speed=15.;
        assert!(b.driveline_rpm()>a.driveline_rpm());
        assert!(gear_limit(short,3)<gear_limit(CAR,3));
    }
    #[test]
    fn flywheel_inertia_changes_transient_rpm_not_steady_torque(){
        let profile=crate::f_garage::ClutchKind::Standard.profile();
        use crate::f_garage::RunningPartKind::*;
        let spec=|part:crate::f_garage::RunningPartKind|CarSpec{clutch:profile.hardware(1.,22.,part.flywheel_inertia()),..CAR};
        let light=spec(LightFlywheel);let normal=spec(StockFlywheel);let heavy=spec(HeavyFlywheel);
        assert!(light.clutch.inertia<normal.clutch.inertia&&normal.clutch.inertia<heavy.clutch.inertia);
        assert_eq!(dyno_third(light,4500.),dyno_third(heavy,4500.));
        let drive=|c|{let mut r=Race::new(5,c,30.,1.);r.configure_launch(true,0);for _ in 0..50{r.step_controlled(Action::None,0.65);}let high=r.rpm();for _ in 0..20{r.step_controlled(Action::None,0.);} (high,r.rpm())};
        let a=drive(light);let b=drive(heavy);
        assert!(a.0>b.0);assert!(a.0-a.1>b.0-b.1);
    }
    #[test]
    fn material_geometry_determines_nominal_capacity_and_hot_fade(){
        use crate::f_garage::ClutchKind::*;
        let o=Standard.profile();let c=Competition.profile();let d=Drag.profile();
        assert_eq!(Standard.capacity_nm(),420);assert_eq!(Reinforced.capacity_nm(),750);assert_eq!(Competition.capacity_nm(),1250);assert_eq!(Drag.capacity_nm(),2200);
        let h=|p:crate::powertrain_clutch::Profile|p.hardware(1.,22.,0.1089);
        let organic=h(o);let ceramic=h(c);
        assert!(organic.capacity(250.)/organic.nominal_nm<ceramic.capacity(250.)/ceramic.nominal_nm);
        assert_eq!(d.faces,4);assert!(c.assembly_kg<o.assembly_kg);
    }
    #[test]
    fn clutch_overload_engine_flare_recovers_and_does_not_make_tire_smoke(){
        use crate::powertrain_clutch::Hardware;
        let spec=CarSpec{clutch:Hardware{nominal_nm:120.,health:0.7,temperature:22.,..Hardware::UNLIMITED},..CAR};
        let mut weak=Race::new(7,spec,20.,1.);let mut strong=Race::new(7,CAR,20.,1.);
        for r in [&mut weak,&mut strong]{r.phase=Phase::Racing;r.gear=3;r.speed=14.;r.throttle=1.;}
        let rpm=weak.rpm();for _ in 0..90{weak.advance_car();strong.advance_car();}
        assert!(weak.rpm()>rpm+500.);assert!(weak.clutch.excess_rpm>1000.);assert!(weak.speed<strong.speed);
        assert_eq!(weak.frame().slip,0.);assert!(weak.clutch.energy_j>1000.);
        let before=weak.rpm();weak.step_controlled(Action::Shift,1.);assert!((weak.rpm()-before).abs()<400.);
        for _ in 0..15{let was=weak.rpm();weak.step_controlled(Action::None,1.);assert!((weak.rpm()-was).abs()<450.);}
        for _ in 0..240{weak.throttle=0.;weak.advance_car();}
        assert!(weak.clutch.excess_rpm<10.);
        assert!(weak.clutch.temperature>22.);
    }
    #[test]
    fn clutch_capacity_limits_output_without_adding_power(){
        use crate::powertrain_clutch::Hardware;
        let fit=|nominal_nm,health|CarSpec{clutch:Hardware{nominal_nm,health,temperature:22.,..Hardware::UNLIMITED},..CAR};
        let rpm=CAR.redline*0.7;
        let weak=fit(150.,1.);let good=fit(500.,1.);let worn=fit(500.,0.02);
        assert_eq!(dyno_third(good,rpm),dyno_third(CAR,rpm));
        assert!(dyno_third(weak,rpm).0<dyno_third(good,rpm).0);
        assert_eq!(dyno_third_loaded(weak,rpm,0.1),dyno_third_loaded(good,rpm,0.1));
        assert!(dyno_third(worn,rpm).0<dyno_third(good,rpm).0);
    }
    #[test]
    fn heat_and_fuel_are_joint_limits_not_additive_power_bonuses(){
        use crate::powertrain_thermal::{Hardware,State};
        let c=CarSpec{boost_psi:9.,induction_kind:1,fuel_pump:1.85,fuel_injectors:1.85,..CAR};
        let improved=CarSpec{cooling:Hardware{radiator:1.75,oil:1.85,charge:1.75},..c};
        assert_eq!(dyno_third(c,c.redline),dyno_third(improved,c.redline));
        let hot=CarSpec{heat:State{coolant:118.,oil:135.,intake:90.},..c};
        assert!(dyno_third(hot,c.redline).0<dyno_third(c,c.redline).0);
        // Engine protection reduces requested fuel instead of applying
        // two independent penalties for the same missing combustion load.
        assert!(fuel_delivery(hot,1.,9.,1.).0<fuel_delivery(c,1.,9.,1.).0);
        let fuel_limited=CarSpec{fuel_pump:1.10,fuel_injectors:1.05,..c};
        for t in 45..=120{let heated=CarSpec{heat:State{coolant:88.,oil:89.,intake:t as f32},..fuel_limited};assert!(dyno_third(heated,c.redline).0<=dyno_third(fuel_limited,c.redline).0+0.01);}
    }
    #[test]
    fn fuel_bottlenecks_reduce_loaded_output_but_not_part_throttle_or_na(){
        let stock=CarSpec{boost_psi:7.,induction_kind:1,..CAR};
        let pump=CarSpec{fuel_pump:1.85,..stock};
        let injectors=CarSpec{fuel_injectors:1.85,..stock};
        let both=CarSpec{fuel_pump:1.85,fuel_injectors:1.85,..stock};
        let rpm=stock.redline;
        let boost=boost_at(stock,rpm);
        let (_,a,pa)=fuel_delivery(stock,1.,boost,1.);
        let (_,b,pb)=fuel_delivery(pump,1.,boost,1.);
        let (_,c,pc)=fuel_delivery(injectors,1.,boost,1.);
        let (_,d,pd)=fuel_delivery(both,1.,boost,1.);
        assert!(a<b&&a<c&&b<d&&c<d);
        assert!(pa<1.&&pb==1.&&pa==pc&&pd==1.);
        assert_eq!(d,1.);
        assert!(dyno_third(both,rpm).0>dyno_third(stock,rpm).0);
        assert_eq!(fuel_delivery(stock,1.,boost,0.3).1,1.);
        assert_eq!(dyno_third(CAR,rpm),dyno_third(CarSpec{fuel_pump:1.85,fuel_injectors:1.85,..CAR},rpm));
        let (_,_,na)=play(CAR,16,0.90);let (_,_,na_both)=play(CarSpec{fuel_pump:1.85,fuel_injectors:1.85,..CAR},16,0.90);assert_eq!(na,na_both);
        let (_,_,restricted)=play(stock,16,0.90);let (_,_,supported)=play(both,16,0.90);assert!(restricted.et-supported.et>0.1);
    }
    #[test]
    fn induction_envelopes_are_distinct_smooth_and_spool_is_not_instant(){
        let turbo=CarSpec{induction_kind:1,boost_psi:7.,..CAR};
        let blower=CarSpec{induction_kind:2,boost_psi:5.,..CAR};
        assert!(boost_at(turbo,CAR.redline*0.35)<boost_at(blower,CAR.redline*0.35));
        assert!(boost_at(turbo,CAR.redline*0.8)>boost_at(blower,CAR.redline*0.8));
        for car in [turbo,blower]{
            for i in 0..1000{let u=i as f32/1000.;assert!((torque_envelope(car,u+0.001)-torque_envelope(car,u)).abs()<0.005);}
        }
        let mut r=Race::new(7,turbo,20.,1.);
        r.phase=Phase::Racing;r.gear=3;r.speed=CAPS[3]*turbo.spread*0.8;
        r.advance_car();let first=r.live_boost();assert!(first>0.&&first<1.);
        for _ in 0..120{r.advance_car();}
        let loaded=r.live_boost();assert!(loaded>first+2.);
        r.throttle=0.;for _ in 0..120{r.advance_car();}assert!(r.live_boost()<0.1);
    }
    fn play(car: CarSpec, delay: u32, shift: f32) -> (Vec<Action>, Vec<Frame>, ResultSlip) {
        let mut race = Race::new(7, car, 15.5, 1.);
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
    fn physical_fuel_consumes_mass_without_direct_power_bonus(){
        let base=CarSpec{wheels:crate::powertrain_wheels::Hardware{fuel_l:30.,..crate::powertrain_wheels::Hardware::FWD},..CAR};
        let lighter=CarSpec{wheels:crate::powertrain_wheels::Hardware{mass_kg:970.,front_weight:0.64,..base.wheels},..base};
        let rpm=base.redline*0.8;
        assert_eq!(dyno_third(base,rpm),dyno_third(lighter,rpm));
        let (inputs,_,slip)=play(base,16,0.858);let (_,_,light)=play(lighter,16,0.858);
        assert!(light.et<slip.et,"{} >= {}",light.et,slip.et);
        let mut r=Race::new(7,base,15.5,1.);for a in inputs{r.step(a);}
        let used=r.fuel_used_l();assert!(used>0.02&&used<1.,"fuel used {used}");
        assert!((base.wheels.mass_kg-r.wheel_hardware().mass_kg-used*crate::chassis::FUEL_KG_L).abs()<0.03);
        assert!((30.-r.wheel_hardware().fuel_l-used).abs()<0.002);
    }
    #[test]
    fn stock_clean_pass_beats_reference_rival_and_replays_exactly() {
        let (inputs, trace, slip) = play(CAR, 16, 0.858);
        assert!(slip.won, "{slip:?}");
        assert!((15.0..15.5).contains(&slip.et));
        assert_eq!(slip.clean_shifts, 5);
        let mut b = Race::new(7, CAR, 15.5, 1.);
        for (action, expected) in inputs.into_iter().zip(trace) { assert_eq!(b.step(action), expected); }
        assert_eq!(b.frame().distance, QUARTER_MILE);
        for rival in [false,true] {
            let times:Vec<_>=(1..=5).map(|key| b.timing_value(key,rival)).collect();
            assert!(times[0] > 0. && times.windows(2).all(|w|w[0]<w[1]));
            assert!((b.timing_value(0,rival)+times[4]-b.timing_value(8,rival)).abs()<0.00001);
            assert!(b.timing_value(6,rival)>0.);
            assert!(b.timing_value(7,rival)>b.timing_value(6,rival));
        }
        assert!((b.timing_value(8,false)-slip.et).abs()<0.00001);
        assert_eq!(Race::new(7,CAR,15.,1.).timing_value(1,false),-1.);

    }
    #[test]
    fn upshift_coasts_and_catches_in_the_existing_cut_window() {
        // Normal, worn, and fastest supported gearbox. Cover the grade
        // penalties and both the lifted and held throttle cases.
        for lag in [-0.12, 0.034, 0.3] {
            for (fraction, grade) in [(0.73, -1), (0.86, 0), (0.97, 1)] {
                for pedal in [0., 1.] {
                    for gear in 1..6 {
                        let mut race = Race::new(7, CarSpec { shift_lag: lag, ..CAR }, 20., 1.);
                        race.phase = Phase::Racing;
                        race.gear = gear;
                        race.speed = (fraction - 0.28) / 0.72 * CAPS[gear] * race.car.spread;
                        let before = race.rpm();
                        let first = race.step_controlled(Action::Shift, pedal);
                        let gap = before - race.driveline_rpm();
                        assert_eq!((first.gear, first.event, first.shift_grade), (gear as u32 + 1, 4, grade));
                        assert!(first.rpm < before && first.rpm > before - gap * 0.3);
                        let mut prev = first.rpm;
                        while race.cut > 0 {
                            let next = race.step_controlled(Action::None, pedal);
                            assert!(next.rpm + 0.01 >= race.driveline_rpm());
                            assert!((prev - next.rpm).abs() < gap * 0.5);
                            prev = next.rpm;
                        }
                        assert_eq!(race.rpm(), race.driveline_rpm());
                    }
                }
            }
        }
    }

    #[test]
    fn rev_sync_has_bounded_effect_on_beam_crossings_and_preserves_shift_scoring() {
        let (inputs, _, result) = play(CAR, 16, 0.858);
        let mut instant = Race::new(7, CAR, 15.5, 1.);
        for input in inputs {
            instant.step(input);
            instant.shift_sync = None;
        }
        let other=instant.frame().result.unwrap();
        assert_eq!(other.clean_shifts,result.clean_shifts);
        assert_eq!(other.foul,result.foul);
        assert_eq!(other.reaction,result.reaction);
        assert!((other.et-result.et).abs()<0.06, "{other:?} vs {result:?}");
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
    fn manual_neutral_can_meter_throttle_or_reach_redline_without_moving() {
        let mut race=Race::new(7,CAR,20.,1.);
        race.configure_launch(true,0);
        race.step_controlled(Action::Stage,0.);
        for _ in 0..150 {race.step_controlled(Action::None,0.38);}
        let partial=race.frame();
        assert!((2_000.0..6_000.0).contains(&partial.rpm));
        for _ in 0..150 {race.step_controlled(Action::None,1.);}
        assert_eq!(race.frame().rpm,CAR.redline);
        assert_eq!(race.frame().gear,0);
        assert_eq!(race.frame().speed,0.);
        assert_eq!(race.rollout_metres(),0.);
        for _ in 0..30 {race.step_controlled(Action::None,0.);}
        assert!(race.frame().rpm < CAR.redline - 500.);
    }

    #[test]
    fn two_step_holds_rpm_and_release_moves_before_the_beam() {
        let mut modern=Race::new(7,CAR,20.,1.);
        modern.configure_launch(true,4_200);
        let mut legacy=Race::new(7,CAR,20.,1.);
        for r in [&mut modern,&mut legacy] {
            r.step_controlled(Action::Stage,1.);
            while !r.frame().green {r.step_controlled(Action::None,1.);}
        }
        assert!((4_080.0..4_320.0).contains(&modern.frame().rpm));
        assert_eq!(modern.frame().gear,0);
        let a=modern.step_controlled(Action::Launch,1.);
        let b=legacy.step_controlled(Action::Launch,1.);
        assert_eq!(a.gear,1);
        assert!(a.speed>0. && modern.rollout_metres()>0.);
        assert_eq!(b.speed,0.);
        assert!(!modern.limiter_cut);
        let ticks_to_beam=|r:&mut Race| {
            let mut ticks=0;
            while r.frame().phase==Phase::Staged&&ticks<110 {r.step_controlled(Action::None,1.);ticks+=1;}
            assert_eq!(r.frame().phase,Phase::Racing);
            ticks
        };
        let modern_ticks=ticks_to_beam(&mut modern);
        let legacy_ticks=ticks_to_beam(&mut legacy);
        assert!(modern_ticks<legacy_ticks, "{modern_ticks} must be quicker than {legacy_ticks}");
        assert!(modern.frame().speed>1.);
    }

    #[test]
    fn strict_start_checks_motion_even_one_tick_before_green() {
        for strict in [false, true] {
            let mut race = Race::new(7, CAR, 20., 1.);
            race.configure_launch(true, 0);
            race.configure_strict_launch_motion(strict);
            race.step_controlled(Action::Stage, 0.);
            while race.staged_ticks() + 2 < race.green_after {
                let frame = race.step_controlled(Action::None, 1.);
                assert_eq!(frame.speed, 0.); // Free revs in neutral.
            }
            let frame = race.step_controlled(Action::Launch, 1.);
            if strict {
                assert_eq!(frame.result.unwrap().foul, 1);
                assert_eq!(race.rollout_metres(), 0.);
            } else {
                assert_eq!(frame.phase, Phase::Staged);
                assert!(race.rollout_metres() > 0.);
                assert!(race.rollout_metres() < STAGING_BEAM_M);
            }
        }

        let mut race = Race::new(7, CAR, 20., 1.);
        race.configure_launch(true, 0);
        race.configure_strict_launch_motion(true);
        race.step_controlled(Action::Stage, 0.);
        let parked = race.step_controlled(Action::Launch, 0.);
        assert_eq!(parked.gear, 1); // Selecting a gear without motion is legal.
        assert_eq!(parked.speed, 0.);
        while race.staged_ticks() + 1 < race.green_after {
            assert_eq!(race.step_controlled(Action::None, 0.).phase, Phase::Staged);
        }
        let frame = race.step_controlled(Action::None, 1.);
        assert!(frame.green && frame.speed > 0. && frame.result.is_none());
        while race.frame().phase == Phase::Staged { race.step_controlled(Action::None, 1.); }
        assert_eq!(race.frame().phase, Phase::Racing);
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

#[cfg(test)]
mod torque_envelope_tests{
    use super::*;
    #[test]
    fn smooth_i4_envelope_has_a_peak_and_no_discontinuous_falloff(){
        let peak=smooth_torque(0.70);
        assert!(peak>smooth_torque(0.40));
        assert!(peak>smooth_torque(1.0));
        for i in 20..1000{
            let a=i as f32/1000.;
            assert!((smooth_torque(a+0.001)-smooth_torque(a)).abs()<0.002);
        }
        let rpm=crate::civic::STOCK.redline;
        let a=dyno_third(crate::civic::STOCK,rpm*0.69).0;
        let b=dyno_third(crate::civic::STOCK,rpm*0.70).0;
        assert!((a-b).abs()<a*0.01);
    }
}

#[cfg(test)]
mod stroker_tests{
    use super::*;
    #[test]fn stroker_demand_is_limited_by_fuel_hardware(){
        let base=crate::CARS[0];
        let stock=CarSpec{internals:crate::powertrain_internals::Hardware{enabled:true,crank_enabled:true,..crate::powertrain_internals::Hardware::LEGACY},fuel_pump:1.34,fuel_injectors:1.29,boost_psi:7.,induction_kind:1,..base};
        let long=CarSpec{internals:crate::powertrain_internals::Hardware{stroke_ratio:1.15,..stock.internals},..stock};
        let full=CarSpec{fuel_pump:2.5,fuel_injectors:2.5,..long};
        let (req_a,supply_a,_)=fuel_delivery(stock,1.,7.,1.);
        let (req_b,supply_b,_)=fuel_delivery(long,1.,7.,1.);
        assert!(req_b>req_a&&supply_b<supply_a);
        assert!(pressure_factor(full,7.,1.,1.)>pressure_factor(long,7.,1.,1.));
        assert!((pressure_factor(long,0.,0.5,1.)/pressure_factor(stock,0.,0.5,1.)-1.15).abs()<0.001);
    }
}

#[cfg(test)]
mod valvetrain_dyno_tests {
    use super::*;
    #[test]
    fn valvetrain_realized_charge_is_shared_by_dyno_and_fuel(){
        use crate::powertrain_internals::Hardware;
        let base=crate::CARS[0];
        let stock=CarSpec{internals:Hardware{enabled:true,valve_enabled:true,..Hardware::LEGACY},..base};
        for rpm in [2500.,4000.,base.redline]{assert_eq!(dyno_third(base,rpm),dyno_third(stock,rpm));}
        let high=CarSpec{internals:Hardware{head_flow:1.25,head_rpm:9600.,cam_charge:[0.88,1.02,1.22],cam_rpm:9500.,..stock.internals},..stock};
        assert!(dyno_third(high,2500.).0<dyno_third(stock,2500.).0);
        assert!(dyno_third(high,base.redline).0>dyno_third(stock,base.redline).0);
        assert_eq!(high.redline,stock.redline);
        let weak=CarSpec{boost_psi:7.,induction_kind:1,fuel_pump:1.34,fuel_injectors:1.29,..high};
        let full=CarSpec{fuel_pump:2.5,fuel_injectors:2.5,..weak};
        assert!(pressure_factor(full,7.,1.,1.)>pressure_factor(weak,7.,1.,1.));
        assert!(fuel_delivery(weak,1.,7.,1.).0>fuel_delivery(CarSpec{internals:stock.internals,..weak},1.,7.,1.).0);
    }
}

#[cfg(test)]
mod intake_dyno_tests {
    use super::*;
    use crate::powertrain_internals::Hardware;
    #[test]
    fn intake_flow_changes_dyno_and_fuel_together() {
        let h=Hardware{enabled:true,valve_enabled:true,intake_enabled:true,head_flow:1.25,head_rpm:9600.,cam_charge:[0.88,1.02,1.22],cam_rpm:9500.,..Hardware::LEGACY};
        let base=CarSpec{internals:h,fuel_pump:2.5,fuel_injectors:2.5,boost_psi:7.,induction_kind:1,..crate::CARS[0]};
        let better=CarSpec{internals:Hardware{intake_charge:[0.91,1.015,1.10],intake_flow:1.30,intake_pressure:2.50,..h},..base};
        let rpm=base.redline;
        assert!(dyno_third(better,rpm).0>dyno_third(base,rpm).0);
        assert!(fuel_delivery(better,1.,7.,1.).0>fuel_delivery(base,1.,7.,1.).0);
        let limited=CarSpec{fuel_pump:1.34,fuel_injectors:1.29,..better};
        assert!(pressure_factor(limited,7.,1.,1.)<pressure_factor(better,7.,1.,1.));
        assert!(dyno_third(better,2500.).0<dyno_third(base,2500.).0);
    }
}
