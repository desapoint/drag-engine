//! Initial DollarV1 replacement-material and labor catalogue.
//! These are intentionally fictional in-game asks, not conversion ratios or
//! contemporary dealership quotes. Fitment, time and expertise stay authoritative.
use crate::{
    economy::CashQuote,
    f_garage::{ClutchKind, Component, RunningPartKind},
    platform_upgrade::Upgrade,
    vehicle_platform::ModelId,
    workshop::{self, FitQuote},
};

pub fn generic_material(component: Component) -> u32 {
    match component {
        Component::Engine => 2400, Component::Gearbox => 1500,
        Component::Clutch => 370, Component::Tires => 420, Component::Fluids => 85,
    }
}

pub fn generic_fit(component: Component) -> FitQuote {
    let q = workshop::generic_quote(component);
    FitQuote { labor: match component {
        Component::Engine => 950, Component::Gearbox => 700,
        Component::Clutch => 475, Component::Tires => 90, Component::Fluids => 45,
    }, ..q }
}

pub fn clutch_material(kind: ClutchKind) -> u32 {
    match kind {
        ClutchKind::Standard => 370, ClutchKind::Reinforced => 650,
        ClutchKind::OtherGearbox => 820, ClutchKind::Competition => 1150, ClutchKind::Drag => 1950,
    }
}

pub fn running_material(kind: RunningPartKind) -> u32 {
    use RunningPartKind::*;
    match kind {
        Street=>420, Drag=>920, EnduranceTire=>680, OtherRim=>570,
        StandardBrake=>380, SprintBrake=>740, EnduranceBrake=>960, OtherMount=>620,
        NaturallyAspirated=>250, StreetTurbo=>2400, RootsSupercharger=>2850, OtherManifold=>2800,
        StockPump=>160, HighFlowPump=>390, OtherPump=>450,
        StockInjectors=>270, HighFlowInjectors=>640, OtherInjectors=>700,
        StockRadiator=>210, LargeRadiator=>460, StockOilCooling=>140, OilCooler=>380,
        StockChargeCooling=>180, Intercooler=>580, OtherRadiator=>420, OtherOilCooler=>330, OtherIntercooler=>520,
        StockFlywheel=>250, LightFlywheel=>480, HeavyFlywheel=>410, OtherFlywheel=>460,
        StockGearbox=>1500, ReinforcedGearbox=>2600, CloseGearbox=>3150, DragGearbox=>4400, OtherTransmission=>2900,
        StockDifferential=>650, HelicalDifferential=>980, PlatedDifferential=>1450, ShortDifferential=>990, LongDifferential=>900, OtherDifferential=>1100,
        FrontPadsStock=>110, FrontPadsSprint=>185, FrontPadsEndurance=>260,
        FrontRotorStock=>170, FrontRotorSprint=>300, FrontRotorEndurance=>420,
        FrontCaliperStock=>280, FrontCaliperSprint=>500, FrontCaliperEndurance=>690,
        RearPadsStock=>95, RearPadsSprint=>150, RearPadsEndurance=>210,
        RearRotorStock=>145, RearRotorSprint=>250, RearRotorEndurance=>340,
        RearCaliperStock=>220, RearCaliperSprint=>420, RearCaliperEndurance=>565,
        StockSuspension=>430, StreetCoilovers=>840, DragCoilovers=>1300,
        StockRims=>430, ForgedRims=>1320, SteelRims=>300, OtherRims=>650,
        StockBlock=>850, ReinforcedBlock=>1800, DragBlock=>3400, OtherBlock=>1700,
        StockPistonRods=>620, ForgedPistonRods=>1320, DragPistonRods=>2250, OtherPistonRods=>1550,
        StockCrank=>520, ForgedCrank=>1250, LightCrank=>1780, StrokerCrank=>1850, StrokerPistonRods=>1500, OtherCrank=>1400,
        StockHead=>650, SportHead=>1350, DragHead=>2350, OtherHead=>1250,
        StockCam=>290, TorqueCam=>480, StreetCam=>620, HighRpmCam=>890, OtherCam=>650,
        StockEcu=>280, ProgrammableEcu=>950, OtherEcu=>820,
        StockIgnition=>160, SportIgnition=>290, DragIgnition=>510, OtherIgnition=>310,
        StockIntakeManifold=>230, TorqueIntakeManifold=>390, StreetIntakeManifold=>560, DragIntakeManifold=>850, OtherIntakeManifold=>630,
        StockAirDuct=>85, ColdAirDuct=>210, DragAirDuct=>360, OtherAirDuct=>220,
        StockHeader=>280, TorqueHeader=>510, DragHeader=>850, OtherHeader=>640,
        StockExhaustLine=>380, SportExhaustLine=>690, DragExhaustLine=>980, OtherExhaustLine=>750,
        StockOilPump=>160, SportOilPump=>310, DragOilPump=>510, OtherOilPump=>300,
        StockOilPan=>115, BaffledOilPan=>240, DragOilPan=>390, OtherOilPan=>250,
        StockWaterPump=>130, SportWaterPump=>260, ElectricWaterPump=>420, OtherWaterPump=>320,
        StockCoolantCircuit=>90, SportCoolantCircuit=>190, DragCoolantCircuit=>290, OtherCoolantCircuit=>230,
        StockTiming=>210, SportTiming=>340, DragTiming=>520, OtherTiming=>390,
        StockWastegate=>135, SportWastegate=>290, DragWastegate=>440, OtherWastegate=>320,
        RecircBov=>120, AtmosphericBov=>235, FlutterBov=>285, OtherBov=>220,
        NoNitrous=>70, StreetNitrous=>760, DragNitrous=>1240, OtherNitrous=>920,
        StockHalfshafts=>320, StreetHalfshafts=>520, SportHalfshafts=>850, DragHalfshafts=>1450, OtherHalfshafts=>680,
        AdjustableDifferential=>1720, LockedSpool=>1300, WeldedDifferential=>650, WeldedLongDifferential=>900,
        StockInterior=>250, StrippedInterior=>40, LightInterior=>640,
        StockTank=>320, SmallTank=>360, FuelCell=>650,
        NoCage=>65, StreetCage=>850, RaceCage=>1650,
        StockSeat=>180, RaceSeat=>430, StockBelt=>85, RaceHarness=>250,
        StockPanels=>450, LightPanels=>1850, NoParachute=>40, DragParachute=>980,
        StockWing=>150, LightWing=>430, SportTire16=>620, WideDragTire15=>1050,
        SportRim16=>750, WideDragRim15=>820, BigFrontPad=>230, BigFrontRotor=>490, BigFrontCaliper=>780,
        BuiltStockGearbox=>2800, BuiltCloseGearbox=>4500, BuiltReinforcedGearbox=>3800,
    }
}

pub fn running_fit(kind: RunningPartKind) -> FitQuote {
    let q = workshop::running_quote(kind);
    let labor = match kind.family() {
        0=>90, 1=>220, 2=>540, 3=>170, 4=>210, 5=>185, 6=>170, 7=>190, 8=>420,
        9=>700, 10=>460,
        11..=16=>match (kind.family()-11)%3 { 0=>95,1=>125,_=>145 },
        17=>370, 18=>90, 19=>1250, 20=>950, 21=>1550, 22=>820, 23=>450,
        24=>240, 25=>100, 26=>260, 27=>70, 28=>300, 29=>180,
        30=>400, 31=>260, 32=>240, 33=>130, 34=>470,
        35=>160, 36=>85, 37=>300, 38=>280,
        45=>140, 46=>280, 47=>650, 48=>125, 49=>95, 50=>275, 51=>330, 52=>110,
        _=>unreachable!("catalogue family"),
    };
    FitQuote { labor, ..q }
}

/// Material-only order and full service share the same catalogue amounts.
/// Express fulfillment changes shipping only, not the fitting labor.
pub fn quote(material: u32, fit: FitQuote, express: bool) -> CashQuote {
    CashQuote { material, labor: fit.labor, shipping: if express { express_shipping(material) } else { 0 } }
}
pub fn express_shipping(material: u32) -> u32 {
    (material.div_ceil(10)).clamp(25, 250)
}
pub fn fuel(amount_l: f32) -> u32 {
    if !amount_l.is_finite() || amount_l <= 0. { return 0; }
    (amount_l * 1.65).ceil() as u32
}
pub fn nitrous(amount_kg: f32) -> u32 {
    if !amount_kg.is_finite() || amount_kg <= 0. { return 0; }
    (amount_kg * 22.).ceil() as u32
}

/// Model-specific specialist compatibility is evaluated by the existing
/// catalogue. Only the material and labor fields change; no extra availability.
pub fn specialist_quote(model: ModelId, id: u16) -> Option<(u32, FitQuote)> {
    let (_, legacy) = crate::platform_workshop::SpecialistWorkshop::quote(model, id)?;
    if let Some(k) = RunningPartKind::from_id(u32::from(id)).filter(|k|k.chassis_part()) {
        return Some((running_material(k), running_fit(k)));
    }
    let (material, labor) = match id {
        156=>(620,550),157=>(1050,550),158=>(1750,550),
        159=>(680,900),160=>(1250,900),161=>(2100,900),
        162=>(800,230),
        163=>(820,750),164=>(1500,750),165=>(2450,750),
        166=>(1150,950),167=>(2050,950),168=>(3200,950),
        172=>(1100,620),173=>(1550,620),174=>(1850,620),175=>(2500,620),
        176=>(420,280),177=>(650,280),178=>(950,280),179=>(1500,280),
        300..=380=>{
            let u=Upgrade::from_id(id)?;
            let (prices,labor)=match u.target {
                1=>([1500,2750,4500],850),2=>([370,850,1800],480),
                3=>([420,710,1050],90),6|9=>([110,190,280],95),
                7|10=>([170,310,470],125),8|11=>([280,520,810],145),
                12|14=>([650,1200,2000],460),13|15=>([320,720,1450],280),
                19=>([250,2400,4400],540),20=>([160,390,720],170),
                21=>([270,640,1120],210),22=>([210,530,1050],185),
                23=>([1450,3200,5900],1450),24=>([650,1350,2350],820),
                25=>([290,620,890],450),26=>([230,560,850],260),_=>return None,
            };
            let fit=model.model().fit;
            let (n,d)=match u.target {
                3=>(fit.rim_width_mm,178),
                6..=8=>(fit.brake_diameter_mm,280),
                9..=11=>(model.identity().map_or(fit.brake_diameter_mm,|i|i.rear_brake_mm),280),
                _=>(1,1)
            };
            (u32::from(n).saturating_mul(prices[u.grade as usize]).div_ceil(d),labor)
        },
        _=>return None,
    };
    Some((material,FitQuote{labor,..legacy}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_running_prices_and_compatible_fit_times() {
        for id in 0..=255 {
            if let Some(k)=RunningPartKind::from_id(id) {
                let material=running_material(k); assert!(material>0,"{k:?}");
                let fit=running_fit(k); let old=workshop::running_quote(k);
                assert_eq!(fit.professional_ticks,old.professional_ticks);
                assert_eq!(fit.self_ticks,old.self_ticks);
                assert_eq!(fit.expertise_required,old.expertise_required);
                assert!(fit.labor>0);
                let q=quote(material,fit,true);assert_eq!(q.total(),Some(material+fit.labor+q.shipping));
                assert_eq!(q.diy().total(),Some(material+q.shipping));
            }
        }
    }
    #[test]
    fn specialist_availability_and_fit_metadata_unchanged() {
        for model in ModelId::ALL {
            for id in 1..=380 {
                let old=crate::platform_workshop::SpecialistWorkshop::quote(model,id);
                let new=specialist_quote(model,id);
                assert_eq!(old.is_some(),new.is_some(),"{model:?} {id}");
                if let (Some((_,a)),Some((m,b)))=(old,new) {
                    assert!(m>0&&b.labor>0);
                    assert_eq!((a.professional_ticks,a.self_ticks,a.expertise_required),(b.professional_ticks,b.self_ticks,b.expertise_required));
                }
            }
        }
    }
    #[test]
    fn initial_cost_hierarchy_and_consumables() {
        use RunningPartKind::*;
        assert!(running_material(StreetTurbo)>running_material(DragAirDuct));
        assert!(running_material(DragBlock)>running_material(ReinforcedBlock));
        assert!(running_material(Drag)>running_material(Street));
        assert!(running_material(StrippedInterior)<running_material(LightInterior));
        assert_eq!(fuel(5.),9); assert_eq!(fuel(0.),0); assert_eq!(nitrous(4.),88);
        assert_eq!(express_shipping(85),25);assert_eq!(express_shipping(5900),250);
        for c in [Component::Engine,Component::Gearbox,Component::Clutch,Component::Tires,Component::Fluids]{
            assert!(generic_material(c)>0&&generic_fit(c).labor>0)
        }
    }
}
