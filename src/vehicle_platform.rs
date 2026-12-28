//! Versioned model definitions for the multi-platform career.
//! These are original game fixtures, not OEM homologation data. The old Civic
//! save has its own immutable baseline. New models are not exposed in the
//! career until their fleet, artwork and workshop paths are connected.
use crate::{civic,driveline::{DriveLayout, GearboxFamily, Platform, PropShaft, RearAxle, TransferCase}, powertrain_transmission::{Hardware as Transmission, Variator}, race::CarSpec};

#[repr(u16)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModelId {
    CivicLegacy = 1,
    RearCoupe = 2,
    RearAutomatic = 3,
    AllWheelSport = 4,
    DualClutchHatch = 5,
    CvtCompact = 6,
    SequentialCoupe = 7,
    Mazda3Gx = 8,
    Mazda3GsAwd = 9,
    Mazda3GtTurbo = 10,
    Mazda3SportGx = 11,
    Mazda3SportGtManual = 12,
    Mazda3SportGtTurbo = 13,
    ForteLx = 14,
    ForteEx = 15,
    ForteGtLine = 16,
    ForteGtLimited = 17,
    CivicLxB = 18,
    CivicEx = 19,
    CivicSport = 20,
    CivicTouring = 21,
    CivicSi = 22,
    SentraSv = 23,
    SentraSr = 24,
    CorollaSeUpgrade = 25,
    ElantraEssential = 26,
    ElantraPreferred = 27,
    ElantraLuxury = 28,
    ElantraNLine = 29,
    Accord18LxManual = 30,
    Accord18SportManual = 31,
    Accord18Sport20Manual = 32,
    Accord24Ex = 33,
    JettaComfortline19 = 34,
    GolfComfortline19 = 35,
    GolfGtiRabbit19 = 36,
    GolfR19 = 37,
    FocusSeSport16 = 38,
    FocusTitanium16 = 39,
    Mazda6Sport18 = 40,
    Mazda6Touring18 = 41,
    Mazda6GrandTouring18 = 42,
    Mx5Sport19 = 43,
    Mx5Club19 = 44,
    Mx5RfGt19 = 45,
    BrzTs24 = 46,
    Gr86Base24 = 47,
    Gr86Premium24 = 48,
    ImprezaBase24 = 49,
    ImprezaSport24 = 50,
    ImprezaRs24 = 51,
    WrxBase21 = 52,
    WrxPremium21 = 53,
    MustangV615 = 54,
    MustangEco15 = 55,
    MustangGt15 = 56,
    ChallengerRt15 = 57,
    ChallengerScat15 = 58,
    CruzeL16 = 59,
    CruzeLs16 = 60,
    CamaroLtTurbo16 = 61,
    CamaroLtV616 = 62,
    Bmw323i11 = 63,
    Bmw328i11 = 64,
    CamryLe17 = 65,
    CamryXleV617 = 66,
    AltimaS16 = 67,
    AltimaSlV616 = 68,
    LancerEsMt17 = 69,
    LancerEsCvt17 = 70,
    Legacy25Mt17 = 71,






}

impl ModelId {
    pub const ALL: [Self; 71] = [Self::CivicLegacy, Self::RearCoupe, Self::RearAutomatic, Self::AllWheelSport, Self::DualClutchHatch, Self::CvtCompact, Self::SequentialCoupe,
        Self::Mazda3Gx, Self::Mazda3GsAwd, Self::Mazda3GtTurbo, Self::Mazda3SportGx, Self::Mazda3SportGtManual, Self::Mazda3SportGtTurbo, Self::ForteLx, Self::ForteEx, Self::ForteGtLine,Self::ForteGtLimited,Self::CivicLxB,Self::CivicEx,Self::CivicSport,Self::CivicTouring,Self::CivicSi,Self::SentraSv,Self::SentraSr,Self::CorollaSeUpgrade,Self::ElantraEssential,Self::ElantraPreferred,Self::ElantraLuxury,Self::ElantraNLine,Self::Accord18LxManual,Self::Accord18SportManual,Self::Accord18Sport20Manual,Self::Accord24Ex,Self::JettaComfortline19,Self::GolfComfortline19,Self::GolfGtiRabbit19,Self::GolfR19,Self::FocusSeSport16,Self::FocusTitanium16,Self::Mazda6Sport18,Self::Mazda6Touring18,Self::Mazda6GrandTouring18,Self::Mx5Sport19,Self::Mx5Club19,Self::Mx5RfGt19,Self::BrzTs24,Self::Gr86Base24,Self::Gr86Premium24,Self::ImprezaBase24,Self::ImprezaSport24,Self::ImprezaRs24,Self::WrxBase21,Self::WrxPremium21,Self::MustangV615,Self::MustangEco15,Self::MustangGt15,Self::ChallengerRt15,Self::ChallengerScat15,Self::CruzeL16,Self::CruzeLs16,Self::CamaroLtTurbo16,Self::CamaroLtV616,Self::Bmw323i11,Self::Bmw328i11,Self::CamryLe17,Self::CamryXleV617,Self::AltimaS16,Self::AltimaSlV616,Self::LancerEsMt17,Self::LancerEsCvt17,Self::Legacy25Mt17];
    pub fn from_id(id: u16) -> Option<Self> { Self::ALL.into_iter().find(|m| *m as u16 == id) }
    /// Factory vehicle classes for the staged career market. A used
    /// starter is always class 1 regardless of the model it resembles.
    pub fn factory_class(self)->u32{match self{Self::CivicLegacy=>1,Self::CvtCompact|Self::RearCoupe|Self::RearAutomatic|Self::Mazda3Gx|Self::Mazda3GsAwd|Self::Mazda3SportGx|Self::Mazda3SportGtManual|Self::ForteLx|Self::ForteEx|Self::ForteGtLine|Self::CivicLxB|Self::CivicEx|Self::CivicSport|Self::CivicTouring|Self::SentraSv|Self::SentraSr|Self::CorollaSeUpgrade|Self::ElantraEssential|Self::ElantraPreferred|Self::ElantraLuxury|Self::Accord18LxManual|Self::Accord18SportManual|Self::Accord24Ex|Self::JettaComfortline19|Self::GolfComfortline19|Self::FocusSeSport16|Self::FocusTitanium16|Self::Mazda6Sport18|Self::Mazda6Touring18|Self::Mx5Sport19|Self::Mx5Club19|Self::Mx5RfGt19|Self::ImprezaBase24|Self::ImprezaSport24|Self::ImprezaRs24|Self::CruzeL16|Self::CruzeLs16|Self::Bmw323i11|Self::Bmw328i11|Self::CamryLe17|Self::AltimaS16|Self::LancerEsMt17|Self::LancerEsCvt17|Self::Legacy25Mt17=>2,
        Self::DualClutchHatch|Self::AllWheelSport|Self::Mazda3GtTurbo|Self::Mazda3SportGtTurbo|Self::ForteGtLimited|Self::CivicSi|Self::ElantraNLine|Self::Accord18Sport20Manual|Self::GolfGtiRabbit19|Self::Mazda6GrandTouring18|Self::BrzTs24|Self::Gr86Base24|Self::Gr86Premium24|Self::WrxBase21|Self::WrxPremium21|Self::MustangV615|Self::MustangEco15|Self::CamaroLtTurbo16|Self::CamaroLtV616|Self::CamryXleV617|Self::AltimaSlV616=>3,Self::SequentialCoupe|Self::GolfR19|Self::MustangGt15|Self::ChallengerRt15|Self::ChallengerScat15=>4}}
    pub fn model(self) -> &'static Model {
        let i=self as usize-1;
        if i<MODELS.len(){&MODELS[i]}else{&daily_roster::MODELS[i-MODELS.len()]}
    }
    pub fn identity(self)->Option<&'static daily_roster::TrimIdentity>{daily_roster::identity(self)}
    pub fn is_daily_roster(self)->bool{self.identity().is_some()}
    /// Physical engine layout determines firing cadence and exhaust banks.
    pub fn engine_layout(self)->crate::audio::EngineLayout{if matches!(self,Self::Bmw323i11|Self::Bmw328i11){crate::audio::EngineLayout::InlineSix}else if matches!(self,Self::MustangV615|Self::CamaroLtV616|Self::CamryXleV617|Self::AltimaSlV616){crate::audio::EngineLayout::EvenFireV6}else if matches!(self,Self::MustangGt15|Self::ChallengerRt15|Self::ChallengerScat15){crate::audio::EngineLayout::CrossPlaneV8}else if matches!(self,Self::BrzTs24|Self::Gr86Base24|Self::Gr86Premium24|Self::ImprezaBase24|Self::ImprezaSport24|Self::ImprezaRs24|Self::WrxBase21|Self::WrxPremium21|Self::Legacy25Mt17){crate::audio::EngineLayout::BoxerFour}else{crate::audio::EngineLayout::InlineFour}}
    /// Estimated combined crank/flywheel/clutch inertia; mass is already included in OEM curb mass.
    pub fn engine_inertia(self)->f32{match self{
        Self::Mx5Sport19|Self::Mx5Club19=>0.21,Self::Mx5RfGt19=>0.26,
        Self::BrzTs24|Self::Gr86Base24=>0.24,Self::Gr86Premium24=>0.28,
        Self::ImprezaBase24|Self::ImprezaSport24=>0.26,Self::ImprezaRs24=>0.30,
        Self::WrxBase21|Self::WrxPremium21=>0.31,Self::MustangV615=>0.35,Self::MustangEco15=>0.29,Self::MustangGt15=>0.42,Self::ChallengerRt15=>0.48,Self::ChallengerScat15=>0.51,Self::CruzeL16=>0.23,Self::CruzeLs16=>0.27,Self::CamaroLtTurbo16=>0.28,Self::CamaroLtV616=>0.34,Self::Bmw323i11=>0.29,Self::Bmw328i11=>0.32,Self::CamryLe17=>0.29,Self::CamryXleV617=>0.36,Self::AltimaS16=>0.29,Self::AltimaSlV616=>0.36,Self::LancerEsMt17=>0.25,Self::LancerEsCvt17=>0.28,Self::Legacy25Mt17=>0.29,_=>0.27}}
    pub fn mechanical_center(self)->bool{matches!(self,Self::WrxBase21|Self::WrxPremium21|Self::Legacy25Mt17)}
    pub fn engine_acoustics(self)->Option<crate::audio::EngineAcoustics>{
        let trim=self.identity()?;let m=self.model();
        let liters=trim.displacement_cc as f32/1000.;
        let turbo=trim.engine.stock_boost_psi>0.;
        // Approximate header dimensions from displacement per cylinder and
        // exhaust layout, not a manufactured audio pitch difference.
        let scale=(liters/2.).cbrt();
        let layout=self.engine_layout();
        // OEM firing order in zero-indexed cylinder numbering. Ford numbers banks
        // consecutively; GM/Chrysler use odd/even numbering.
        if layout==crate::audio::EngineLayout::InlineSix{
            let scale=(liters/3.).cbrt();
            return Some(crate::audio::EngineAcoustics{layout,liters,order:&[0,4,2,5,1,3],banks:[0;8],
                primary_m:[0.48,0.51,0.54,0.58,0.62,0.66,0.5,0.5].map(|m|m*scale),collector_m:[0.47*scale;2],exhaust_m:m.wheelbase_m*0.70,turbocharged:turbo})
        }
        let v=match self{
            Self::MustangV615=>Some((&[0,3,1,4,2,5][..],[0,0,0,1,1,1,0,0])),
            Self::CamaroLtV616|Self::CamryXleV617|Self::AltimaSlV616=>Some((&[0,1,2,3,4,5][..],[0,1,0,1,0,1,0,0])),
            Self::MustangGt15=>Some((&[0,4,3,7,5,2,6,1][..],[0,0,0,0,1,1,1,1])),
            Self::ChallengerRt15|Self::ChallengerScat15=>Some((&[0,7,3,2,5,4,6,1][..],[0,1,0,1,0,1,0,1])),
            _=>None};
        if let Some((order,banks))=v{
            let scale=(liters/layout.cylinders() as f32/0.5).cbrt();
            let primary=if self==Self::CamryXleV617{[0.32,0.38,0.36,0.42,0.39,0.45,0.5,0.5]}else if self==Self::AltimaSlV616{[0.35,0.37,0.40,0.41,0.45,0.48,0.5,0.5]}else if layout==crate::audio::EngineLayout::CrossPlaneV8{[0.52,0.47,0.51,0.57,0.53,0.49,0.50,0.56]}else{[0.40,0.42,0.48,0.46,0.51,0.50,0.5,0.5]};
            return Some(crate::audio::EngineAcoustics{layout,liters,order,banks,primary_m:primary.map(|m|m*scale),collector_m:[0.42*scale,0.46*scale],exhaust_m:(m.wheelbase_m*0.72).clamp(0.2,2.5),turbocharged:turbo})
        }
        let boxer=self.engine_layout()==crate::audio::EngineLayout::BoxerFour;
        let primary=if boxer{if turbo{[0.32,0.33,0.32,0.33]}else{[0.46,0.47,0.46,0.47]}}else if turbo{[0.24,0.27,0.25,0.28]}else{[0.43,0.48,0.44,0.50]};
        let mut runners=[0.5;8];for (target,v) in runners[..4].iter_mut().zip(primary){*target=v*scale;}
        let collector=if turbo{0.30}else{0.39};
        Some(crate::audio::EngineAcoustics{layout:self.engine_layout(),liters,order:if boxer{&[0,2,1,3]}else{&[0,2,3,1]},banks:if boxer{[0,1,0,1,0,0,0,0]}else{[0;8]},
            primary_m:runners,collector_m:[collector*scale;2],exhaust_m:(m.wheelbase_m*0.64).clamp(0.2,2.5),turbocharged:turbo})
    }
    pub fn market_family(self)->&'static str{self.identity().map_or("Legacy platform",|i|i.family)}
    pub fn stock_center_id(self)->u16{if self.is_daily_roster()&&self.model().drive==DriveLayout::AllWheel&&!self.mechanical_center(){174}else{172}}
    pub fn prize_bit(self)->Option<u128>{if self!=Self::CivicLegacy{Some(1u128<<(self as u16-1))}else{None}}

}

/// Stable fitment groups, independent of a product's marketing name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EngineMount { CivicI4, LongitudinalI4, TransverseSportI4, TransverseCompactI4, MazdaSkyactiv25Na, MazdaSkyactiv25Turbo, KiaNu20Mpi, KiaGamma16T,HondaK20C2,HondaL15Turbo,NissanMr20Dd,Toyota2ZrFe, HyundaiNu20Atkinson,HyundaiGamma16Cvvd, HondaAccord18L15T,HondaAccord18K20T,HondaAccord24L15T,VwEa21114T,VwEa888Gti,VwEa888R,FordDuratec20,Mazda6SkyactivNa,Mazda6SkyactivT,MazdaMx5Pe,SubaruFa24,ToyotaFa24,SubaruFb20,SubaruFb25,SubaruFa20T,FordCyclone37,FordEcoboost23Long,FordCoyote50,Hemi57,Hemi64,ChevyLe2,ChevyLtg,ChevyLgx,BmwN52B25,BmwN52B30,Toyota2ArFe,Toyota2GrFe,NissanQr25De,NissanVq35De,Mitsu4B11,SubaruLegacyFb25 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gearcase { CivicManual, RearManual, RearAutomatic, AwdManual, TransverseDct, TransverseCvt, RearSequential, Mazda6AtFwd, Mazda6AtAwd, Mazda6MtFwd, KiaIvt, Kia7Dct,HondaCvt20,HondaCvt15T,HondaSi6Mt,NissanXtronic,ToyotaCvtiS, HyundaiSmartstreamIvt, Hyundai7Dct, HondaAccord18Mt15T,HondaAccord18Mt20T,HondaAccord24Cvt,VwMq250Jetta,VwMq250Golf,VwMq350Gti,VwMq350R,FordMt5,FordPowershift6,Mazda6Mt,Mazda6At,Mazda6TAt,Mx5Mt,Mx5At,Brz6Mt,Gr86Mt,Gr86At,ImprezaTr580,WrxTy75,MustangMt82V6,MustangMt82Eco,MustangMt82Gt,ChallengerTr6060Rt,ChallengerTr6060Scat,CruzeM32,Cruze6T35,CamaroTr3160Ltg,CamaroTr3160Lgx,Bmw323Gs6,Bmw328Gs6,CamryU760E,CamryU660E,AltimaRe0F10D,AltimaRe0F10E,LancerF5Mbb,LancerCvt8,Legacy6Mt }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fitment {
    pub engine_mount: EngineMount,
    pub gearcase: Gearcase,
    pub wheel_bolts: u8,
    pub bolt_circle_mm: u16,
    pub rim_inches: u8,
    pub rim_width_mm: u16,
    pub brake_diameter_mm: u16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Model {
    pub id: ModelId,
    pub key: &'static str,
    pub name: &'static str,
    pub drive: DriveLayout,
    pub gearbox: GearboxFamily,
    pub forward_gears: u8,
    /// Internal ratios only. A CVT has no fixed gears.
    pub ratios: [f32; 6],
    pub final_drive: f32,
    pub curb_kg: f32,
    pub wheelbase_m: f32,
    pub cg_height_m: f32,
    pub front_weight: f32,
    pub tire_radius_m: f32,
    pub wheel_inertia: f32,
    pub grip: f32,
    pub engine_drive: f32,
    pub redline: f32,
    pub boost_psi: f32,
    pub tank_l: f32,
    pub fuel_position: f32,
    pub gearbox_nm: f32,
    pub differential_nm: f32,
    pub halfshaft_nm: f32,
    pub clutch_nm: f32,
    pub base_price: u32,
    pub fit: Fitment,
}
const CIVIC_FIT: Fitment = Fitment{engine_mount:EngineMount::CivicI4,gearcase:Gearcase::CivicManual,wheel_bolts:4,bolt_circle_mm:100,rim_inches:15,rim_width_mm:152,brake_diameter_mm:262};
const REAR_FIT: Fitment = Fitment{engine_mount:EngineMount::LongitudinalI4,gearcase:Gearcase::RearManual,wheel_bolts:5,bolt_circle_mm:114,rim_inches:16,rim_width_mm:178,brake_diameter_mm:280};
const FWD_SPORT_FIT: Fitment = Fitment{engine_mount:EngineMount::TransverseSportI4,gearcase:Gearcase::TransverseDct,wheel_bolts:5,bolt_circle_mm:112,rim_inches:17,rim_width_mm:190,brake_diameter_mm:312};
const MODELS: [Model;7] = [
    Model{id:ModelId::CivicLegacy,key:"civic-ek-fixture",name:"Civic EK-inspired 1.6 I4",drive:DriveLayout::Front,gearbox:GearboxFamily::Manual,forward_gears:6,ratios:[0.;6],final_drive:3.8,curb_kg:1040.,wheelbase_m:2.62,cg_height_m:0.48,front_weight:0.62,tire_radius_m:0.285,wheel_inertia:0.95,grip:1.45,engine_drive:0.51,redline:6900.,boost_psi:0.,tank_l:45.,fuel_position:0.20,gearbox_nm:600.,differential_nm:6500.,halfshaft_nm:1600.,clutch_nm:280.,base_price:85,fit:CIVIC_FIT},
    Model{id:ModelId::RearCoupe,key:"rear-coupe-5mt",name:"Roadster 2.0 · 5MT",drive:DriveLayout::Rear,gearbox:GearboxFamily::Manual,forward_gears:5,ratios:[3.56,2.10,1.40,1.00,0.82,0.],final_drive:3.90,curb_kg:1120.,wheelbase_m:2.35,cg_height_m:0.47,front_weight:0.51,tire_radius_m:0.301,wheel_inertia:1.03,grip:1.48,engine_drive:0.73,redline:7200.,boost_psi:0.,tank_l:45.,fuel_position:0.17,gearbox_nm:520.,differential_nm:7000.,halfshaft_nm:2300.,clutch_nm:360.,base_price:180,fit:REAR_FIT},
    Model{id:ModelId::RearAutomatic,key:"rear-coupe-5at",name:"Touring Coupé · 5AT",drive:DriveLayout::Rear,gearbox:GearboxFamily::ConverterAutomatic,forward_gears:5,ratios:[3.65,2.15,1.45,1.00,0.82,0.],final_drive:3.65,curb_kg:1390.,wheelbase_m:2.65,cg_height_m:0.51,front_weight:0.53,tire_radius_m:0.316,wheel_inertia:1.16,grip:1.48,engine_drive:0.92,redline:6600.,boost_psi:0.,tank_l:56.,fuel_position:0.18,gearbox_nm:550.,differential_nm:7600.,halfshaft_nm:2600.,clutch_nm:400.,base_price:225,fit:Fitment{gearcase:Gearcase::RearAutomatic,..REAR_FIT}},
    Model{id:ModelId::AllWheelSport,key:"awd-sport-6mt",name:"Rally Sport 2.0T · 6MT",drive:DriveLayout::AllWheel,gearbox:GearboxFamily::Manual,forward_gears:6,ratios:[3.55,2.18,1.52,1.13,0.86,0.69],final_drive:4.10,curb_kg:1430.,wheelbase_m:2.56,cg_height_m:0.51,front_weight:0.58,tire_radius_m:0.315,wheel_inertia:1.18,grip:1.54,engine_drive:0.73,redline:7000.,boost_psi:7.,tank_l:55.,fuel_position:0.29,gearbox_nm:650.,differential_nm:7700.,halfshaft_nm:2700.,clutch_nm:430.,base_price:315,fit:Fitment{engine_mount:EngineMount::LongitudinalI4,gearcase:Gearcase::AwdManual,wheel_bolts:5,bolt_circle_mm:114,rim_inches:17,rim_width_mm:203,brake_diameter_mm:310}},
    Model{id:ModelId::DualClutchHatch,key:"fwd-sport-6dct",name:"Sport Hatch 2.0T · DCT",drive:DriveLayout::Front,gearbox:GearboxFamily::DualClutch,forward_gears:6,ratios:[3.56,2.17,1.48,1.09,0.85,0.68],final_drive:4.00,curb_kg:1340.,wheelbase_m:2.62,cg_height_m:0.52,front_weight:0.61,tire_radius_m:0.313,wheel_inertia:1.14,grip:1.48,engine_drive:0.70,redline:6700.,boost_psi:6.,tank_l:50.,fuel_position:0.20,gearbox_nm:580.,differential_nm:6700.,halfshaft_nm:2400.,clutch_nm:420.,base_price:270,fit:FWD_SPORT_FIT},
    Model{id:ModelId::CvtCompact,key:"fwd-compact-cvt",name:"Compact 1.8 · CVT",drive:DriveLayout::Front,gearbox:GearboxFamily::Cvt,forward_gears:0,ratios:[0.;6],final_drive:4.40,curb_kg:1190.,wheelbase_m:2.60,cg_height_m:0.53,front_weight:0.63,tire_radius_m:0.298,wheel_inertia:0.99,grip:1.40,engine_drive:0.66,redline:6400.,boost_psi:0.,tank_l:45.,fuel_position:0.20,gearbox_nm:360.,differential_nm:5900.,halfshaft_nm:1800.,clutch_nm:300.,base_price:145,fit:Fitment{engine_mount:EngineMount::TransverseCompactI4,gearcase:Gearcase::TransverseCvt,wheel_bolts:5,bolt_circle_mm:114,rim_inches:16,rim_width_mm:165,brake_diameter_mm:270}},
    Model{id:ModelId::SequentialCoupe,key:"rear-track-6seq",name:"Track Coupé · 6SEQ",drive:DriveLayout::Rear,gearbox:GearboxFamily::Sequential,forward_gears:6,ratios:[3.30,2.10,1.54,1.19,0.96,0.81],final_drive:3.90,curb_kg:1180.,wheelbase_m:2.48,cg_height_m:0.44,front_weight:0.50,tire_radius_m:0.315,wheel_inertia:1.05,grip:1.60,engine_drive:0.96,redline:7600.,boost_psi:0.,tank_l:45.,fuel_position:0.15,gearbox_nm:750.,differential_nm:8500.,halfshaft_nm:3200.,clutch_nm:480.,base_price:365,fit:Fitment{gearcase:Gearcase::RearSequential,..REAR_FIT}},
];

#[path="daily_roster.rs"]
pub mod daily_roster;

impl Model {
    /// Centre hardware is rated at gearbox output, not crankshaft input.
    /// Match the platform's factory clutch envelope at first-gear reduction,
    /// with a modest transient reserve; preserve relative specialist grades.
    fn transfer_hardware(&self,part:crate::driveline::TransferPart)->TransferCase {
        let mut h=part.hardware();
        let max_reduction=if self.gearbox==GearboxFamily::Cvt{daily_roster::cvt_range(self.id).map_or(2.65,|(_,max)|max)}else{self.ratios[0]};
        let stock_output=self.clutch_nm*max_reduction*1.15;
        h.input_nm*=stock_output/TransferCase::MECHANICAL.input_nm;
        h.final_ratio=self.final_drive;
        // Model-specific front-biased electronically coupled AWD; base split is
        // a transparent game fixture, not a reverse-engineered i-Activ map.
        if self.id.mechanical_center(){h.front_share=0.50;}else if self.id.is_daily_roster(){h.front_share=0.60;}
        h
    }
    /// New high-output RWD platforms need a matching prop shaft rated at gearbox output.
    /// Preserve the old journal envelopes for earlier models and keep material grades relative.
    fn prop_hardware(&self,part:crate::driveline::PropShaftPart)->PropShaft{
        let mut h=part.hardware();
        if (self.id as u16)>=54&&self.drive==DriveLayout::Rear{
            h.rating_nm*=((self.clutch_nm*self.ratios[0]*1.1)/PropShaft::STOCK.rating_nm).max(1.);
        }
        h
    }
    pub fn platform(&self) -> Platform { Platform{id:self.key,drive:self.drive,gearbox:self.gearbox,career_playable:self.id==ModelId::CivicLegacy} }
    /// The old Civic remains exactly the same simulation fixture; its ratios
    /// are not made up as though they were real OEM gear teeth.
    pub fn factory_spec(&self) -> CarSpec {
        if self.id == ModelId::CivicLegacy { return civic::STOCK; }
        let mut transmission = match self.gearbox {
            GearboxFamily::Manual => Transmission::MANUAL_5,
            GearboxFamily::Sequential => Transmission::SEQUENTIAL_6,
            GearboxFamily::ConverterAutomatic => Transmission::AUTOMATIC_5,
            GearboxFamily::DualClutch => Transmission::DCT_6,
            GearboxFamily::Cvt => Transmission{variator:Variator{final_drive:self.final_drive,..Variator::STOCK},..Transmission::CVT},
        };
        transmission.forward_gears = usize::from(self.forward_gears.max(1));
        if self.id.is_daily_roster(){
            match self.gearbox{
                GearboxFamily::ConverterAutomatic=>{
                    transmission.converter.rating_nm=self.clutch_nm;
                    transmission.converter.lockup_nm=self.clutch_nm;
                    transmission.internal_clutch_nm=self.gearbox_nm;
                },
                GearboxFamily::DualClutch=>{transmission.dual.rating_nm=self.clutch_nm;},
                GearboxFamily::Cvt=>{
                    let (min,max)=daily_roster::cvt_range(self.id).expect("daily roster CVT ratio range");
                    transmission.variator.min_pulley=min;
                    transmission.variator.max_pulley=max;
                    transmission.variator.rating_nm=self.clutch_nm;
                },_=>{}
            }
        }
        // Reference static reduction for the historic CAPS envelope at
        // spread=1.0. Preserve it for old saves; encode exact new gearsets.
        let caps=[15.,24.,35.,47.,62.,79.];
        let reference = 6900. * std::f32::consts::TAU / 60. * 0.285;
        let final_scale=if self.gearbox==GearboxFamily::Cvt{1.}else{self.final_drive/3.8};
        let exact_gearset=daily_roster::exact_gearset(self.id);
        let gear_scale=if exact_gearset.is_some(){[1.;6]}else{std::array::from_fn(|i|if self.ratios[i]>0.{self.ratios[i]*3.8*caps[i]/reference}else{1.})};
        let rear=self.drive!=DriveLayout::Front;
        let all=self.drive==DriveLayout::AllWheel;
        let wheels=crate::powertrain_wheels::Hardware{enabled:true,layout:self.drive,front_weight:self.front_weight,mass_kg:self.curb_kg,wheelbase_m:self.wheelbase_m,cg_height_m:self.cg_height_m,radius_m:self.tire_radius_m,inertia_kgm2:self.wheel_inertia,peak_mu:self.grip,fuel_l:30.,fuel_position:self.fuel_position,..crate::powertrain_wheels::Hardware::FWD};
        let gear=crate::powertrain_gears::Hardware{
            gear_scale,final_scale,exact_gearset,transmission,gearbox_nm:self.gearbox_nm,axle_nm:self.differential_nm,shaft_nm:self.halfshaft_nm,bias:if matches!(self.id,ModelId::CivicSi|ModelId::GolfGtiRabbit19|ModelId::Mx5Club19|ModelId::BrzTs24|ModelId::Gr86Base24|ModelId::Gr86Premium24|ModelId::MustangV615|ModelId::MustangEco15|ModelId::MustangGt15|ModelId::ChallengerRt15|ModelId::ChallengerScat15|ModelId::CamaroLtTurbo16|ModelId::CamaroLtV616){2.5}else if self.id.is_daily_roster(){1.0}else if rear{2.5}else{1.5},
            center:if all{self.transfer_hardware(if self.id.stock_center_id()==174{crate::driveline::TransferPart::ElectronicAuto}else{crate::driveline::TransferPart::Mechanical})}else{TransferCase::NONE},
            rear:if all{RearAxle{ring_nm:self.differential_nm,shaft_nm:self.halfshaft_nm,..if self.id.is_daily_roster(){RearAxle::REFERENCE}else{RearAxle::SPORT}}}else{RearAxle::REFERENCE},
            prop:if rear{self.prop_hardware(crate::driveline::PropShaftPart::Stock)}else{PropShaft::NONE},..crate::powertrain_gears::Hardware::REFERENCE
        };
        // Every named production turbo has a factory charge-cooling path;
        // it is not the uncooled aftermarket reference fitted to the old EK.
        // The thermal model's 5 C/psi target is divided by a normalized
        // hardware coefficient. Estimate that coefficient from compression
        // heating at ambient, 72% compressor efficiency and 72% intercooler
        // effectiveness (explicit model assumptions, not OEM measurements).
        let mut cooling=crate::powertrain_thermal::Hardware::STOCK;
        if self.id.is_daily_roster()&&self.boost_psi>0. {
            let pressure_ratio=1.+self.boost_psi/14.7;
            let charge_rise=(273.15+crate::powertrain_thermal::AMBIENT)*(pressure_ratio.powf(2./7.)-1.)/0.72*(1.-0.72);
            cooling.charge=(5.*self.boost_psi/charge_rise.max(1.)).clamp(1.,4.);
        }
        CarSpec{id:self.key,name:self.name,redline:self.redline,drive:self.engine_drive,engine_map:self.id.identity().map(|i|i.engine),spread:1.,boost_psi:self.boost_psi,induction_kind:u8::from(self.boost_psi>0.),cooling,
            fuel_pump:if self.id.is_daily_roster()&&self.boost_psi>0.{3.0}else if self.boost_psi>0.{2.0}else{1.34},
            fuel_injectors:if self.id.is_daily_roster()&&self.boost_psi>0.{3.0}else if self.boost_psi>0.{2.0}else{1.29},clutch:crate::powertrain_clutch::Hardware{nominal_nm:self.clutch_nm,inertia:self.id.engine_inertia(),..crate::powertrain_clutch::Hardware::UNLIMITED},wheels,gears:gear,..civic::STOCK}
    }
    pub fn accepts_specialist(&self,id:u16)->bool{
        let p=self.platform();
        if let Some(part)=crate::powertrain_transmission::Part::from_id(id){return part.compatible(p)}
        if crate::driveline::GearboxReinforcement::from_id(id).is_some(){return self.id!=ModelId::CivicLegacy}
        if let Some(part)=crate::driveline::TransferPart::from_id(id){return part.compatible(p)}
        if let Some(part)=crate::driveline::PropShaftPart::from_id(id){return part.compatible(p)}
        false
    }
}

/// Starter trims are lower-output versions of the same mechanically
/// compatible platforms. The later factory market retains its higher trims.
pub const STARTER_BUDGET:u32=109;
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct StarterOffer{
    pub model:ModelId,pub price:u32,pub drive:f32,pub boost_psi:f32,
    pub used_part:u16,pub part_health:f32,pub tire_health:f32,pub clutch_health:f32,
    pub engine_health:f32,pub gearbox_health:f32,pub fluids_health:f32,pub pad_health:[f32;2],
    pub description:&'static str,
}
pub const STARTERS:[StarterOffer;6]=[
    StarterOffer{model:ModelId::CivicLegacy,price:85,drive:0.51,boost_psi:0.,used_part:0,part_health:1.,tire_health:1.,clutch_health:1.,engine_health:1.,gearbox_health:1.,fluids_health:1.,pad_health:[1.;2],description:"Origine · état neuf · entretien abordable"},
    StarterOffer{model:ModelId::RearCoupe,price:79,drive:0.584,boost_psi:0.,used_part:181,part_health:1.,tire_health:0.89,clutch_health:0.93,engine_health:0.94,gearbox_health:0.94,fluids_health:0.94,pad_health:[0.88,0.95],description:"Allégée · moteur 94 % · pneus 89 %"},
    StarterOffer{model:ModelId::RearAutomatic,price:95,drive:0.68,boost_psi:0.,used_part:157,part_health:0.84,tire_health:0.96,clutch_health:1.,engine_health:1.,gearbox_health:1.,fluids_health:1.,pad_health:[1.,1.],description:"Convertisseur Street 84 % · moteur 100 %"},
    StarterOffer{model:ModelId::AllWheelSport,price:89,drive:0.60,boost_psi:3.,used_part:0,part_health:1.,tire_health:0.94,clutch_health:0.95,engine_health:0.98,gearbox_health:0.96,fluids_health:0.93,pad_health:[0.94,0.96],description:"Intégrale turbo · moteur 98 % · fluides 93 %"},
    StarterOffer{model:ModelId::DualClutchHatch,price:96,drive:0.56,boost_psi:3.,used_part:164,part_health:0.86,tire_health:0.95,clutch_health:1.,engine_health:1.,gearbox_health:1.,fluids_health:1.,pad_health:[1.,1.],description:"Double embrayage Street 86 % · moteur 100 %"},
    StarterOffer{model:ModelId::CvtCompact,price:65,drive:0.55,boost_psi:0.,used_part:0,part_health:1.,tire_health:0.92,clutch_health:1.,engine_health:0.88,gearbox_health:0.91,fluids_health:0.80,pad_health:[0.85,0.95],description:"Origine · moteur 88 % · fluides 80 %"},
];
// New budget-market offers preserve actual factory output; cheaper vehicles
// are used and mechanically worn. No invented detuning of a production trim.
const fn used_offer(model:ModelId,price:u32,used_part:u16,part_health:f32,tire:f32,clutch:f32,engine:f32,gearbox:f32,fluids:f32,pads:[f32;2],description:&'static str)->StarterOffer{
    let factory=daily_roster::MODELS[model as usize-8];
    StarterOffer{model,price,drive:factory.engine_drive,boost_psi:factory.boost_psi,used_part,part_health,tire_health:tire,clutch_health:clutch,engine_health:engine,gearbox_health:gearbox,fluids_health:fluids,pad_health:pads,description}
}
pub const USED_STARTERS:[StarterOffer;13]=[
    used_offer(ModelId::LancerEsMt17,74,0,1.,0.81,0.86,0.85,0.88,0.82,[0.80,0.91],"Origine · pneus 81 % · moteur 85 %"),
    used_offer(ModelId::CruzeL16,84,0,1.,0.88,0.90,0.83,0.88,0.81,[0.87,0.92],"Turbo d'origine · moteur 83 %"),
    used_offer(ModelId::ForteEx,68,0,1.,0.75,0.90,0.80,0.84,0.78,[0.73,0.86],"Origine · pneus 75 % · moteur 80 %"),
    used_offer(ModelId::SentraSv,76,0,1.,0.88,0.96,0.88,0.85,0.80,[0.81,0.88],"Origine · fluides 80 % · boîte 85 %"),
    used_offer(ModelId::CorollaSeUpgrade,79,0,1.,0.91,0.96,0.94,0.88,0.86,[0.83,0.92],"Origine · moteur 94 % · pneus 91 %"),
    used_offer(ModelId::CivicLxB,89,0,1.,0.87,0.96,0.88,0.91,0.89,[0.88,0.94],"Origine · moteur 88 % · boîte 91 %"),
    used_offer(ModelId::Mazda3Gx,97,0,1.,0.76,0.93,0.72,0.80,0.78,[0.75,0.81],"Origine · moteur 72 % · pneus 76 %"),
    used_offer(ModelId::CamryLe17,93,0,1.,0.82,0.94,0.78,0.86,0.83,[0.85,0.91],"Origine · moteur 78 % · pneus 82 %"),
    used_offer(ModelId::CruzeLs16,88,157,0.84,0.86,0.95,0.83,0.86,0.80,[0.83,0.92],"Convertisseur Street 84 % · moteur 83 %"),
    used_offer(ModelId::ImprezaBase24,86,0,1.,0.90,0.96,0.84,0.88,0.83,[0.87,0.92],"Intégrale · moteur 84 %"),
    used_offer(ModelId::Legacy25Mt17,92,0,1.,0.84,0.87,0.82,0.87,0.83,[0.85,0.92],"Intégrale · embrayage 87 %"),
    used_offer(ModelId::Bmw323i11,95,0,1.,0.80,0.84,0.74,0.82,0.79,[0.80,0.89],"Propulsion · moteur 74 %"),
    used_offer(ModelId::FocusTitanium16,91,164,0.86,0.86,0.96,0.85,0.87,0.84,[0.85,0.93],"Double embrayage Street 86 %"),
];
impl StarterOffer{
    pub fn by_model(model:ModelId)->Option<Self>{STARTERS.into_iter().chain(USED_STARTERS).find(|o|o.model==model)}
    pub fn remaining_credits(self)->u32{STARTER_BUDGET-self.price}
}
/// Each seed chooses six offers: familiar Civic, weak manual, low-cost CVT,
/// automatic, AWD/RWD and double clutch. Stable stream, no route RNG consumed.
pub fn starter_offers(seed:u32)->[StarterOffer;6]{
    let index=|salt:u32,n:usize|{let mut x=seed^salt;x^=x>>16;x=x.wrapping_mul(0x7feb352d);x^=x>>15;x=x.wrapping_mul(0x846ca68b);x^=x>>16;x as usize%n};
    [STARTERS[0],USED_STARTERS[index(0x135b,2)],USED_STARTERS[2+index(0x28c3,4)],
        USED_STARTERS[6+index(0x3749,3)],USED_STARTERS[9+index(0x47e1,3)],
        USED_STARTERS[12]]
}

/// Independent persistent mechanical condition of an acquired non-legacy car.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlatformCondition {
    pub chassis_health:f32,
    pub engine_health:f32,
    pub fluids_health:f32,
    pub gearbox_service_health:f32,
    pub fuel_l:f32,
    pub heat:crate::powertrain_thermal::State,
    pub clutch_health:f32,
    pub clutch_temperature:f32,
    pub tire_health:f32,
    pub tire_temperature:[f32;4],
    /// Front pads, discs, calipers, then rear.
    pub brake_health:[f32;6],
    pub brake_thermal:[crate::f_shutdown::Thermal;2],
}
impl PlatformCondition {
    fn new(model:ModelId)->Self{Self{
        chassis_health:1.,engine_health:1.,fluids_health:1.,gearbox_service_health:1.,fuel_l:30_f32.min(model.model().tank_l),heat:crate::powertrain_thermal::State::COLD,
        clutch_health:1.,clutch_temperature:22.,tire_health:1.,tire_temperature:[22.;4],
        brake_health:[1.;6],brake_thermal:[crate::f_shutdown::Thermal::default();2],
    }}
    fn cool(&mut self,seconds:f32){
        let seconds=seconds.max(0.);
        self.heat.cool(seconds);
        self.clutch_temperature=crate::powertrain_clutch::cool(self.clutch_temperature,seconds);
        self.tire_temperature=self.tire_temperature.map(|t|crate::powertrain_wheels::cool(t,seconds));
        for t in &mut self.brake_thermal{t.cool((-seconds/180.).exp());}
    }
    fn apply(self,model:ModelId,mut spec:CarSpec)->CarSpec{
        let m=model.model();let fuel=self.fuel_l;
        // Factory mass and static axle moment include the initial 30L.
        let delta=(fuel-30_f32.min(m.tank_l))*crate::chassis::FUEL_KG_L;
        let previous=spec.wheels.mass_kg;
        spec.wheels.mass_kg+=delta;
        spec.wheels.front_weight=(previous*spec.wheels.front_weight+delta*m.fuel_position)/spec.wheels.mass_kg;
        spec.wheels.cg_height_m=(previous*spec.wheels.cg_height_m+delta*0.30)/spec.wheels.mass_kg;
        spec.wheels.fuel_l=fuel;
        spec.wheels.temperatures=[self.tire_temperature[0],self.tire_temperature[1]];
        spec.wheels.rear_temperatures=[self.tire_temperature[2],self.tire_temperature[3]];
        spec.wheels.peak_mu*=0.60+0.40*self.tire_health;
        // These are the same campaign-level service impairments as the Civic.
        // The physical specialist components remain independent.
        spec.drive*=1.-0.20*(1.-self.engine_health)-0.07*(1.-self.fluids_health);
        spec.shift_lag+=0.10*(1.-self.gearbox_service_health);
        let fluid_scale=0.65+0.35*self.fluids_health;
        spec.cooling.radiator*=fluid_scale;spec.cooling.oil*=fluid_scale;
        spec.heat=self.heat.prepared();spec.clutch.health=self.clutch_health;
        spec.clutch.temperature=self.clutch_temperature;
        spec
    }
    fn brake_axles(self,model:ModelId)->[crate::brake_parts::Axle;2]{
        std::array::from_fn(|axle|{
            let m=model.model();
            let diameter=if axle==1{model.identity().map_or(m.fit.brake_diameter_mm,|i|i.rear_brake_mm)}else{m.fit.brake_diameter_mm} as f32;
            let [pad,disc,caliper]=[self.brake_health[axle*3],self.brake_health[axle*3+1],self.brake_health[axle*3+2]];
            crate::brake_parts::Axle{bite:0.34+0.66*pad,fade:0.60,cooling:1.,
                heat_capacity:(diameter/262.)*(0.55+0.45*disc),clamp:(diameter/262.)*(0.35+0.65*caliper),
                pad_wear:3.,rotor_wear:0.85}
        })
    }
}

/// State belongs to one acquired vehicle. The campaign inventory/journal
/// will own this value, rather than using global "active drivetrain" state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlatformDrive {
    model: ModelId,
    starter_trim:bool,
    gears: crate::powertrain_gears::Hardware,
    condition: PlatformCondition,
    chassis:[crate::f_garage::RunningPartKind;8],
    grades:[u8;27],
    engine_parts:[f32;8],
}
impl PlatformDrive {
    /// Legacy Civic retains its existing Garage state and journal.
    pub fn new(model:ModelId)->Option<Self>{
        (model!=ModelId::CivicLegacy).then(||Self{model,starter_trim:false,gears:model.model().factory_spec().gears,condition:PlatformCondition::new(model),chassis:Self::stock_chassis(),grades:[0;27],engine_parts:[1.;8]})
    }
    pub fn starter(model:ModelId)->Option<Self>{
        let o=StarterOffer::by_model(model)?;let mut d=Self::new(model)?;d.starter_trim=true;
        d.condition.tire_health=o.tire_health;d.condition.clutch_health=o.clutch_health;
        d.condition.engine_health=o.engine_health;d.condition.gearbox_service_health=o.gearbox_health;
        d.gears.gearbox_health=o.gearbox_health;d.condition.fluids_health=o.fluids_health;
        d.condition.brake_health[0]=o.pad_health[0];d.condition.brake_health[3]=o.pad_health[1];
        if o.used_part!=0{
            if let Some(kind)=crate::f_garage::RunningPartKind::from_id(o.used_part.into()).filter(|k|k.chassis_part()){
                if !d.fit_chassis(kind){return None}
            }else{
                if !d.fit_new_specialist(o.used_part){return None}
                match o.used_part{157=>d.gears.transmission.converter.health=o.part_health,164=>d.gears.transmission.dual.health=[o.part_health;2],_=>return None}
            }
        }
        Some(d)
    }
    pub fn is_starter(self)->bool{self.starter_trim}
    pub fn initial_used_part(self)->u16{if self.starter_trim{StarterOffer::by_model(self.model).map_or(0,|o|o.used_part)}else{0}}
    pub fn model(self)->ModelId{self.model}
    pub fn gears(self)->crate::powertrain_gears::Hardware{self.gears}
    pub(crate) fn gears_mut(&mut self)->&mut crate::powertrain_gears::Hardware{&mut self.gears}
    pub fn condition(self)->PlatformCondition{self.condition}
    pub const fn stock_chassis()->[crate::f_garage::RunningPartKind;8]{
        use crate::f_garage::RunningPartKind::*;[StockInterior,StockTank,NoCage,StockSeat,StockBelt,StockPanels,NoParachute,StockWing]
    }
    pub fn chassis_part(self,slot:usize)->crate::f_garage::RunningPartKind{self.chassis[slot]}
    pub fn tank_capacity(self)->f32{if self.chassis[1]==crate::f_garage::RunningPartKind::StockTank{self.model.model().tank_l}else{self.chassis[1].tank_spec().0}}
    pub(crate) fn fit_chassis(&mut self,kind:crate::f_garage::RunningPartKind)->bool{
        if !kind.chassis_part(){return false}
        self.chassis[kind.family()-45]=kind;
        self.condition.fuel_l=self.condition.fuel_l.min(self.tank_capacity());true
    }
    pub fn safety_missing(self,tier:u32)->u32{
        use crate::f_garage::RunningPartKind::*;
        let mut missing=0;if tier>=5{if self.chassis[2]!=RaceCage{missing|=1}if self.chassis[3]!=RaceSeat{missing|=2}if self.chassis[4]!=RaceHarness{missing|=4}}
        if tier>=6&&self.chassis[1]!=FuelCell{missing|=8}if tier>=7&&self.chassis[6]!=DragParachute{missing|=16}missing
    }
    pub(crate) fn upgrade_grade(self,target:u8)->u8{self.grades[target as usize]}
    /// Install the actual model-sized part and transfer its saved condition.
    pub(crate) fn fit_upgrade(&mut self,part:crate::platform_upgrade::Upgrade,health:f32)->bool{
        if !part.supported(self.model)||!health.is_finite()||!(0. ..=1.).contains(&health){return false}
        let i=part.target as usize;self.grades[i]=part.grade;
        let c=&mut self.condition;let g=&mut self.gears;let m=self.model.model();
        let strength=[1.,1.55,2.35][part.grade as usize];
        match i{
            1=>{g.gearbox_nm=m.gearbox_nm*strength;g.gearbox_health=health;c.gearbox_service_health=health;},
            2=>{c.clutch_health=health;c.clutch_temperature=22.;},
            3=>{c.tire_health=health;c.tire_temperature=[22.;4];},
            6..=11=>c.brake_health[i-6]=health,
            12=>{g.axle_nm=m.differential_nm*strength;g.axle_health=health;},
            13=>{g.shaft_nm=m.halfshaft_nm*strength;g.shaft_health=health;},
            14=>{g.rear.ring_nm=m.differential_nm*strength;g.rear.health=health;},
            15=>{g.rear.shaft_nm=m.halfshaft_nm*strength;g.rear.shaft_health=health;},
            19..=26=>self.engine_parts[i-19]=health,_=>return false
        }true
    }
    pub(crate) fn brake_axles(self,effect:crate::card_rewards::Effects)->[crate::brake_parts::Axle;2]{
        let mut a=self.condition.brake_axles(self.model);
        for (i,axle) in a.iter_mut().enumerate(){
            let p=self.grades[6+i*3]as usize;let r=self.grades[7+i*3]as usize;let c=self.grades[8+i*3]as usize;
            axle.bite*=[1.,1.12,1.28][p];axle.fade*=[1.,0.88,0.73][p];axle.pad_wear*=[1.,0.9,0.8][p];
            axle.heat_capacity*=[1.,1.3,1.75][r];axle.cooling*=[1.,1.18,1.4][r];axle.rotor_wear*=[1.,0.9,0.78][r];
            axle.clamp*=[1.,1.2,1.45][c];
            axle.bite*=(1.+effect.bite).clamp(0.35,1.8);
            axle.fade=(axle.fade+(0.60+effect.fade).clamp(0.,0.96)-0.60).clamp(0.,0.96);
            axle.cooling*=(1.+effect.cooling).clamp(0.35,2.5);
        }a
    }
    pub fn race_spec(self)->CarSpec{
        use crate::f_garage::RunningPartKind::*;
        let mut factory=self.model.model().factory_spec();
        if self.starter_trim{let o=StarterOffer::by_model(self.model).expect("starter trim");factory.drive=o.drive;factory.boost_psi=o.boost_psi;factory.induction_kind=u8::from(o.boost_psi>0.);}
        let gr=|i:usize|self.grades[i]as usize;
        let health=|i:usize|self.engine_parts[i-19];
        if gr(19)>0{
            factory.induction_kind=1;
            let pressure=if self.model.identity().is_some_and(|i|i.engine.stock_boost_psi>0.){
                // Every source-backed turbo engine uses the same existing
                // incremental package semantics; the former model whitelist
                // accidentally sold some Street upgrades with no added boost.
                factory.boost_psi+[0.,2.,5.][gr(19)]
            }else{
                // Explicitly installed compatible NA-to-turbo conversion
                // package (or prior generic fixture), never stock behavior.
                factory.boost_psi.max([0.,9.,17.][gr(19)])
            };
            factory.boost_psi=pressure*(0.65+0.35*health(19));
        }
        factory.fuel_pump=if gr(20)>0{factory.fuel_pump.max([0.,2.7,4.0][gr(20)])}else{factory.fuel_pump};factory.fuel_pump*=0.65+0.35*health(20);
        factory.fuel_injectors=if gr(21)>0{factory.fuel_injectors.max([0.,2.65,4.0][gr(21)])}else{factory.fuel_injectors};factory.fuel_injectors*=0.65+0.35*health(21);
        let cool=[1.,1.4,1.9][gr(22)]*(0.7+0.3*health(22));factory.cooling.radiator*=cool;factory.cooling.oil*=cool;factory.cooling.charge*=cool;
        if gr(19)>0||gr(23)>0{
            let h=&mut factory.internals;h.enabled=true;h.crank_enabled=true;
            let capacity=self.model.model().clutch_nm.max(300.)*[1.,1.55,2.35][gr(23)];
            h.block_nm=capacity;h.rods_nm=capacity*0.9;h.crank_nm=capacity*1.15;
            h.block_health=health(23);h.rods_health=health(23);h.crank_health=health(23);
            h.stroke_ratio=[1.,1.10,1.23][gr(23)];h.rods_rpm=factory.redline*1.12;
        }
        // Preserve the original healthy stock curve. Model-sized top-end
        // upgrades use the same charge/flow and fatigue solver as Civic.
        // RPM ratings scale with the engine's stock mechanical speed; fitting
        // a head, cam or manifold never changes the ECU limiter.
        if (24..=26).any(|i|gr(i)>0||health(i)<1.) {
            let h=&mut factory.internals;
            if !h.enabled {
                h.enabled=true;
                let capacity=self.model.model().clutch_nm.max(300.);
                h.block_nm=capacity;h.rods_nm=capacity*0.9;
                h.rods_rpm=factory.redline*1.12;
            }
            h.valve_enabled=true;
            h.head_flow=[1.03,1.12,1.25][gr(24)];
            h.head_rpm=factory.redline*[1.08,1.20,1.40][gr(24)];
            h.cam_charge=[[1.;3],[1.04,1.09,1.08],[0.95,1.13,1.22]][gr(25)];
            h.cam_rpm=factory.redline*[1.08,1.20,1.38][gr(25)];
            h.head_health=health(24);h.cam_health=health(25);
            if gr(26)>0||health(26)<1. {
                h.intake_enabled=true;
                h.intake_charge=[[1.;3],[1.03,1.06,1.055],[0.94,1.10,1.12]][gr(26)];
                h.intake_flow=[1.06,1.16,1.30][gr(26)];
                h.intake_pressure=[1.60,1.95,2.50][gr(26)];
                h.intake_health=health(26);
            }
        }
        let clutch_grade=[crate::f_garage::ClutchKind::Standard,crate::f_garage::ClutchKind::Reinforced,crate::f_garage::ClutchKind::Drag][gr(2)];
        let profile=clutch_grade.profile();
        factory.clutch.nominal_nm*= [1.,1.5,2.2][gr(2)];
        // Material/thermal changes are as important as clamp capacity.
        // Retain model-specific rated torque rather than importing Civic geometry.
        factory.clutch.kinetic_ratio=profile.kinetic_ratio;
        factory.clutch.fade_start=profile.fade_start;factory.clutch.fade_end=profile.fade_end;
        factory.clutch.heat_capacity=profile.heat_capacity;factory.clutch.wear_energy_j=profile.wear_energy_j;
        factory.wheels.peak_mu*= [1.,1.12,1.26][gr(3)];factory.wheels.wear_energy_j*= [1.,0.88,0.72][gr(3)];
        let mut c=self.condition.apply(self.model,CarSpec{gears:self.gears,..factory});
        let h=&mut c.wheels;let mut x=h.mass_kg*h.front_weight;let mut z=h.mass_kg*h.cg_height_m;
        for (i,p) in self.chassis.into_iter().enumerate(){let delta=p.chassis_delta_kg();let (front,height)=crate::chassis::location(i);h.mass_kg+=delta;x+=delta*front;z+=delta*height;}
        // Factory fuel location is model-specific, and its original tank is
        // retained unless the player actually installs a replacement.
        if self.chassis[1]!=StockTank{let fuel=self.condition.fuel_l*crate::chassis::FUEL_KG_L;let pos=self.chassis[1].tank_spec().1;
            x+=fuel*(pos-self.model.model().fuel_position);h.fuel_position=pos;}
        h.front_weight=x/h.mass_kg;h.cg_height_m=z/h.mass_kg;
        h.parachute_cda=if self.chassis[6]==DragParachute{4.2}else{0.};h.peak_mu*=0.85+0.15*self.condition.chassis_health;c
    }
    /// Called only for a completed race with the matching model. The returned
    /// runoff is the same solver used for the historic Civic career. The
    /// calling journal must ensure this completion is applied exactly once.
    pub fn complete_pass(&mut self,race:&crate::race::Race,tier:u32)->Option<crate::f_shutdown::Runoff>{
        self.complete_pass_with_effects(race,tier,Default::default())
    }
    pub(crate) fn complete_pass_with_effects(&mut self,race:&crate::race::Race,tier:u32,effect:crate::card_rewards::Effects)->Option<crate::f_shutdown::Runoff>{
        let slip=race.frame().result?;
        if race.car_id()!=self.model.model().key{return None}
        let c=self.condition;
        let thermal=c.brake_thermal;
        let hardware=crate::f_shutdown::Hardware{grip:0.88,health:1.,fluid_health:c.fluids_health,bite:1.,fade:0.60,cooling:1.,wear:3};
        let runoff=crate::f_shutdown::simulate_axles(slip.trap,thermal[0],hardware,crate::f_shutdown::pavement(tier),
            race.wheel_hardware(),race.wheel_state(),[c.tire_temperature[2],c.tire_temperature[3]],
            race.wheel_asymmetry(),race.coast_engine(),Some((self.brake_axles(effect),thermal)));
        let coast=runoff.seconds;
        self.record_pass(race.gear_state(),race.transmission_state(),coast);
        let clutch_h=self.race_spec().clutch;
        let c=&mut self.condition;
        c.fuel_l=(c.fuel_l-race.fuel_used_l()).max(0.);
        c.heat=race.temperatures();c.heat.cool(coast);
        let cs=race.clutch_state();
        c.clutch_temperature=crate::powertrain_clutch::cool(cs.temperature,coast);
        if matches!(self.model.model().gearbox,GearboxFamily::Manual|GearboxFamily::Sequential){
            c.clutch_health=(c.clutch_health-f32::from(cs.wear(clutch_h))/100.).max(0.);
        }
        let cage=match self.chassis[2]{crate::f_garage::RunningPartKind::RaceCage=>1.32,crate::f_garage::RunningPartKind::StreetCage=>1.18,_=>1.};
        let c=&mut self.condition;
        c.chassis_health=(c.chassis_health-f32::from(runoff.chassis)/(100.*cage)).max(0.);
        c.tire_health=(c.tire_health-(f32::from(race.wheel_wear())+runoff.slip_wear_points)/100.).max(0.);
        c.tire_temperature=runoff.tire_temperatures;
        for i in 0..6{c.brake_health[i]=(c.brake_health[i]-runoff.component_wear[i]/100.).max(0.);}
        if let Some(t)=runoff.axle_thermal{c.brake_thermal=t;}
        let damage=race.internal_state().damage;
        self.engine_parts[4]=(self.engine_parts[4]-damage[..3].iter().copied().fold(0.,f32::max)/100.).max(0.);
        self.engine_parts[5]=(self.engine_parts[5]-damage[3]/100.).max(0.);
        self.engine_parts[6]=(self.engine_parts[6]-damage[4]/100.).max(0.);
        self.engine_parts[7]=(self.engine_parts[7]-race.internal_state().intake_damage/100.).max(0.);
        if slip.foul==0||slip.foul==4{
            for i in 0..4{if self.grades[19+i]>0{self.engine_parts[i]=(self.engine_parts[i]-[0.025,0.012,0.012,0.009][i]).max(0.);}}
        }
        Some(runoff)
    }
    /// An OEM forced-induction package is rated at its stock boost. The
    /// existing induction surcharge is a game maintenance penalty for
    /// aftermarket preparation, not for the factory turbo's advertised output.
    /// Heat and solver overload still increase wear independently.
    pub fn induction_service_surcharge(self)->u8{
        let spec=self.race_spec();
        if self.model.identity().is_some_and(|i|i.engine.stock_boost_psi>0.&&spec.induction_kind==1&&spec.boost_psi<=i.engine.stock_boost_psi+0.01){return 0}
        match spec.induction_kind{1=>2,2=>1,_=>0}
    }
    /// Career service wear is separate from solver-derived component overload,
    /// slip and heat. Use the very same policy/card values as the Civic;
    /// only the coupling's maintenance interval varies by actual architecture.
    /// Predict the exact non-thermal per-pass wear from the installed
    /// architecture/grade and the offered card's real cumulative effects.
    /// The independent thermal and component overload solvers remain active.
    pub fn career_service_wear(self,base:[u8;5],extra:[i16;5])->[u8;5]{
        let clutch_grade=[crate::f_garage::ClutchKind::Standard,crate::f_garage::ClutchKind::Reinforced,crate::f_garage::ClutchKind::Drag][self.grades[2]as usize];
        let coupling=match self.gears.transmission.family{
            GearboxFamily::Manual|GearboxFamily::Sequential=>base[2].saturating_sub(clutch_grade.wear_reduction()),
            GearboxFamily::ConverterAutomatic|GearboxFamily::Cvt=>base[2].div_ceil(3),
            GearboxFamily::DualClutch=>base[2].div_ceil(2),
        };
        let routine=[base[0],base[1],coupling,base[3].saturating_add(if self.grades[3]==2{3}else{0}),base[4]];
        std::array::from_fn(|i|(i16::from(routine[i])+extra[i]).clamp(0,100)as u8)
    }
    pub fn apply_career_wear(&mut self,base:[u8;5],extra:[i16;5],peak:crate::powertrain_thermal::State,completed:bool){
        let wear=self.career_service_wear(base,extra).map(|x|f32::from(x)/100.);
        let c=&mut self.condition;
        c.engine_health=(c.engine_health-wear[0]-if completed{f32::from(peak.wear())/100.}else{0.}).max(0.);
        c.fluids_health=(c.fluids_health-wear[4]).max(0.);
        c.gearbox_service_health=(c.gearbox_service_health-wear[1]).max(0.);
        c.tire_health=(c.tire_health-wear[3]).max(0.);
        let t=&mut self.gears.transmission;
        match t.family{
            GearboxFamily::Manual|GearboxFamily::Sequential=>c.clutch_health=(c.clutch_health-wear[2]).max(0.),
            GearboxFamily::ConverterAutomatic=>t.internal_health=(t.internal_health-wear[2]).max(0.),
            GearboxFamily::DualClutch=>for h in &mut t.dual.health{*h=(*h-wear[2]).max(0.);},
            GearboxFamily::Cvt=>t.variator.health=(t.variator.health-wear[2]).max(0.),
        }
    }
    pub fn service_health(self,target:u32)->Option<f32>{
        let c=self.condition;let g=self.gears;let t=g.transmission;let m=self.model.model();
        Some(match target{
            0=>c.engine_health,1=>c.gearbox_service_health.min(g.gearbox_health),
            2=>match t.family{GearboxFamily::Manual|GearboxFamily::Sequential=>c.clutch_health, GearboxFamily::ConverterAutomatic=>t.internal_health,GearboxFamily::DualClutch=>t.dual.health[0].min(t.dual.health[1]),GearboxFamily::Cvt=>t.variator.health},
            3=>c.tire_health,4=>c.fluids_health,5=>c.chassis_health,
            6..=11=>c.brake_health[(target-6)as usize],
            12=>g.axle_health,13=>g.shaft_health,
            14 if m.drive==DriveLayout::AllWheel=>g.rear.health,
            15 if m.drive==DriveLayout::AllWheel=>g.rear.shaft_health,
            16 if m.drive==DriveLayout::AllWheel=>g.center.health,
            17 if m.drive!=DriveLayout::Front=>g.prop.health,
            18 if m.gearbox==GearboxFamily::ConverterAutomatic=>t.converter.health,
            19..=26=>self.engine_parts[(target-19)as usize],
            _=>return None,
        })
    }
    pub(crate) fn service(&mut self,target:u32)->bool{
        if self.service_health(target).is_none_or(|h|h>=1.){return false}
        let c=&mut self.condition;let g=&mut self.gears;let t=&mut g.transmission;
        match target{
            0=>c.engine_health=1.,1=>{c.gearbox_service_health=1.;g.gearbox_health=1.;g.gearbox_temp=22.;},
            2=>match t.family{GearboxFamily::Manual|GearboxFamily::Sequential=>{c.clutch_health=1.;c.clutch_temperature=22.;},GearboxFamily::ConverterAutomatic=>{t.internal_health=1.;t.internal_temp=22.;},GearboxFamily::DualClutch=>{t.dual.health=[1.;2];t.dual.temperature=[22.;2];},GearboxFamily::Cvt=>{t.variator.health=1.;t.variator.temperature=22.;}},
            3=>{c.tire_health=1.;c.tire_temperature=[22.;4];},4=>c.fluids_health=1.,5=>c.chassis_health=1.,
            6..=11=>c.brake_health[(target-6)as usize]=1.,12=>g.axle_health=1.,13=>g.shaft_health=1.,
            14=>g.rear.health=1.,15=>g.rear.shaft_health=1.,16=>g.center.health=1.,17=>g.prop.health=1.,18=>{t.converter.health=1.;t.converter.temperature=22.;},
            19..=26=>self.engine_parts[(target-19)as usize]=1.,
            _=>return false,
        }true
    }
    pub const SERVICE_TARGETS:u32=crate::platform_upgrade::TARGETS;
    pub fn healthy_spec(mut self)->CarSpec{self.restore();self.race_spec()}
    pub fn rating(self)->Option<crate::vehicle_rank::Rating>{
        let healthy=self.healthy_spec();let current=self.race_spec();
        let mut r=crate::vehicle_rank::estimate_for_rules(healthy,current,healthy.gears.transmission.forward_gears as u32,crate::campaign::wheel_thresholds(),true)?;
        if !self.can_race(){r.current_et_seconds=None;}Some(r)
    }
    /// Full repair kit restores the installed hardware without replacing it,
    /// changing the ratio, controller tune, model, or advancing the calendar.
    pub fn restore(&mut self){
        let h=&mut self.gears;h.gearbox_health=1.;h.axle_health=1.;h.shaft_health=1.;
        h.rear.health=1.;h.rear.shaft_health=1.;h.center.health=1.;h.prop.health=1.;
        let t=&mut h.transmission;t.converter.health=1.;t.internal_health=1.;t.dual.health=[1.;2];t.variator.health=1.;
        let fuel=self.condition.fuel_l;self.condition=PlatformCondition::new(self.model);self.condition.fuel_l=fuel;
        self.engine_parts=[1.;8];self.cool(f32::INFINITY);
    }
    pub fn cool(&mut self,seconds:f32){
        self.condition.cool(seconds);
        let h=&mut self.gears;let cool=|temp|crate::powertrain_gears::cool(temp,seconds);
        h.gearbox_temp=cool(h.gearbox_temp);h.axle_temp=cool(h.axle_temp);h.rear.temperature=cool(h.rear.temperature);h.center.temperature=cool(h.center.temperature);
        let t=&mut h.transmission;t.converter.temperature=cool(t.converter.temperature);t.internal_temp=cool(t.internal_temp);t.dual.temperature=t.dual.temperature.map(cool);t.variator.temperature=cool(t.variator.temperature);
    }

    pub fn can_race(self)->bool{
        let g=self.gears;let t=g.transmission;let m=self.model.model();
        self.engine_parts.iter().all(|&h|h>0.)&&self.condition.fuel_l>=0.25&&self.condition.engine_health>0.&&self.condition.fluids_health>0.&&self.condition.gearbox_service_health>0.&&self.condition.chassis_health>0.&&self.condition.tire_health>0.&&self.condition.brake_health.iter().all(|h|*h>0.)&&self.condition.clutch_health>0.
        &&g.gearbox_health>0.&&g.axle_health>0.&&g.shaft_health>0.
        &&(m.drive==DriveLayout::Front||g.prop.health>0.)
        &&(m.drive!=DriveLayout::AllWheel||g.center.health>0.&&g.rear.health>0.&&g.rear.shaft_health>0.)
        &&match m.gearbox{
            GearboxFamily::ConverterAutomatic=>t.converter.health>0.&&t.internal_health>0.,
            GearboxFamily::DualClutch=>t.dual.health.iter().all(|h|*h>0.),
            GearboxFamily::Cvt=>t.variator.health>0.,_=>true,
        }
    }
    /// Load the physical result of a race conducted with this exact spec.
    /// Damage retains fractional condition and real residual heat.
    pub fn record_pass(&mut self,g:crate::powertrain_gears::State,t:crate::powertrain_transmission::State,coast:f32){
        let h=&mut self.gears;let damage=|health:f32,points:f32|(health-points.max(0.)/100.).clamp(0.,1.);
        let cool=|temp|crate::powertrain_gears::cool(temp,coast);
        h.gearbox_health=damage(h.gearbox_health,g.gear_damage);h.gearbox_temp=cool(g.gearbox_temp);
        h.axle_health=damage(h.axle_health,g.axle_damage);h.axle_temp=cool(g.axle_temp);h.shaft_health=damage(h.shaft_health,g.shaft_damage);
        if self.model.model().drive!=DriveLayout::Front{h.prop.health=damage(h.prop.health,g.prop_damage);}
        if self.model.model().drive==DriveLayout::AllWheel{
            h.rear.health=damage(h.rear.health,g.rear_damage);h.rear.shaft_health=damage(h.rear.shaft_health,g.rear_shaft_damage);h.rear.temperature=cool(g.rear_temp);
            h.center.health=damage(h.center.health,g.center_damage);h.center.temperature=cool(g.center_temp);
        }
        let p=&mut h.transmission;
        match p.family{
            GearboxFamily::ConverterAutomatic=>{
                p.converter.health=damage(p.converter.health,t.converter_damage);p.converter.temperature=cool(t.converter_temp);
                p.internal_health=damage(p.internal_health,t.internal_damage);p.internal_temp=cool(t.internal_temp);
            }
            GearboxFamily::DualClutch=>for i in 0..2{p.dual.health[i]=damage(p.dual.health[i],t.dual_damage[i]);p.dual.temperature[i]=cool(t.dual_temperature[i]);},
            GearboxFamily::Cvt=>{p.variator.health=damage(p.variator.health,t.variator_damage);p.variator.temperature=cool(t.variator_temperature);},
            _=>{},
        }
    }
    /// Called only at a completed workshop transaction. Hardware ratings and
    /// controller options change, but unrelated wear/heat and geometry do not.
    /// This does not buy, reserve or deliver a part; the journal must do that.
    pub fn fit_new_specialist(&mut self,id:u16)->bool{
        let m=self.model.model();if !m.accepts_specialist(id){return false}
        let p=m.platform();let old=self.gears;
        if let Some(part)=crate::powertrain_transmission::Part::from_id(id){
            let Some(mut fitted)=part.apply(old.transmission,p)else{return false};
            // A variator kit changes pulley limits, not the platform's final drive.
            if matches!(part,crate::powertrain_transmission::Part::CvtStock|crate::powertrain_transmission::Part::CvtStreet|crate::powertrain_transmission::Part::CvtDrag){fitted.variator.final_drive=old.transmission.variator.final_drive}
            if m.id.is_daily_roster(){
                use crate::powertrain_transmission::Part::*;
                let stock=m.factory_spec().gears.transmission;
                match part{
                    ConverterStock=>fitted.converter=stock.converter,
                    DctStock=>fitted.dual=stock.dual,
                    AutomaticClutchesStock=>fitted.internal_clutch_nm=stock.internal_clutch_nm,
                    CvtStock=>fitted.variator=stock.variator,
                    CvtStreet|CvtDrag=>{
                        fitted.variator.min_pulley=fitted.variator.min_pulley.min(stock.variator.min_pulley);
                        fitted.variator.max_pulley=fitted.variator.max_pulley.max(stock.variator.max_pulley);
                    },
                    ConverterStreet|ConverterDrag=>{
                        let ratio=if part==ConverterStreet{1.30}else{1.90};
                        fitted.converter.rating_nm=fitted.converter.rating_nm.max(stock.converter.rating_nm*ratio);
                        fitted.converter.lockup_nm=fitted.converter.lockup_nm.max(stock.converter.lockup_nm*ratio);
                    },
                    AutomaticClutchesStreet|AutomaticClutchesDrag=>{
                        let ratio=if part==AutomaticClutchesStreet{1.45}else{2.0};
                        fitted.internal_clutch_nm=fitted.internal_clutch_nm.max(stock.internal_clutch_nm*ratio);
                    },
                    _=>{}
                }
            }
            self.gears.transmission=fitted;return true
        }
        if let Some(part)=crate::driveline::GearboxReinforcement::from_id(id){
            let Some(fitted)=part.apply(old,p)else{return false};
            // Reinforcement is not a replacement/repair of the old box.
            if fitted.gearbox_nm<=old.gearbox_nm{return false}
            self.gears.gearbox_nm=fitted.gearbox_nm;return true
        }
        if let Some(part)=crate::driveline::TransferPart::from_id(id){
            let Some(mut fitted)=part.apply(old,p)else{return false};
            fitted.center=m.transfer_hardware(part);fitted.center.final_ratio=old.center.final_ratio;self.gears=fitted;return true
        }
        if let Some(part)=crate::driveline::PropShaftPart::from_id(id){
            let Some(mut fitted)=part.apply(old,p)else{return false};
            fitted.prop=m.prop_hardware(part);self.gears=fitted;return true
        }
        false
    }
}

/// An owned vehicle has its own identity even when two cars share a model.
/// The fleet debits the existing run Garage wallet; it does not mint a
/// second currency or let the caller provide a discounted purchase price.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VehicleInstance {
    pub id:u16,
    pub model:ModelId,
    pub paid_price:u32,
    pub drivetrain:Option<PlatformDrive>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Fleet {
    cars:Vec<VehicleInstance>,
    active:u16,
    next:u32,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FleetError { UnknownModel, LegacyOnly, UnknownVehicle, AlreadyActive, Full, Wallet }
impl Default for Fleet{
    fn default()->Self{Self{cars:vec![VehicleInstance{id:1,model:ModelId::CivicLegacy,paid_price:0,drivetrain:None}],active:1,next:2}}
}
impl Fleet{
    pub const MAX_CARS:usize=32;
    pub fn starter(model:ModelId)->Option<Self>{
        Self::starter_with_economy(model,crate::economy::EconomyVersion::LegacyCredits)
    }
    pub(crate) fn starter_with_economy(model:ModelId,version:crate::economy::EconomyVersion)->Option<Self>{
        let o=StarterOffer::by_model(model)?;
        if model==ModelId::CivicLegacy{
            let mut fleet=Self::default();
            if version==crate::economy::EconomyVersion::DollarV1{fleet.cars[0].paid_price=version.starter_price(o);}
            return Some(fleet)
        }
        Some(Self{cars:vec![VehicleInstance{id:1,model,paid_price:version.starter_price(o),drivetrain:Some(PlatformDrive::starter(model)?)}],active:1,next:2})
    }
    pub fn cars(&self)->&[VehicleInstance]{&self.cars}
    pub fn car(&self,id:u16)->Option<&VehicleInstance>{self.cars.iter().find(|v|v.id==id)}
    pub(crate) fn drive_mut(&mut self,id:u16)->Option<&mut PlatformDrive>{self.cars.iter_mut().find(|v|v.id==id)?.drivetrain.as_mut()}
    pub fn cool_parked(&mut self,seconds:f32){for v in &mut self.cars{if v.id!=self.active{if let Some(d)=v.drivetrain.as_mut(){d.cool(seconds);}}}}
    pub fn cool_all(&mut self,seconds:f32){for v in &mut self.cars{if let Some(d)=v.drivetrain.as_mut(){d.cool(seconds);}}}
    /// Same price and service tick as ordinary career refueling, paid out of
    /// the existing run wallet. Only the selected non-legacy car gets fuel.
    pub fn refuel_active(&mut self,garage:&mut crate::f_garage::Garage)->Result<u32,FleetError>{
        let id=self.active;
        let d=self.drive_mut(id).ok_or(FleetError::LegacyOnly)?;
        let amount=(d.tank_capacity()-d.condition.fuel_l).clamp(0.,5.);
        if amount<=0.{return Ok(0)}
        let price=Self::fuel_price(garage.economy(),amount);
        garage.debit(price).map_err(|_|FleetError::Wallet)?;
        d.condition.fuel_l+=amount;
        let seconds=garage.elapsed_seconds(1);garage.workshop_elapsed(1);self.cool_all(seconds);
        Ok(price)
    }
    fn fuel_price(version:crate::economy::EconomyVersion,amount:f32)->u32{
        if version==crate::economy::EconomyVersion::DollarV1{crate::economy::parts::fuel(amount)}else{(amount/4.).ceil() as u32}
    }
    pub fn active_refuel_quote(&self,version:crate::economy::EconomyVersion)->Option<u32>{
        let d=self.active().drivetrain?;
        Some(Self::fuel_price(version,(d.tank_capacity()-d.condition.fuel_l).clamp(0.,5.)))
    }
    pub fn active(&self)->&VehicleInstance{self.cars.iter().find(|v|v.id==self.active).expect("invariant: active vehicle owned")}
    pub fn active_drive_mut(&mut self)->Option<&mut PlatformDrive>{
        self.cars.iter_mut().find(|v|v.id==self.active)?.drivetrain.as_mut()
    }
    pub fn vehicle_class(v:&VehicleInstance)->u32{if v.drivetrain.is_none()||v.drivetrain.is_some_and(|d|d.is_starter()){1}else{v.model.factory_class()}}
    pub fn highest_class(&self)->u32{self.cars.iter().map(Self::vehicle_class).max().unwrap_or(1)}
    pub fn active_class(&self)->u32{Self::vehicle_class(self.active())}
    fn acquire(&mut self,model:ModelId,price:u32)->Result<u16,FleetError>{
        let drive=PlatformDrive::new(model).ok_or(FleetError::LegacyOnly)?;
        if self.cars.len()>=Self::MAX_CARS||self.next>u16::MAX as u32{return Err(FleetError::Full)}
        let id=self.next as u16;self.next+=1;self.cars.push(VehicleInstance{id,model,paid_price:price,drivetrain:Some(drive)});Ok(id)
    }
    /// A championship entitlement is verified by the session before this call.
    pub(crate) fn claim_prize(&mut self,model:ModelId)->Result<u16,FleetError>{self.acquire(model,0)}
    pub fn buy(&mut self,garage:&mut crate::f_garage::Garage,id:u16)->Result<u16,FleetError>{
        let model=ModelId::from_id(id).ok_or(FleetError::UnknownModel)?;
        // The legacy Civic acquisition still uses the old journal.
        if model==ModelId::CivicLegacy{return Err(FleetError::LegacyOnly)}
        if self.cars.len()>=Self::MAX_CARS||self.next>u16::MAX as u32{return Err(FleetError::Full)}
        let price=garage.economy().factory_price(model);
        garage.debit(price).map_err(|_|FleetError::Wallet)?;
        self.acquire(model,price)
    }
    pub fn switch(&mut self,garage:&mut crate::f_garage::Garage,id:u16)->Result<(),FleetError>{
        if id==self.active{return Err(FleetError::AlreadyActive)}
        if !self.cars.iter().any(|c|c.id==id){return Err(FleetError::UnknownVehicle)}
        // Same existing Garage event gate as ordinary workshop transactions.
        garage.debit(0).map_err(|_|FleetError::Wallet)?;
        self.active=id;Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::race::{Race,Phase,Action};
    #[test] fn dollar_fleet_purchases_refuel_and_prizes_share_wallet(){
        use crate::{economy::EconomyVersion::DollarV1,f_garage::{Garage,Policy}};
        let e=DollarV1;let offer=StarterOffer::by_model(ModelId::Mazda3Gx).unwrap();
        let mut f=Fleet::starter_with_economy(offer.model,e).unwrap();
        let mut g=Garage::new_with_economy(Policy{starting_credits:30_000,job_credits:30,job_ticks:2,ticks_per_day:8,service_ticks:1,prices:[1;5],standard_ticks:16,express_ticks:8,express_cost:2,wear_per_pass:[1;5]},e).unwrap();
        assert_eq!(f.active().paid_price,e.starter_price(offer));
        let q=f.active_refuel_quote(e).unwrap();let cash=g.credits();
        assert_eq!(f.refuel_active(&mut g).unwrap(),q);assert_eq!(g.credits(),cash-q);
        let p=e.factory_price(ModelId::ForteEx);let cash=g.credits();
        let id=f.buy(&mut g,ModelId::ForteEx as u16).unwrap();
        assert_eq!(f.car(id).unwrap().paid_price,p);assert_eq!(g.credits(),cash-p);
        let cash=g.credits();let count=f.cars().len();
        assert_eq!(f.buy(&mut g,ModelId::GolfR19 as u16),Err(FleetError::Wallet));
        assert_eq!(g.credits(),cash);assert_eq!(f.cars().len(),count);
        let id=f.claim_prize(ModelId::GolfR19).unwrap();
        assert_eq!(f.car(id).unwrap().paid_price,0);assert_eq!(g.credits(),cash);
    }
    #[test] fn named_turbo_packages_are_monotonic_and_do_not_grant_free_support_hardware(){
        use crate::platform_upgrade::Upgrade;
        let mut checked=0;
        for model in ModelId::ALL.into_iter().filter(|&m|m.identity().is_some_and(|i|i.engine.stock_boost_psi>0.)){
            let mut d=PlatformDrive::new(model).unwrap();let stock=d.race_spec();
            let stock_boost=model.identity().unwrap().engine.stock_boost_psi;
            assert!((stock.boost_psi-stock_boost).abs()<1e-5);
            for (grade,extra) in [(1,2.),(2,5.)]{
                let part=Upgrade{target:19,grade};assert!(part.quote(model).is_some_and(|(price,_)|price>0));
                assert!(d.fit_upgrade(part,1.));
                let upgraded=d.race_spec();assert!((upgraded.boost_psi-stock_boost-extra).abs()<1e-5);
                assert_eq!(upgraded.fuel_pump,stock.fuel_pump);assert_eq!(upgraded.fuel_injectors,stock.fuel_injectors);
                assert_eq!(upgraded.cooling,stock.cooling);assert_eq!(upgraded.gears.gearbox_nm,stock.gears.gearbox_nm);
                assert_eq!(upgraded.clutch.nominal_nm,stock.clutch.nominal_nm);
                // Fuel and heat restrictions remain in actual torque path.
                let (fuel_demand,ratio,pressure)=crate::race::fuel_delivery(upgraded,0.8,upgraded.boost_psi,1.);
                assert!(fuel_demand>0.&&ratio>=0.&&ratio<=1.&&pressure>=0.&&pressure<=1.);
            }
            assert!(d.fit_upgrade(Upgrade{target:19,grade:2},0.5));assert!(d.race_spec().boost_psi<stock_boost+5.);
            assert_eq!(PlatformDrive::new(model).unwrap().race_spec(),stock);checked+=1;
        }
        assert!(checked>=10);
        let na=PlatformDrive::new(ModelId::ForteEx).unwrap().race_spec();assert_eq!(na.boost_psi,0.);assert_eq!(na.induction_kind,0);
    }
    #[test] fn performance_catalog_uses_physical_limits_and_model_fitment(){
        use crate::platform_upgrade::Upgrade;
        for model in ModelId::ALL.into_iter().skip(1){
            let mut d=PlatformDrive::new(model).unwrap();let baseline=d.race_spec();
            for part in match model.model().gearbox{GearboxFamily::ConverterAutomatic=>vec![158,161,162],GearboxFamily::DualClutch=>vec![165,162],GearboxFamily::Cvt=>vec![168,162],_=>vec![]}{assert!(d.fit_new_specialist(part));}
            if model.model().drive!=DriveLayout::Front{assert!(d.fit_new_specialist(179));}
            if model.model().drive==DriveLayout::AllWheel{assert!(d.fit_new_specialist(175));}
            for target in [1,2,3,6,7,8,9,10,11,12,13,20,21,22,23,19]{
                if !(Upgrade{target,grade:2}).supported(model){continue}
                assert!(d.fit_upgrade(Upgrade{target,grade:2},1.));
            }
            let upgraded=d.race_spec();
            assert!(upgraded.gears.gearbox_nm>baseline.gears.gearbox_nm);
            assert!(upgraded.wheels.peak_mu>baseline.wheels.peak_mu);
            assert!(upgraded.boost_psi>baseline.boost_psi&&upgraded.internals.displacement()>1.);
            assert!(upgraded.fuel_pump>baseline.fuel_pump&&upgraded.fuel_injectors>baseline.fuel_injectors);
            assert!(upgraded.cooling.radiator>baseline.cooling.radiator);
            assert!(d.brake_axles(Default::default())[0].heat_capacity>d.condition.brake_axles(model)[0].heat_capacity);
            let before=d.race_spec();assert!(d.fit_upgrade(Upgrade{target:20,grade:2},0.5));assert!(d.race_spec().fuel_pump<before.fuel_pump);
            assert!(d.service(20));assert_eq!(d.race_spec().fuel_pump,before.fuel_pump);
            d.restore();assert_eq!(d.upgrade_grade(20),2);
            if let (Some(a),Some(b))=(PlatformDrive::new(model).unwrap().rating(),d.rating()){eprintln!("{model:?}: baseline {:?}, upgraded {:?}",a.current_et_seconds,b.current_et_seconds);assert!(b.healthy_et_seconds<a.healthy_et_seconds);}
            else{panic!("missing rating for {model:?}")}
        }
    }
    /// Diagnostic envelope, not a free upgrade in the career. Use actual
    /// starter trim and legal top-grade catalog fitments. Report remaining
    /// distance to S separately from the stochastic reward-card system.
    #[test] fn starter_catalog_physical_envelope(){
        use crate::platform_upgrade::Upgrade;
        for offer in STARTERS.into_iter().filter(|o|o.model!=ModelId::CivicLegacy){
            let model=offer.model;
            let mut d=PlatformDrive::starter(model).unwrap();
            let opening=d.rating().unwrap();
            for part in match model.model().gearbox{
                GearboxFamily::ConverterAutomatic=>vec![158,161,162],
                GearboxFamily::DualClutch=>vec![165,162],
                GearboxFamily::Cvt=>vec![168,162],_=>vec![]
            }{assert!(d.fit_new_specialist(part));}
            if model.model().drive!=DriveLayout::Front{assert!(d.fit_new_specialist(179));}
            if model.model().drive==DriveLayout::AllWheel{assert!(d.fit_new_specialist(175));}
            for target in 0..crate::platform_upgrade::TARGETS as u8{
                let u=Upgrade{target,grade:2};
                if u.supported(model){assert!(d.fit_upgrade(u,1.));}
            }
            assert!(d.fit_chassis(crate::f_garage::RunningPartKind::LightInterior));
            d.restore();
            let maximum=d.rating().unwrap();
            if model==ModelId::DualClutchHatch {
                let mut baseline=d;
                for target in 24..=26{assert!(baseline.fit_upgrade(Upgrade{target,grade:0},1.));}
                assert!(maximum.healthy_et_seconds < baseline.rating().unwrap().healthy_et_seconds);
                // A high-output DCT must not upshift from wheelspin at
                // walking speed; the same reference driver uses road speed.
                let c=d.healthy_spec();
                let pass=crate::civic::reference_pass_with_traction(crate::civic::SEED,c,6,true).unwrap();
                let first=pass.frames.iter().find(|f|f.phase==Phase::Racing&&f.gear==2).unwrap();
                assert!(first.speed>7.0,"premature shift at {} m/s",first.speed);
            }
            eprintln!("starter envelope {model:?} opening {:.3}s, catalog {:.3}s rank {:?}",
                opening.healthy_et_seconds,maximum.healthy_et_seconds,maximum.rank);
            assert!(maximum.healthy_et_seconds<opening.healthy_et_seconds);
        }
    }
    #[test] fn model_top_end_is_paid_fitment_with_serial_flow_and_wear(){
        use crate::platform_upgrade::Upgrade;
        for model in ModelId::ALL.into_iter().skip(1){
            let stock=PlatformDrive::new(model).unwrap();
            let base=stock.race_spec();let mut head=stock;
            assert!(head.fit_upgrade(Upgrade{target:24,grade:2},1.));
            let h=head.race_spec();
            assert_eq!(h.redline,base.redline);
            assert_eq!(h.internals.breathing(5500.),1.);
            let mut matched=head;
            for target in [25,26]{assert!(matched.fit_upgrade(Upgrade{target,grade:2},1.));}
            let m=matched.race_spec();
            assert!(m.internals.breathing(base.redline)>h.internals.breathing(base.redline));
            assert_eq!(m.redline,base.redline);
            assert!(matched.fit_upgrade(Upgrade{target:25,grade:2},0.5));
            assert!(matched.race_spec().internals.breathing(base.redline)<m.internals.breathing(base.redline));
            assert!(matched.service(25));
            assert_eq!(matched.race_spec().internals.breathing(base.redline),m.internals.breathing(base.redline));
        }
    }
    #[test] fn platform_clutch_grades_change_wear_and_thermal_material() {
        use crate::platform_upgrade::Upgrade;
        for model in [ModelId::RearCoupe,ModelId::AllWheelSport,ModelId::SequentialCoupe] {
            let mut stock=PlatformDrive::new(model).unwrap();let mut sport=stock;let mut drag=stock;
            assert!(sport.fit_upgrade(Upgrade{target:2,grade:1},1.));
            assert!(drag.fit_upgrade(Upgrade{target:2,grade:2},1.));
            let a=stock.race_spec().clutch;let b=sport.race_spec().clutch;let c=drag.race_spec().clutch;
            assert!(a.nominal_nm<b.nominal_nm&&b.nominal_nm<c.nominal_nm);
            assert!(a.wear_energy_j<b.wear_energy_j&&b.wear_energy_j<c.wear_energy_j);
            assert!(a.fade_start<b.fade_start&&b.fade_start<c.fade_start);
            for d in [&mut stock,&mut sport,&mut drag]{d.apply_career_wear([7,5,12,8,6],[0;5],crate::powertrain_thermal::State::COLD,false);}
            assert!((stock.condition.clutch_health-0.88).abs()<1e-6);
            assert!((sport.condition.clutch_health-0.93).abs()<1e-6);
            assert!((drag.condition.clutch_health-0.96).abs()<1e-6);
            let mut tire=stock;assert!(tire.fit_upgrade(Upgrade{target:3,grade:2},1.));
            tire.apply_career_wear([7,5,12,8,6],[0;5],crate::powertrain_thermal::State::COLD,false);
            assert!((tire.condition.tire_health-0.89).abs()<1e-6);
        }
    }
    #[test] fn ids_and_fitments_are_stable_and_distinct() {
        for id in ModelId::ALL {assert_eq!(ModelId::from_id(id as u16),Some(id));assert_eq!(id.model().id,id);}
        assert!(ModelId::from_id(0).is_none());assert!(ModelId::from_id(72).is_none());
        assert_eq!(ModelId::CivicLegacy.model().factory_spec(),civic::STOCK);
        for id in ModelId::ALL.into_iter().skip(1) {
            let m=id.model();let s=m.factory_spec();
            assert_eq!(m.key,s.id);assert_eq!(s.wheels.layout,m.drive);assert_eq!(s.gears.transmission.family,m.gearbox);
            assert_eq!(s.wheels,s.wheels.finite());assert_eq!(s.gears,s.gears.finite());
            for g in 1..=usize::from(m.forward_gears) {
                let expected=s.gears.exact_gearset.and_then(|set|set.axle_ratio(g)).unwrap_or_else(||m.ratios[g-1]*m.final_drive);
                assert!((crate::race::axle_reduction(s,g)-expected).abs()<0.001,"{} gear {g}",m.key);
            }
            assert!(!m.platform().career_playable);
        }
    }
    #[test] fn parts_are_not_universal() {
        let c=ModelId::CivicLegacy.model();let a=ModelId::RearAutomatic.model();let aw=ModelId::AllWheelSport.model();
        assert!(!c.accepts_specialist(156)&&!c.accepts_specialist(172)&&!c.accepts_specialist(176));
        assert!(a.accepts_specialist(156)&&a.accepts_specialist(162)&&a.accepts_specialist(176)&&!a.accepts_specialist(172));
        assert!(aw.accepts_specialist(172)&&aw.accepts_specialist(176)&&!aw.accepts_specialist(156));
        assert!(ModelId::DualClutchHatch.model().accepts_specialist(163));
        assert!(ModelId::CvtCompact.model().accepts_specialist(166));
        assert!(!ModelId::SequentialCoupe.model().accepts_specialist(162));
    }
    #[test] fn paid_fleet_purchase_and_switch_are_atomic_and_model_scoped(){
        use crate::f_garage::{Garage,Policy};
        let mut g=Garage::new(Policy{starting_credits:500,job_credits:12,job_ticks:2,ticks_per_day:8,service_ticks:2,prices:[10;5],standard_ticks:7,express_ticks:2,express_cost:5,wear_per_pass:[1;5]}).unwrap();
        let mut f=Fleet::default();
        assert_eq!(f.buy(&mut g,99),Err(FleetError::UnknownModel));assert_eq!(g.credits(),500);
        let a=f.buy(&mut g,ModelId::RearCoupe as u16).unwrap();let b=f.buy(&mut g,ModelId::RearCoupe as u16).unwrap();
        assert_ne!(a,b);assert_eq!(g.credits(),140);assert_eq!(f.active().id,1);
        let before=f.clone();assert_eq!(f.buy(&mut g,ModelId::AllWheelSport as u16),Err(FleetError::Wallet));assert_eq!(f,before);assert_eq!(g.credits(),140);
        f.switch(&mut g,a).unwrap();assert!(f.active_drive_mut().unwrap().fit_new_specialist(179));
        f.switch(&mut g,b).unwrap();assert_eq!(f.active().drivetrain.unwrap().gears().prop,PropShaft::STOCK);
        g.set_in_event(true);assert_eq!(f.switch(&mut g,a),Err(FleetError::Wallet));assert_eq!(f.active().id,b);
        g.set_in_event(false);f.switch(&mut g,a).unwrap();assert_eq!(f.active().drivetrain.unwrap().gears().prop,PropShaft::DRAG);
        assert_eq!(g.credits(),140);
        let old=g.time();let b_fuel=f.car(b).unwrap().drivetrain.unwrap().condition().fuel_l;
        assert_eq!(f.refuel_active(&mut g),Ok(2));
        assert_eq!(g.credits(),138);assert_eq!(g.time(),old+1);
        assert_eq!(f.active().drivetrain.unwrap().condition().fuel_l,35.);
        assert_eq!(f.car(b).unwrap().drivetrain.unwrap().condition().fuel_l,b_fuel);
    }
    #[test] fn fitted_specialists_and_residual_state_are_vehicle_specific() {
        let mut awd=PlatformDrive::new(ModelId::AllWheelSport).unwrap();
        let mut other=awd;
        let mut auto=PlatformDrive::new(ModelId::RearAutomatic).unwrap();
        let mut cvt=PlatformDrive::new(ModelId::CvtCompact).unwrap();
        let before=awd.gears();
        assert!(!awd.fit_new_specialist(157));assert_eq!(awd.gears(),before);
        let mut wear=crate::powertrain_gears::State::new(before);
        wear.gear_damage=12.5;wear.center_damage=5.;wear.prop_damage=2.7;wear.gearbox_temp=90.;
        awd.record_pass(wear,crate::powertrain_transmission::State::new(before.transmission),0.);
        assert_eq!(awd.gears().gearbox_health,0.875);assert_eq!(awd.gears().center.health,0.95);
        assert_eq!(other.gears(),before);
        assert!(awd.fit_new_specialist(171));assert_eq!(awd.gears().gearbox_health,0.875);
        assert_eq!(awd.gears().gearbox_temp,90.);assert_eq!(awd.gears().gear_scale,before.gear_scale);
        assert!(!awd.fit_new_specialist(171));
        assert!(awd.fit_new_specialist(175));assert_eq!(awd.gears().center.final_ratio,4.10);
        assert!(awd.gears().center.input_nm>before.center.input_nm);
        assert!(other.fit_new_specialist(172));assert_eq!(other.gears().center,before.center);
        assert!(awd.fit_new_specialist(179));assert_eq!(awd.gears().prop.health,1.);
        assert!(other.fit_new_specialist(176));assert_ne!(awd.gears(),other.gears());
        let g=auto.gears();let mut t=crate::powertrain_transmission::State::new(g.transmission);t.converter_damage=30.;t.internal_damage=8.;t.converter_temp=145.;
        auto.record_pass(crate::powertrain_gears::State::new(g),t,0.);
        assert_eq!(auto.gears().transmission.converter.health,0.7);
        assert!(auto.fit_new_specialist(158));assert_eq!(auto.gears().transmission.converter.health,1.);assert_eq!(auto.gears().transmission.internal_health,0.92);
        let before=auto.gears();auto.restore();assert_eq!(auto.gears().transmission.converter.rating_nm,before.transmission.converter.rating_nm);assert_eq!(auto.gears().transmission.internal_health,1.);assert_eq!(auto.gears().transmission.converter.temperature,22.);assert_eq!(auto.gears().gear_scale,before.gear_scale);
        assert!(cvt.fit_new_specialist(168));assert_eq!(cvt.gears().transmission.variator.final_drive,4.40);
        assert!(!cvt.fit_new_specialist(176));assert!(!cvt.fit_new_specialist(158));
    }
    #[test] fn real_passes_use_actual_axles_and_transmission_family() {
        for id in ModelId::ALL.into_iter().skip(1) {let m=id.model();
            for seed in [7,45,91] { for assist in [false,true] {
                let mut owned=PlatformDrive::new(id).unwrap();let c=owned.race_spec();
                let mut race=Race::new(seed,c,50.,1.);race.configure_launch(true,0);race.configure_strict_launch_motion(true);race.configure_shift_assist(assist);
                let mut green=0;let mut result=None;let mut peak=[0f32;2];
                for _ in 0..12000 {
                    let f=race.frame();
                    let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},Phase::Racing if !assist&&f.gear<usize::from(m.forward_gears) as u32&&f.rpm>c.redline*0.858=>Action::Shift,_=>Action::None};
                    let f=race.step_controlled(cmd,1.);
                    let w=race.wheel_state();peak[0]=peak[0].max(w.driven.iter().map(|w|w.torque_nm.abs()).sum());peak[1]=peak[1].max(w.rear.iter().map(|w|w.torque_nm.abs()).sum());
                    if let Some(e)=f.result {result=Some(e);break;}
                }
                let e=result.expect("pass must end");
                assert_eq!(e.foul,0,"{} {assist}: {e:?}",m.key);
                eprintln!("{} seed={seed} assist={assist} ET {:.3}, trap {:.1} m/s, axle torque {:?}, center peak {:.0} Nm, damage {:.2}, temp {:.1}",m.key,e.et,e.trap,peak,race.gear_state().center_peak_nm,race.gear_state().center_damage,race.gear_state().center_temp);
                match m.drive{DriveLayout::Front=>assert!(peak[0]>100.&&peak[1]<0.01),DriveLayout::Rear=>assert!(peak[1]>100.&&peak[0]<0.01),DriveLayout::AllWheel=>assert!(peak[0]>100.&&peak[1]>100.)}
                if m.drive==DriveLayout::AllWheel{let g=race.gear_state();assert!(g.center_peak_nm<c.gears.center.input_nm);assert!(g.center_damage<1.5);assert_eq!(g.center_overload_s,0.);}
                if m.gearbox==GearboxFamily::Cvt{let t=race.transmission_state();assert_eq!(race.frame().gear,1);assert!(t.variator_max_seen>t.variator_min_seen+0.1)}
                let wrong_id=if id==ModelId::RearCoupe{ModelId::AllWheelSport}else{ModelId::RearCoupe};
                let mut wrong=PlatformDrive::new(wrong_id).unwrap();let unchanged=wrong;
                assert!(wrong.complete_pass(&race,1).is_none());assert_eq!(wrong,unchanged);
                let fresh=owned;
                let mut with_card=fresh;let effect=crate::card_rewards::Effects{bite:0.2,fade:-0.12,cooling:0.6,..Default::default()};
                let enhanced=with_card.complete_pass_with_effects(&race,1,effect).unwrap();
                let runoff=owned.complete_pass(&race,1).expect("real completed pass");
                let a=fresh.brake_axles(Default::default());let b=fresh.brake_axles(effect);
                assert!(b[0].capacity(0.9,0.)>a[0].capacity(0.9,0.));
                assert!(b[1].cooling>a[1].cooling);
                assert_ne!(enhanced.axle_thermal,runoff.axle_thermal);
                assert_eq!(with_card.condition().fuel_l,owned.condition().fuel_l);
                assert!(runoff.physical&&runoff.seconds>0.);
                assert!(owned.condition().fuel_l<fresh.condition().fuel_l);
                assert!(owned.condition().brake_health.iter().any(|h|*h<1.));
                assert!(owned.condition().brake_thermal.iter().any(|t|t.rotor>0.));
                assert!(owned.race_spec().wheels.mass_kg<fresh.race_spec().wheels.mass_kg);
                let after=owned;owned.cool(86400.);assert_eq!(owned.condition().brake_health,after.condition().brake_health);
                assert!(owned.condition().brake_thermal[0].rotor<after.condition().brake_thermal[0].rotor);
                owned.restore();assert_eq!(owned.condition().brake_health,[1.;6]);
                assert_eq!(owned.condition().fuel_l,after.condition().fuel_l);
                assert_eq!(owned.gears().gear_scale,fresh.gears().gear_scale);
            }}
        }
    }
}
