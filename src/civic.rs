//! First local slice: a Civic EK-inspired fixture, not a calibrated OEM trim.
use crate::{
    audio::{Audio, Exhaust},
    race::{Action, CarSpec, Frame, Phase, Race, ResultSlip, TICK_HZ},
};
use std::{fs, io::{self, BufWriter, Write}, path::Path};

pub const SAMPLE_RATE: u32 = 48_000;
pub const SEED: u32 = 123;
const ENGINE: u32 = 4;
pub(crate) const STOCK: CarSpec = CarSpec {
    id: "civic-ek-fixture",
    name: "Civic EK-inspired 1.6 I4",
    redline: 6_900.,
    drive: 0.51,
    engine_map:None,
    grip: -0.035,
    spread: 0.82,
    shift_lag: 0.06,
    power: 0.,
    launch: 0.,
    shift_window: 0., induction_kind:0, boost_psi:0., fuel_pump:1.34, fuel_injectors:1.29, fuel_demand_scale:1., cooling:crate::powertrain_thermal::Hardware::STOCK, heat:crate::powertrain_thermal::State::WARM, clutch:crate::powertrain_clutch::Hardware::UNLIMITED, gears:crate::powertrain_gears::Hardware::REFERENCE,internals:crate::powertrain_internals::Hardware::LEGACY,ecu:crate::powertrain_ecu::Calibration::LEGACY,wheels:crate::powertrain_wheels::Hardware::LEGACY,
};
pub const FACTORY_STYLE: Exhaust = Exhaust {
    length_m: 2.35,
    reflection: -0.44,
    attenuation_hz: 670.,
    transmission: 0.61,
};
pub const FREER_FLOW: Exhaust = Exhaust {
    length_m: 2.15,
    reflection: -0.25,
    attenuation_hz: 2_050.,
    transmission: 0.83,
};

pub struct Pass {
    pub frames: Vec<Frame>,
    pub result: ResultSlip,
}

/// Reference driver: reaction and shift target are fixed for reproducibility.
pub fn reference_pass(seed: u32) -> Option<Pass> {
    reference_pass_for(seed, STOCK, 5)
}

pub(crate) fn reference_pass_for(seed: u32, car: CarSpec, forward_gears: u32) -> Option<Pass> {
    reference_pass_with_traction(seed,car,forward_gears,false)
}
pub(crate) fn reference_pass_with_traction(seed:u32,car:CarSpec,forward_gears:u32,traction:bool)->Option<Pass>{
    let mut frames=Vec::new();
    let result=run_reference(seed,car,forward_gears,traction,false,|frame|frames.push(frame))?;
    Some(Pass{frames,result})
}
pub(crate) fn reference_result_with_traction(seed:u32,car:CarSpec,forward_gears:u32,traction:bool)->Option<ResultSlip>{
    run_reference(seed,car,forward_gears,traction,false,|_|{})
}
pub(crate) fn reference_result_model_shift(seed:u32,car:CarSpec,forward_gears:u32,traction:bool)->Option<ResultSlip>{
    run_reference(seed,car,forward_gears,traction,true,|_|{})
}
fn run_reference(seed:u32,car:CarSpec,forward_gears:u32,traction:bool,model_shift:bool,mut record:impl FnMut(Frame))->Option<ResultSlip>{
    if !(1..=7).contains(&forward_gears) || (forward_gears==7&&(!car.gears.exact_gearset.is_some_and(|g|g.valid())||car.gears.transmission.forward_gears!=7)) || !car.redline.is_finite() {
        return None;
    }
    let mut race = Race::new(seed, car, 19., 1.);
    if traction {race.configure_traction_feedback();}
    if model_shift {race.configure_shift_assist(true);}
    if car.wheels.enabled{race.configure_launch(true,0);race.configure_strict_launch_motion(true);}
    let mut green_tick = None;
    for _ in 0..(96 * TICK_HZ) {
        let prior = race.frame();
        if prior.event == 2 {
            green_tick = Some(prior.tick);
        }
        let input = match prior.phase {
            Phase::Ready => Action::Stage,
            Phase::Staged if prior.gear==0&&green_tick.is_some_and(|g| prior.tick - g >= 14) => Action::Launch,
            Phase::Racing if !model_shift&&prior.gear < forward_gears && prior.rpm >= car.redline * 0.858 && race.assisted_shift_ready(car.redline * 0.858) => Action::Shift,
            _ => Action::None,
        };
        let frame = if car.wheels.enabled{race.step_controlled(input,1.)}else{race.step(input)};
        record(frame);
        if let Some(result) = frame.result {return Some(result);}
    }
    None
}

fn render(frames: &[Frame], exhaust: Exhaust) -> Vec<i16> {
    let mut engine = Audio::new(SAMPLE_RATE, ENGINE);
    assert!(engine.set_exhaust(exhaust));
    // A/B is the isolated engine/exhaust stem: no starter, tire or UI layers.
    engine.set_mix(0.84, 0.);
    let per_tick = (SAMPLE_RATE / TICK_HZ) as usize;
    let mut out = Vec::with_capacity(per_tick * frames.len());
    let to_pcm = |v: f32| (v.clamp(-1., 1.) * 32_767.).round() as i16;
    for f in frames {
        engine.update(f.rpm, f.load, f.slip, f.engine_on, 0);
        out.extend((0..per_tick).map(|_| to_pcm(engine.sample())));
    }
    // Drain the pending pressure response after the final frame, with no new pulses.
    out.extend((0..SAMPLE_RATE / 5).map(|_| to_pcm(engine.sample())));
    out
}

fn write_wav(path: &Path, pcm: &[i16]) -> io::Result<()> {
    let bytes = u32::try_from(pcm.len() * 2).expect("bounded WAV size");
    let mut file = BufWriter::new(fs::File::create(path)?);
    file.write_all(b"RIFF")?;
    file.write_all(&(36 + bytes).to_le_bytes())?;
    file.write_all(b"WAVEfmt ")?;
    file.write_all(&16u32.to_le_bytes())?;
    for word in [1u16, 1] {
        file.write_all(&word.to_le_bytes())?;
    }
    file.write_all(&SAMPLE_RATE.to_le_bytes())?;
    file.write_all(&(SAMPLE_RATE * 2).to_le_bytes())?;
    for word in [2u16, 16] {
        file.write_all(&word.to_le_bytes())?;
    }
    file.write_all(b"data")?;
    file.write_all(&bytes.to_le_bytes())?;
    for sample in pcm {
        file.write_all(&sample.to_le_bytes())?;
    }
    file.flush()
}

pub fn export(directory: &Path) -> io::Result<ResultSlip> {
    let pass = reference_pass(SEED)
        .filter(|p| p.result.foul == 0)
        .ok_or_else(|| io::Error::other("reference pass did not finish cleanly"))?;
    let a = render(&pass.frames, FACTORY_STYLE);
    let b = render(&pass.frames, FREER_FLOW);
    fs::create_dir_all(directory)?;
    write_wav(&directory.join("A-factory-style.wav"), &a)?;
    write_wav(&directory.join("B-freer-flow.wav"), &b)?;
    let mut combined = a;
    combined.resize(combined.len() + SAMPLE_RATE as usize, 0);
    combined.extend(&b);
    write_wav(&directory.join("Civic-EK-A-then-B.wav"), &combined)?;
    let mut csv = BufWriter::new(fs::File::create(directory.join("telemetry.csv"))?);
    writeln!(csv, "tick,seconds,phase,event,gear,rpm,load,speed_mps,distance_m,slip,engine_on")?;
    for f in &pass.frames {
        writeln!(csv, "{},{:.6},{},{},{},{:.3},{:.4},{:.4},{:.4},{:.4},{}",
            f.tick, f.tick as f64 / TICK_HZ as f64, f.phase as u32, f.event, f.gear,
            f.rpm, f.load, f.speed, f.distance, f.slip, u8::from(f.engine_on))?;
    }
    csv.flush()?;
    Ok(pass.result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::race::QUARTER_MILE;

    #[test]
    fn civic_reference_pass_finishes_and_repeats_exactly() {
        let x = reference_pass(SEED).unwrap();
        let y = reference_pass(SEED).unwrap();
        assert_eq!(x.frames, y.frames);
        assert_eq!(x.result, y.result);
        assert_eq!(x.result.foul, 0);
        assert_eq!(x.frames.last().unwrap().distance, QUARTER_MILE);
        assert!((13.0..26.0).contains(&x.result.et));
        assert!((2..=4).contains(&x.result.clean_shifts));
        assert_eq!(x.result.reaction, 15. / TICK_HZ as f32);
    }

    #[test]
    fn exhaust_changes_acoustics_without_changing_the_pass() {
        let x = reference_pass(SEED).unwrap();
        let a = render(&x.frames, FACTORY_STYLE);
        let b = render(&x.frames, FREER_FLOW);
        assert_eq!(a.len(), b.len());
        assert_eq!(a, render(&x.frames, FACTORY_STYLE));
        assert_eq!(b, render(&x.frames, FREER_FLOW));
        assert_ne!(a, b);
        for pcm in [&a, &b] {
            let peak = pcm.iter().map(|v| (*v as i32).abs()).max().unwrap();
            assert!(peak > 300 && peak < 32_000, "{peak}");
        }
        assert_eq!(x.frames, reference_pass(SEED).unwrap().frames);
    }

    #[test]
    fn exhaust_rejects_nonfinite_and_out_of_bounds() {
        let mut a = Audio::new(SAMPLE_RATE, ENGINE);
        assert!(!a.set_exhaust(Exhaust { length_m: f32::NAN, ..FACTORY_STYLE }));
        assert!(!a.set_exhaust(Exhaust { reflection: 1., ..FACTORY_STYLE }));
        assert!(a.set_exhaust(FACTORY_STYLE));
    }
}
