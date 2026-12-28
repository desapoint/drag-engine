//! Drag racing rules and audio DSP independent of operating system and UI.
pub mod audio;
pub mod civic;
pub mod championship;
pub mod f_tree;
pub mod f_run;
pub mod f_garage;
pub mod workshop;
pub mod f_shutdown;
pub mod brake_parts;
pub mod chassis;
pub mod chassis_tuning;
pub mod f_draft;
pub mod driver_progress;
pub mod campaign;
pub mod economy;
pub mod card_rewards;
pub mod run_progression;
mod f_browser;
mod f_market;
pub mod vehicle_rank;
pub mod progression;
pub mod race;
pub mod powertrain_thermal;
pub mod powertrain_clutch;
pub mod powertrain_gears;
pub mod driveline;
pub mod vehicle_platform;
pub mod platform_workshop;
pub mod platform_upgrade;
pub mod powertrain_transmission;
pub mod powertrain_wheels;
pub mod wheelie;
pub mod powertrain_internals;
pub mod powertrain_airpath;
pub mod powertrain_service;
pub mod powertrain_boost;
pub mod powertrain_ecu;
mod bridge;

use race::CarSpec;

pub const CARS: [CarSpec; 2] = [
    CarSpec { id:"turbo-i4", name:"Kestrel 2.0T", redline:7100.0, drive:0.672, engine_map:None, grip:0.06,
        spread:0.86, shift_lag:0.024, power:0.0, launch:0.0, shift_window:0.0, induction_kind:0, boost_psi:0., fuel_pump:1.34, fuel_injectors:1.29, fuel_demand_scale:1., cooling:powertrain_thermal::Hardware::STOCK, heat:powertrain_thermal::State::WARM, clutch:powertrain_clutch::Hardware::UNLIMITED, gears:powertrain_gears::Hardware::REFERENCE, internals:powertrain_internals::Hardware::LEGACY,ecu:powertrain_ecu::Calibration::LEGACY,wheels:powertrain_wheels::Hardware::LEGACY },
    CarSpec { id:"crossplane-v8", name:"Ironwood 5.0", redline:6500.0, drive:0.69, engine_map:None, grip:-0.018,
        spread:0.91, shift_lag:0.039, power:0.0, launch:0.0, shift_window:0.0, induction_kind:0, boost_psi:0., fuel_pump:1.34, fuel_injectors:1.29, fuel_demand_scale:1., cooling:powertrain_thermal::Hardware::STOCK, heat:powertrain_thermal::State::WARM, clutch:powertrain_clutch::Hardware::UNLIMITED, gears:powertrain_gears::Hardware::REFERENCE, internals:powertrain_internals::Hardware::LEGACY,ecu:powertrain_ecu::Calibration::LEGACY,wheels:powertrain_wheels::Hardware::LEGACY },
];

pub fn career_car(c: &progression::Campaign) -> CarSpec {
    let mut car = CARS[c.car.min(1) as usize];
    let tune = c.tuning();
    car.power += tune[0];
    car.grip += tune[1];
    car.shift_window += tune[2];
    car.launch += tune[3];
    car
}

/// Existing alpha session entry points, shared by the legacy bridge and native client.
pub mod session {
    pub use crate::f_browser::{de_f_configure_route, de_f_configure_starter_route, de_f_configure_starter_economy, de_f_starter_preview, de_f_launch_model, de_f_reward_model,
        de_f_status, de_f_action, de_f_tick, de_f_frame, de_f_vehicle_stat, de_f_dyno, de_f_dyno_with_heat, dyno_live_hardware, dyno_live_values, de_f_slip, de_f_rival_timing, de_f_runoff, de_f_instrument_mask, de_f_instrument, de_f_progression_start, de_f_driver_start, de_f_driver_xp, de_f_driver_last, de_f_driver_level};
}
