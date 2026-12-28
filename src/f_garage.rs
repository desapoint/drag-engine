//! Run-local garage rules. All balance values are supplied by the caller.
use crate::{race::CarSpec,f_shutdown::{Runoff,Thermal},economy::{self,EconomyVersion,parts as dollar}};

pub const COMPONENTS: usize = 5;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(usize)]
pub enum Component { Engine, Gearbox, Clutch, Tires, Fluids }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Policy {
    pub starting_credits: u32,
    pub job_credits: u32,
    pub job_ticks: u32,
    pub ticks_per_day: u32,
    pub service_ticks: u32,
    pub prices: [u32; COMPONENTS],
    pub standard_ticks: u32,
    pub express_ticks: u32,
    pub express_cost: u32,
    /// Condition points removed on completing an ordinary pass.
    pub wear_per_pass: [u8; COMPONENTS],
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Order { pub component: Component, pub ready_at: u64 }

/// First part-level family. Values are adjustable alpha fixtures, not OEM
/// ratings. The legacy component pool is retained for deterministic old logs.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum ClutchKind { Standard=1, Reinforced=2, OtherGearbox=3, Competition=4, Drag=5 }
impl ClutchKind {
    pub fn from_id(id:u32)->Option<Self>{match id{1=>Some(Self::Standard),2=>Some(Self::Reinforced),3=>Some(Self::OtherGearbox),4=>Some(Self::Competition),5=>Some(Self::Drag),_=>None}}
    pub fn compatible(self)->bool { self!=Self::OtherGearbox }
    pub fn profile(self)->crate::powertrain_clutch::Profile{
        use crate::powertrain_clutch::Profile;
        // Calibrated synthetic assemblies; these are not OEM measured forces.
        let (friction,kinetic_ratio,clamp_n,inner_m,outer_m,faces,assembly_kg,fade_start,fade_end,heat_capacity,wear_energy_j)=match self{
            Self::Standard=>(0.34,0.86,6862.745,0.06,0.12,2,6.5,135.,300.,6400.,90_000.),
            Self::Reinforced=>(0.37,0.88,11261.262,0.06,0.12,2,7.2,155.,325.,7000.,115_000.),
            Self::OtherGearbox=>(0.40,0.82,4444.444,0.06,0.12,2,6.5,175.,350.,6500.,125_000.),
            Self::Competition=>(0.46,0.82,14302.06,0.065,0.125,2,5.3,210.,390.,6100.,145_000.),
            Self::Drag=>(0.43,0.84,15047.88,0.06,0.11,4,9.5,230.,420.,8500.,180_000.),
        };
        Profile{friction,kinetic_ratio,clamp_n,inner_m,outer_m,faces,assembly_kg,fade_start,fade_end,heat_capacity,wear_energy_j}
    }
    pub fn capacity_nm(self)->u32{self.profile().torque_nm().round() as u32}
    pub fn price(self,base:u32)->u32{match self{Self::Standard=>base,Self::Reinforced=>base+12,Self::OtherGearbox=>base+19,Self::Competition=>base+35,Self::Drag=>base+60}}
    pub fn wear_reduction(self)->u8{match self{Self::Reinforced=>5,Self::Competition=>7,Self::Drag=>8,_=>0}}
    pub fn engagement_lag(self)->f32{match self{Self::Reinforced=>0.025,Self::Competition=>0.035,Self::Drag=>0.045,_=>0.}}
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClutchPart { pub id:u16, pub kind:ClutchKind, pub health:u8 }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClutchOrder { pub part:ClutchPart, pub ready_at:u64 }
const MAX_CLUTCH_INVENTORY:usize=512;


/// Physical axle-set replacements: explicit fitment and behavior. These are
/// alpha fixture parameters, not measured OEM tire or brake ratings.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum RunningPartKind { Street=1, Drag=2, EnduranceTire=3, OtherRim=4,
    StandardBrake=5, SprintBrake=6, EnduranceBrake=7, OtherMount=8, NaturallyAspirated=9, StreetTurbo=10, RootsSupercharger=11, OtherManifold=12, StockPump=13, HighFlowPump=14, OtherPump=15, StockInjectors=16, HighFlowInjectors=17, OtherInjectors=18, StockRadiator=19, LargeRadiator=20, StockOilCooling=21, OilCooler=22, StockChargeCooling=23, Intercooler=24, OtherRadiator=25, OtherOilCooler=26, OtherIntercooler=27, StockFlywheel=28, LightFlywheel=29, HeavyFlywheel=30, OtherFlywheel=31, StockGearbox=32, ReinforcedGearbox=33, CloseGearbox=34, DragGearbox=35, OtherTransmission=36, StockDifferential=37, HelicalDifferential=38, PlatedDifferential=39, ShortDifferential=40, LongDifferential=41, OtherDifferential=42, FrontPadsStock=43, FrontPadsSprint=44, FrontPadsEndurance=45, FrontRotorStock=46, FrontRotorSprint=47, FrontRotorEndurance=48, FrontCaliperStock=49, FrontCaliperSprint=50, FrontCaliperEndurance=51, RearPadsStock=52, RearPadsSprint=53, RearPadsEndurance=54, RearRotorStock=55, RearRotorSprint=56, RearRotorEndurance=57, RearCaliperStock=58, RearCaliperSprint=59, RearCaliperEndurance=60, StockSuspension=61, StreetCoilovers=62, DragCoilovers=63, StockRims=64, ForgedRims=65, SteelRims=66, OtherRims=67, StockBlock=68, ReinforcedBlock=69, DragBlock=70, OtherBlock=71, StockPistonRods=72, ForgedPistonRods=73, DragPistonRods=74, OtherPistonRods=75, StockCrank=76, ForgedCrank=77, LightCrank=78, StrokerCrank=79, StrokerPistonRods=80, OtherCrank=81, StockHead=82, SportHead=83, DragHead=84, OtherHead=85, StockCam=86, TorqueCam=87, StreetCam=88, HighRpmCam=89, OtherCam=90, StockEcu=91, ProgrammableEcu=92, OtherEcu=93, StockIgnition=94, SportIgnition=95, DragIgnition=96, OtherIgnition=97, StockIntakeManifold=98, TorqueIntakeManifold=99, StreetIntakeManifold=100, DragIntakeManifold=101, OtherIntakeManifold=102, StockAirDuct=103, ColdAirDuct=104, DragAirDuct=105, OtherAirDuct=106, StockHeader=107, TorqueHeader=108, DragHeader=109, OtherHeader=110, StockExhaustLine=111, SportExhaustLine=112, DragExhaustLine=113, OtherExhaustLine=114, StockOilPump=115, SportOilPump=116, DragOilPump=117, OtherOilPump=118, StockOilPan=119, BaffledOilPan=120, DragOilPan=121, OtherOilPan=122, StockWaterPump=123, SportWaterPump=124, ElectricWaterPump=125, OtherWaterPump=126, StockCoolantCircuit=127, SportCoolantCircuit=128, DragCoolantCircuit=129, OtherCoolantCircuit=130, StockTiming=131, SportTiming=132, DragTiming=133, OtherTiming=134, StockWastegate=135, SportWastegate=136, DragWastegate=137, OtherWastegate=138, RecircBov=139, AtmosphericBov=140, FlutterBov=141, OtherBov=142, NoNitrous=143, StreetNitrous=144, DragNitrous=145, OtherNitrous=146, StockHalfshafts=147, StreetHalfshafts=148, SportHalfshafts=149, DragHalfshafts=150, OtherHalfshafts=151, AdjustableDifferential=152, LockedSpool=153, WeldedDifferential=154, WeldedLongDifferential=155, StockInterior=180,StrippedInterior=181,LightInterior=182,StockTank=183,SmallTank=184,FuelCell=185,NoCage=186,StreetCage=187,RaceCage=188,StockSeat=189,RaceSeat=190,StockBelt=191,RaceHarness=192,StockPanels=193,LightPanels=194,NoParachute=195,DragParachute=196,StockWing=197,LightWing=198,SportTire16=199,WideDragTire15=200,SportRim16=201,WideDragRim15=202,BigFrontPad=203,BigFrontRotor=204,BigFrontCaliper=205, BuiltStockGearbox=210, BuiltCloseGearbox=211, BuiltReinforcedGearbox=212 }
impl RunningPartKind {
    pub fn from_id(id:u32)->Option<Self>{match id{1=>Some(Self::Street),2=>Some(Self::Drag),3=>Some(Self::EnduranceTire),4=>Some(Self::OtherRim),5=>Some(Self::StandardBrake),6=>Some(Self::SprintBrake),7=>Some(Self::EnduranceBrake),8=>Some(Self::OtherMount),9=>Some(Self::NaturallyAspirated),10=>Some(Self::StreetTurbo),11=>Some(Self::RootsSupercharger),12=>Some(Self::OtherManifold),13=>Some(Self::StockPump),14=>Some(Self::HighFlowPump),15=>Some(Self::OtherPump),16=>Some(Self::StockInjectors),17=>Some(Self::HighFlowInjectors),18=>Some(Self::OtherInjectors),19=>Some(Self::StockRadiator),20=>Some(Self::LargeRadiator),21=>Some(Self::StockOilCooling),22=>Some(Self::OilCooler),23=>Some(Self::StockChargeCooling),24=>Some(Self::Intercooler),25=>Some(Self::OtherRadiator),26=>Some(Self::OtherOilCooler),27=>Some(Self::OtherIntercooler),28=>Some(Self::StockFlywheel),29=>Some(Self::LightFlywheel),30=>Some(Self::HeavyFlywheel),31=>Some(Self::OtherFlywheel),32=>Some(Self::StockGearbox),33=>Some(Self::ReinforcedGearbox),34=>Some(Self::CloseGearbox),35=>Some(Self::DragGearbox),36=>Some(Self::OtherTransmission),37=>Some(Self::StockDifferential),38=>Some(Self::HelicalDifferential),39=>Some(Self::PlatedDifferential),40=>Some(Self::ShortDifferential),41=>Some(Self::LongDifferential),42=>Some(Self::OtherDifferential),43=>Some(Self::FrontPadsStock),44=>Some(Self::FrontPadsSprint),45=>Some(Self::FrontPadsEndurance),46=>Some(Self::FrontRotorStock),47=>Some(Self::FrontRotorSprint),48=>Some(Self::FrontRotorEndurance),49=>Some(Self::FrontCaliperStock),50=>Some(Self::FrontCaliperSprint),51=>Some(Self::FrontCaliperEndurance),52=>Some(Self::RearPadsStock),53=>Some(Self::RearPadsSprint),54=>Some(Self::RearPadsEndurance),55=>Some(Self::RearRotorStock),56=>Some(Self::RearRotorSprint),57=>Some(Self::RearRotorEndurance),58=>Some(Self::RearCaliperStock),59=>Some(Self::RearCaliperSprint),60=>Some(Self::RearCaliperEndurance),61=>Some(Self::StockSuspension),62=>Some(Self::StreetCoilovers),63=>Some(Self::DragCoilovers),64=>Some(Self::StockRims),65=>Some(Self::ForgedRims),66=>Some(Self::SteelRims),67=>Some(Self::OtherRims),68=>Some(Self::StockBlock),69=>Some(Self::ReinforcedBlock),70=>Some(Self::DragBlock),71=>Some(Self::OtherBlock),72=>Some(Self::StockPistonRods),73=>Some(Self::ForgedPistonRods),74=>Some(Self::DragPistonRods),75=>Some(Self::OtherPistonRods),76=>Some(Self::StockCrank),77=>Some(Self::ForgedCrank),78=>Some(Self::LightCrank),79=>Some(Self::StrokerCrank),80=>Some(Self::StrokerPistonRods),81=>Some(Self::OtherCrank),82=>Some(Self::StockHead),83=>Some(Self::SportHead),84=>Some(Self::DragHead),85=>Some(Self::OtherHead),86=>Some(Self::StockCam),87=>Some(Self::TorqueCam),88=>Some(Self::StreetCam),89=>Some(Self::HighRpmCam),90=>Some(Self::OtherCam),91=>Some(Self::StockEcu),92=>Some(Self::ProgrammableEcu),93=>Some(Self::OtherEcu),94=>Some(Self::StockIgnition),95=>Some(Self::SportIgnition),96=>Some(Self::DragIgnition),97=>Some(Self::OtherIgnition),98=>Some(Self::StockIntakeManifold),99=>Some(Self::TorqueIntakeManifold),100=>Some(Self::StreetIntakeManifold),101=>Some(Self::DragIntakeManifold),102=>Some(Self::OtherIntakeManifold),103=>Some(Self::StockAirDuct),104=>Some(Self::ColdAirDuct),105=>Some(Self::DragAirDuct),106=>Some(Self::OtherAirDuct),107=>Some(Self::StockHeader),108=>Some(Self::TorqueHeader),109=>Some(Self::DragHeader),110=>Some(Self::OtherHeader),111=>Some(Self::StockExhaustLine),112=>Some(Self::SportExhaustLine),113=>Some(Self::DragExhaustLine),114=>Some(Self::OtherExhaustLine),115=>Some(Self::StockOilPump),116=>Some(Self::SportOilPump),117=>Some(Self::DragOilPump),118=>Some(Self::OtherOilPump),119=>Some(Self::StockOilPan),120=>Some(Self::BaffledOilPan),121=>Some(Self::DragOilPan),122=>Some(Self::OtherOilPan),123=>Some(Self::StockWaterPump),124=>Some(Self::SportWaterPump),125=>Some(Self::ElectricWaterPump),126=>Some(Self::OtherWaterPump),127=>Some(Self::StockCoolantCircuit),128=>Some(Self::SportCoolantCircuit),129=>Some(Self::DragCoolantCircuit),130=>Some(Self::OtherCoolantCircuit),131=>Some(Self::StockTiming),132=>Some(Self::SportTiming),133=>Some(Self::DragTiming),134=>Some(Self::OtherTiming),135=>Some(Self::StockWastegate),136=>Some(Self::SportWastegate),137=>Some(Self::DragWastegate),138=>Some(Self::OtherWastegate),139=>Some(Self::RecircBov),140=>Some(Self::AtmosphericBov),141=>Some(Self::FlutterBov),142=>Some(Self::OtherBov),143=>Some(Self::NoNitrous),144=>Some(Self::StreetNitrous),145=>Some(Self::DragNitrous),146=>Some(Self::OtherNitrous),147=>Some(Self::StockHalfshafts),148=>Some(Self::StreetHalfshafts),149=>Some(Self::SportHalfshafts),150=>Some(Self::DragHalfshafts),151=>Some(Self::OtherHalfshafts),152=>Some(Self::AdjustableDifferential),153=>Some(Self::LockedSpool),154=>Some(Self::WeldedDifferential),155=>Some(Self::WeldedLongDifferential),180=>Some(Self::StockInterior),181=>Some(Self::StrippedInterior),182=>Some(Self::LightInterior),183=>Some(Self::StockTank),184=>Some(Self::SmallTank),185=>Some(Self::FuelCell),186=>Some(Self::NoCage),187=>Some(Self::StreetCage),188=>Some(Self::RaceCage),189=>Some(Self::StockSeat),190=>Some(Self::RaceSeat),191=>Some(Self::StockBelt),192=>Some(Self::RaceHarness),193=>Some(Self::StockPanels),194=>Some(Self::LightPanels),195=>Some(Self::NoParachute),196=>Some(Self::DragParachute),197=>Some(Self::StockWing),198=>Some(Self::LightWing),199=>Some(Self::SportTire16),200=>Some(Self::WideDragTire15),201=>Some(Self::SportRim16),202=>Some(Self::WideDragRim15),203=>Some(Self::BigFrontPad),204=>Some(Self::BigFrontRotor),205=>Some(Self::BigFrontCaliper),210=>Some(Self::BuiltStockGearbox),211=>Some(Self::BuiltCloseGearbox),212=>Some(Self::BuiltReinforcedGearbox),_=>None}}
    pub fn compatible(self)->bool{!matches!(self,Self::OtherRim|Self::OtherMount|Self::OtherManifold|Self::OtherPump|Self::OtherInjectors|Self::OtherRadiator|Self::OtherOilCooler|Self::OtherIntercooler|Self::OtherFlywheel|Self::OtherTransmission|Self::OtherDifferential|Self::OtherRims|Self::OtherBlock|Self::OtherPistonRods|Self::OtherCrank|Self::OtherHead|Self::OtherCam|Self::OtherEcu|Self::OtherIgnition|Self::OtherIntakeManifold|Self::OtherAirDuct|Self::OtherHeader|Self::OtherExhaustLine|Self::OtherOilPump|Self::OtherOilPan|Self::OtherWaterPump|Self::OtherCoolantCircuit|Self::OtherTiming|Self::OtherWastegate|Self::OtherBov|Self::OtherNitrous|Self::OtherHalfshafts)}
    pub fn fitment_part(self)->bool{(199..=205).contains(&(self as u8))}
    pub fn big_brake(self)->bool{matches!(self,Self::BigFrontPad|Self::BigFrontRotor|Self::BigFrontCaliper)}
    pub fn rim_dimensions(self)->crate::chassis_tuning::Rim{use crate::chassis_tuning::{Rim,STOCK_RIM};match self{
        Self::ForgedRims=>Rim{mass:5.4,inertia:0.22,..STOCK_RIM},
        Self::SteelRims=>Rim{mass:9.5,inertia:0.39,..STOCK_RIM},
        Self::OtherRims=>Rim{inches:17,width_in:8.,barrel_mm:362.,bolt_100:false,mass:9.,inertia:0.40},
        Self::SportRim16=>Rim{inches:16,width_in:7.,barrel_mm:352.,bolt_100:true,mass:7.2,inertia:0.36},
        Self::WideDragRim15=>Rim{inches:15,width_in:8.,barrel_mm:320.,bolt_100:true,mass:6.4,inertia:0.28},_=>STOCK_RIM}}
    pub fn tire_dimensions(self)->crate::chassis_tuning::Tire{use crate::chassis_tuning::{Tire,STOCK_TIRE};match self{
        Self::SportTire16=>Tire{bead_in:16,width_mm:205,aspect:50,rim_min:6.,rim_max:7.5,radius_m:0.292,grip:1.06,mass_delta:0.8,inertia_delta:0.06},
        Self::WideDragTire15=>Tire{bead_in:15,width_mm:225,aspect:50,rim_min:7.,rim_max:8.5,radius_m:0.290,grip:1.22,mass_delta:1.5,inertia_delta:0.12},
        Self::OtherRim=>Tire{bead_in:17,width_mm:215,aspect:45,..STOCK_TIRE},_=>STOCK_TIRE}}
    pub fn rotor_diameter(self)->f32{if self.big_brake(){300.}else if self.brake_slot().is_some_and(|slot|slot>=3){240.}else{262.}}
    pub fn chassis_part(self)->bool{(180..=198).contains(&(self as u8))}
    pub fn chassis_delta_kg(self)->f32{match self{Self::StockInterior=>0.0,Self::StrippedInterior=>-48.0,Self::LightInterior=>-66.0,Self::StockTank=>0.0,Self::SmallTank=>-5.0,Self::FuelCell=>4.0,Self::NoCage=>0.0,Self::StreetCage=>24.0,Self::RaceCage=>38.0,Self::StockSeat=>0.0,Self::RaceSeat=>-7.0,Self::StockBelt=>0.0,Self::RaceHarness=>2.0,Self::StockPanels=>0.0,Self::LightPanels=>-21.0,Self::NoParachute=>0.0,Self::DragParachute=>8.0,Self::StockWing=>0.0,Self::LightWing=>3.0,_=>0.}}
    pub fn tank_spec(self)->(f32,f32){match self{Self::SmallTank=>(20.,0.20),Self::FuelCell=>(12.,0.15),_=>(45.,0.20)}}
    pub fn halfshafts(self)->bool{(147..=151).contains(&(self as u8))}
    /// Maximum sustained torque of one CV axle in the synthetic FWD fixture.
    pub fn shaft_rating(self)->f32{match self{Self::StockHalfshafts=>1600.,Self::StreetHalfshafts=>2300.,Self::SportHalfshafts=>3400.,Self::DragHalfshafts=>5200.,_=>0.}}
    pub fn boost_control(self)->bool{(135..=146).contains(&(self as u8))}
    pub fn service(self)->bool{(115..=134).contains(&(self as u8))}
    pub fn airpath(self)->bool{(103..=114).contains(&(self as u8))}
    pub fn intake_manifold(self)->bool{(98..=102).contains(&(self as u8))}
    /// Low/mid/high runner resonance and relative flow ceiling; provisional fixture.
    /// Pressure is the normalized absolute manifold pressure rating.
    pub fn intake_profile(self)->([f32;3],f32,f32){match self{
        Self::TorqueIntakeManifold=>([1.07,1.025,0.94],1.04,1.65),
        Self::StreetIntakeManifold=>([0.99,1.04,1.055],1.16,1.95),
        Self::DragIntakeManifold=>([0.91,1.015,1.10],1.30,2.50),
        _=>([1.;3],1.06,1.60)}}
    pub fn ignition(self)->bool{(94..=97).contains(&(self as u8))}
    /// Relative combustion pressure and recharge-frequency limits, not OEM coil ratings.
    pub fn ignition_profile(self)->(f32,f32){match self{Self::SportIgnition=>(1.65,8500.),Self::DragIgnition=>(2.25,10500.),_=>(1.27,7400.)}}
    pub fn ecu(self)->bool{(91..=93).contains(&(self as u8))}
    pub fn internals(self)->bool{(68..=90).contains(&(self as u8))}
    pub fn valvetrain(self)->bool{(82..=90).contains(&(self as u8))}
    pub fn head(self)->bool{(82..=85).contains(&(self as u8))}
    /// Relative flow ceiling and mechanical engine-speed rating, alpha fixture.
    pub fn head_profile(self)->(f32,f32){match self{Self::SportHead=>(1.12,8250.),Self::DragHead=>(1.25,9600.),_=>(1.03,7400.)}}
    /// Low/mid/high relative charge request and mechanical speed rating.
    pub fn cam_profile(self)->([f32;3],f32){match self{Self::TorqueCam=>([1.10,1.03,0.91],7400.),Self::StreetCam=>([0.98,1.06,1.12],8250.),Self::HighRpmCam=>([0.88,1.02,1.22],9500.),_=>([1.;3],7400.)}}
    pub fn crank(self)->bool{matches!(self,Self::StockCrank|Self::ForgedCrank|Self::LightCrank|Self::StrokerCrank|Self::OtherCrank)}
    pub fn long_stroke(self)->bool{matches!(self,Self::StrokerCrank|Self::StrokerPistonRods)}
    /// Torque rating, stroke ratio and polar inertia of the crank (alpha fixture).
    pub fn crank_profile(self)->(f32,f32,f32){match self{Self::ForgedCrank=>(850.,1.,0.11),Self::LightCrank=>(1050.,1.,0.08),Self::StrokerCrank=>(900.,1.15,0.125),_=>(420.,1.,0.10)}}
    pub fn internal_profile(self)->(f32,f32,f32){match self{
        Self::StockBlock=>(340.,0.,0.),Self::ReinforcedBlock=>(650.,0.,0.),Self::DragBlock=>(1050.,0.,0.),
        Self::StockPistonRods=>(0.,300.,7400.),Self::ForgedPistonRods=>(0.,610.,8500.),Self::DragPistonRods=>(0.,1000.,10000.),Self::StrokerPistonRods=>(0.,820.,8600.),_=>(0.,0.,0.)}}
    pub fn suspension(self)->bool{(61..=63).contains(&(self as u8))}
    pub fn rims(self)->bool{(64..=67).contains(&(self as u8))||matches!(self,Self::SportRim16|Self::WideDragRim15)}
    /// Per-wheel rim mass and polar inertia; same stock tire and brake fit envelope.
    pub fn rim_profile(self)->(f32,f32){let r=self.rim_dimensions();(r.mass,r.inertia)}
    /// Effective pitch natural frequency (rad/s), damping ratio, CG height and camber degrees.
    pub fn suspension_profile(self)->(f32,f32,f32,f32){match self{Self::StreetCoilovers=>(9.,0.85,0.44,1.2),Self::DragCoilovers=>(6.,1.05,0.46,0.25),_=>(0.,1.,0.48,0.)}}
    pub fn axle_brake(self)->bool{(43..=60).contains(&(self as u8))||self.big_brake()}
    pub fn brake_slot(self)->Option<usize>{if self.big_brake(){Some(self as usize-203)}else{self.axle_brake().then(|| (self as usize-43)/3)}}
    pub fn brake_grade(self)->usize{if self.big_brake(){3}else if self.axle_brake(){(self as usize-43)%3}else{0}}
    pub fn brake(self)->bool{(5..=8).contains(&(self as u8))}
    pub fn induction(self)->bool{(9..=12).contains(&(self as u8))}
    pub fn fuel(self)->bool{(13..=18).contains(&(self as u8))}
    pub fn flywheel(self)->bool{(28..=31).contains(&(self as u8))}
    pub fn flywheel_mass(self)->f32{match self{Self::StockFlywheel=>8.,Self::LightFlywheel=>4.8,Self::HeavyFlywheel=>10.8,_=>0.}}
    pub fn flywheel_inertia(self)->f32{let radius:f32=match self{Self::StockFlywheel=>0.165,Self::LightFlywheel=>0.155,Self::HeavyFlywheel=>0.168,_=>0.};0.5*self.flywheel_mass()*radius*radius}
    pub fn cooling(self)->bool{(19..=27).contains(&(self as u8))}
    pub fn cooling_capacity(self)->f32{match self{Self::StockRadiator|Self::StockOilCooling|Self::StockChargeCooling=>1.,Self::LargeRadiator=>1.75,Self::OilCooler=>1.85,Self::Intercooler=>1.75,_=>0.}}
    pub fn gearbox(self)->bool{(32..=36).contains(&(self as u8))||self.built_gearbox()}
    pub fn built_gearbox(self)->bool{(210..=212).contains(&(self as u8))}
    pub fn manual_build_result(self)->Option<Self>{match self{Self::StockGearbox=>Some(Self::BuiltStockGearbox),Self::CloseGearbox=>Some(Self::BuiltCloseGearbox),Self::ReinforcedGearbox=>Some(Self::BuiltReinforcedGearbox),_=>None}}
    pub fn differential(self)->bool{(37..=42).contains(&(self as u8))||self.advanced_differential()}
    pub fn advanced_differential(self)->bool{(152..=155).contains(&(self as u8))}
    pub fn welded(self)->bool{matches!(self,Self::WeldedDifferential|Self::WeldedLongDifferential)}
    pub fn locked(self)->bool{self.welded()||self==Self::LockedSpool}
    pub fn weld_result(self)->Option<Self>{match self{Self::StockDifferential=>Some(Self::WeldedDifferential),Self::LongDifferential=>Some(Self::WeldedLongDifferential),_=>None}}
    pub fn differential_coupling(self,preset:u8)->(f32,f32){match self{Self::AdjustableDifferential=>[(1.35,15.),(2.5,70.),(6.,240.)][usize::from(preset.min(2))],Self::PlatedDifferential=>(4.,140.),_=> (self.differential_profile().3,0.)}}
    pub fn gearbox_profile(self)->([f32;6],f32,f32,f32){match self{
        Self::StockGearbox=>([1.;6],600.,0.96,0.),
        Self::ReinforcedGearbox=>([1.;6],1050.,0.95,0.015),
        Self::CloseGearbox=>([1.,1.04,1.09,1.12,1.10,1.],950.,0.955,0.),
        Self::BuiltStockGearbox=>([1.;6],1800.,0.96,0.),
        Self::BuiltCloseGearbox=>([1.,1.04,1.09,1.12,1.10,1.],1800.,0.955,0.),
        Self::BuiltReinforcedGearbox=>([1.;6],1800.,0.95,0.015),
        Self::DragGearbox=>([1.04,1.03,1.01,1.,0.97,1.],1800.,0.95,-0.015),
        _=>([1.;6],0.,0.96,0.)
    }}
    pub fn differential_profile(self)->(f32,f32,f32,f32){match self{
        Self::StockDifferential=>(1.,5000.,0.97,1.),
        Self::HelicalDifferential=>(1.,6500.,0.968,3.),
        Self::PlatedDifferential=>(1.,10000.,0.96,4.),
        Self::ShortDifferential=>(1.12,6500.,0.965,3.),
        Self::LongDifferential=>(0.90,6500.,0.968,1.),
        Self::AdjustableDifferential=>(1.,10000.,0.96,2.5),
        Self::LockedSpool=>(1.,12000.,0.965,8.),
        Self::WeldedDifferential=>(1.,5000.,0.965,8.),
        Self::WeldedLongDifferential=>(0.90,6500.,0.963,8.),
        _=>(1.,0.,0.97,1.)
    }}
    pub fn family(self)->usize{if self.chassis_part(){match self{Self::StockInterior=>45,Self::StrippedInterior=>45,Self::LightInterior=>45,Self::StockTank=>46,Self::SmallTank=>46,Self::FuelCell=>46,Self::NoCage=>47,Self::StreetCage=>47,Self::RaceCage=>47,Self::StockSeat=>48,Self::RaceSeat=>48,Self::StockBelt=>49,Self::RaceHarness=>49,Self::StockPanels=>50,Self::LightPanels=>50,Self::NoParachute=>51,Self::DragParachute=>51,Self::StockWing=>52,Self::LightWing=>52,_=>unreachable!()}}else if self.halfshafts(){38}else if self.boost_control(){35+(self as usize-135)/4}else if self.service(){30+(self as usize-115)/4}else if self.airpath(){27+(self as usize-103)/4}else if self.intake_manifold(){26}else if self.ignition(){25}else if self.ecu(){24}else if self.valvetrain(){if self.head(){22}else{23}}else if self.crank(){21}else if self.internals(){if (self as u8)<72{19}else{20}}else if self.suspension(){17}else if self.rims(){18}else if let Some(slot)=self.brake_slot(){11+slot}else if self.gearbox(){9}else if self.differential(){10}else if self.flywheel(){8}else if self.cooling(){match self{Self::StockRadiator|Self::LargeRadiator|Self::OtherRadiator=>5,Self::StockOilCooling|Self::OilCooler|Self::OtherOilCooler=>6,_=>7}}else if self.fuel(){if (self as u8)<16{3}else{4}}else if self.induction(){2}else{usize::from(self.brake())}}
    /// Capacity relative to the installed workshop package's naturally aspirated full-load fuel target.
    pub fn fuel_capacity(self)->f32{match self{Self::StockPump=>1.34,Self::HighFlowPump=>1.85,Self::StockInjectors=>1.29,Self::HighFlowInjectors=>1.85,_=>0.}}
    pub fn boost_psi(self)->f32{match self{Self::StreetTurbo=>7.,Self::RootsSupercharger=>5.,_=>0.}}
    pub fn induction_wear(self)->u8{match self{Self::StreetTurbo=>3,Self::RootsSupercharger=>2,_=>0}}
    pub fn engine_wear(self)->i16{match self{Self::StreetTurbo=>2,Self::RootsSupercharger=>1,_=>0}}
    pub fn induction_kind(self)->u8{match self{Self::StreetTurbo=>1,Self::RootsSupercharger=>2,_=>0}}
    pub fn price(self,base:u32)->u32{if self.fitment_part(){return match self{Self::SportTire16=>34,Self::WideDragTire15=>48,Self::SportRim16=>58,Self::WideDragRim15=>64,Self::BigFrontPad=>12,Self::BigFrontRotor=>24,Self::BigFrontCaliper=>39,_=>unreachable!()}}if self.chassis_part(){return match self{Self::StockInterior=>15,Self::StrippedInterior=>10,Self::LightInterior=>58,Self::StockTank=>26,Self::SmallTank=>34,Self::FuelCell=>62,Self::NoCage=>12,Self::StreetCage=>68,Self::RaceCage=>115,Self::StockSeat=>20,Self::RaceSeat=>46,Self::StockBelt=>12,Self::RaceHarness=>38,Self::StockPanels=>35,Self::LightPanels=>112,Self::NoParachute=>10,Self::DragParachute=>86,Self::StockWing=>15,Self::LightWing=>45,_=>unreachable!()}}if self.halfshafts(){return [32,48,70,102,65][self as usize-147]}if self.boost_control(){return [20,34,51,42,18,31,36,30,10,56,85,70][self as usize-135]}if self.service(){return [24,39,58,52,20,35,52,45,25,42,64,56,18,30,44,40,29,46,64,55][self as usize-115]}if self.airpath(){return [20,32,46,42,32,54,76,70,35,56,80,72][self as usize-103]}if self.intake_manifold(){return match self{Self::StockIntakeManifold=>26,Self::TorqueIntakeManifold=>39,Self::StreetIntakeManifold=>53,Self::DragIntakeManifold=>72,_=>55}}if self.ignition(){return match self{Self::StockIgnition=>18,Self::SportIgnition=>31,Self::DragIgnition=>49,_=>40}}if self.ecu(){return match self{Self::StockEcu=>24,Self::ProgrammableEcu=>78,_=>65}}if self.internals(){return match self{Self::StockBlock=>58,Self::ReinforcedBlock=>99,Self::DragBlock=>155,Self::StockPistonRods=>48,Self::ForgedPistonRods=>86,Self::DragPistonRods=>135,Self::StockCrank=>68,Self::ForgedCrank=>115,Self::LightCrank=>145,Self::StrokerCrank=>145,Self::StrokerPistonRods=>105,Self::StockHead=>48,Self::SportHead=>82,Self::DragHead=>120,Self::StockCam=>32,Self::TorqueCam=>48,Self::StreetCam=>60,Self::HighRpmCam=>78,_=>110}}if self.axle_brake(){return crate::brake_parts::fitted_price(self.brake_slot().unwrap(),self.brake_grade())}if self.suspension()||self.rims(){return match self{Self::StockSuspension=>32,Self::StreetCoilovers=>52,Self::DragCoilovers=>67,Self::StockRims=>24,Self::ForgedRims=>55,Self::SteelRims=>18,_=>44}}base.saturating_add(match self{Self::Street|Self::StandardBrake=>0,Self::Drag|Self::SprintBrake=>12,Self::EnduranceTire|Self::EnduranceBrake=>8,Self::NaturallyAspirated=>0,Self::StreetTurbo=>72,Self::RootsSupercharger=>60,Self::OtherManifold=>82,Self::StockPump|Self::StockInjectors=>0,Self::HighFlowPump=>25,Self::HighFlowInjectors=>34,Self::StockRadiator|Self::StockOilCooling|Self::StockChargeCooling=>0,Self::LargeRadiator=>25,Self::OilCooler=>22,Self::Intercooler=>32,Self::StockFlywheel=>0,Self::LightFlywheel=>22,Self::HeavyFlywheel=>12,Self::StockGearbox|Self::StockDifferential=>0,Self::ReinforcedGearbox=>34,Self::CloseGearbox=>45,Self::DragGearbox=>73,Self::BuiltStockGearbox=>47,Self::BuiltCloseGearbox=>84,Self::BuiltReinforcedGearbox=>77,Self::HelicalDifferential=>32,Self::PlatedDifferential=>58,Self::ShortDifferential=>47,Self::LongDifferential=>28,Self::AdjustableDifferential=>79,Self::LockedSpool=>91,Self::WeldedDifferential=>0,Self::WeldedLongDifferential=>28,_=>18})}
    /// Longitudinal grip multiplier (same tire grip for launch and shutdown).
    pub fn grip_factor(self)->f32{match self{Self::Drag=>1.18,Self::EnduranceTire=>0.96,Self::SportTire16|Self::WideDragTire15=>self.tire_dimensions().grip,_=>1.0}}
    /// Bite multiplier, maximum heat-fade loss fraction, cooling multiplier.
    pub fn brake_profile(self)->(f32,f32,f32){match self{Self::SprintBrake=>(1.2,0.72,1.0),Self::EnduranceBrake=>(0.95,0.30,1.30),_=>(1.,0.60,1.)}}
    pub fn brake_wear(self)->u8{match self{Self::SprintBrake=>5,Self::EnduranceBrake=>2,_=>3}}
    pub fn tire_wear(self,base:u8)->u8{match self{Self::Drag|Self::WideDragTire15=>base.saturating_add(3),Self::EnduranceTire=>base.saturating_sub(3),_=>base}}
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RunningPart { pub id:u16,pub kind:RunningPartKind,pub health:u8 }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RunningPartOrder { pub part:RunningPart,pub ready_at:u64 }
const MAX_RUNNING_INVENTORY:usize=512;
const BRAKE_BASE_PRICE:u32=30;

#[derive(Debug, Eq, PartialEq)]
pub enum Error { InvalidPolicy, InEvent, InsufficientCredits, NoReplacement, InventoryFull }

/// A purchased part reserved for a workshop intervention; cannot be sold or fitted twice.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ReservedPart { Generic(Component), Clutch(ClutchPart), Running(RunningPart), RunningPair(RunningPart,RunningPart), RunningTriple(RunningPart,RunningPart,RunningPart) }

#[derive(Clone)]
pub struct Garage {
    economy: EconomyVersion,
    policy: Policy,
    credits: u32,
    now: u64,
    health: [u8; COMPONENTS],
    stock: [u16; COMPONENTS],
    orders: Vec<Order>,
    in_event: bool,
    fitted_clutch:ClutchPart, parked_clutch:ClutchPart,
    clutch_temperature:[f32;2],last_clutch_overload:[f32;2],
    clutch_spares:Vec<ClutchPart>, clutch_orders:Vec<ClutchOrder>, next_clutch_id:u32,
    fitted_running:[RunningPart;39], parked_running:[RunningPart;39],
    chassis_enabled:bool, chassis_parts:[[RunningPart;8];2], fuel_l:[f32;2],
    shaft_enabled:bool,shaft_fatigue:[f32;2],boost_enabled:bool,boost_fatigue:[[f32;4];2],nitrous_remaining:[f32;2],nitrous_auto:[bool;2],service_enabled:bool,service_fatigue:[[f32;5];2],airpath_enabled:bool,airpath_fatigue:[[f32;3];2],intake_enabled:bool,intake_fatigue:[f32;2], ignition_enabled:bool, ignition_fatigue:[f32;2], ecu_enabled:bool, ecu_tune:[crate::powertrain_ecu::Tune;2],
    internal_enabled:bool, crank_enabled:bool, valvetrain_enabled:bool, internal_fatigue:[[f32;5];2],
    differential_enabled:bool,differential_setup:[u8;2],suspension_setup:[u8;2],suspension_custom:[Option<crate::chassis_tuning::SuspensionTune>;2],split_brakes:[bool;2], axle_thermal:[[Thermal;2];2], axle_wear:[[f32;6];2],
    gear_temperatures:[[f32;2];2],gear_fatigue:[[f32;2];2],tire_temperature:[[f32;4];2],brake_slip_wear_remainder:[f32;2],
    thermal:[Thermal;2], heat:[crate::powertrain_thermal::State;2], chassis:[u8;2],
    running_spares:Vec<RunningPart>, running_orders:Vec<RunningPartOrder>, next_running_id:u32,
    reserved_clutches:usize,reserved_running:usize,workshop_pricing:bool,
    remembered_kits:Vec<crate::workshop::RunningKit>,reserved_parts:Vec<ReservedPart>,

}

impl Garage {
    pub fn new(policy: Policy) -> Result<Self, Error> {
        Self::new_with_economy(policy, EconomyVersion::LegacyCredits)
    }
    /// Explicit internal constructor: no saved session or gameplay API selects
    /// DollarV1 until transaction and journal migration is complete.
    pub(crate) fn new_with_economy(policy: Policy, economy: EconomyVersion) -> Result<Self,Error>{
        if policy.job_ticks == 0 || policy.job_ticks >= policy.ticks_per_day
            || policy.service_ticks == 0 || policy.service_ticks >= policy.ticks_per_day
            || policy.express_ticks == 0 || policy.express_ticks >= policy.standard_ticks
        {
            return Err(Error::InvalidPolicy);
        }
        Ok(Self { economy, policy, credits: policy.starting_credits, now: 0, health: [100; COMPONENTS],
            stock: [0; COMPONENTS], orders: Vec::new(), in_event: false,
            fitted_clutch:ClutchPart{id:1,kind:ClutchKind::Standard,health:100},
            parked_clutch:ClutchPart{id:2,kind:ClutchKind::Standard,health:100},
            clutch_spares:Vec::new(),clutch_orders:Vec::new(),next_clutch_id:3,clutch_temperature:[22.;2],last_clutch_overload:[0.;2],gear_temperatures:[[22.;2];2],gear_fatigue:[[0.;2];2],tire_temperature:[[22.;4];2],brake_slip_wear_remainder:[0.;2],
            internal_enabled:false,crank_enabled:false,valvetrain_enabled:false,shaft_enabled:false,shaft_fatigue:[0.;2],boost_enabled:false,boost_fatigue:[[0.;4];2],nitrous_remaining:[0.;2],nitrous_auto:[true;2],service_enabled:false,service_fatigue:[[0.;5];2],airpath_enabled:false,airpath_fatigue:[[0.;3];2],intake_enabled:false,intake_fatigue:[0.;2],ignition_enabled:false,ignition_fatigue:[0.;2],ecu_enabled:false,ecu_tune:[crate::powertrain_ecu::Tune::STOCK;2],internal_fatigue:[[0.;5];2],differential_enabled:false,differential_setup:[1;2],suspension_setup:[0;2],suspension_custom:[None;2],split_brakes:[false;2],axle_thermal:[[Thermal::default();2];2],axle_wear:[[0.;6];2],thermal:[Thermal::default();2],heat:[crate::powertrain_thermal::State::COLD;2],chassis:[100;2],
            chassis_enabled:false,chassis_parts:[[RunningPart{id:65100,kind:RunningPartKind::StockInterior,health:100},RunningPart{id:65101,kind:RunningPartKind::StockTank,health:100},RunningPart{id:65102,kind:RunningPartKind::NoCage,health:100},RunningPart{id:65103,kind:RunningPartKind::StockSeat,health:100},RunningPart{id:65104,kind:RunningPartKind::StockBelt,health:100},RunningPart{id:65105,kind:RunningPartKind::StockPanels,health:100},RunningPart{id:65106,kind:RunningPartKind::NoParachute,health:100},RunningPart{id:65107,kind:RunningPartKind::StockWing,health:100}],[RunningPart{id:65108,kind:RunningPartKind::StockInterior,health:100},RunningPart{id:65109,kind:RunningPartKind::StockTank,health:100},RunningPart{id:65110,kind:RunningPartKind::NoCage,health:100},RunningPart{id:65111,kind:RunningPartKind::StockSeat,health:100},RunningPart{id:65112,kind:RunningPartKind::StockBelt,health:100},RunningPart{id:65113,kind:RunningPartKind::StockPanels,health:100},RunningPart{id:65114,kind:RunningPartKind::NoParachute,health:100},RunningPart{id:65115,kind:RunningPartKind::StockWing,health:100}]],fuel_l:[30.;2],
            fitted_running:[RunningPart{id:1,kind:RunningPartKind::Street,health:100},RunningPart{id:2,kind:RunningPartKind::StandardBrake,health:100},RunningPart{id:65000,kind:RunningPartKind::NaturallyAspirated,health:100},RunningPart{id:65002,kind:RunningPartKind::StockPump,health:100},RunningPart{id:65003,kind:RunningPartKind::StockInjectors,health:100},RunningPart{id:65006,kind:RunningPartKind::StockRadiator,health:100},RunningPart{id:65007,kind:RunningPartKind::StockOilCooling,health:100},RunningPart{id:65008,kind:RunningPartKind::StockChargeCooling,health:100},RunningPart{id:65012,kind:RunningPartKind::StockFlywheel,health:100},RunningPart{id:65014,kind:RunningPartKind::StockGearbox,health:100},RunningPart{id:65015,kind:RunningPartKind::StockDifferential,health:100},RunningPart{id:65018,kind:RunningPartKind::FrontPadsStock,health:100},RunningPart{id:65019,kind:RunningPartKind::FrontRotorStock,health:100},RunningPart{id:65020,kind:RunningPartKind::FrontCaliperStock,health:100},RunningPart{id:65021,kind:RunningPartKind::RearPadsStock,health:100},RunningPart{id:65022,kind:RunningPartKind::RearRotorStock,health:100},RunningPart{id:65023,kind:RunningPartKind::RearCaliperStock,health:100},RunningPart{id:65030,kind:RunningPartKind::StockSuspension,health:100},RunningPart{id:65031,kind:RunningPartKind::StockRims,health:100},RunningPart{id:65034,kind:RunningPartKind::StockBlock,health:100},RunningPart{id:65035,kind:RunningPartKind::StockPistonRods,health:100},RunningPart{id:65038,kind:RunningPartKind::StockCrank,health:100},RunningPart{id:65040,kind:RunningPartKind::StockHead,health:100},RunningPart{id:65041,kind:RunningPartKind::StockCam,health:100},RunningPart{id:65044,kind:RunningPartKind::StockEcu,health:100},RunningPart{id:65046,kind:RunningPartKind::StockIgnition,health:100},RunningPart{id:65048,kind:RunningPartKind::StockIntakeManifold,health:100},RunningPart{id:65050,kind:RunningPartKind::StockAirDuct,health:100},RunningPart{id:65052,kind:RunningPartKind::StockHeader,health:100},RunningPart{id:65054,kind:RunningPartKind::StockExhaustLine,health:100},RunningPart{id:65056,kind:RunningPartKind::StockOilPump,health:100},RunningPart{id:65058,kind:RunningPartKind::StockOilPan,health:100},RunningPart{id:65060,kind:RunningPartKind::StockWaterPump,health:100},RunningPart{id:65062,kind:RunningPartKind::StockCoolantCircuit,health:100},RunningPart{id:65064,kind:RunningPartKind::StockTiming,health:100},RunningPart{id:65066,kind:RunningPartKind::StockWastegate,health:100},RunningPart{id:65068,kind:RunningPartKind::RecircBov,health:100},RunningPart{id:65070,kind:RunningPartKind::NoNitrous,health:100},RunningPart{id:65072,kind:RunningPartKind::StockHalfshafts,health:100}],
            parked_running:[RunningPart{id:3,kind:RunningPartKind::Street,health:100},RunningPart{id:4,kind:RunningPartKind::StandardBrake,health:100},RunningPart{id:65001,kind:RunningPartKind::NaturallyAspirated,health:100},RunningPart{id:65004,kind:RunningPartKind::StockPump,health:100},RunningPart{id:65005,kind:RunningPartKind::StockInjectors,health:100},RunningPart{id:65009,kind:RunningPartKind::StockRadiator,health:100},RunningPart{id:65010,kind:RunningPartKind::StockOilCooling,health:100},RunningPart{id:65011,kind:RunningPartKind::StockChargeCooling,health:100},RunningPart{id:65013,kind:RunningPartKind::StockFlywheel,health:100},RunningPart{id:65016,kind:RunningPartKind::StockGearbox,health:100},RunningPart{id:65017,kind:RunningPartKind::StockDifferential,health:100},RunningPart{id:65024,kind:RunningPartKind::FrontPadsStock,health:100},RunningPart{id:65025,kind:RunningPartKind::FrontRotorStock,health:100},RunningPart{id:65026,kind:RunningPartKind::FrontCaliperStock,health:100},RunningPart{id:65027,kind:RunningPartKind::RearPadsStock,health:100},RunningPart{id:65028,kind:RunningPartKind::RearRotorStock,health:100},RunningPart{id:65029,kind:RunningPartKind::RearCaliperStock,health:100},RunningPart{id:65032,kind:RunningPartKind::StockSuspension,health:100},RunningPart{id:65033,kind:RunningPartKind::StockRims,health:100},RunningPart{id:65036,kind:RunningPartKind::StockBlock,health:100},RunningPart{id:65037,kind:RunningPartKind::StockPistonRods,health:100},RunningPart{id:65039,kind:RunningPartKind::StockCrank,health:100},RunningPart{id:65042,kind:RunningPartKind::StockHead,health:100},RunningPart{id:65043,kind:RunningPartKind::StockCam,health:100},RunningPart{id:65045,kind:RunningPartKind::StockEcu,health:100},RunningPart{id:65047,kind:RunningPartKind::StockIgnition,health:100},RunningPart{id:65049,kind:RunningPartKind::StockIntakeManifold,health:100},RunningPart{id:65051,kind:RunningPartKind::StockAirDuct,health:100},RunningPart{id:65053,kind:RunningPartKind::StockHeader,health:100},RunningPart{id:65055,kind:RunningPartKind::StockExhaustLine,health:100},RunningPart{id:65057,kind:RunningPartKind::StockOilPump,health:100},RunningPart{id:65059,kind:RunningPartKind::StockOilPan,health:100},RunningPart{id:65061,kind:RunningPartKind::StockWaterPump,health:100},RunningPart{id:65063,kind:RunningPartKind::StockCoolantCircuit,health:100},RunningPart{id:65065,kind:RunningPartKind::StockTiming,health:100},RunningPart{id:65067,kind:RunningPartKind::StockWastegate,health:100},RunningPart{id:65069,kind:RunningPartKind::RecircBov,health:100},RunningPart{id:65071,kind:RunningPartKind::NoNitrous,health:100},RunningPart{id:65073,kind:RunningPartKind::StockHalfshafts,health:100}],
            running_spares:Vec::new(),running_orders:Vec::new(),next_running_id:5,reserved_clutches:0,reserved_running:0,workshop_pricing:false,remembered_kits:Vec::new(),reserved_parts:Vec::new() })
    }
    pub fn economy(&self)->EconomyVersion{self.economy}
    fn dollar_order(&self,material:u32,express:bool)->(u32,u32){
        let shipping=if express{dollar::express_shipping(material)}else{0};
        (material.saturating_add(shipping),if express{self.policy.express_ticks}else{self.policy.standard_ticks})
    }
    pub fn generic_fit_quote(&self,c:Component)->crate::workshop::FitQuote{
        if self.economy==EconomyVersion::DollarV1{dollar::generic_fit(c)}else{crate::workshop::generic_quote(c)}
    }
    pub fn running_fit_quote(&self,k:RunningPartKind)->crate::workshop::FitQuote{
        if self.economy==EconomyVersion::DollarV1{dollar::running_fit(k)}else{crate::workshop::running_quote(k)}
    }
    pub fn clutch_fit_quote(&self,k:ClutchKind)->crate::workshop::FitQuote{
        if self.economy==EconomyVersion::DollarV1{dollar::generic_fit(Component::Clutch)}else{crate::workshop::clutch_quote(k)}
    }
    pub fn credits(&self) -> u32 { self.credits }
    pub(crate) fn set_roster_service_wear(&mut self){self.policy.wear_per_pass=crate::campaign::ROSTER_SERVICE_WEAR;}
    pub(crate) fn service_wear(&self)->[u8;COMPONENTS]{self.policy.wear_per_pass}
    pub(crate) fn enable_internals(&mut self)->bool{if self.internal_enabled{return false}self.internal_enabled=true;true}
    pub fn internals_enabled(&self)->bool{self.internal_enabled}
    pub(crate) fn enable_crank(&mut self)->bool{if !self.internal_enabled||self.crank_enabled{return false}self.crank_enabled=true;true}
    pub(crate) fn enable_valvetrain(&mut self)->bool{if !self.internal_enabled||self.valvetrain_enabled{return false}self.valvetrain_enabled=true;true}
    pub(crate) fn enable_ecu(&mut self)->bool{if !self.valvetrain_enabled||self.ecu_enabled{return false}self.ecu_enabled=true;true}
    pub(crate) fn enable_intake(&mut self)->bool{if !self.ignition_enabled||self.intake_enabled{return false}self.intake_enabled=true;true}
    pub(crate) fn enable_chassis_parts(&mut self)->bool{if self.chassis_enabled{return false}self.chassis_enabled=true;true}
    pub fn chassis_parts_enabled(&self)->bool{self.chassis_enabled}
    pub fn fuel_remaining_l(&self)->f32{self.fuel_l[0]}
    pub fn tank_capacity_l(&self)->f32{self.fitted_family(46).kind.tank_spec().0}
    pub fn consume_fuel(&mut self,l:f32){if self.chassis_enabled&&l.is_finite(){self.fuel_l[0]=(self.fuel_l[0]-l.max(0.)).max(0.);}}
    pub fn refuel_quote(&self)->u32{if !self.chassis_enabled{return 0}let l=(self.tank_capacity_l()-self.fuel_l[0]).clamp(0.,5.);if self.economy==EconomyVersion::DollarV1{dollar::fuel(l)}else{(l/4.).ceil() as u32}}
    pub fn refuel(&mut self)->Result<(),Error>{let cost=self.refuel_quote();if cost==0{return Err(Error::NoReplacement)}self.debit(cost)?;self.fuel_l[0]=(self.fuel_l[0]+5.).min(self.tank_capacity_l());self.advance(1);Ok(())}
    /// Defined game-series scrutineering requirements (not sanctioning-body rules).
    /// B+: cage, competition seat and harness; A+: race fuel cell; S/final: chute.
    pub fn safety_missing(&self,tier:u32)->u32{if !self.chassis_enabled{return 0}use RunningPartKind::*;
        let mut missing=0;
        if tier>=5{if self.fitted_family(47).kind!=RaceCage{missing|=1;}if self.fitted_family(48).kind!=RaceSeat{missing|=2;}if self.fitted_family(49).kind!=RaceHarness{missing|=4;}}
        if tier>=6&&self.fitted_family(46).kind!=FuelCell{missing|=8;}
        if tier>=7&&self.fitted_family(51).kind!=DragParachute{missing|=16;}
        missing
    }
    pub fn chassis_factor(&self)->f32{if !self.chassis_enabled{return 1.}match self.fitted_family(47).kind{RunningPartKind::StreetCage=>1.18,RunningPartKind::RaceCage=>1.32,_=>1.}}
    pub(crate) fn enable_shafts(&mut self)->bool{if self.shaft_enabled{return false}self.shaft_enabled=true;true}
    pub fn shafts_enabled(&self)->bool{self.shaft_enabled}
    pub(crate) fn enable_differential(&mut self)->bool{if self.differential_enabled||!self.shaft_enabled{return false}self.differential_enabled=true;true}
    pub fn differential_enabled(&self)->bool{self.differential_enabled}
    pub fn can_manual_build(&self)->bool{let p=self.fitted_family(9);p.health>0&&p.kind.manual_build_result().is_some()}
    pub(crate) fn complete_manual_build(&mut self){if self.can_manual_build(){let p=&mut self.fitted_running[9];p.kind=p.kind.manual_build_result().unwrap();}}
    pub fn differential_setup(&self)->u8{self.differential_setup[0]}
    pub fn can_differential_work(&self,mode:u8)->bool{let part=self.fitted_family(10);self.differential_enabled&&part.health>0&&if mode==3{part.kind.weld_result().is_some()}else{mode<3&&part.kind==RunningPartKind::AdjustableDifferential&&mode!=self.differential_setup[0]}}
    pub(crate) fn complete_differential_work(&mut self,mode:u8){if !self.can_differential_work(mode){return}if mode==3{let p=&mut self.fitted_running[10];p.kind=p.kind.weld_result().unwrap();}else{self.differential_setup[0]=mode;}}

    pub(crate) fn enable_boost_control(&mut self)->bool{if !self.service_enabled||self.boost_enabled{return false}self.boost_enabled=true;true}
    pub fn boost_enabled(&self)->bool{self.boost_enabled}
    pub fn nitrous_capacity(&self)->f32{match self.fitted_family(37).kind{RunningPartKind::StreetNitrous=>1.8,RunningPartKind::DragNitrous=>3.6,_=>0.}}
    pub fn nitrous_remaining(&self)->f32{self.nitrous_remaining[0]}
    pub fn nitrous_auto(&self)->bool{self.nitrous_auto[0]}
    pub fn nitrous_refill_cost(&self)->u32{if !self.boost_enabled{0}else{let kg=(self.nitrous_capacity()-self.nitrous_remaining[0]).max(0.);if self.economy==EconomyVersion::DollarV1{dollar::nitrous(kg)}else{(kg*12.).ceil() as u32}}}
    pub fn refill_nitrous(&mut self)->Result<(),Error>{self.ensure_free()?;let cost=self.nitrous_refill_cost();if cost==0{return Err(Error::NoReplacement)}self.debit(cost)?;self.nitrous_remaining[0]=self.nitrous_capacity();self.advance(1);Ok(())}
    pub fn set_nitrous_mode(&mut self,automatic:bool)->bool{if !self.boost_enabled||self.nitrous_capacity()==0.||self.nitrous_auto[0]==automatic{return false}self.nitrous_auto[0]=automatic;true}
    pub(crate) fn enable_service(&mut self)->bool{if !self.airpath_enabled||self.service_enabled{return false}self.service_enabled=true;true}
    pub(crate) fn enable_airpath(&mut self)->bool{if !self.intake_enabled||self.airpath_enabled{return false}self.airpath_enabled=true;true}
    pub fn service_enabled(&self)->bool{self.service_enabled}
    pub fn airpath_enabled(&self)->bool{self.airpath_enabled}
    pub fn airpath_exhaust_variant(&self)->u32{u32::from(self.fitted_running[29].kind!=RunningPartKind::StockExhaustLine)}
    pub fn intake_enabled(&self)->bool{self.intake_enabled}
    pub(crate) fn enable_ignition(&mut self)->bool{if !self.ecu_enabled||self.ignition_enabled{return false}self.ignition_enabled=true;true}
    pub fn ignition_enabled(&self)->bool{self.ignition_enabled}
    pub fn ecu_enabled(&self)->bool{self.ecu_enabled}
    pub fn ecu_calibration(&self)->crate::powertrain_ecu::Calibration{crate::powertrain_ecu::Calibration{enabled:self.ecu_enabled,tune:self.ecu_tune[0]}}
    pub fn programmable_ecu(&self)->bool{self.ecu_enabled&&self.fitted_family(24).kind==RunningPartKind::ProgrammableEcu}
    pub fn set_ecu_tune(&mut self,t:crate::powertrain_ecu::Tune){self.ecu_tune[0]=t;}
    pub fn valvetrain_enabled(&self)->bool{self.valvetrain_enabled}
    pub fn internal_family_enabled(&self,i:usize)->bool{match i{19|20=>self.internal_enabled,21=>self.crank_enabled,22|23=>self.valvetrain_enabled,_=>false}}
    pub fn crank_enabled(&self)->bool{self.crank_enabled}
    pub fn geometry_fits(&self,kind:RunningPartKind)->bool{
        if self.chassis_enabled{
            let rim=self.fitted_family(18).kind.rim_dimensions();
            let rotor=self.fitted_family(12).kind.rotor_diameter();
            match kind.family(){
                0=>return kind.tire_dimensions().fits(rim),
                18=>{let r=kind.rim_dimensions();return self.fitted_family(0).kind.tire_dimensions().fits(r)&&crate::chassis_tuning::rotor_fits(r,rotor,19.);},
                11..=13=>{let other=(11..=13).filter(|&f|f!=kind.family()).all(|f|self.fitted_family(f).kind.big_brake()==kind.big_brake());return other&&crate::chassis_tuning::rotor_fits(rim,kind.rotor_diameter(),19.);},
                _=>{}
            }
        }
        match kind.family(){35|36=>self.fitted_induction().kind.induction_kind()==1,20=>kind.long_stroke()==self.fitted_family(21).kind.long_stroke(),21=>kind.long_stroke()==self.fitted_family(20).kind.long_stroke(),_=>true}}
    pub fn pair_for_wheels(&self,id:u16)->Option<(RunningPart,RunningPart)>{
        if !self.chassis_enabled{return None}let a=*self.running_spares.iter().find(|p|p.id==id&&matches!(p.kind.family(),0|18)&&p.kind.compatible()&&p.health>0&&!self.geometry_fits(p.kind))?;
        let target=if a.kind.family()==0{18}else{0};let b=*self.running_spares.iter().filter(|p|p.kind.family()==target&&p.kind.compatible()&&p.health>0).filter(|b|{
            let (t,r)=if target==0{(b.kind,a.kind)}else{(a.kind,b.kind)};let rim=r.rim_dimensions();
            t.tire_dimensions().fits(rim)&&crate::chassis_tuning::rotor_fits(rim,self.fitted_family(12).kind.rotor_diameter(),19.)
        }).max_by_key(|p|(p.health,std::cmp::Reverse(p.id)))?;
        Some((a,b))
    }
    pub fn trio_for_brakes(&self,id:u16)->Option<[RunningPart;3]>{
        if !self.chassis_enabled{return None}let a=*self.running_spares.iter().find(|p|p.id==id&&(11..=13).contains(&p.kind.family())&&p.kind.compatible()&&p.health>0&&!self.geometry_fits(p.kind))?;
        if !crate::chassis_tuning::rotor_fits(self.fitted_family(18).kind.rim_dimensions(),a.kind.rotor_diameter(),19.){return None}
        let select=|family|if a.kind.family()==family{Some(a)}else{self.running_spares.iter().filter(|p|p.kind.family()==family&&p.kind.compatible()&&p.health>0&&(p.kind.big_brake()==a.kind.big_brake())).max_by_key(|p|(p.health,std::cmp::Reverse(p.id))).copied()};
        Some([select(11)?,select(12)?,select(13)?])
    }
    pub fn reserve_wheel_pair(&mut self,id:u16)->Result<ReservedPart,Error>{self.ensure_free()?;let(a,b)=self.pair_for_wheels(id).ok_or(Error::NoReplacement)?;self.running_spares.retain(|p|p.id!=a.id&&p.id!=b.id);self.reserved_running+=2;let r=ReservedPart::RunningPair(a,b);self.reserved_parts.push(r);Ok(r)}
    pub fn reserve_brake_trio(&mut self,id:u16)->Result<ReservedPart,Error>{self.ensure_free()?;let[a,b,c]=self.trio_for_brakes(id).ok_or(Error::NoReplacement)?;self.running_spares.retain(|p|![a.id,b.id,c.id].contains(&p.id));self.reserved_running+=3;let r=ReservedPart::RunningTriple(a,b,c);self.reserved_parts.push(r);Ok(r)}
    pub fn pair_for_crank(&self,id:u16)->Option<(RunningPart,RunningPart)>{if !self.crank_enabled{return None}let crank=*self.running_spares.iter().find(|p|p.id==id&&p.kind.crank()&&p.kind.compatible()&&p.health>0&&!self.geometry_fits(p.kind))?;let rods=*self.running_spares.iter().filter(|p|p.kind.family()==20&&p.kind.compatible()&&p.health>0&&p.kind.long_stroke()==crank.kind.long_stroke()).max_by_key(|p|(p.health,std::cmp::Reverse(p.id)))?;Some((crank,rods))}
    pub fn reserve_crank_pair(&mut self,id:u16)->Result<ReservedPart,Error>{self.ensure_free()?;let (a,b)=self.pair_for_crank(id).ok_or(Error::NoReplacement)?;self.running_spares.retain(|p|p.id!=a.id&&p.id!=b.id);self.reserved_running+=2;let r=ReservedPart::RunningPair(a,b);self.reserved_parts.push(r);Ok(r)}
    pub fn internal_hardware(&self,healthy:bool)->crate::powertrain_internals::Hardware{crate::powertrain_internals::Hardware::from_parts(self.fitted_family(19),self.fitted_family(20),self.fitted_family(21),self.internal_enabled,self.crank_enabled,healthy).with_valvetrain(self.fitted_family(22),self.fitted_family(23),self.valvetrain_enabled,healthy).with_ignition(self.fitted_family(25),self.ignition_enabled,healthy).with_intake(self.fitted_family(26),self.intake_enabled,healthy).with_airpath([self.fitted_family(27),self.fitted_family(28),self.fitted_family(29)],self.airpath_enabled,healthy).with_service([self.fitted_family(30),self.fitted_family(31),self.fitted_family(32),self.fitted_family(33),self.fitted_family(34)],self.service_enabled,healthy).with_boost_control([self.fitted_family(35),self.fitted_family(36),self.fitted_family(37)],self.boost_enabled,healthy,self.nitrous_remaining[0],self.nitrous_auto[0])}
    pub fn apply_internal_wear(&mut self,damage:crate::powertrain_internals::State){
        if self.boost_enabled{self.nitrous_remaining[0]=(self.nitrous_remaining[0]-damage.nitrous_used).max(0.);for i in 0..4{let sum=self.boost_fatigue[0][i]+damage.boost_damage[i];self.boost_fatigue[0][i]=sum.fract();let family=if i==3{2}else{35+i};self.fitted_running[family].health=self.fitted_running[family].health.saturating_sub(sum.floor().min(100.)as u8);}}
        if self.service_enabled{for i in 0..5{let sum=self.service_fatigue[0][i]+damage.service_damage[i];self.service_fatigue[0][i]=sum.fract();self.fitted_running[30+i].health=self.fitted_running[30+i].health.saturating_sub(sum.floor().min(100.)as u8);}}
        if self.airpath_enabled{for i in 0..3{let sum=self.airpath_fatigue[0][i]+damage.airpath_damage[i];self.airpath_fatigue[0][i]=sum.fract();self.fitted_running[27+i].health=self.fitted_running[27+i].health.saturating_sub(sum.floor().min(100.)as u8);}}
        if self.intake_enabled{let sum=self.intake_fatigue[0]+damage.intake_damage;self.intake_fatigue[0]=sum.fract();self.fitted_running[26].health=self.fitted_running[26].health.saturating_sub(sum.floor().min(100.)as u8);}
        if self.ignition_enabled{let sum=self.ignition_fatigue[0]+damage.ignition_damage;self.ignition_fatigue[0]=sum.fract();self.fitted_running[25].health=self.fitted_running[25].health.saturating_sub(sum.floor().min(100.)as u8);}
        if !self.internal_enabled{return}
        for i in 0..5{if !self.internal_family_enabled(19+i){continue}let sum=self.internal_fatigue[0][i]+damage.damage[i];self.internal_fatigue[0][i]=sum.fract();self.fitted_running[19+i].health=self.fitted_running[19+i].health.saturating_sub(sum.floor().min(100.)as u8);}
    }
    pub(crate) fn enable_workshop_pricing(&mut self){self.workshop_pricing=true;}
    pub(crate) fn part_only(&self,total:u32,labor:u32)->u32{crate::workshop::part_only(total,labor,self.workshop_pricing)}
    pub fn time(&self) -> u64 { self.now }
    pub fn condition(&self, c: Component) -> u8 { self.health[c as usize] }
    pub fn stock(&self, c: Component) -> u16 { self.stock[c as usize] }
    pub fn orders(&self) -> &[Order] { &self.orders }
    pub fn set_in_event(&mut self, state: bool) { self.in_event = state; }
    pub fn award(&mut self, credits: u32) { self.credits = self.credits.saturating_add(credits); }
    pub fn debit(&mut self, credits: u32) -> Result<(), Error> {
        self.ensure_free()?;
        self.credits = self.credits.checked_sub(credits).ok_or(Error::InsufficientCredits)?;
        Ok(())
    }
    pub fn swap_condition(&mut self, other: &mut [u8; COMPONENTS]) {
        std::mem::swap(&mut self.health, other);
        std::mem::swap(&mut self.fitted_clutch,&mut self.parked_clutch);
        std::mem::swap(&mut self.fitted_running,&mut self.parked_running);
        self.chassis_parts.swap(0,1);self.fuel_l.swap(0,1);
        self.ecu_tune.swap(0,1);self.intake_fatigue.swap(0,1);self.airpath_fatigue.swap(0,1);self.service_fatigue.swap(0,1);self.boost_fatigue.swap(0,1);self.shaft_fatigue.swap(0,1);self.nitrous_remaining.swap(0,1);self.nitrous_auto.swap(0,1);self.ignition_fatigue.swap(0,1);self.internal_fatigue.swap(0,1);self.differential_setup.swap(0,1);self.suspension_setup.swap(0,1);self.suspension_custom.swap(0,1);self.split_brakes.swap(0,1);self.axle_thermal.swap(0,1);self.axle_wear.swap(0,1);self.gear_temperatures.swap(0,1);self.gear_fatigue.swap(0,1);self.tire_temperature.swap(0,1);self.brake_slip_wear_remainder.swap(0,1);self.clutch_temperature.swap(0,1);self.last_clutch_overload.swap(0,1);self.thermal.swap(0,1);self.heat.swap(0,1);self.chassis.swap(0,1);
    }
    pub fn buy_stock(&mut self, component: Component, price: u32) -> Result<(), Error> {
        let index=component as usize;
        let reserved=self.orders.iter().filter(|o|o.component==component).count();
        if usize::from(self.stock[index])+reserved >= u16::MAX as usize {
            return Err(Error::InventoryFull);
        }
        self.debit(price)?;
        self.stock[index]+=1;
        Ok(())
    }
    pub fn fitted_clutch(&self)->ClutchPart {
        ClutchPart{health:self.condition(Component::Clutch),..self.fitted_clutch}
    }
    pub fn clutch_spares(&self)->&[ClutchPart]{&self.clutch_spares}
    pub fn clutch_orders(&self)->&[ClutchOrder]{&self.clutch_orders}
    pub fn has_usable_clutch(&self)->bool {
        self.stock(Component::Clutch)>0 || self.clutch_spares.iter().any(|p|p.kind.compatible()&&p.health>0)
            || self.clutch_orders.iter().any(|p|p.part.kind.compatible())
    }
    fn clutch_space(&self)->bool{
        self.clutch_spares.len()+self.clutch_orders.len()+self.reserved_clutches<MAX_CLUTCH_INVENTORY && self.next_clutch_id<=u16::MAX as u32
    }
    fn new_clutch(&mut self,kind:ClutchKind,health:u8)->ClutchPart{
        let p=ClutchPart{id:self.next_clutch_id as u16,kind,health};
        self.next_clutch_id+=1;p
    }
    pub fn buy_clutch(&mut self,kind:ClutchKind,health:u8,price:u32)->Result<(),Error>{
        self.ensure_free()?;
        if !self.clutch_space()||health>100{return Err(Error::InventoryFull);}
        self.debit(price)?;
        let p=self.new_clutch(kind,health);self.clutch_spares.push(p);Ok(())
    }
    pub fn clutch_quote(&self,kind:ClutchKind,express:bool)->(u32,u32){
        if self.economy==EconomyVersion::DollarV1{return self.dollar_order(dollar::clutch_material(kind),express)}
        let (base,delay)=self.quote_order(Component::Clutch,express);
        (kind.price(base),delay)
    }
    pub fn order_clutch(&mut self,kind:ClutchKind,express:bool)->Result<(),Error>{
        self.ensure_free()?;
        if !self.clutch_space(){return Err(Error::InventoryFull);}
        let (price,delay)=self.clutch_quote(kind,express);
        self.debit(price)?;
        let part=self.new_clutch(kind,100);
        self.clutch_orders.push(ClutchOrder{part,ready_at:self.now.saturating_add(u64::from(delay))});
        Ok(())
    }
    /// id=0 materializes one pre-existing legacy replacement into a distinct part.
    /// The historical opcode 7 retains its original behavior.
    pub fn fit_clutch(&mut self,id:u16)->Result<(),Error>{
        self.ensure_free()?;
        let next=if id==0{
            if self.stock(Component::Clutch)==0{return Err(Error::NoReplacement);}
            if !self.clutch_space(){return Err(Error::InventoryFull);}
            self.stock[Component::Clutch as usize]-=1;
            self.new_clutch(ClutchKind::Standard,100)
        }else{
            let pos=self.clutch_spares.iter().position(|p|p.id==id&&p.kind.compatible()&&p.health>0).ok_or(Error::NoReplacement)?;
            self.clutch_spares.remove(pos)
        };
        self.swap_clutch(next);self.advance(self.policy.service_ticks);Ok(())
    }
    fn swap_clutch(&mut self,next:ClutchPart){
        let removed=self.fitted_clutch();
        self.clutch_spares.push(removed);
        self.fitted_clutch=next;self.clutch_temperature[0]=22.;self.last_clutch_overload[0]=0.;
        self.health[Component::Clutch as usize]=next.health;
    }
    pub fn clutch_resale(&self,id:u16)->Option<u32>{
        self.clutch_spares.iter().find(|p|p.id==id).map(|p|self.clutch_resale_amount(p.kind,p.health))
    }
    pub(crate) fn clutch_resale_amount(&self,kind:ClutchKind,health:u8)->u32{
        if self.economy==EconomyVersion::DollarV1{return economy::resale(dollar::clutch_material(kind),health)}
        let full=self.part_only(kind.price(self.policy.prices[Component::Clutch as usize]),if kind.compatible(){crate::workshop::clutch_quote(kind).labor}else{0})/2;
        3+full.saturating_sub(3)*u32::from(health.min(100))/100
    }
    pub fn sell_clutch(&mut self,id:u16)->Result<(),Error>{
        self.ensure_free()?;
        let price=self.clutch_resale(id).ok_or(Error::NoReplacement)?;
        self.clutch_spares.retain(|p|p.id!=id);
        self.award(price);Ok(())
    }
    pub fn fitted_running(&self,brake:bool)->RunningPart{
        let p=self.fitted_running[usize::from(brake)];
        RunningPart{health:if brake{self.brake_health()}else{self.condition(Component::Tires)},..p}
    }
    pub fn fitted_induction(&self)->RunningPart{self.fitted_running[2]}
    pub fn fitted_family(&self,family:usize)->RunningPart{if (45..=52).contains(&family){self.chassis_parts[0][family-45]}else if family<2{self.fitted_running(family==1)}else if family==9{RunningPart{health:self.condition(Component::Gearbox),..self.fitted_running[family]}}else{self.fitted_running[family]}}
    pub fn fuel_capacity(&self,family:usize,healthy:bool)->f32{let p=self.fitted_family(family);p.kind.fuel_capacity()*if healthy{1.}else{0.72+0.28*f32::from(p.health)/100.}}
    pub fn running_spares(&self)->&[RunningPart]{&self.running_spares}
    pub fn running_orders(&self)->&[RunningPartOrder]{&self.running_orders}
    pub fn has_usable_running(&self,brake:bool)->bool{
        (!brake&&self.stock(Component::Tires)>0)
            ||self.running_spares.iter().any(|p|p.kind.family()==usize::from(brake)&&p.kind.compatible()&&p.health>0)
            ||self.running_orders.iter().any(|o|o.part.kind.family()==usize::from(brake)&&o.part.kind.compatible())
    }
    pub fn parked_fuel_operable(&self)->bool{(!self.chassis_enabled||self.fuel_l[1]>=0.25)&&(!self.shaft_enabled||self.parked_running[38].health>0)&&self.parked_running[3..=5].iter().all(|p|p.health>0)&&self.parked_running[8].health>0&&self.parked_running[10].health>0&&(!self.internal_enabled||self.parked_running[19..21].iter().all(|p|p.health>0))&&(!self.crank_enabled||self.parked_running[21].health>0)&&(!self.valvetrain_enabled||self.parked_running[22..24].iter().all(|p|p.health>0))&&(!self.ignition_enabled||self.parked_running[25].health>0)&&(!self.intake_enabled||self.parked_running[26].health>0)&&(!self.airpath_enabled||self.parked_running[27..30].iter().all(|p|p.health>0))&&(!self.service_enabled||self.parked_running[30..35].iter().all(|p|p.health>0))&&(!self.boost_enabled||(self.parked_running[2].kind.induction_kind()!=1||self.parked_running[35..37].iter().all(|p|p.health>0)))}
    pub fn has_usable_family(&self,family:usize)->bool{self.running_spares.iter().any(|p|p.kind.family()==family&&p.kind.compatible()&&self.geometry_fits(p.kind)&&p.health>0)||self.running_orders.iter().any(|o|o.part.kind.family()==family&&o.part.kind.compatible()&&self.geometry_fits(o.part.kind))}
    pub fn powertrain_heat(&self)->crate::powertrain_thermal::State{self.heat[0]}
    pub fn cooling_hardware(&self,healthy:bool)->crate::powertrain_thermal::Hardware{
        let cap=|i|{let p=self.fitted_family(i);p.kind.cooling_capacity()*if healthy{1.}else{0.50+0.50*f32::from(p.health)/100.}};
        let fluid=if healthy{1.}else{0.65+0.35*f32::from(self.condition(Component::Fluids))/100.};
        crate::powertrain_thermal::Hardware{radiator:cap(5)*fluid,oil:cap(6)*fluid,charge:cap(7)}
    }
    pub fn apply_powertrain_heat(&mut self,mut heat:crate::powertrain_thermal::State,peak:crate::powertrain_thermal::State,boosted:bool,coast_seconds:f32,completed:bool){
        heat.cool(coast_seconds);self.heat[0]=heat;
        if completed{
            self.health[Component::Engine as usize]=self.health[Component::Engine as usize].saturating_sub(peak.wear());
            if peak.coolant>101.{self.fitted_running[5].health=self.fitted_running[5].health.saturating_sub(1);}
            if peak.oil>108.{self.fitted_running[6].health=self.fitted_running[6].health.saturating_sub(1);}
            if boosted&&peak.intake>54.{self.fitted_running[7].health=self.fitted_running[7].health.saturating_sub(1);}
        }
    }
    pub fn thermal(&self)->Thermal {self.thermal[0]}
    pub fn chassis(&self)->u8 {self.chassis[0]}
    pub fn parked_chassis(&self)->u8 {self.chassis[1]}
    pub fn chassis_quote(&self)->u32 {let damage=u32::from(100-self.chassis[0]);if self.economy==EconomyVersion::DollarV1{if damage==0{0}else{120+damage*35}}else{damage.div_ceil(3)}}
    pub fn repair_chassis(&mut self)->Result<(),Error> {
        if self.chassis[0]==100{return Err(Error::NoReplacement);}
        self.debit(self.chassis_quote())?;
        self.chassis[0]=100;self.advance(self.policy.service_ticks);Ok(())
    }
    pub fn idle_pit(&mut self,remaining:u32) { if self.in_event { self.advance(remaining); } }
    pub fn apply_runoff(&mut self,r:&Runoff) {
        self.thermal[0]=r.thermal;
        if let Some(t)=r.axle_thermal{if self.split_brakes(){
            self.axle_thermal[0]=t;
            for i in 0..6{let total=self.axle_wear[0][i]+r.component_wear[i];self.axle_wear[0][i]=total.fract();self.fitted_running[11+i].health=self.fitted_running[11+i].health.saturating_sub(total.floor().min(100.)as u8);}
        }}
        self.chassis[0]=self.chassis[0].saturating_sub(if self.chassis_enabled{(r.chassis as f32/self.chassis_factor()).round()as u8}else{r.chassis});
    }
    pub fn no_launch(&mut self) {if !self.in_event {self.advance(self.policy.ticks_per_day);}}
    pub fn split_brakes(&self)->bool{self.split_brakes[0]}
    pub fn axle_thermal(&self)->[Thermal;2]{self.axle_thermal[0]}
    pub fn axle_hardware(&self,bite:f32,fade:f32,cooling:f32)->[crate::brake_parts::Axle;2]{
        std::array::from_fn(|a|crate::brake_parts::Axle::new(
            std::array::from_fn(|i|self.fitted_running[11+a*3+i]),bite,fade,cooling))
    }
    pub(crate) fn activate_split_brakes(&mut self){
        if self.split_brakes[0]{return}
        let old=self.fitted_running[1];let grade=match old.kind{RunningPartKind::SprintBrake=>1,RunningPartKind::EnduranceBrake=>2,_=>0};
        for i in 0..6{self.fitted_running[11+i].kind=RunningPartKind::from_id(43+3*i as u32+grade).unwrap();self.fitted_running[11+i].health=old.health;}
        self.axle_thermal[0]=[self.thermal[0];2];self.split_brakes[0]=true;
    }
    pub fn brake_health(&self)->u8{if self.split_brakes(){self.fitted_running[11..17].iter().map(|p|p.health).min().unwrap()}else{self.fitted_running[1].health}}
    pub fn parked_brake_health(&self)->u8{if self.split_brakes[1]{self.parked_running[11..17].iter().map(|p|p.health).min().unwrap()}else{self.parked_running[1].health}}
    pub fn record_brake_wear(&mut self,extra:u8){if !self.split_brakes(){self.fitted_running[1].health=self.brake_health().saturating_sub(extra);}}
    fn running_space(&self)->bool{
        self.running_spares.len()+self.running_orders.len()+self.reserved_running<MAX_RUNNING_INVENTORY&&self.next_running_id<65000
    }
    fn new_running(&mut self,kind:RunningPartKind,health:u8)->RunningPart{
        let p=RunningPart{id:self.next_running_id as u16,kind,health};self.next_running_id+=1;p
    }
    fn running_base(&self,kind:RunningPartKind)->u32{
        if kind.gearbox(){self.policy.prices[Component::Gearbox as usize]}else if kind.differential(){38}else if kind.flywheel(){28}else if kind.cooling(){match kind.family(){5=>25,6=>22,_=>25}}else if kind.fuel(){if kind.family()==3{22}else{30}}else if kind.induction(){28}else if kind.brake(){BRAKE_BASE_PRICE}else{self.policy.prices[Component::Tires as usize]}
    }
    pub fn buy_running(&mut self,kind:RunningPartKind,health:u8,price:u32)->Result<(),Error>{
        self.ensure_free()?;
        if !self.running_space()||health>100{return Err(Error::InventoryFull);}if (kind.chassis_part()||kind.fitment_part())&&!self.chassis_enabled{return Err(Error::NoReplacement)}if kind.built_gearbox()||kind.advanced_differential()&&(!self.differential_enabled||kind.welded()){return Err(Error::NoReplacement)}
        self.debit(price)?;
        let p=self.new_running(kind,health);self.running_spares.push(p);Ok(())
    }
    pub fn running_quote(&self,kind:RunningPartKind,express:bool)->(u32,u32){
        if self.economy==EconomyVersion::DollarV1{return self.dollar_order(dollar::running_material(kind),express)}
        let delay=if express{self.policy.express_ticks}else{self.policy.standard_ticks};
        let surcharge=if express{self.policy.express_cost}else{0};
        (self.part_only(kind.price(self.running_base(kind)),if kind.compatible(){crate::workshop::running_quote(kind).labor}else{0}).saturating_add(surcharge),delay)
    }
    pub fn order_running(&mut self,kind:RunningPartKind,express:bool)->Result<(),Error>{
        self.ensure_free()?;
        if !self.running_space(){return Err(Error::InventoryFull);}if (kind.chassis_part()||kind.fitment_part())&&!self.chassis_enabled{return Err(Error::NoReplacement)}if kind.built_gearbox()||kind.advanced_differential()&&(!self.differential_enabled||kind.welded()){return Err(Error::NoReplacement)}
        let (price,delay)=self.running_quote(kind,express);
        self.debit(price)?;
        let part=self.new_running(kind,100);
        self.running_orders.push(RunningPartOrder{part,ready_at:self.now.saturating_add(u64::from(delay))});Ok(())
    }
    fn swap_running(&mut self,next:RunningPart){
        let family=next.kind.family();
        if (11..=16).contains(&family){self.activate_split_brakes();}
        let removed=self.fitted_family(family);
        self.running_spares.push(removed);
        if (45..=52).contains(&family){self.chassis_parts[0][family-45]=next;if family==46{self.fuel_l[0]=self.fuel_l[0].min(next.kind.tank_spec().0);}return}
        self.fitted_running[family]=next;if family==38{self.shaft_fatigue[0]=0.;}if family==17{self.suspension_setup[0]=0;self.suspension_custom[0]=None;}if family==10{self.differential_setup[0]=1;}if (19..=23).contains(&family){self.internal_fatigue[0][family-19]=0.;}if family==25{self.ignition_fatigue[0]=0.;}if family==26{self.intake_fatigue[0]=0.;}if (27..30).contains(&family){self.airpath_fatigue[0][family-27]=0.;}if (30..35).contains(&family){self.service_fatigue[0][family-30]=0.;}if (35..38).contains(&family){self.boost_fatigue[0][family-35]=0.;if family==37{self.nitrous_remaining[0]=self.nitrous_remaining[0].min(self.nitrous_capacity());}}if family==2{self.boost_fatigue[0][3]=0.;}if family==24{self.ecu_tune[0]=crate::powertrain_ecu::Tune::STOCK;}
        if family==0{self.health[Component::Tires as usize]=next.health;self.tire_temperature[0]=[22.;4];self.brake_slip_wear_remainder[0]=0.;}
        else if family==9{self.health[Component::Gearbox as usize]=next.health;self.gear_temperatures[0][0]=22.;self.gear_fatigue[0][0]=0.;}
        else if family==10{self.gear_temperatures[0][1]=22.;self.gear_fatigue[0][1]=0.;}
        else if (11..=16).contains(&family){let slot=family-11;self.axle_wear[0][slot]=0.;if slot%3==1{self.axle_thermal[0][slot/3].rotor=0.;self.thermal[0].rotor=self.axle_thermal[0].iter().map(|t|t.rotor).fold(0.,f32::max);}}
        else if family==1{self.thermal[0].rotor=0.;} // Replacement discs start cold; the hydraulic fluid does not.
    }
    fn do_fit_running(&mut self,id:u16,pit:bool)->Result<(),Error>{
        let next=if id==0 {
            if self.stock(Component::Tires)==0||!self.geometry_fits(RunningPartKind::Street){return Err(Error::NoReplacement);}
            if !self.running_space(){return Err(Error::InventoryFull);}
            self.stock[Component::Tires as usize]-=1;
            self.new_running(RunningPartKind::Street,100)
        }else{
            let pos=self.running_spares.iter().position(|p|p.id==id&&p.kind.compatible()&&p.health>0&&self.geometry_fits(p.kind)&&(!p.kind.crank()||self.crank_enabled)&&(!p.kind.valvetrain()||self.valvetrain_enabled)&&(!p.kind.ecu()||self.ecu_enabled)&&(!p.kind.ignition()||self.ignition_enabled)&&(!p.kind.intake_manifold()||self.intake_enabled)&&(!p.kind.airpath()||self.airpath_enabled)&&(!p.kind.service()||self.service_enabled)&&(!p.kind.boost_control()||self.boost_enabled)&&(!p.kind.halfshafts()||self.shaft_enabled)&&(!p.kind.advanced_differential()||self.differential_enabled)&&(!(p.kind.chassis_part()||p.kind.fitment_part())||self.chassis_enabled)).ok_or(Error::NoReplacement)?;
            if self.split_brakes()&&self.running_spares[pos].kind.brake(){return Err(Error::NoReplacement);}
            if pit&&self.running_spares[pos].kind.family()!=0{return Err(Error::InEvent);}
            self.running_spares.remove(pos)
        };
        self.swap_running(next);self.advance(self.policy.service_ticks);Ok(())
    }
    pub fn fit_running(&mut self,id:u16)->Result<(),Error>{self.ensure_free()?;self.do_fit_running(id,false)}
    pub fn pit_fit_running(&mut self,id:u16,remaining:u32)->Result<u32,Error>{
        if !self.in_event||remaining<self.policy.service_ticks{return Err(Error::InEvent);}
        if self.economy==EconomyVersion::DollarV1{
            let kind=if id==0{RunningPartKind::Street}else{self.running_spares.iter().find(|p|p.id==id).ok_or(Error::NoReplacement)?.kind};
            // Commit wallet, inventory and pit time atomically, or none.
            let mut trial=self.clone();
            trial.credits=trial.credits.checked_sub(self.running_fit_quote(kind).labor).ok_or(Error::InsufficientCredits)?;
            trial.do_fit_running(id,true)?;
            *self=trial;
        }else{self.do_fit_running(id,true)?;}
        Ok(remaining-self.policy.service_ticks)
    }
    /// Take ownership of a real spare; the reservation occupies its inventory
    /// slot until the removed part is returned when installation completes.
    pub fn reserve_clutch(&mut self,id:u16)->Result<ReservedPart,Error>{
        self.ensure_free()?;
        let part=if id==0{
            if self.stock(Component::Clutch)==0||!self.clutch_space(){return Err(Error::NoReplacement)}
            self.stock[Component::Clutch as usize]-=1;self.new_clutch(ClutchKind::Standard,100)
        }else{
            let pos=self.clutch_spares.iter().position(|p|p.id==id&&p.kind.compatible()&&p.health>0).ok_or(Error::NoReplacement)?;
            self.clutch_spares.remove(pos)
        };
        self.reserved_clutches+=1;let reserved=ReservedPart::Clutch(part);self.reserved_parts.push(reserved);Ok(reserved)
    }
    pub fn reserve_running(&mut self,id:u16)->Result<ReservedPart,Error>{
        self.ensure_free()?;
        let part=if id==0{
            if self.stock(Component::Tires)==0||!self.running_space()||!self.geometry_fits(RunningPartKind::Street){return Err(Error::NoReplacement)}
            self.stock[Component::Tires as usize]-=1;self.new_running(RunningPartKind::Street,100)
        }else{
            let pos=self.running_spares.iter().position(|p|p.id==id&&p.kind.compatible()&&p.health>0&&self.geometry_fits(p.kind)&&(!p.kind.crank()||self.crank_enabled)&&(!p.kind.valvetrain()||self.valvetrain_enabled)&&(!p.kind.ecu()||self.ecu_enabled)&&(!p.kind.ignition()||self.ignition_enabled)&&(!p.kind.intake_manifold()||self.intake_enabled)&&(!p.kind.airpath()||self.airpath_enabled)&&(!p.kind.service()||self.service_enabled)&&(!p.kind.boost_control()||self.boost_enabled)&&(!p.kind.halfshafts()||self.shaft_enabled)&&(!p.kind.advanced_differential()||self.differential_enabled)&&(!(p.kind.chassis_part()||p.kind.fitment_part())||self.chassis_enabled)).ok_or(Error::NoReplacement)?;
            if self.split_brakes()&&self.running_spares[pos].kind.brake(){return Err(Error::NoReplacement);}
            self.running_spares.remove(pos)
        };
        self.reserved_running+=1;let reserved=ReservedPart::Running(part);self.reserved_parts.push(reserved);Ok(reserved)
    }
    pub fn reserve_generic(&mut self,c:Component)->Result<ReservedPart,Error>{
        self.ensure_free()?;
        match c{
            Component::Clutch=>return self.reserve_clutch(0),
            Component::Tires=>return self.reserve_running(0),
            Component::Gearbox=>{
                if self.stock(c)==0||!self.running_space(){return Err(Error::NoReplacement)}
                self.stock[c as usize]-=1;let part=self.new_running(RunningPartKind::StockGearbox,100);
                self.reserved_running+=1;let reserved=ReservedPart::Running(part);self.reserved_parts.push(reserved);return Ok(reserved)
            },
            _=>{}
        }
        self.stock[c as usize]=self.stock[c as usize].checked_sub(1).ok_or(Error::NoReplacement)?;
        let reserved=ReservedPart::Generic(c);self.reserved_parts.push(reserved);Ok(reserved)
    }
    pub(crate) fn complete_reserved(&mut self,part:ReservedPart)->usize{
        let pos=self.reserved_parts.iter().position(|p|*p==part).expect("accepted reservation");self.reserved_parts.remove(pos);
        match part{
            ReservedPart::Generic(c)=>{self.health[c as usize]=100;c as usize},
            ReservedPart::Clutch(p)=>{self.reserved_clutches-=1;self.swap_clutch(p);Component::Clutch as usize},
            ReservedPart::RunningTriple(a,b,c)=>{self.reserved_running-=3;self.swap_running(a);self.swap_running(b);self.swap_running(c);6},
            ReservedPart::RunningPair(a,b)=>{self.reserved_running-=2;self.swap_running(a);self.swap_running(b);if matches!(a.kind.family(),0|18){3}else{0}},
            ReservedPart::Running(p)=>{
                self.reserved_running-=1;self.swap_running(p);
                if p.kind.chassis_part()||p.kind.internals()||p.kind.ecu()||p.kind.ignition()||p.kind.intake_manifold()||p.kind.airpath()||p.kind.service()||p.kind.boost_control(){0}else if p.kind.halfshafts(){15}else if p.kind.axle_brake(){6}else if p.kind.suspension()||p.kind.rims(){3}else{[3,6,7,8,9,10,11,12,13,1,15][p.kind.family()]}
            }
        }
    }
    pub fn workshop_elapsed(&mut self,ticks:u32){self.advance(ticks);}
    pub(crate) fn elapsed_seconds(&self,ticks:u32)->f32{if self.in_event{40.*ticks as f32}else{86400.*ticks as f32/self.policy.ticks_per_day as f32}}
    /// Initial commercial kit purchase delivers independent catalogue parts.
    /// This first core slice reuses the standard/express delivery path; market
    /// offers and the player-facing grouped install/maintenance are later UI.
    pub fn purchase_running_kit(&mut self,kit:crate::workshop::RunningKit,express:bool)->Result<(),Error>{
        self.ensure_free()?;
        if !kit.valid()||self.remembered_kits.iter().any(|k|k.id==kit.id){return Err(Error::NoReplacement)}
        let mut trial=self.clone();
        for &kind in &kit.parts{trial.order_running(kind,express)?;}
        trial.remembered_kits.push(kit);*self=trial;Ok(())
    }
    pub fn remembered_kits(&self)->&[crate::workshop::RunningKit]{&self.remembered_kits}
    /// Installed and spare are distinct; pick the healthiest compatible
    /// exact reference, preferring the installed one on a tie. Incoming parts
    /// count as pending rather than missing so completing never double orders.
    pub fn running_kit_plan(&self,id:u32)->Option<Vec<crate::workshop::KitItem>>{
        use crate::workshop::KitItem;
        let kit=self.remembered_kits.iter().find(|k|k.id==id)?;
        Some(kit.parts.iter().map(|&kind|{
            let fitted=self.fitted_family(kind.family());
            let best=self.running_spares.iter().filter(|p|p.kind==kind&&p.health>0)
                .max_by_key(|p|(p.health,std::cmp::Reverse(p.id))).copied();
            if (!kind.axle_brake()||self.split_brakes())&&fitted.kind==kind&&fitted.health>0&&best.is_none_or(|p|fitted.health>=p.health){
                KitItem::Installed(fitted)
            }else if let Some(p)=best{KitItem::Spare(p)}
            else if let Some(p)=self.reserved_parts.iter().filter_map(|r|match r{ReservedPart::Running(p) if p.kind==kind=>Some(*p),ReservedPart::RunningPair(a,b)=>[a,b].into_iter().find(|p|p.kind==kind).copied(),ReservedPart::RunningTriple(a,b,c)=>[a,b,c].into_iter().find(|p|p.kind==kind).copied(),_=>None}).max_by_key(|p|(p.health,std::cmp::Reverse(p.id))){KitItem::Reserved(p)}
            else if let Some(o)=self.running_orders.iter().filter(|o|o.part.kind==kind&&o.part.health>0).min_by_key(|o|(o.ready_at,o.part.id)){
                KitItem::Incoming{part:o.part,ready_at:o.ready_at}
            }else{KitItem::Missing{kind,standard:self.running_quote(kind,false).0,express:self.running_quote(kind,true).0}}
        }).collect())
    }
    /// Completion orders only missing lines, paying exactly the displayed
    /// catalogue quote. Atomic for cash, identity allocation and deliveries.
    pub fn complete_running_kit(&mut self,id:u32,express:bool)->Result<(),Error>{
        use crate::workshop::KitItem;
        self.ensure_free()?;
        let plan=self.running_kit_plan(id).ok_or(Error::NoReplacement)?;
        let mut trial=self.clone();let mut count=0;
        for line in plan{if let KitItem::Missing{kind,..}=line{trial.order_running(kind,express)?;count+=1;}}
        if count==0{return Err(Error::NoReplacement)}
        *self=trial;Ok(())
    }
    pub fn running_resale(&self,id:u16)->Option<u32>{
        self.running_spares.iter().find(|p|p.id==id).map(|p|self.running_resale_amount(p.kind,p.health))
    }
    pub(crate) fn running_resale_amount(&self,kind:RunningPartKind,health:u8)->u32{
        if self.economy==EconomyVersion::DollarV1{return economy::resale(dollar::running_material(kind),health)}
        let full=self.part_only(kind.price(self.running_base(kind)),if kind.compatible(){crate::workshop::running_quote(kind).labor}else{0})/2;
        3+full.saturating_sub(3)*u32::from(health.min(100))/100
    }
    pub fn sell_running(&mut self,id:u16)->Result<(),Error>{
        self.ensure_free()?;
        let price=self.running_resale(id).ok_or(Error::NoReplacement)?;
        self.running_spares.retain(|p|p.id!=id);self.award(price);Ok(())
    }
    pub fn emergency_brake_repair(&mut self)->bool{
        if self.brake_health()==100{return false;}self.fitted_running[1].health=100;if self.split_brakes(){for p in &mut self.fitted_running[11..17]{p.health=100;}self.axle_wear[0]=[0.;6];}true
    }
    pub fn clutch_hardware(&self,healthy:bool)->crate::powertrain_clutch::Hardware{
        self.fitted_clutch.kind.profile().hardware(if healthy{1.}else{self.condition(Component::Clutch).min(self.fitted_family(8).health) as f32/100.},if healthy{22.}else{self.clutch_temperature[0]},self.fitted_family(8).kind.flywheel_inertia()+self.internal_hardware(healthy).inertia_delta())
    }
    pub fn apply_clutch_heat(&mut self,s:crate::powertrain_clutch::State,coast:f32){
        self.clutch_temperature[0]=crate::powertrain_clutch::cool(s.temperature,coast);self.last_clutch_overload[0]=s.overload_seconds;
        self.health[Component::Clutch as usize]=self.health[Component::Clutch as usize].saturating_sub(s.wear(self.clutch_hardware(false)));
        let resurfacing=(s.energy_j/360_000.).floor().clamp(0.,5.) as u8;self.fitted_running[8].health=self.fitted_running[8].health.saturating_sub(resurfacing);
    }
    pub fn clutch_overload_observed(&self)->bool{self.last_clutch_overload[0]>0.2}
    pub fn healthy_clutch_lag(&self)->f32 {self.fitted_clutch.kind.engagement_lag()}
    pub fn clutch_wear(&self)->u8{self.policy.wear_per_pass[Component::Clutch as usize].saturating_sub(self.fitted_clutch.kind.wear_reduction())}
    pub fn service_ticks(&self)->u32{self.policy.service_ticks}
    pub fn suspension_setup(&self)->u8{self.suspension_setup[0]}
    pub fn suspension_custom(&self)->Option<crate::chassis_tuning::SuspensionTune>{self.suspension_custom[0]}
    pub fn adjustable_suspension(&self)->bool{self.chassis_enabled&&matches!(self.fitted_family(17).kind,RunningPartKind::StreetCoilovers|RunningPartKind::DragCoilovers)}
    pub fn set_suspension_custom(&mut self,t:crate::chassis_tuning::SuspensionTune){if self.adjustable_suspension(){self.suspension_custom[0]=Some(t);}}
    pub fn set_suspension_setup(&mut self,preset:u8,diy:bool)->Result<(),Error>{
        self.ensure_free()?;
        if !matches!(self.fitted_family(17).kind,RunningPartKind::StreetCoilovers|RunningPartKind::DragCoilovers)||preset>2||preset==self.suspension_setup[0]&&self.suspension_custom[0].is_none(){return Err(Error::NoReplacement)}
        if !diy{self.debit(economy::ServiceFee::SuspensionPreset.amount(self.economy))?;}
        self.suspension_setup[0]=preset;self.suspension_custom[0]=None;self.advance(if diy{3}else{2});Ok(())
    }
    pub fn wheel_hardware(&self,healthy:bool,enabled:bool)->crate::powertrain_wheels::Hardware{
        let p=self.fitted_running(false);let (inertia,peak,sliding,energy)=match p.kind{
            RunningPartKind::Drag|RunningPartKind::WideDragTire15=>(1.08,0.13,0.81,85000.),
            RunningPartKind::EnduranceTire=>(0.99,0.09,0.81,150000.),
            _=>(0.95,0.105,0.77,100000.)
        };
        let (rim_mass,rim_i)=self.fitted_family(18).kind.rim_profile();
        let (mut pitch_omega,mut pitch_damping,mut cg_height_m,mut camber_deg)=self.fitted_family(17).kind.suspension_profile();
        let mut rebound_damping=0.;
        if let Some(t)=self.suspension_custom[0].filter(|_|self.adjustable_suspension()){(pitch_omega,pitch_damping,rebound_damping,cg_height_m,camber_deg)=t.apply((pitch_omega,pitch_damping,cg_height_m,camber_deg));}
        else if pitch_omega>0.{match self.suspension_setup[0]{1=>{pitch_omega*=0.8;pitch_damping=1.1;camber_deg=0.15;},2=>{pitch_omega*=1.2;pitch_damping=0.75;cg_height_m-=0.015;camber_deg=2.;},_=>{}}}
        let mut h=crate::powertrain_wheels::Hardware{enabled,mass_kg:1040.+4.*(rim_mass-7.5)+if self.service_enabled{0.85*(self.internal_hardware(healthy).service.sump_l-4.)}else{0.},inertia_kgm2:inertia+(rim_i-0.31),pitch_omega,pitch_damping,rebound_damping,cg_height_m,camber_deg,peak_slip:peak,sliding_ratio:sliding,wear_energy_j:energy,temperatures:if healthy{[22.;2]}else{[self.tire_temperature[0][0],self.tire_temperature[0][1]]},..crate::powertrain_wheels::Hardware::FWD};
        if self.chassis_enabled{
            let tire=p.kind.tire_dimensions();h.mass_kg+=4.*tire.mass_delta;h.inertia_kgm2+=tire.inertia_delta;h.radius_m=tire.radius_m;
            let fuel=self.fuel_l[0];let tank=self.fitted_family(46).kind;
            // Baseline fixture includes 30 L of gasoline. Static axle/vertical moments
            // are recalculated from real signed masses, not a power modifier.
            let mut moment=h.mass_kg*h.front_weight;let mut height=h.mass_kg*h.cg_height_m;
            let mut add=|mass:f32,front:f32,z:f32|{h.mass_kg+=mass;moment+=mass*front;height+=mass*z;};
            add(-30.*crate::chassis::FUEL_KG_L,0.20,0.30);
            for (i,p) in self.chassis_parts[0].iter().enumerate(){
                let (front,z)=crate::chassis::location(i);
                add(p.kind.chassis_delta_kg(),front,z);
            }
            add(fuel*crate::chassis::FUEL_KG_L,tank.tank_spec().1,0.30);
            h.front_weight=moment/h.mass_kg;h.cg_height_m=height/h.mass_kg;
            h.fuel_l=fuel;h.fuel_position=tank.tank_spec().1;h.parachute_cda=if self.fitted_family(51).kind==RunningPartKind::DragParachute{4.2}else{0.};
        }
        h
    }
    pub fn apply_wheel_state(&mut self,s:crate::powertrain_wheels::State,coast:f32,extra_wear:u8){
        self.tire_temperature[0][..2].copy_from_slice(&s.driven.map(|w|crate::powertrain_wheels::cool(w.temperature,coast)));
        for t in &mut self.tire_temperature[0][2..]{*t=crate::powertrain_wheels::cool(*t,coast);}
        self.health[Component::Tires as usize]=self.health[Component::Tires as usize].saturating_sub(extra_wear);
    }
    pub fn tire_temperatures(&self)->[f32;4]{self.tire_temperature[0]}
    /// Fractional brake slip wear is retained even if a single stop
    /// produces less than one displayed condition point.
    pub fn carry_shutdown_wear(&mut self,points:f32)->u8{
        let total=self.brake_slip_wear_remainder[0]+points.fract();
        self.brake_slip_wear_remainder[0]=total.fract();
        total.floor().clamp(0.,1.)as u8
    }
    pub fn apply_shutdown_tires(&mut self,r:&Runoff,extra_wear:u8){
        if r.physical{self.tire_temperature[0]=r.tire_temperatures;self.health[Component::Tires as usize]=self.health[Component::Tires as usize].saturating_sub(extra_wear);}
    }
    pub fn gear_hardware(&self,healthy:bool)->crate::powertrain_gears::Hardware{
        let g=self.fitted_family(9);let a=self.fitted_family(10);let (gear_scale,gearbox_nm,mesh_eff,_)=g.kind.gearbox_profile();let(final_scale,axle_nm,axle_eff,_)=a.kind.differential_profile();let(bias,preload_nm)=a.kind.differential_coupling(self.differential_setup[0]);
        crate::powertrain_gears::Hardware{gear_scale,final_scale,exact_gearset:None,gearbox_nm,axle_nm,mesh_eff,axle_eff,bias,preload_nm,locked:a.kind.locked(),gearbox_health:if healthy{1.}else{g.health as f32/100.},axle_health:if healthy{1.}else{a.health as f32/100.},gearbox_temp:if healthy{22.}else{self.gear_temperatures[0][0]},axle_temp:if healthy{22.}else{self.gear_temperatures[0][1]},shaft_nm:if self.shaft_enabled{self.fitted_family(38).kind.shaft_rating()}else{1e6},shaft_health:if healthy||!self.shaft_enabled{1.}else{self.fitted_family(38).health as f32/100.},center:crate::driveline::TransferCase::NONE,rear:crate::driveline::RearAxle::REFERENCE,transmission:crate::powertrain_transmission::Hardware::LEGACY_MANUAL,prop:crate::driveline::PropShaft::NONE}
    }
    pub fn gear_shift_lag(&self)->f32{self.fitted_family(9).kind.gearbox_profile().3}
    pub fn apply_gear_wear(&mut self,s:crate::powertrain_gears::State,coast:f32){
        self.gear_temperatures[0]=[crate::powertrain_gears::cool(s.gearbox_temp,coast),crate::powertrain_gears::cool(s.axle_temp,coast)];
        let combined=[s.gear_damage+self.gear_fatigue[0][0],s.axle_damage+self.gear_fatigue[0][1]];self.gear_fatigue[0]=combined.map(f32::fract);
        self.health[Component::Gearbox as usize]=self.health[Component::Gearbox as usize].saturating_sub(combined[0].floor().clamp(0.,100.)as u8);
        self.fitted_running[10].health=self.fitted_running[10].health.saturating_sub(combined[1].floor().clamp(0.,100.)as u8);
        if self.shaft_enabled{let damage=self.shaft_fatigue[0]+s.shaft_damage;self.shaft_fatigue[0]=damage.fract();self.fitted_running[38].health=self.fitted_running[38].health.saturating_sub(damage.floor().clamp(0.,100.)as u8);}
    }
    pub fn can_start_pass(&self) -> bool { (!self.chassis_enabled||self.fuel_l[0]>=0.25)&&(!self.shaft_enabled||self.fitted_running[38].health>0)&&self.health.iter().all(|&x| x > 0) && self.brake_health()>0 && self.chassis()>0 && self.fitted_family(3).health>0 && self.fitted_family(4).health>0 && self.fitted_family(5).health>0 && self.fitted_family(8).health>0 && self.fitted_family(10).health>0&&(!self.internal_enabled||self.fitted_running[19..21].iter().all(|p|p.health>0))&&(!self.crank_enabled||self.fitted_running[21].health>0&&self.geometry_fits(self.fitted_running[21].kind))&&(!self.valvetrain_enabled||self.fitted_running[22..24].iter().all(|p|p.health>0))&&(!self.ignition_enabled||self.fitted_running[25].health>0)&&(!self.intake_enabled||self.fitted_running[26].health>0)&&(!self.airpath_enabled||self.fitted_running[27..30].iter().all(|p|p.health>0))&&(!self.service_enabled||self.fitted_running[30..35].iter().all(|p|p.health>0))&&(!self.boost_enabled||self.fitted_running[2].kind.induction_kind()!=1||self.fitted_running[35..37].iter().all(|p|p.health>0)) }
    pub fn nominal_tire_grip(&self,base:f32)->f32 {base+(self.fitted_running(false).kind.grip_factor()-1.)}
    pub fn current_setup(&self, healthy: CarSpec) -> Option<CarSpec> {
        if !self.can_start_pass() { return None; }
        let wear = |c| 1. - self.condition(c) as f32 / 100.;
        // Simplified mapping; wear doesn't mutate or re-rank the healthy setup.
        Some(CarSpec {
            drive: healthy.drive * (1. - 0.20 * wear(Component::Engine)
                - 0.07 * wear(Component::Fluids)),
            grip: self.nominal_tire_grip(healthy.grip) - 0.10 * wear(Component::Tires) - 0.09*(1.-f32::from(self.chassis())/100.),
            shift_lag: healthy.shift_lag + 0.10 * wear(Component::Gearbox),
            boost_psi: healthy.boost_psi * f32::from(self.fitted_induction().health)/100.,
            fuel_pump:self.fuel_capacity(3,false), fuel_injectors:self.fuel_capacity(4,false),
            cooling:self.cooling_hardware(false),heat:self.powertrain_heat().prepared(),clutch:self.clutch_hardware(false),gears:self.gear_hardware(false),wheels:self.wheel_hardware(false,healthy.wheels.enabled),internals:self.internal_hardware(false),
            ..healthy
        })
    }
    pub fn record_pass(&mut self) {
        self.record_pass_with([0;COMPONENTS]);
    }
    pub fn record_pass_with(&mut self, extra:[u8;COMPONENTS]) {
        let reference=self.fitted_running(true).kind.brake_wear();
        self.record_pass_with_brakes(extra,reference);
    }
    pub fn record_pass_with_brakes(&mut self, extra:[u8;COMPONENTS], brake_wear:u8) {
        self.record_pass_with_signed_brakes(extra.map(i16::from),brake_wear);
    }
    pub fn record_pass_with_signed_brakes(&mut self,extra:[i16;COMPONENTS],brake_wear:u8){
        let mut policy_wear=self.policy.wear_per_pass;
        policy_wear[Component::Clutch as usize]=self.clutch_wear();
        policy_wear[Component::Tires as usize]=self.fitted_running(false).kind.tire_wear(policy_wear[Component::Tires as usize]);
        self.record_brake_wear(brake_wear);
        let p=&mut self.fitted_running[2];
        p.health=p.health.saturating_sub(p.kind.induction_wear());
        policy_wear[0]=policy_wear[0].saturating_add(p.kind.engine_wear() as u8);
        // Fuel wear is charged only when this boosted assembly runs under load.
        if p.kind.boost_psi()>0.{for f in &mut self.fitted_running[3..=4]{let wear=if f.kind.fuel_capacity()<1.5{2}else{1};f.health=f.health.saturating_sub(wear);}}
        for (i,(state, wear)) in self.health.iter_mut().zip(policy_wear).enumerate() {
            let wear=(i16::from(wear)+extra[i]).clamp(0,100) as u8;
            *state = state.saturating_sub(wear);
        }
        // Event days and repair windows are scheduled by the event, not each heat.
        if !self.in_event { self.advance(self.policy.ticks_per_day); }
    }
    /// Instant one-use recovery handled by the caller; the garage clock is unchanged.
    pub fn emergency_repair(&mut self, target: Component) -> bool {
        let condition=&mut self.health[target as usize];
        if *condition==100 {return false;}
        *condition=100;
        true
    }
    /// A rare full rescue kit returns the active fitted vehicle to its
    /// pristine mechanical/thermal baseline; parts and elapsed time stay put.
    pub fn needs_full_restore(&self)->bool{
        self.health.iter().any(|&v|v<100)||self.brake_health()<100||self.chassis()<100||
        (2..=10).chain(19..=23).any(|i|self.fitted_family(i).health<100)||(self.ignition_enabled&&(self.fitted_running[25].health<100||self.ignition_fatigue[0]>0.))||(self.intake_enabled&&(self.fitted_running[26].health<100||self.intake_fatigue[0]>0.))||(self.airpath_enabled&&(self.fitted_running[27..30].iter().any(|p|p.health<100)||self.airpath_fatigue[0].iter().any(|&v|v>0.)))||(self.service_enabled&&(self.fitted_running[30..35].iter().any(|p|p.health<100)||self.service_fatigue[0].iter().any(|&v|v>0.)))||(self.boost_enabled&&(self.fitted_running[35..38].iter().any(|p|p.health<100)||self.boost_fatigue[0].iter().any(|&v|v>0.)))||(self.shaft_enabled&&(self.fitted_running[38].health<100||self.shaft_fatigue[0]>0.))||self.internal_fatigue[0].iter().any(|&v|v>0.)||self.gear_fatigue[0].iter().any(|&v|v>0.)||
        self.heat[0]!=crate::powertrain_thermal::State::COLD||self.thermal[0]!=Thermal::default()||
        self.clutch_temperature[0]!=22.||self.last_clutch_overload[0]!=0.||self.gear_temperatures[0]!=[22.;2]||self.tire_temperature[0]!=[22.;4]||self.brake_slip_wear_remainder[0]>0.||self.axle_wear[0].iter().any(|&w|w>0.)
    }
    pub fn emergency_restore(&mut self) -> bool {
        if !self.needs_full_restore(){return false;}
        self.health.fill(100);self.internal_fatigue[0]=[0.;5];self.ignition_fatigue[0]=0.;self.intake_fatigue[0]=0.;self.airpath_fatigue[0]=[0.;3];self.service_fatigue[0]=[0.;5];self.boost_fatigue[0]=[0.;4];self.shaft_fatigue[0]=0.;self.gear_fatigue[0]=[0.;2];self.emergency_brake_repair();self.chassis[0]=100;for f in &mut self.fitted_running[2..]{f.health=100;}
        self.thermal[0]=Thermal::default();self.axle_thermal[0]=[Thermal::default();2];self.axle_wear[0]=[0.;6];self.heat[0]=crate::powertrain_thermal::State::COLD;
        self.clutch_temperature[0]=22.;self.last_clutch_overload[0]=0.;self.gear_temperatures[0]=[22.;2];self.tire_temperature[0]=[22.;4];self.brake_slip_wear_remainder[0]=0.;
        true
    }
    pub fn job_pay(&self)->u32{self.policy.job_credits}
    pub fn shop_job(&mut self) -> Result<(), Error> {
        self.ensure_free()?;
        self.award(self.policy.job_credits);
        self.advance(self.policy.job_ticks);
        Ok(())
    }
    pub(crate) fn inspect(&mut self, ticks: u32) -> Result<(), Error> {
        self.ensure_free()?;
        self.advance(ticks);
        Ok(())
    }
    pub fn wait_day(&mut self) -> Result<(), Error> {
        self.ensure_free()?;
        self.advance(self.policy.ticks_per_day);
        Ok(())
    }
    pub fn quote_order(&self, component: Component, express: bool) -> (u32, u32) {
        if self.economy==EconomyVersion::DollarV1{return self.dollar_order(dollar::generic_material(component),express)}
        let surcharge = if express { self.policy.express_cost } else { 0 };
        let delay = if express { self.policy.express_ticks } else { self.policy.standard_ticks };
        (self.part_only(self.policy.prices[component as usize],crate::workshop::generic_quote(component).labor).saturating_add(surcharge), delay)
    }
    pub fn place_order(&mut self, component: Component, express: bool) -> Result<Order, Error> {
        self.ensure_free()?;
        if usize::from(self.stock(component)) + self.orders.iter().filter(|o| o.component == component).count()
            >= u16::MAX as usize { return Err(Error::InventoryFull); }
        let (price, delay) = self.quote_order(component, express);
        self.credits = self.credits.checked_sub(price).ok_or(Error::InsufficientCredits)?;
        let order = Order { component, ready_at: self.now.saturating_add(u64::from(delay)) };
        self.orders.push(order);
        Ok(order)
    }
    pub fn install(&mut self, component: Component) -> Result<(), Error> {
        if component==Component::Tires{return self.fit_running(0);}
        if component==Component::Gearbox{self.ensure_free()?;if self.stock[component as usize]==0||!self.running_space(){return Err(Error::NoReplacement)}self.stock[component as usize]-=1;let next=self.new_running(RunningPartKind::StockGearbox,100);self.swap_running(next);self.advance(self.policy.service_ticks);return Ok(())}
        self.ensure_free()?;
        let i = component as usize;
        self.stock[i] = self.stock[i].checked_sub(1).ok_or(Error::NoReplacement)?;
        self.health[i] = 100;
        if component==Component::Clutch{self.clutch_temperature[0]=22.;self.last_clutch_overload[0]=0.;}
        self.advance(self.policy.service_ticks);
        Ok(())
    }
    /// Shared-wallet quick pit job for a named platform. Consume only the
    /// portable fluid supply (when requested), never the parked Civic's
    /// mechanical condition. Costs and time commit together.
    pub(crate) fn named_pit_paid(&mut self,fluid:bool,labor:u32,remaining:u32)->Result<u32,Error>{
        if !self.in_event||remaining<self.policy.service_ticks{return Err(Error::InEvent)}
        if fluid&&self.stock(Component::Fluids)==0{return Err(Error::NoReplacement)}
        let credits=self.credits.checked_sub(labor).ok_or(Error::InsufficientCredits)?;
        self.credits=credits;
        if fluid{self.stock[Component::Fluids as usize]-=1;}
        self.advance(self.policy.service_ticks);
        Ok(remaining-self.policy.service_ticks)
    }
    /// Quick service only: event controls the length of the available window.
    pub fn pit_service(&mut self, component: Component, remaining: u32) -> Result<u32,Error> {
        if !self.in_event || !matches!(component,Component::Tires|Component::Fluids) ||
            remaining < self.policy.service_ticks {return Err(Error::InEvent);}
        if component==Component::Tires{return self.pit_fit_running(0,remaining);}
        let i=component as usize;
        let stock=self.stock[i].checked_sub(1).ok_or(Error::NoReplacement)?;
        if self.economy==EconomyVersion::DollarV1{self.credits=self.credits.checked_sub(self.generic_fit_quote(component).labor).ok_or(Error::InsufficientCredits)?;}
        self.stock[i]=stock;
        self.health[i]=100;
        self.advance(self.policy.service_ticks);
        Ok(remaining-self.policy.service_ticks)
    }
    fn ensure_free(&self) -> Result<(), Error> {
        if self.in_event { Err(Error::InEvent) } else { Ok(()) }
    }
    fn advance(&mut self, ticks: u32) {
        self.now = self.now.saturating_add(u64::from(ticks));
        // Championship service windows are minutes, not the fraction of a
        // calendar day their abstract tick value represents outside an event.
        let factor=if self.in_event{0.84_f32}else{0.40_f32}.powi(ticks.min(64) as i32);
        for heat in &mut self.thermal{heat.cool(factor);}
        for car in &mut self.axle_thermal{for heat in car{heat.cool(factor);}}
        let seconds=self.elapsed_seconds(ticks);
        for heat in &mut self.heat{heat.cool(seconds);}
        for ts in &mut self.tire_temperature{for t in ts{*t=crate::powertrain_wheels::cool(*t,seconds);}}
        for ts in &mut self.gear_temperatures{for t in ts{*t=crate::powertrain_gears::cool(*t,seconds);}}
        for t in &mut self.clutch_temperature{*t=crate::powertrain_clutch::cool(*t,seconds);}
        self.running_orders.retain(|o|{
            if o.ready_at>self.now{return true;}
            self.running_spares.push(o.part);false
        });
        self.clutch_orders.retain(|o|{
            if o.ready_at>self.now{return true;}
            self.clutch_spares.push(o.part);false
        });
        self.orders.retain(|o| {
            if o.ready_at > self.now { return true; }
            self.stock[o.component as usize] += 1;
            false
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Component::*;
    pub(super) fn fixture() -> Garage {
        Garage::new(Policy { starting_credits: 20, job_credits: 15, job_ticks: 2,
            ticks_per_day: 8, service_ticks: 1, prices: [60, 50, 25, 20, 10],
            standard_ticks: 16, express_ticks: 8, express_cost: 15,
            wear_per_pass: [10, 3, 35, 8, 2] }).unwrap()
    }
    #[test]
    fn dollar_pit_jobs_charge_once_and_insufficient_cash_is_atomic(){
        let mut g=Garage::new_with_economy(Policy{starting_credits:1000,..fixture().policy},EconomyVersion::DollarV1).unwrap();
        g.buy_stock(Fluids,0).unwrap();g.buy_stock(Tires,0).unwrap();
        g.set_in_event(true);
        let cash=g.credits();let t=g.time();
        assert_eq!(g.pit_service(Fluids,1),Ok(0));
        assert_eq!(g.credits(),cash-g.generic_fit_quote(Fluids).labor);
        assert_eq!(g.time(),t+1);
        let cash=g.credits();let t=g.time();
        let stock=g.stock(Tires);let fitted=g.fitted_family(0);
        g.credits=0;
        assert_eq!(g.pit_service(Tires,1),Err(Error::InsufficientCredits));
        assert_eq!((g.credits(),g.time(),g.stock(Tires),g.fitted_family(0)),(0,t,stock,fitted));
        g.credits=cash;
        assert_eq!(g.pit_service(Tires,1),Ok(0));
        assert_eq!(g.credits(),cash-g.running_fit_quote(RunningPartKind::Street).labor);
        assert_eq!(g.stock(Tires),stock-1);
    }
    #[test]
    fn explicit_dollar_orders_debit_exact_material_and_shipping() {
        let mut g=Garage::new_with_economy(Policy{starting_credits:3000,..fixture().policy},EconomyVersion::DollarV1).unwrap();
        assert_eq!(g.economy(),EconomyVersion::DollarV1);
        assert_eq!(g.quote_order(Fluids,false),(85,16));
        assert_eq!(g.place_order(Fluids,false).unwrap().ready_at,16);
        assert_eq!(g.credits(),2915);
        let k=RunningPartKind::Drag;
        let (p,t)=g.running_quote(k,true); assert_eq!((p,t),(1012,8));
        g.order_running(k,true).unwrap();assert_eq!(g.credits(),2915-p);
        let (p,t)=g.clutch_quote(ClutchKind::Reinforced,true);assert_eq!((p,t),(715,8));
        let cash=g.credits();g.order_clutch(ClutchKind::Reinforced,true).unwrap();assert_eq!(g.credits(),cash-p);
        let cash=g.credits();assert_eq!(g.order_running(RunningPartKind::DragBlock,true),Err(Error::InsufficientCredits));
        assert_eq!(g.credits(),cash);
        g.advance(8);
        let item=g.running_spares().iter().find(|p|p.kind==k).unwrap().id;
        let sale=g.running_resale(item).unwrap();assert_eq!(sale,460);g.sell_running(item).unwrap();assert_eq!(g.credits(),cash+sale);
        assert_eq!(g.generic_fit_quote(Fluids).labor,45);
        assert_eq!(g.running_fit_quote(k).labor,90);
        assert_eq!(g.clutch_fit_quote(ClutchKind::Reinforced).labor,475);
    }
    #[test]
    fn explicit_dollar_kit_quotes_are_atomic_and_consumables_match_debits(){
        let mut g=Garage::new_with_economy(Policy{starting_credits:2000,..fixture().policy},EconomyVersion::DollarV1).unwrap();
        let kit=crate::workshop::RunningKit{id:12,parts:vec![RunningPartKind::Drag,RunningPartKind::DragBlock]};
        let cash=g.credits();assert_eq!(g.purchase_running_kit(kit,false),Err(Error::InsufficientCredits));
        assert_eq!(g.credits(),cash);assert!(g.remembered_kits().is_empty());assert!(g.running_orders.is_empty());
        g.enable_chassis_parts();let quote=g.refuel_quote();assert_eq!(quote,9);
        g.refuel().unwrap();assert_eq!(g.credits(),cash-quote);
        g.chassis[0]=90;let cash=g.credits();let q=g.chassis_quote();assert_eq!(q,470);g.repair_chassis().unwrap();assert_eq!(g.credits(),cash-q);
    }
    #[test]
    fn full_kit_restores_active_thermal_baseline_without_time_or_parts_swap(){
        let mut g=fixture();let now=g.now;let cash=g.credits();let ids=g.fitted_running.map(|p|p.id);
        assert_eq!(g.carry_shutdown_wear(0.40),0);assert_eq!(g.carry_shutdown_wear(0.65),1);assert!((g.brake_slip_wear_remainder[0]-0.05).abs()<0.0001);
        g.heat[0]=crate::powertrain_thermal::State::WARM;g.thermal[0]=Thermal{rotor:0.7,fluid:0.5};
        g.gear_temperatures[0]=[112.,98.];g.gear_fatigue[0]=[0.71,0.2];g.clutch_temperature[0]=154.;
        g.tire_temperature[0]=[61.,57.,45.,43.];g.last_clutch_overload[0]=1.;g.brake_slip_wear_remainder[0]=0.7;
        g.heat[1]=crate::powertrain_thermal::State::WARM;g.tire_temperature[1]=[80.;4];
        assert!(g.needs_full_restore());assert!(g.emergency_restore());assert!(!g.needs_full_restore());assert!(!g.emergency_restore());
        assert_eq!(g.now,now);assert_eq!(g.credits(),cash);assert_eq!(g.fitted_running.map(|p|p.id),ids);
        assert_eq!(g.heat[0],crate::powertrain_thermal::State::COLD);assert_eq!(g.thermal[0],Thermal::default());
        assert_eq!(g.tire_temperature[0],[22.;4]);assert_eq!(g.clutch_temperature[0],22.);
        assert_eq!(g.gear_temperatures[0],[22.;2]);assert_eq!(g.gear_fatigue[0],[0.;2]);assert_eq!(g.brake_slip_wear_remainder[0],0.);
        assert_eq!(g.heat[1],crate::powertrain_thermal::State::WARM);assert_eq!(g.tire_temperature[1],[80.;4]);
    }
    #[test]
    fn driven_tire_heat_and_replacements_stay_with_vehicle(){
        let mut g=fixture();let mut w=crate::powertrain_wheels::State::new(g.wheel_hardware(false,true),900.);
        w.driven[0].temperature=110.;w.driven[1].temperature=80.;
        g.apply_wheel_state(w,0.,2);
        assert_eq!(g.wheel_hardware(false,true).temperatures,[110.,80.]);assert_eq!(g.condition(Component::Tires),98);
        assert!(g.emergency_restore());assert_eq!(g.wheel_hardware(false,true).temperatures,[22.,22.]);assert_eq!(g.condition(Component::Tires),100);
        g.apply_wheel_state(w,0.,0);
        let mut parked=[100;COMPONENTS];g.swap_condition(&mut parked);assert_eq!(g.wheel_hardware(false,true).temperatures,[22.;2]);
        g.swap_condition(&mut parked);assert_eq!(g.wheel_hardware(false,true).temperatures,[110.,80.]);
        g.wait_day().unwrap();assert!(g.wheel_hardware(false,true).temperatures[0]<23.);
    }
    #[test]
    fn manual_strength_retains_part_identity_and_gearset(){
        let mut g=fixture();g.award(300);
        let original=g.fitted_family(9);
        let before=g.gear_hardware(false);
        assert!(g.can_manual_build());g.complete_manual_build();
        let after=g.gear_hardware(false);
        assert_eq!(g.fitted_family(9).id,original.id);
        assert_eq!(g.fitted_family(9).health,original.health);
        assert_eq!((after.gear_scale,after.final_scale,after.mesh_eff),(before.gear_scale,before.final_scale,before.mesh_eff));
        assert_eq!(after.gearbox_nm,1800.);
        assert!(!g.can_manual_build());
        assert!(g.order_running(RunningPartKind::BuiltStockGearbox,false).is_err());
        assert!(g.buy_running(RunningPartKind::BuiltCloseGearbox,100,1).is_err());
        g.buy_running(RunningPartKind::CloseGearbox,73,30).unwrap();let id=g.running_spares().last().unwrap().id;
        g.fit_running(id).unwrap();let old=g.gear_hardware(false);g.complete_manual_build();
        assert_eq!(g.fitted_family(9).id,id);assert_eq!(g.fitted_family(9).health,73);
        let new=g.gear_hardware(false);assert_eq!(new.gear_scale,old.gear_scale);
        assert_eq!(new.gearbox_health,old.gearbox_health);assert_eq!(new.gearbox_nm,1800.);
        let mut parked=[100;COMPONENTS];g.swap_condition(&mut parked);assert_eq!(g.fitted_family(9).kind,RunningPartKind::StockGearbox);
        g.swap_condition(&mut parked);assert_eq!(g.fitted_family(9).kind,RunningPartKind::BuiltCloseGearbox);
        assert!(g.running_spares().iter().any(|p|p.id==original.id&&p.kind==RunningPartKind::BuiltStockGearbox));
    }
    #[test]
    fn gearbox_and_differential_are_independent_paid_components(){
        let mut g=fixture();g.award(200);let original=g.fitted_family(9);let original_diff=g.fitted_family(10);
        let price=g.running_quote(RunningPartKind::ReinforcedGearbox,false).0;let money=g.credits();
        g.order_running(RunningPartKind::ReinforcedGearbox,false).unwrap();assert_eq!(g.credits(),money-price);assert_eq!(g.fitted_family(9),original);
        g.wait_day().unwrap();g.wait_day().unwrap();let id=g.running_spares().last().unwrap().id;g.fit_running(id).unwrap();
        assert_eq!(g.fitted_family(9).kind,RunningPartKind::ReinforcedGearbox);assert_eq!(g.fitted_family(10),original_diff);
        assert!(g.running_spares().contains(&original));
        g.buy_running(RunningPartKind::ShortDifferential,75,15).unwrap();let id=g.running_spares().last().unwrap().id;g.fit_running(id).unwrap();
        assert_eq!(g.gear_hardware(false).final_scale,1.12);assert_eq!(g.gear_hardware(false).axle_health,0.75);
        let mut damage=crate::powertrain_gears::State::new(g.gear_hardware(false));damage.axle_damage=80.;g.apply_gear_wear(damage,0.);
        assert!(!g.can_start_pass());assert!(g.emergency_restore());assert!(g.can_start_pass());
        let mut parked=[100;COMPONENTS];g.swap_condition(&mut parked);assert_eq!(g.fitted_family(9).kind,RunningPartKind::StockGearbox);assert_eq!(g.fitted_family(10).kind,RunningPartKind::StockDifferential);
        g.swap_condition(&mut parked);assert_eq!(g.fitted_family(10).kind,RunningPartKind::ShortDifferential);
    }
    #[test]
    fn recover_without_operable_vehicle_and_pay_only_once() {
        let mut g = fixture();
        for _ in 0..3 { g.record_pass(); }
        assert!(!g.can_start_pass());
        assert_eq!(g.place_order(Clutch, false), Err(Error::InsufficientCredits));
        assert_eq!(g.time(), 24);
        g.shop_job().unwrap();
        let order = g.place_order(Clutch, false).unwrap();
        assert_eq!(order.ready_at, 42);
        assert_eq!(g.credits(), 10);
        assert_eq!(g.install(Clutch), Err(Error::NoReplacement));
        for _ in 0..8 { g.shop_job().unwrap(); }
        assert_eq!(g.stock(Clutch), 1);
        assert!(g.orders().is_empty());
        g.install(Clutch).unwrap();
        assert!(g.can_start_pass());
        assert_eq!(g.condition(Engine), 70);
        assert_eq!(g.install(Clutch), Err(Error::NoReplacement));
        assert_eq!(g.credits(), 130);
    }
    #[test]
    fn express_quote_and_event_restrictions_are_enforced() {
        let mut g = fixture();
        assert_eq!(g.quote_order(Fluids, true), (25, 8));
        g.set_in_event(true);
        assert_eq!(g.shop_job(), Err(Error::InEvent));
        assert_eq!(g.place_order(Fluids, false), Err(Error::InEvent));
        assert_eq!(g.wait_day(), Err(Error::InEvent));
        let before = g.current_setup(crate::civic::STOCK).unwrap();
        g.record_pass();
        let after = g.current_setup(crate::civic::STOCK).unwrap();
        assert!(after.drive < before.drive && after.grip < before.grip);
        assert_eq!(g.time(), 0);
        g.set_in_event(false);
        g.shop_job().unwrap();
        g.place_order(Fluids, true).unwrap();
        g.wait_day().unwrap();
        assert_eq!(g.stock(Fluids), 1);
    }
}

#[cfg(test)]
mod fitted_parts_tests {
    use super::*;
    fn garage()->Garage{
        Garage::new(Policy{starting_credits:100,job_credits:12,job_ticks:2,ticks_per_day:8,service_ticks:1,prices:[55,42,26,22,12],standard_ticks:16,express_ticks:8,express_cost:10,wear_per_pass:[7,5,12,8,6]}).unwrap()
    }
    #[test]
    fn physical_clutch_identity_and_condition_survive_purchase_fit_and_car_swap(){
        let mut g=garage();
        for _ in 0..4{g.record_pass();}
        assert_eq!(g.fitted_clutch().health,52);
        let t=g.time();let balance=g.credits();
        g.buy_clutch(ClutchKind::Reinforced,74,23).unwrap();
        let spare=g.clutch_spares()[0];
        assert_eq!(g.fitted_clutch().id,1);
        assert_eq!(g.credits(),balance-23);
        let worn=g.current_setup(crate::civic::STOCK).unwrap();
        g.fit_clutch(spare.id).unwrap();
        assert_eq!(g.fitted_clutch(),spare);
        assert_eq!(g.clutch_spares(),&[ClutchPart{id:1,kind:ClutchKind::Standard,health:52}]);
        assert_eq!(g.time(),t+1);
        let fitted=g.current_setup(crate::civic::STOCK).unwrap();assert_eq!(fitted.drive,worn.drive);assert!(fitted.clutch.capacity(22.)>worn.clutch.capacity(22.));
        let mut parked=[100;5];g.swap_condition(&mut parked);assert_eq!(g.fitted_clutch().id,2);
        g.swap_condition(&mut parked);assert_eq!(g.fitted_clutch(),spare);
        let wear=g.clutch_wear();g.record_pass();assert_eq!(g.fitted_clutch().health,74-wear);
        let price=g.clutch_resale(1).unwrap();let before=g.credits();
        g.sell_clutch(1).unwrap();assert_eq!(g.credits(),before+price);
        assert!(g.sell_clutch(1).is_err());
    }
    #[test]
    fn incompatible_and_delivery_do_not_change_car_or_duplicate_payment(){
        let mut g=garage();
        g.buy_clutch(ClutchKind::OtherGearbox,100,12).unwrap();
        let id=g.clutch_spares()[0].id;let t=g.time();let c=g.credits();
        assert_eq!(g.fit_clutch(id),Err(Error::NoReplacement));
        assert_eq!((g.time(),g.credits()),(t,c));
        g.order_clutch(ClutchKind::Standard,true).unwrap();
        let ordered=g.clutch_orders()[0].part;
        assert!(g.fit_clutch(ordered.id).is_err());
        g.set_in_event(true);
        assert!(g.sell_clutch(id).is_err());assert!(g.fit_clutch(id).is_err());
        assert!(g.wait_day().is_err());g.set_in_event(false);
        let paid=g.credits();g.wait_day().unwrap();
        assert_eq!(g.clutch_orders().len(),0);
        assert_eq!(g.credits(),paid);
        assert!(g.clutch_spares().contains(&ordered));
        g.fit_clutch(ordered.id).unwrap();assert_eq!(g.fitted_clutch(),ordered);
        assert!(g.fit_clutch(ordered.id).is_err());
        assert_eq!(g.credits(),paid);
    }
}

#[cfg(test)]
mod running_parts_tests {
    use super::*;
    fn garage()->Garage{
        Garage::new(Policy{starting_credits:200,job_credits:12,job_ticks:2,ticks_per_day:8,service_ticks:1,prices:[55,42,26,22,12],standard_ticks:16,express_ticks:8,express_cost:10,wear_per_pass:[7,5,12,8,6]}).unwrap()
    }
    #[test]
    fn running_identity_wear_grip_and_active_swap() {
        let mut g=garage();
        let base=crate::civic::STOCK;
        g.record_pass();
        assert_eq!(g.brake_health(),97);
        assert_eq!(g.condition(Component::Fluids),94);
        let initial=g.current_setup(base).unwrap();
        g.buy_running(RunningPartKind::Drag,80,24).unwrap();
        let tire=g.running_spares()[0];
        g.fit_running(tire.id).unwrap();
        assert!(g.current_setup(base).unwrap().grip>initial.grip);
        assert_eq!(g.running_spares()[0].health,92);
        g.buy_running(RunningPartKind::SprintBrake,75,25).unwrap();
        let brake=g.running_spares()[1];
        g.fit_running(brake.id).unwrap();
        assert_eq!(g.brake_health(),75);
        assert_eq!(g.condition(Component::Fluids),94);
        let mut parked=[100;5];
        g.swap_condition(&mut parked);
        assert_eq!(g.fitted_running(false).id,3);assert_eq!(g.fitted_running(true).id,4);
        assert_eq!(g.brake_health(),100);
        g.swap_condition(&mut parked);
        assert_eq!(g.fitted_running(false),tire);assert_eq!(g.fitted_running(true),brake);
        let pre=g.current_setup(base).unwrap().grip;
        g.record_pass();
        assert_eq!(g.fitted_running(false).health,69);
        assert_eq!(g.brake_health(),70);
        assert!(g.current_setup(base).unwrap().grip<pre);
        g.emergency_restore();assert_eq!(g.brake_health(),100);assert_eq!(g.fitted_running(false).health,100);
        assert_eq!(g.fitted_running(true).id,brake.id);
    }
    #[test]
    fn running_atomic_order_fit_restriction_and_resale(){
        let mut g=garage();
        let (q,delay)=g.running_quote(RunningPartKind::EnduranceBrake,true);
        assert_eq!((q,delay),(48,8));
        let cash=g.credits();
        g.order_running(RunningPartKind::EnduranceBrake,true).unwrap();
        let ordered=g.running_orders()[0].part;
        assert_eq!(g.credits(),cash-q);
        assert_eq!(g.fit_running(ordered.id),Err(Error::NoReplacement));
        g.wait_day().unwrap();
        assert_eq!(g.running_spares(),&[ordered]);assert!(g.running_orders().is_empty());
        assert_eq!(g.credits(),cash-q);
        g.buy_running(RunningPartKind::OtherMount,100,12).unwrap();
        let bad=g.running_spares()[1].id;
        assert_eq!(g.fit_running(bad),Err(Error::NoReplacement));
        let t=g.time();let c=g.credits();
        assert_eq!(g.buy_running(RunningPartKind::Drag,100,c+1),Err(Error::InsufficientCredits));
        assert_eq!((g.time(),g.credits()),(t,c));assert_eq!(g.running_spares().len(),2);
        g.buy_running(RunningPartKind::Street,53,8).unwrap();
        let tire=g.running_spares()[2];
        g.set_in_event(true);
        assert_eq!(g.pit_fit_running(ordered.id,1),Err(Error::InEvent));
        assert_eq!(g.pit_fit_running(tire.id,0),Err(Error::InEvent));
        assert_eq!(g.pit_fit_running(tire.id,1),Ok(0));
        assert_eq!(g.fitted_running(false),tire);
        g.set_in_event(false);
        g.fit_running(ordered.id).unwrap();
        assert_eq!(g.fitted_running(true),ordered);
        let resale=g.running_resale(bad).unwrap();let cash=g.credits();
        g.sell_running(bad).unwrap();assert_eq!(g.credits(),cash+resale);
        assert_eq!(g.sell_running(bad),Err(Error::NoReplacement));
    }
    #[test]
    fn tire_legacy_install_is_identity_safe_and_brake_wear_independent(){
        let mut g=garage();
        let healthy=g.current_setup(crate::civic::STOCK).unwrap();
        g.record_brake_wear(27);
        assert_eq!(g.current_setup(crate::civic::STOCK),Some(healthy)); // no official ET impact
        assert_eq!(g.condition(Component::Fluids),100);
        g.emergency_repair(Component::Fluids);
        assert_eq!(g.brake_health(),73);
        g.record_brake_wear(73);assert!(!g.can_start_pass());
        assert_eq!(g.condition(Component::Fluids),100);
        g.emergency_restore();assert_eq!(g.brake_health(),100);assert!(g.can_start_pass());
        g.record_pass();
        let old=g.fitted_running(false);
        g.buy_stock(Component::Tires,20).unwrap();
        g.install(Component::Tires).unwrap();
        assert_eq!(g.stock(Component::Tires),0);
        assert!(g.running_spares().contains(&old));
        assert_ne!(g.fitted_running(false).id,old.id);
        assert_eq!(g.fitted_running(false).health,100);
    }
}

#[cfg(test)]
mod runoff_maintenance_tests {
    use super::*;
    #[test]
    fn heat_is_per_car_and_only_real_idle_intervals_cool_new_heat() {
        let mut g=super::tests::fixture();
        let t=Thermal{rotor:0.56,fluid:0.43};
        g.record_pass_with_brakes([0;COMPONENTS],4);
        g.apply_runoff(&Runoff{thermal:t,chassis:20,..Runoff::default()});
        assert_eq!(g.thermal(),t);assert_eq!(g.brake_health(),96);assert_eq!(g.chassis(),80);
        let mut other=[100;COMPONENTS];
        g.swap_condition(&mut other);assert_eq!(g.thermal(),Thermal::default());assert_eq!(g.chassis(),100);
        g.swap_condition(&mut other);assert_eq!(g.thermal(),t);
        g.set_in_event(true);
        assert_eq!(g.wait_day(),Err(Error::InEvent));
        g.idle_pit(1);let after=g.thermal();assert!(after.rotor<t.rotor&&after.rotor>0.4);
        g.idle_pit(0);assert_eq!(g.thermal(),after); // no double cooling after service
        g.set_in_event(false);
        g.wait_day().unwrap();assert!(g.thermal().rotor<0.002&&g.thermal().fluid<0.02);
        assert_eq!(g.brake_health(),96);assert_eq!(g.chassis(),80);
        let credits=g.credits();let quote=g.chassis_quote();
        g.repair_chassis().unwrap();assert_eq!(g.credits(),credits-quote);
        assert_eq!(g.chassis(),100);assert_eq!(g.brake_health(),96);
    }
}

#[cfg(test)]
mod kit_tests{
    use super::*;
    use crate::workshop::{RunningKit,KitItem};
    #[test]fn commercial_kit_stays_visible_incomplete_without_duplicate_orders(){
        let mut g=super::tests::fixture();g.award(400);
        let kit=RunningKit{id:1,parts:vec![RunningPartKind::LargeRadiator,RunningPartKind::OilCooler]};
        let before=g.credits();let total=kit.parts.iter().map(|&k|g.running_quote(k,false).0).sum::<u32>();
        g.purchase_running_kit(kit.clone(),false).unwrap();assert_eq!(g.credits(),before-total);
        assert_eq!(g.remembered_kits(),&[kit]);assert_eq!(g.running_orders().len(),2);
        assert!(g.running_kit_plan(1).unwrap().iter().all(|l|matches!(l,KitItem::Incoming{..})));
        assert!(g.complete_running_kit(1,true).is_err());assert_eq!(g.credits(),before-total);
        g.wait_day().unwrap();g.wait_day().unwrap();
        let p=g.running_spares().iter().find(|p|p.kind==RunningPartKind::LargeRadiator).unwrap().id;
        g.fit_running(p).unwrap();assert!(matches!(g.running_kit_plan(1).unwrap()[0],KitItem::Installed(_)));
        let oil=g.running_spares().iter().find(|p|p.kind==RunningPartKind::OilCooler).unwrap().id;
        g.sell_running(oil).unwrap();
        assert!(matches!(g.running_kit_plan(1).unwrap()[1],KitItem::Missing{..}));
        let before=g.credits();let exact=g.running_quote(RunningPartKind::OilCooler,true).0;
        g.complete_running_kit(1,true).unwrap();assert_eq!(g.credits(),before-exact);
        assert_eq!(g.running_orders().len(),1);assert_eq!(g.running_orders()[0].part.kind,RunningPartKind::OilCooler);
        assert!(g.complete_running_kit(1,true).is_err());
        assert_eq!(g.credits(),before-exact);
    }
    #[test]fn bundles_choose_highest_condition_and_never_partially_charge(){
        let mut g=super::tests::fixture();
        let kit=RunningKit{id:2,parts:vec![RunningPartKind::HighFlowPump,RunningPartKind::HighFlowInjectors]};
        let money=g.credits();assert!(g.purchase_running_kit(kit.clone(),false).is_err());
        assert_eq!(g.credits(),money);assert!(g.running_orders().is_empty());assert!(g.remembered_kits().is_empty());
        g.award(400);g.purchase_running_kit(kit,false).unwrap();g.wait_day().unwrap();g.wait_day().unwrap();
        g.buy_running(RunningPartKind::HighFlowPump,80,4).unwrap();
        let first=g.running_spares().iter().find(|p|p.kind==RunningPartKind::HighFlowPump&&p.health==100).unwrap().id;
        assert!(matches!(g.running_kit_plan(2).unwrap()[0],KitItem::Spare(p) if p.id==first));
        let first_reservation=g.reserve_running(first).unwrap();
        let alternate=g.running_spares().iter().find(|p|p.kind==RunningPartKind::HighFlowPump).unwrap().id;
        let alternate_reservation=g.reserve_running(alternate).unwrap();
        assert!(matches!(g.running_kit_plan(2).unwrap()[0],KitItem::Reserved(p) if p.id==first));
        assert!(g.complete_running_kit(2,true).is_err());
        g.complete_reserved(first_reservation);g.complete_reserved(alternate_reservation);
        assert!(g.purchase_running_kit(RunningKit{id:3,parts:vec![RunningPartKind::OtherPump]},false).is_err());
        assert!(g.purchase_running_kit(RunningKit{id:4,parts:vec![RunningPartKind::StockPump,RunningPartKind::HighFlowPump]},false).is_err());
    }
}
