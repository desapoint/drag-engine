//! Source-backed daily-driver trim catalogue. Stable trim IDs, grouped by family.
//! OEM published inputs are intentionally separated from the game calibration;
//! see docs/daily-roster.md for provenance and estimated parameters.
use super::{Model,ModelId,EngineMount,Gearcase,Fitment};
use crate::{driveline::{DriveLayout,GearboxFamily},race::EngineMap};

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct TrimIdentity{
    pub family:&'static str,
    pub year:u16,
    pub body:&'static str,
    pub trim:&'static str,
    pub displacement_cc:u16,
    pub engine:EngineMap,
    pub rear_brake_mm:u16,
    pub source:&'static str,
}
const MAZDA_SOURCE:&str="https://prod.mazda.ca/globalassets/mazda-canada/en/pdf/brochures/vehicles/mazda3/2025-mazda-mazda3-specs-en.pdf";
const SPORT_SOURCE:&str="https://www.mazda.ca/globalassets/mazda-canada/en/pdf/brochures/vehicles/mazda3-sport/2025-mazda-mazda3-sport-specs-en.pdf";
const FORTE_SOURCE:&str="https://www.kia.ca/content/dam/marketing/content/vehicles/brochures/2024/forte/MY24_Forte_ENG.pdf";
// Regular fuel is the only stock fuel economy currently simulated.
const MAZDA_NA:EngineMap=EngineMap{peak_nm:186.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:191.,power_rpm:6000.,reference_redline:6500.,stock_boost_psi:0.};
const MAZDA_TURBO:EngineMap=EngineMap{peak_nm:310.*1.3558179,peak_rpm:2000.,peak_end_rpm:2000.,rated_hp:227.,power_rpm:5000.,reference_redline:6300.,stock_boost_psi:14.};
const FORTE_NA:EngineMap=EngineMap{peak_nm:132.*1.3558179,peak_rpm:4500.,peak_end_rpm:4500.,rated_hp:147.,power_rpm:6200.,reference_redline:6500.,stock_boost_psi:0.};
const FORTE_TURBO:EngineMap=EngineMap{peak_nm:195.*1.3558179,peak_rpm:1500.,peak_end_rpm:4500.,rated_hp:201.,power_rpm:6000.,reference_redline:6500.,stock_boost_psi:12.};
const FORTE_DCT:crate::powertrain_gears::Gearset7=crate::powertrain_gears::Gearset7{
    internal:[3.643,2.174,1.826,1.024,0.809,0.854,0.717],
    final_drive:[4.643,4.643,3.611,4.643,4.643,3.611,3.611],
};
pub(crate) fn exact_gearset(id:ModelId)->Option<crate::powertrain_gears::Gearset7>{
    match id{
        ModelId::ForteGtLimited|ModelId::ElantraNLine=>Some(FORTE_DCT),
        ModelId::GolfGtiRabbit19=>Some(crate::powertrain_gears::Gearset7{
            internal:[3.76,2.08,1.46,1.08,1.09,0.91,0.],final_drive:[3.24,3.24,3.24,3.24,2.62,2.62,0.]}),
        ModelId::GolfR19=>Some(crate::powertrain_gears::Gearset7{
            internal:[3.36,2.09,1.48,1.09,1.1,0.91,0.],final_drive:[4.24,4.24,4.24,4.24,3.27,3.27,0.]}),
        ModelId::Mx5Sport19|ModelId::Mx5Club19=>Some(crate::powertrain_gears::Gearset7{
            internal:[5.087,2.991,2.035,1.594,1.286,1.,0.],final_drive:[2.866,2.866,2.866,2.866,2.866,2.866,0.]}),
        id if (id as u16)>=54&&id.model().forward_gears==6=>{
            let m=id.model();let r=m.ratios;let f=m.final_drive;
            Some(crate::powertrain_gears::Gearset7{internal:[r[0],r[1],r[2],r[3],r[4],r[5],0.],final_drive:[f,f,f,f,f,f,0.]})
        },
        _=>None
    }
}
const fn mazda(id:ModelId,key:&'static str,name:&'static str,curb:f32,awd:bool,turbo:bool,manual:bool,gt_wheels:bool,price:u32)->Model{
    let e=if turbo{MAZDA_TURBO}else{MAZDA_NA};
    Model{id,key,name,drive:if awd{DriveLayout::AllWheel}else{DriveLayout::Front},
      gearbox:if manual{GearboxFamily::Manual}else{GearboxFamily::ConverterAutomatic},forward_gears:6,
      // MY2025 Mazda US spec deck (same powertrain/body as Canada):
      // FWD 6AT / AWD 6AT / turbo AWD 6AT have distinct final reductions.
      ratios:if manual{[3.700,1.947,1.300,1.029,0.837,0.680]}else if turbo{[3.487,1.992,1.449,1.000,0.707,0.600]}else{[3.552,2.022,1.347,1.000,0.745,0.599]},
      final_drive:if manual{3.850}else if turbo{3.583}else if awd{3.626}else{3.422},curb_kg:curb,wheelbase_m:2.725,cg_height_m:0.52,
      front_weight:if awd{0.59}else{0.61},
      tire_radius_m:if gt_wheels{0.32535}else{0.3262},
      wheel_inertia:if gt_wheels{1.21}else{1.07},grip:1.42,
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:e.stock_boost_psi,
      tank_l:if awd{48.}else{50.},fuel_position:0.22,
      gearbox_nm:if turbo{630.}else{450.},differential_nm:if turbo{7900.}else{6900.},
      halfshaft_nm:if turbo{2900.}else{2300.},clutch_nm:if turbo{550.}else{350.},base_price:price,
      fit:Fitment{engine_mount:if turbo{EngineMount::MazdaSkyactiv25Turbo}else{EngineMount::MazdaSkyactiv25Na},
        gearcase:if manual{Gearcase::Mazda6MtFwd}else if awd{Gearcase::Mazda6AtAwd}else{Gearcase::Mazda6AtFwd},
        wheel_bolts:5,bolt_circle_mm:114,rim_inches:if gt_wheels{18}else{16},rim_width_mm:if gt_wheels{178}else{165},
        brake_diameter_mm:if awd{295}else{280}}}
}
const fn forte(id:ModelId,key:&'static str,name:&'static str,curb:f32,inch:u8,width:u16,radius:f32,inertia:f32,price:u32)->Model{
    Model{id,key,name,drive:DriveLayout::Front,gearbox:GearboxFamily::Cvt,forward_gears:0,ratios:[0.;6],
      final_drive:4.892,curb_kg:curb,wheelbase_m:2.700,cg_height_m:0.53,front_weight:0.62,
      tire_radius_m:radius,wheel_inertia:inertia,grip:1.40,engine_drive:FORTE_NA.drive(),redline:FORTE_NA.reference_redline,boost_psi:0.,
      tank_l:53.,fuel_position:0.20,gearbox_nm:360.,differential_nm:6000.,halfshaft_nm:1900.,clutch_nm:250.,base_price:price,
      fit:Fitment{engine_mount:EngineMount::KiaNu20Mpi,gearcase:Gearcase::KiaIvt,
        wheel_bolts:5,bolt_circle_mm:114,rim_inches:inch,rim_width_mm:width,brake_diameter_mm:280}}
}

const HONDA_SOURCE:&str="https://hondanews.ca/en-CA/hci-automobiles/releases/release-1128768177ab00a73471b1938c154799-2024-honda-civic-sedan-specifications";
const SI_SOURCE:&str="https://hondanews.ca/en-CA/releases/release-1128768177ab00a73471b1938c15637f-2024-civic-si-specifications";
const SENTRA_SOURCE:&str="https://canada.nissannews.com/en-CA/releases/2024-nissan-sentra-specifications";
const COROLLA_SOURCE:&str="https://media.toyota.ca/content/dam/media-toyota/general/unassigned/20145/2019_Toyota_Corolla__CVT_Transmission.pdf";
const CIVIC_NA:EngineMap=EngineMap{peak_nm:138.*1.3558179,peak_rpm:4200.,peak_end_rpm:4200.,rated_hp:158.,power_rpm:6500.,reference_redline:6800.,stock_boost_psi:0.};
const CIVIC_TURBO:EngineMap=EngineMap{peak_nm:177.*1.3558179,peak_rpm:1700.,peak_end_rpm:4500.,rated_hp:180.,power_rpm:6000.,reference_redline:6600.,stock_boost_psi:16.5};
const CIVIC_SI:EngineMap=EngineMap{peak_nm:192.*1.3558179,peak_rpm:1800.,peak_end_rpm:5000.,rated_hp:200.,power_rpm:6000.,reference_redline:6600.,stock_boost_psi:18.};
const SENTRA:EngineMap=EngineMap{peak_nm:146.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:149.,power_rpm:6000.,reference_redline:6600.,stock_boost_psi:0.};
const COROLLA:EngineMap=EngineMap{peak_nm:128.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:132.,power_rpm:6000.,reference_redline:6400.,stock_boost_psi:0.};
pub(super) fn cvt_range(id:ModelId)->Option<(f32,f32)>{
    match id{
        ModelId::ForteLx|ModelId::ForteEx|ModelId::ForteGtLine|ModelId::ElantraEssential|ModelId::ElantraPreferred|ModelId::ElantraLuxury=>Some((0.385,2.680)),
        ModelId::CivicLxB|ModelId::CivicEx|ModelId::CivicSport=>Some((0.408,2.526)),
        ModelId::CivicTouring|ModelId::Accord24Ex=>Some((0.405,2.645)),
        ModelId::SentraSv|ModelId::SentraSr=>Some((0.357,2.805)),
        ModelId::CorollaSeUpgrade=>Some((0.396,2.480)),
        ModelId::ImprezaBase24|ModelId::ImprezaSport24|ModelId::ImprezaRs24=>Some((0.503,4.066)),
        ModelId::AltimaS16|ModelId::LancerEsCvt17=>Some((0.378,2.631)),
        ModelId::AltimaSlV616=>Some((0.383,2.413)),
        _=>None
    }
}
const fn honda(id:ModelId,key:&'static str,name:&'static str,curb:f32,turbo:bool,si:bool,large:bool,inertia:f32,price:u32)->Model{
    let e=if si{CIVIC_SI}else if turbo{CIVIC_TURBO}else{CIVIC_NA};
    Model{id,key,name,drive:DriveLayout::Front,gearbox:if si{GearboxFamily::Manual}else{GearboxFamily::Cvt},
        forward_gears:if si{6}else{0},ratios:if si{[3.643,2.080,1.361,1.024,0.830,0.686]}else{[0.;6]},
        final_drive:if si{4.350}else if turbo{3.238}else{3.941},curb_kg:curb,wheelbase_m:2.735,cg_height_m:0.52,
        front_weight:if si{0.60}else{0.61},tire_radius_m:if large{0.3226}else{0.32145},wheel_inertia:inertia,grip:if si{1.48}else{1.42},
        engine_drive:e.drive(),redline:e.reference_redline,boost_psi:e.stock_boost_psi,tank_l:46.9,fuel_position:0.20,
        gearbox_nm:if si{440.}else if turbo{400.}else{360.},differential_nm:if si{7200.}else{6200.},halfshaft_nm:if si{2600.}else{2100.},clutch_nm:if si{340.}else if turbo{300.}else{245.},base_price:price,
        fit:Fitment{engine_mount:if turbo||si{EngineMount::HondaL15Turbo}else{EngineMount::HondaK20C2},
            gearcase:if si{Gearcase::HondaSi6Mt}else if turbo{Gearcase::HondaCvt15T}else{Gearcase::HondaCvt20},
            wheel_bolts:5,bolt_circle_mm:114,rim_inches:if large{18}else{16},rim_width_mm:if large{203}else{178},
            brake_diameter_mm:if si{312}else{282}}}
}
const fn sentra(id:ModelId,key:&'static str,name:&'static str,curb:f32,sport:bool,price:u32)->Model{
    Model{id,key,name,drive:DriveLayout::Front,gearbox:GearboxFamily::Cvt,forward_gears:0,ratios:[0.;6],final_drive:5.034,
        curb_kg:curb,wheelbase_m:2.70764,cg_height_m:0.53,front_weight:0.61,tire_radius_m:if sport{0.32535}else{0.3262},
        wheel_inertia:if sport{1.18}else{1.05},grip:1.40,engine_drive:SENTRA.drive(),redline:SENTRA.reference_redline,boost_psi:0.,
        tank_l:46.94,fuel_position:0.20,gearbox_nm:360.,differential_nm:6200.,halfshaft_nm:2100.,clutch_nm:255.,base_price:price,
        fit:Fitment{engine_mount:EngineMount::NissanMr20Dd,gearcase:Gearcase::NissanXtronic,wheel_bolts:5,bolt_circle_mm:114,
        rim_inches:if sport{18}else{16},rim_width_mm:165,brake_diameter_mm:279}}
}
const fn identity_h(trim:&'static str,engine:EngineMap,cc:u16,si:bool)->TrimIdentity{
    TrimIdentity{family:"Honda Civic FE",year:2024,body:"Sedan",trim,displacement_cc:cc,engine,rear_brake_mm:if si{282}else{259},source:if si{SI_SOURCE}else{HONDA_SOURCE}}
}
const fn identity_n(trim:&'static str)->TrimIdentity{
    TrimIdentity{family:"Nissan Sentra B18",year:2024,body:"Sedan",trim,displacement_cc:1997,engine:SENTRA,rear_brake_mm:259,source:SENTRA_SOURCE}
}

const ELANTRA_SOURCE:&str="https://tadvantagealpha-com.cdn-convertus.com/uploads/sites/66/2023/12/2024-Elantra.pdf";
const ACCORD18_SOURCE:&str="https://hondanews.ca/en-CA/releases/release-2345ddb00a38db39e5a4a49e2a0218a5-2018-accord-sedan-specifications";
const ACCORD24_SOURCE:&str="https://hondanews.ca/en-CA/releases/release-1128768177ab00a73471b1938c1511b3-2024-honda-accord-specifications";
const ELANTRA_NA:EngineMap=EngineMap{peak_nm:132.*1.3558179,peak_rpm:4500.,peak_end_rpm:4500.,rated_hp:147.,power_rpm:6200.,reference_redline:6500.,stock_boost_psi:0.};
const ELANTRA_NLINE:EngineMap=EngineMap{peak_nm:195.*1.3558179,peak_rpm:1500.,peak_end_rpm:4500.,rated_hp:201.,power_rpm:6000.,reference_redline:6500.,stock_boost_psi:12.};
const ACCORD18_15:EngineMap=EngineMap{peak_nm:192.*1.3558179,peak_rpm:1600.,peak_end_rpm:5000.,rated_hp:192.,power_rpm:5500.,reference_redline:6500.,stock_boost_psi:20.2};
const ACCORD18_20:EngineMap=EngineMap{peak_nm:273.*1.3558179,peak_rpm:1500.,peak_end_rpm:4000.,rated_hp:252.,power_rpm:6500.,reference_redline:6800.,stock_boost_psi:20.8};
const ACCORD24_15:EngineMap=EngineMap{peak_nm:192.*1.3558179,peak_rpm:1700.,peak_end_rpm:5000.,rated_hp:192.,power_rpm:6000.,reference_redline:6600.,stock_boost_psi:18.};
const fn elantra(id:ModelId,key:&'static str,name:&'static str,curb:f32,inch:u8,width:u16,radius:f32,inertia:f32,turbo:bool,price:u32)->Model{
    let e=if turbo{ELANTRA_NLINE}else{ELANTRA_NA};
    Model{id,key,name,drive:DriveLayout::Front,gearbox:if turbo{GearboxFamily::DualClutch}else{GearboxFamily::Cvt},
      forward_gears:if turbo{7}else{0},ratios:if turbo{[3.643,2.174,1.826,1.024,0.809,0.854]}else{[0.;6]},
      final_drive:if turbo{4.643}else{4.892},curb_kg:curb,wheelbase_m:2.720,cg_height_m:0.52,front_weight:0.62,
      tire_radius_m:radius,wheel_inertia:inertia,grip:if turbo{1.45}else{1.40},engine_drive:e.drive(),redline:e.reference_redline,
      boost_psi:e.stock_boost_psi,tank_l:47.,fuel_position:0.20,gearbox_nm:if turbo{450.}else{360.},differential_nm:if turbo{7300.}else{6000.},
      halfshaft_nm:if turbo{2600.}else{1900.},clutch_nm:if turbo{360.}else{250.},base_price:price,
      fit:Fitment{engine_mount:if turbo{EngineMount::HyundaiGamma16Cvvd}else{EngineMount::HyundaiNu20Atkinson},
        gearcase:if turbo{Gearcase::Hyundai7Dct}else{Gearcase::HyundaiSmartstreamIvt},
        wheel_bolts:5,bolt_circle_mm:114,rim_inches:inch,rim_width_mm:width,brake_diameter_mm:if turbo{305}else{280}}}
}
const fn accord(id:ModelId,key:&'static str,name:&'static str,curb:f32,old:bool,sport:bool,big:bool,price:u32)->Model{
    let e=if big{ACCORD18_20}else if old{ACCORD18_15}else{ACCORD24_15};
    Model{id,key,name,drive:DriveLayout::Front,gearbox:if old{GearboxFamily::Manual}else{GearboxFamily::Cvt},
      forward_gears:if old{6}else{0},ratios:if big{[3.625,2.115,1.529,1.125,0.848,0.686]}else if old{[3.643,2.080,1.361,1.024,0.830,0.686]}else{[0.;6]},
      final_drive:if big{3.842}else if old{4.105}else{5.363},curb_kg:curb,wheelbase_m:2.830,cg_height_m:0.53,front_weight:0.60,
      tire_radius_m:if sport{0.3353}else{0.3284},wheel_inertia:if sport{1.37}else{1.14},grip:if sport{1.45}else{1.40},
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:e.stock_boost_psi,tank_l:56.,fuel_position:0.20,
      gearbox_nm:if big{620.}else{440.},differential_nm:if big{8100.}else{6900.},halfshaft_nm:if big{2900.}else{2400.},clutch_nm:if big{500.}else{345.},base_price:price,
      fit:Fitment{engine_mount:if big{EngineMount::HondaAccord18K20T}else if old{EngineMount::HondaAccord18L15T}else{EngineMount::HondaAccord24L15T},
        gearcase:if big{Gearcase::HondaAccord18Mt20T}else if old{Gearcase::HondaAccord18Mt15T}else{Gearcase::HondaAccord24Cvt},
        wheel_bolts:5,bolt_circle_mm:114,rim_inches:if sport{19}else{17},rim_width_mm:if sport{216}else{190},brake_diameter_mm:if sport{312}else{292}}}
}
const fn identity_e(trim:&'static str,turbo:bool)->TrimIdentity{
    TrimIdentity{family:"Hyundai Elantra CN7",year:2024,body:"Sedan",trim,displacement_cc:if turbo{1598}else{1999},
        engine:if turbo{ELANTRA_NLINE}else{ELANTRA_NA},rear_brake_mm:if turbo{284}else{262},source:ELANTRA_SOURCE}
}
const fn identity_a(trim:&'static str,old:bool,big:bool)->TrimIdentity{
    TrimIdentity{family:if old{"Honda Accord CV"}else{"Honda Accord CY"},year:if old{2018}else{2024},body:"Sedan",trim,
        displacement_cc:if big{1996}else{1498},engine:if big{ACCORD18_20}else if old{ACCORD18_15}else{ACCORD24_15},rear_brake_mm:282,
        source:if old{ACCORD18_SOURCE}else{ACCORD24_SOURCE}}
}

const JETTA19_SOURCE:&str="https://newspress-vwusamedia.s3.amazonaws.com/documents%2Foriginal%2F8191-2019JettaTechnicalSpecifications.pdf";
const GOLF19_SOURCE:&str="https://s3-us-west-2.amazonaws.com/hoyvolkswagen/2019Models/2019golf/golf/2019_Golf_Technical_Specifications--9069.pdf";
const GTI19_SOURCE:&str="https://newspress-vwusamedia.s3.amazonaws.com/documents%2Foriginal%2F8726-2019GolfGTITechnicalSpecifications.pdf";
const R19_SOURCE:&str="https://newspress-vwusamedia.s3.amazonaws.com/documents%2Foriginal%2F8730-2019GolfRTechnicalSpecifications.pdf";
const FOCUS16_SOURCE:&str="https://media.ford.com/content/dam/fordmedia/North%20America/US/product/2016/focus/2016-Ford-Focus-Tech-Specs-FINAL.pdf";
const MAZDA6_SOURCE:&str="https://news.mazdausa.com/download/2018-Mazda6-Press-Kit_Version-3.pdf";
const VW14:EngineMap=EngineMap{peak_nm:184.*1.3558179,peak_rpm:1400.,peak_end_rpm:3500.,rated_hp:147.,power_rpm:5000.,reference_redline:6200.,stock_boost_psi:12.};
const VW_GTI:EngineMap=EngineMap{peak_nm:258.*1.3558179,peak_rpm:1500.,peak_end_rpm:4500.,rated_hp:228.,power_rpm:4700.,reference_redline:6500.,stock_boost_psi:17.};
const VW_R:EngineMap=EngineMap{peak_nm:280.*1.3558179,peak_rpm:1800.,peak_end_rpm:4500.,rated_hp:288.,power_rpm:5400.,reference_redline:6800.,stock_boost_psi:20.};
const FOCUS20:EngineMap=EngineMap{peak_nm:146.*1.3558179,peak_rpm:4450.,peak_end_rpm:4450.,rated_hp:160.,power_rpm:6500.,reference_redline:6800.,stock_boost_psi:0.};
const M6_NA:EngineMap=EngineMap{peak_nm:186.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:187.,power_rpm:6000.,reference_redline:6500.,stock_boost_psi:0.};
const M6_T:EngineMap=EngineMap{peak_nm:310.*1.3558179,peak_rpm:2000.,peak_end_rpm:2000.,rated_hp:227.,power_rpm:5000.,reference_redline:6300.,stock_boost_psi:14.};
const fn vw(id:ModelId,key:&'static str,name:&'static str,curb:f32,jetta:bool,gti:bool,r:bool,price:u32)->Model{
    let e=if r{VW_R}else if gti{VW_GTI}else{VW14};
    Model{id,key,name,drive:if r{DriveLayout::AllWheel}else{DriveLayout::Front},gearbox:GearboxFamily::Manual,forward_gears:6,
     ratios:if r{[3.36,2.09,1.48,1.09,1.1,0.91]}else if gti{[3.76,2.08,1.46,1.08,1.09,0.91]}else{[4.11,2.12,1.36,0.97,0.77,0.63]},
     final_drive:if r{4.24}else if gti{3.24}else{3.39},curb_kg:curb,wheelbase_m:if jetta{2.686}else if r{2.630}else if gti{2.631}else{2.637},
     cg_height_m:0.52,front_weight:if r{0.59}else{0.61},tire_radius_m:if r{0.32355}else if gti{0.3186}else if jetta{0.3262}else{0.31725},
     wheel_inertia:if r{1.28}else if gti{1.22}else{1.03},grip:if r{1.53}else if gti{1.48}else{1.40},
     engine_drive:e.drive(),redline:e.reference_redline,boost_psi:e.stock_boost_psi,tank_l:if r{55.}else{50.},fuel_position:0.20,
     gearbox_nm:if r{650.}else if gti{580.}else{410.},differential_nm:if r{8500.}else if gti{7700.}else{6200.},
     halfshaft_nm:if r{3100.}else if gti{2800.}else{2100.},clutch_nm:if r{520.}else if gti{440.}else{320.},base_price:price,
     fit:Fitment{engine_mount:if r{EngineMount::VwEa888R}else if gti{EngineMount::VwEa888Gti}else{EngineMount::VwEa21114T},
      gearcase:if r{Gearcase::VwMq350R}else if gti{Gearcase::VwMq350Gti}else if jetta{Gearcase::VwMq250Jetta}else{Gearcase::VwMq250Golf},
      wheel_bolts:5,bolt_circle_mm:112,rim_inches:if r{19}else if gti{18}else if jetta{16}else{15},rim_width_mm:if r{203}else if gti{190}else if jetta{165}else{152},
      brake_diameter_mm:if r||gti{340}else if jetta{292}else{286}}}
}
const fn focus(id:ModelId,key:&'static str,name:&'static str,curb:f32,dct:bool,price:u32)->Model{
    Model{id,key,name,drive:DriveLayout::Front,gearbox:if dct{GearboxFamily::DualClutch}else{GearboxFamily::Manual},forward_gears:if dct{6}else{5},
      ratios:if dct{[4.182,2.318,1.350,0.959,0.804,0.653]}else{[3.42,2.14,1.45,1.03,0.8,0.]},final_drive:if dct{3.85}else{3.82},
      curb_kg:curb,wheelbase_m:2.64922,cg_height_m:0.53,front_weight:0.61,tire_radius_m:0.3234,wheel_inertia:1.12,grip:1.42,
      engine_drive:FOCUS20.drive(),redline:FOCUS20.reference_redline,boost_psi:0.,tank_l:46.94,fuel_position:0.20,
      gearbox_nm:380.,differential_nm:6200.,halfshaft_nm:2050.,clutch_nm:280.,base_price:price,
      fit:Fitment{engine_mount:EngineMount::FordDuratec20,gearcase:if dct{Gearcase::FordPowershift6}else{Gearcase::FordMt5},
        wheel_bolts:5,bolt_circle_mm:108,rim_inches:17,rim_width_mm:178,brake_diameter_mm:277}}
}
const fn m6(id:ModelId,key:&'static str,name:&'static str,curb:f32,manual:bool,turbo:bool,price:u32)->Model{
    let e=if turbo{M6_T}else{M6_NA};
    Model{id,key,name,drive:DriveLayout::Front,gearbox:if manual{GearboxFamily::Manual}else{GearboxFamily::ConverterAutomatic},forward_gears:6,
      ratios:if manual{[3.700,1.947,1.300,1.029,0.837,0.680]}else if turbo{[3.487,1.992,1.449,1.,0.707,0.600]}else{[3.552,2.022,1.452,1.,0.708,0.599]},
      final_drive:if manual{4.105}else if turbo{4.090}else{3.812},curb_kg:curb,wheelbase_m:2.82956,cg_height_m:0.53,
      front_weight:if manual{0.58}else if turbo{0.60}else{0.59},tire_radius_m:if manual{0.33965}else{0.34255},wheel_inertia:if manual{1.15}else{1.34},
      grip:1.42,engine_drive:e.drive(),redline:e.reference_redline,boost_psi:e.stock_boost_psi,tank_l:62.08,fuel_position:0.20,
      gearbox_nm:if turbo{650.}else{450.},differential_nm:if turbo{7800.}else{6700.},halfshaft_nm:if turbo{2900.}else{2300.},clutch_nm:if turbo{550.}else{350.},base_price:price,
      fit:Fitment{engine_mount:if turbo{EngineMount::Mazda6SkyactivT}else{EngineMount::Mazda6SkyactivNa},
        gearcase:if manual{Gearcase::Mazda6Mt}else if turbo{Gearcase::Mazda6TAt}else{Gearcase::Mazda6At},wheel_bolts:5,bolt_circle_mm:114,rim_inches:if manual{17}else{19},rim_width_mm:190,brake_diameter_mm:297}}
}

const MX5_SOURCE:&str="https://news.mazdausa.com/download/2019-Mazda-MX-5-Spec-Deck.pdf";
const BRZ_SOURCE:&str="https://s3.amazonaws.com/subarumedia.iconicweb.com/mediasite/attachments/24MY_BRZ_tS_-_Specs_-FINAL.pdf";
const GR86_SOURCE:&str="https://www.toyota.com/content/dam/toyota/brochures/pdf/2024/gr86_ebrochure.pdf";
const IMPREZA_SOURCE:&str="https://s3.amazonaws.com/subarumedia.iconicweb.com/mediasite/attachments/24MY_Impreza_-Specs_-FINAL.pdf";
const WRX_SOURCE:&str="https://s3.amazonaws.com/subarumedia.iconicweb.com/mediasite/specs/2021_WRX_Specs-FINAL2.pdf";
const MX5:EngineMap=EngineMap{peak_nm:151.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:181.,power_rpm:7000.,reference_redline:7500.,stock_boost_psi:0.};
const FA24:EngineMap=EngineMap{peak_nm:184.*1.3558179,peak_rpm:3700.,peak_end_rpm:3700.,rated_hp:228.,power_rpm:7000.,reference_redline:7500.,stock_boost_psi:0.};
const FB20:EngineMap=EngineMap{peak_nm:145.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:152.,power_rpm:6000.,reference_redline:6500.,stock_boost_psi:0.};
const FB25:EngineMap=EngineMap{peak_nm:178.*1.3558179,peak_rpm:3700.,peak_end_rpm:3700.,rated_hp:182.,power_rpm:5800.,reference_redline:6200.,stock_boost_psi:0.};
const FA20T:EngineMap=EngineMap{peak_nm:258.*1.3558179,peak_rpm:2000.,peak_end_rpm:5200.,rated_hp:268.,power_rpm:5600.,reference_redline:6700.,stock_boost_psi:15.9};
const fn mx5(id:ModelId,key:&'static str,name:&'static str,curb:f32,manual:bool,large:bool,price:u32)->Model{
    Model{id,key,name,drive:DriveLayout::Rear,gearbox:if manual{GearboxFamily::Manual}else{GearboxFamily::ConverterAutomatic},forward_gears:6,
      ratios:if manual{[5.087,2.991,2.035,1.594,1.286,1.]}else{[3.538,2.060,1.404,1.,0.713,0.582]},
      final_drive:if manual{2.866}else{3.583},curb_kg:curb,wheelbase_m:2.30886,cg_height_m:0.46,front_weight:if manual{0.52}else{0.51},
      tire_radius_m:if large{0.30815}else{0.3007},wheel_inertia:if large{0.99}else{0.90},grip:1.46,engine_drive:MX5.drive(),redline:MX5.reference_redline,boost_psi:0.,
      tank_l:45.,fuel_position:0.20,gearbox_nm:380.,differential_nm:6200.,halfshaft_nm:2300.,clutch_nm:310.,base_price:price,
      fit:Fitment{engine_mount:EngineMount::MazdaMx5Pe,gearcase:if manual{Gearcase::Mx5Mt}else{Gearcase::Mx5At},wheel_bolts:4,bolt_circle_mm:100,rim_inches:if large{17}else{16},rim_width_mm:if large{178}else{165},brake_diameter_mm:279}}
}
const fn boxer_coupe(id:ModelId,key:&'static str,name:&'static str,curb:f32,brz:bool,manual:bool,large:bool,price:u32)->Model{
    Model{id,key,name,drive:DriveLayout::Rear,gearbox:if manual{GearboxFamily::Manual}else{GearboxFamily::ConverterAutomatic},forward_gears:6,
      ratios:if manual{[3.626,2.189,1.541,1.213,1.,0.767]}else{[3.538,2.060,1.404,1.,0.713,0.582]},
      final_drive:if manual{4.1}else{3.909},curb_kg:curb,wheelbase_m:2.57556,cg_height_m:0.45593,front_weight:0.53,
      tire_radius_m:if large{0.3146}else{0.31265},wheel_inertia:if large{1.16}else{1.06},grip:1.50,engine_drive:FA24.drive(),redline:FA24.reference_redline,boost_psi:0.,
      tank_l:50.,fuel_position:0.20,gearbox_nm:460.,differential_nm:7500.,halfshaft_nm:2600.,clutch_nm:360.,base_price:price,
      fit:Fitment{engine_mount:if brz{EngineMount::SubaruFa24}else{EngineMount::ToyotaFa24},gearcase:if brz{Gearcase::Brz6Mt}else if manual{Gearcase::Gr86Mt}else{Gearcase::Gr86At},wheel_bolts:5,bolt_circle_mm:100,rim_inches:if large{18}else{17},rim_width_mm:if large{190}else{178},brake_diameter_mm:if brz{325}else{294}}}
}
const fn impreza(id:ModelId,key:&'static str,name:&'static str,curb:f32,large:bool,rs:bool,price:u32)->Model{
    let e=if rs{FB25}else{FB20};
    Model{id,key,name,drive:DriveLayout::AllWheel,gearbox:GearboxFamily::Cvt,forward_gears:0,ratios:[0.;6],final_drive:3.7,
      curb_kg:curb,wheelbase_m:2.66954,cg_height_m:0.52,front_weight:0.58,tire_radius_m:if large{0.3186}else{0.31595},wheel_inertia:if large{1.23}else{1.06},grip:1.42,
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:0.,tank_l:62.8,fuel_position:0.20,
      gearbox_nm:if rs{420.}else{360.},differential_nm:7200.,halfshaft_nm:2400.,clutch_nm:if rs{340.}else{270.},base_price:price,
      fit:Fitment{engine_mount:if rs{EngineMount::SubaruFb25}else{EngineMount::SubaruFb20},gearcase:Gearcase::ImprezaTr580,wheel_bolts:5,bolt_circle_mm:114,rim_inches:if large{18}else{16},rim_width_mm:if large{178}else{165},brake_diameter_mm:if large{315}else{295}}}
}
const fn wrx(id:ModelId,key:&'static str,name:&'static str,curb:f32,large:bool,price:u32)->Model{
    Model{id,key,name,drive:DriveLayout::AllWheel,gearbox:GearboxFamily::Manual,forward_gears:6,ratios:[3.454,1.947,1.296,0.972,0.780,0.666],final_drive:4.111,
      curb_kg:curb,wheelbase_m:2.64922,cg_height_m:0.50,front_weight:0.58,tire_radius_m:if large{0.3266}else{0.32165},wheel_inertia:if large{1.28}else{1.14},grip:1.52,
      engine_drive:FA20T.drive(),redline:FA20T.reference_redline,boost_psi:FA20T.stock_boost_psi,tank_l:60.2,fuel_position:0.20,
      gearbox_nm:600.,differential_nm:8000.,halfshaft_nm:2800.,clutch_nm:450.,base_price:price,
      fit:Fitment{engine_mount:EngineMount::SubaruFa20T,gearcase:Gearcase::WrxTy75,wheel_bolts:5,bolt_circle_mm:114,rim_inches:if large{18}else{17},rim_width_mm:if large{216}else{203},brake_diameter_mm:315}}
}

const MUSTANG_SOURCE:&str="https://media.ford.com/content/dam/fordmedia/North%20America/US/2015_Specs/2015_Mustang_Specs.pdf";
const CHALLENGER_SOURCE:&str="https://s3.amazonaws.com/chryslermedia.iconicweb.com/mediasite/specs/2015_DG_Challenger_SP.pdf";
const CRUZE_SOURCE:&str="https://static.nhtsa.gov/odi/tsbs/2017/SB-10108622-9340.pdf";
const CAMARO_SOURCE:&str="https://static.nhtsa.gov/odi/tsbs/2016/MC-10135252-9999.pdf";
const MUSTANG_V6:EngineMap=EngineMap{peak_nm:280.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:300.,power_rpm:6500.,reference_redline:7000.,stock_boost_psi:0.};
const MUSTANG_ECO:EngineMap=EngineMap{peak_nm:320.*1.3558179,peak_rpm:2500.,peak_end_rpm:4500.,rated_hp:310.,power_rpm:5500.,reference_redline:6500.,stock_boost_psi:18.};
const MUSTANG_GT:EngineMap=EngineMap{peak_nm:400.*1.3558179,peak_rpm:4250.,peak_end_rpm:4250.,rated_hp:435.,power_rpm:6500.,reference_redline:7000.,stock_boost_psi:0.};
const HEMI57:EngineMap=EngineMap{peak_nm:410.*1.3558179,peak_rpm:4300.,peak_end_rpm:4300.,rated_hp:375.,power_rpm:5150.,reference_redline:5800.,stock_boost_psi:0.};
const HEMI64:EngineMap=EngineMap{peak_nm:475.*1.3558179,peak_rpm:4200.,peak_end_rpm:4200.,rated_hp:485.,power_rpm:6000.,reference_redline:6400.,stock_boost_psi:0.};
const CRUZE:EngineMap=EngineMap{peak_nm:177.*1.3558179,peak_rpm:2000.,peak_end_rpm:4000.,rated_hp:153.,power_rpm:5600.,reference_redline:6200.,stock_boost_psi:14.};
const CAMARO_T:EngineMap=EngineMap{peak_nm:295.*1.3558179,peak_rpm:3000.,peak_end_rpm:4500.,rated_hp:275.,power_rpm:5500.,reference_redline:6500.,stock_boost_psi:20.};
const CAMARO_V6:EngineMap=EngineMap{peak_nm:284.*1.3558179,peak_rpm:5300.,peak_end_rpm:5300.,rated_hp:335.,power_rpm:6800.,reference_redline:7200.,stock_boost_psi:0.};
const fn mustang(id:ModelId,key:&'static str,name:&'static str,curb:f32,variant:u8,price:u32)->Model{
    let e=if variant==0{MUSTANG_V6}else if variant==1{MUSTANG_ECO}else{MUSTANG_GT};
    let gt=variant==2;let turbo=variant==1;
    Model{id,key,name,drive:DriveLayout::Rear,gearbox:GearboxFamily::Manual,forward_gears:6,
      ratios:if gt{[3.657,2.430,1.686,1.315,1.,0.651]}else{[4.236,2.538,1.665,1.238,1.,0.704]},
      final_drive:if variant==0{3.15}else{3.31},curb_kg:curb,wheelbase_m:2.72034,cg_height_m:0.50,front_weight:if gt{0.54}else{0.53},
      tire_radius_m:if gt{0.3461}else{0.34515},wheel_inertia:if gt{1.40}else{1.34},grip:1.44,
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:e.stock_boost_psi,tank_l:if turbo{58.7}else{60.6},fuel_position:0.20,
      gearbox_nm:if gt{720.}else{610.},differential_nm:if gt{10500.}else{9000.},halfshaft_nm:if gt{4000.}else{3500.},clutch_nm:if gt{700.}else{540.},base_price:price,
      fit:Fitment{engine_mount:if gt{EngineMount::FordCoyote50}else if turbo{EngineMount::FordEcoboost23Long}else{EngineMount::FordCyclone37},
          gearcase:if gt{Gearcase::MustangMt82Gt}else if turbo{Gearcase::MustangMt82Eco}else{Gearcase::MustangMt82V6},wheel_bolts:5,bolt_circle_mm:114,rim_inches:if gt{18}else{17},rim_width_mm:if gt{203}else{190},brake_diameter_mm:if gt{352}else{320}}}
}
const fn challenger(id:ModelId,key:&'static str,name:&'static str,curb:f32,scat:bool,price:u32)->Model{
    let e=if scat{HEMI64}else{HEMI57};
    Model{id,key,name,drive:DriveLayout::Rear,gearbox:GearboxFamily::Manual,forward_gears:6,ratios:[2.97,2.10,1.46,1.,0.74,0.50],final_drive:3.90,
      curb_kg:curb,wheelbase_m:2.9504,cg_height_m:0.54,front_weight:0.543,tire_radius_m:0.36425,wheel_inertia:if scat{1.62}else{1.56},grip:if scat{1.53}else{1.46},
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:0.,tank_l:70.,fuel_position:0.20,
      gearbox_nm:if scat{900.}else{780.},differential_nm:if scat{11500.}else{10200.},halfshaft_nm:if scat{4400.}else{4000.},clutch_nm:if scat{830.}else{720.},base_price:price,
      fit:Fitment{engine_mount:if scat{EngineMount::Hemi64}else{EngineMount::Hemi57},gearcase:if scat{Gearcase::ChallengerTr6060Scat}else{Gearcase::ChallengerTr6060Rt},wheel_bolts:5,bolt_circle_mm:115,rim_inches:20,rim_width_mm:if scat{229}else{203},brake_diameter_mm:if scat{360}else{345}}}
}
const fn cruze(id:ModelId,key:&'static str,name:&'static str,curb:f32,manual:bool,price:u32)->Model{
    Model{id,key,name,drive:DriveLayout::Front,gearbox:if manual{GearboxFamily::Manual}else{GearboxFamily::ConverterAutomatic},forward_gears:6,
      ratios:if manual{[4.273,2.158,1.302,0.959,0.744,0.614]}else{[4.449,2.908,1.893,1.446,1.,0.742]},final_drive:if manual{3.833}else{3.140},
      curb_kg:curb,wheelbase_m:2.70,cg_height_m:0.53,front_weight:0.61,tire_radius_m:0.31725,wheel_inertia:1.02,grip:1.40,engine_drive:CRUZE.drive(),redline:CRUZE.reference_redline,boost_psi:CRUZE.stock_boost_psi,
      tank_l:46.,fuel_position:0.20,gearbox_nm:if manual{320.}else{250.},differential_nm:6200.,halfshaft_nm:2200.,clutch_nm:if manual{300.}else{250.},base_price:price,
      fit:Fitment{engine_mount:EngineMount::ChevyLe2,gearcase:if manual{Gearcase::CruzeM32}else{Gearcase::Cruze6T35},wheel_bolts:5,bolt_circle_mm:105,rim_inches:15,rim_width_mm:165,brake_diameter_mm:276}}
}
const fn camaro(id:ModelId,key:&'static str,name:&'static str,curb:f32,turbo:bool,price:u32)->Model{
    let e=if turbo{CAMARO_T}else{CAMARO_V6};
    Model{id,key,name,drive:DriveLayout::Rear,gearbox:GearboxFamily::Manual,forward_gears:6,ratios:[4.40,2.59,1.80,1.34,1.,0.75],final_drive:3.27,
      curb_kg:curb,wheelbase_m:2.81178,cg_height_m:0.49,front_weight:0.53,tire_radius_m:0.3511,wheel_inertia:1.38,grip:1.46,
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:e.stock_boost_psi,tank_l:72.,fuel_position:0.20,gearbox_nm:570.,differential_nm:9200.,halfshaft_nm:3500.,clutch_nm:520.,base_price:price,
      fit:Fitment{engine_mount:if turbo{EngineMount::ChevyLtg}else{EngineMount::ChevyLgx},gearcase:if turbo{Gearcase::CamaroTr3160Ltg}else{Gearcase::CamaroTr3160Lgx},wheel_bolts:5,bolt_circle_mm:120,rim_inches:18,rim_width_mm:216,brake_diameter_mm:320}}
}

const BMW_SOURCE:&str="https://www.press.bmwgroup.com/canada/article/attachment/T0081855EN/123793";
const CAMRY_SOURCE:&str="https://downloads.regulations.gov/NHTSA-2018-0067-12568/attachment_12.pdf";
const ALTIMA_SOURCE:&str="https://usa.nissannews.com/en-US/releases/2016-nissan-altima-specifications";
const LANCER_SOURCE:&str="https://static.nhtsa.gov/odi/tsbs/2016/MC-10091419-0335.pdf";
const LEGACY_SOURCE:&str="https://www.subaru.ca/Print/Specifications.aspx?CarIds=963,965,966,968,970,969,971,972,973,974&GroupID=5&WebSiteID=282&t=1500941015002";
const BMW25:EngineMap=EngineMap{peak_nm:180.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:200.,power_rpm:6000.,reference_redline:7000.,stock_boost_psi:0.};
const BMW30:EngineMap=EngineMap{peak_nm:200.*1.3558179,peak_rpm:2750.,peak_end_rpm:2750.,rated_hp:230.,power_rpm:6500.,reference_redline:7000.,stock_boost_psi:0.};
const CAMRY25:EngineMap=EngineMap{peak_nm:170.*1.3558179,peak_rpm:4100.,peak_end_rpm:4100.,rated_hp:178.,power_rpm:6000.,reference_redline:6500.,stock_boost_psi:0.};
const CAMRY35:EngineMap=EngineMap{peak_nm:248.*1.3558179,peak_rpm:4700.,peak_end_rpm:4700.,rated_hp:268.,power_rpm:6200.,reference_redline:6500.,stock_boost_psi:0.};
const ALTIMA25:EngineMap=EngineMap{peak_nm:180.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:182.,power_rpm:6000.,reference_redline:6200.,stock_boost_psi:0.};
const ALTIMA35:EngineMap=EngineMap{peak_nm:251.*1.3558179,peak_rpm:4400.,peak_end_rpm:4400.,rated_hp:270.,power_rpm:6400.,reference_redline:6600.,stock_boost_psi:0.};
const LANCER20:EngineMap=EngineMap{peak_nm:145.*1.3558179,peak_rpm:4200.,peak_end_rpm:4200.,rated_hp:148.,power_rpm:6000.,reference_redline:6500.,stock_boost_psi:0.};
const LEGACY25:EngineMap=EngineMap{peak_nm:174.*1.3558179,peak_rpm:4000.,peak_end_rpm:4000.,rated_hp:175.,power_rpm:5800.,reference_redline:6200.,stock_boost_psi:0.};
const fn bmw(id:ModelId,key:&'static str,name:&'static str,large:bool,price:u32)->Model{
    let e=if large{BMW30}else{BMW25};
    Model{id,key,name,drive:DriveLayout::Rear,gearbox:GearboxFamily::Manual,forward_gears:6,
      ratios:if large{[4.35,2.50,1.67,1.23,1.,0.85]}else{[4.32,2.46,1.66,1.23,1.,0.85]},final_drive:if large{3.38}else{3.23},
      curb_kg:if large{1525.}else{1500.},wheelbase_m:2.76,cg_height_m:0.51,front_weight:if large{0.505}else{0.510},tire_radius_m:if large{0.31715}else{0.31595},wheel_inertia:if large{1.15}else{1.08},grip:1.43,
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:0.,tank_l:61.,fuel_position:0.20,gearbox_nm:430.,differential_nm:7600.,halfshaft_nm:2600.,clutch_nm:if large{380.}else{340.},base_price:price,
      fit:Fitment{engine_mount:if large{EngineMount::BmwN52B30}else{EngineMount::BmwN52B25},gearcase:if large{Gearcase::Bmw328Gs6}else{Gearcase::Bmw323Gs6},wheel_bolts:5,bolt_circle_mm:120,rim_inches:if large{17}else{16},rim_width_mm:if large{203}else{178},brake_diameter_mm:312}}
}
const fn camry(id:ModelId,key:&'static str,name:&'static str,v6:bool,price:u32)->Model{
    let e=if v6{CAMRY35}else{CAMRY25};
    Model{id,key,name,drive:DriveLayout::Front,gearbox:GearboxFamily::ConverterAutomatic,forward_gears:6,ratios:[3.300,1.900,1.420,1.,0.713,0.608],final_drive:if v6{3.458}else{3.634},
      curb_kg:if v6{3460.*0.45359237}else{3245.*0.45359237},wheelbase_m:2.77622,cg_height_m:0.53,front_weight:if v6{0.62}else{0.60},tire_radius_m:if v6{0.33415}else{0.33645},wheel_inertia:if v6{1.22}else{1.10},grip:1.42,
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:0.,tank_l:64.35,fuel_position:0.20,gearbox_nm:if v6{510.}else{380.},differential_nm:if v6{7800.}else{6600.},halfshaft_nm:if v6{2900.}else{2300.},clutch_nm:if v6{460.}else{320.},base_price:price,
      fit:Fitment{engine_mount:if v6{EngineMount::Toyota2GrFe}else{EngineMount::Toyota2ArFe},gearcase:if v6{Gearcase::CamryU660E}else{Gearcase::CamryU760E},wheel_bolts:5,bolt_circle_mm:114,rim_inches:if v6{17}else{16},rim_width_mm:178,brake_diameter_mm:296}}
}
const fn altima(id:ModelId,key:&'static str,name:&'static str,v6:bool,price:u32)->Model{
    let e=if v6{ALTIMA35}else{ALTIMA25};
    Model{id,key,name,drive:DriveLayout::Front,gearbox:GearboxFamily::Cvt,forward_gears:0,ratios:[0.;6],final_drive:if v6{4.677}else{4.828},
      curb_kg:if v6{3463.*0.45359237}else{3212.*0.45359237},wheelbase_m:2.77622,cg_height_m:0.53,front_weight:if v6{0.62}else{0.60},
      tire_radius_m:if v6{0.33435}else{0.3322},wheel_inertia:if v6{1.23}else{1.12},grip:1.42,
      engine_drive:e.drive(),redline:e.reference_redline,boost_psi:0.,tank_l:68.14,fuel_position:0.20,gearbox_nm:if v6{500.}else{360.},differential_nm:if v6{7700.}else{6600.},halfshaft_nm:if v6{2800.}else{2200.},clutch_nm:if v6{430.}else{320.},base_price:price,
      fit:Fitment{engine_mount:if v6{EngineMount::NissanVq35De}else{EngineMount::NissanQr25De},gearcase:if v6{Gearcase::AltimaRe0F10E}else{Gearcase::AltimaRe0F10D},wheel_bolts:5,bolt_circle_mm:114,rim_inches:if v6{18}else{16},rim_width_mm:if v6{190}else{178},brake_diameter_mm:297}}
}
const fn lancer(id:ModelId,key:&'static str,name:&'static str,manual:bool,price:u32)->Model{
    Model{id,key,name,drive:DriveLayout::Front,gearbox:if manual{GearboxFamily::Manual}else{GearboxFamily::Cvt},forward_gears:if manual{5}else{0},
      ratios:if manual{[3.833,1.913,1.333,0.972,0.775,0.]}else{[0.;6]},final_drive:if manual{3.944}else{6.026},
      curb_kg:if manual{1310.}else{1340.},wheelbase_m:2.634,cg_height_m:0.53,front_weight:0.61,tire_radius_m:0.3262,wheel_inertia:1.09,grip:1.40,
      engine_drive:LANCER20.drive(),redline:LANCER20.reference_redline,boost_psi:0.,tank_l:59.,fuel_position:0.20,
      gearbox_nm:if manual{350.}else{330.},differential_nm:6200.,halfshaft_nm:2200.,clutch_nm:if manual{290.}else{270.},base_price:price,
      fit:Fitment{engine_mount:EngineMount::Mitsu4B11,gearcase:if manual{Gearcase::LancerF5Mbb}else{Gearcase::LancerCvt8},wheel_bolts:5,bolt_circle_mm:114,rim_inches:16,rim_width_mm:165,brake_diameter_mm:276}}
}

pub(super) const MODELS:[Model;64]=[
    mazda(ModelId::Mazda3Gx,"mazda3-2025-sedan-gx","Mazda3 GX 2025 · 6AT",1389.,false,false,false,false,175),
    mazda(ModelId::Mazda3GsAwd,"mazda3-2025-sedan-gs-awd","Mazda3 GS 2025 · AWD",1480.,true,false,false,false,215),
    mazda(ModelId::Mazda3GtTurbo,"mazda3-2025-sedan-gt-t","Mazda3 GT Turbo 2025",1548.,true,true,false,true,285),
    mazda(ModelId::Mazda3SportGx,"mazda3-2025-sport-gx","Mazda3 Sport GX 2025",1399.,false,false,false,false,180),
    mazda(ModelId::Mazda3SportGtManual,"mazda3-2025-sport-gt-mt","Mazda3 Sport GT · 6MT",1372.,false,false,true,true,205),
    mazda(ModelId::Mazda3SportGtTurbo,"mazda3-2025-sport-gt-t","Mazda3 Sport GT Turbo",1550.,true,true,false,true,300),
    // US manufacturer publishes a common 1256–1319 kg curb range for
    // 2.0L IVT. These particular trim masses are estimates inside that range.
    forte(ModelId::ForteLx,"forte-2024-lx","Forte LX 2024 · IVT",1256.,15,152,0.31725,1.03,140),
    forte(ModelId::ForteEx,"forte-2024-ex","Forte EX 2024 · IVT",1280.,16,165,0.31595,1.00,153),
    forte(ModelId::ForteGtLine,"forte-2024-gt-line","Forte GT-Line 2024 · IVT",1319.,17,178,0.31715,1.13,170),
    // Canadian GT Limited uses the seven-speed dry DCT. US manufacturer
    // gives the exact internal and dual final-drive ratios; mass here is an
    // estimate within the corresponding GT 1366–1397 kg curb range.
    Model{id:ModelId::ForteGtLimited,key:"forte-2024-gt-limited-dct7",name:"Forte GT Limited · 7DCT",
      drive:DriveLayout::Front,gearbox:GearboxFamily::DualClutch,forward_gears:7,
      ratios:[3.643,2.174,1.826,1.024,0.809,0.854],final_drive:4.643,curb_kg:1397.,
      wheelbase_m:2.700,cg_height_m:0.52,front_weight:0.61,tire_radius_m:0.3186,wheel_inertia:1.24,
      grip:1.45,engine_drive:FORTE_TURBO.drive(),redline:FORTE_TURBO.reference_redline,boost_psi:FORTE_TURBO.stock_boost_psi,
      tank_l:53.,fuel_position:0.20,gearbox_nm:450.,differential_nm:7300.,halfshaft_nm:2600.,clutch_nm:360.,base_price:255,
      fit:Fitment{engine_mount:EngineMount::KiaGamma16T,gearcase:Gearcase::Kia7Dct,wheel_bolts:5,bolt_circle_mm:114,rim_inches:18,rim_width_mm:190,brake_diameter_mm:305}},
    honda(ModelId::CivicLxB,"civic-2024-lx-b","Civic LX-B 2024 · CVT",1313.,false,false,false,1.12,160),
    honda(ModelId::CivicEx,"civic-2024-ex","Civic EX 2024 · CVT",1330.,false,false,false,1.06,175),
    honda(ModelId::CivicSport,"civic-2024-sport","Civic Sport 2024 · CVT",1345.,false,false,true,1.22,185),
    honda(ModelId::CivicTouring,"civic-2024-touring","Civic Touring 2024 · CVT",1371.,true,false,true,1.22,235),
    honda(ModelId::CivicSi,"civic-2024-si","Civic Si 2024 · 6MT",1360.,true,true,true,1.22,260),
    sentra(ModelId::SentraSv,"sentra-2024-sv","Sentra SV 2024 · CVT",3038.*0.45359237,false,155),
    sentra(ModelId::SentraSr,"sentra-2024-sr","Sentra SR 2024 · CVT",3084.*0.45359237,true,172),
    // Canadian SE Upgrade is equipped with rear discs and 17-inch wheels;
    // base SE/LE use drums, omitted until drum brake simulation exists.
    Model{id:ModelId::CorollaSeUpgrade,key:"corolla-2019-se-upgrade",name:"Corolla SE Upgrade 2019 · CVT",
      drive:DriveLayout::Front,gearbox:GearboxFamily::Cvt,forward_gears:0,ratios:[0.;6],final_drive:4.761,
      curb_kg:1315.,wheelbase_m:2.700,cg_height_m:0.53,front_weight:0.62,tire_radius_m:0.31265,wheel_inertia:1.10,grip:1.40,
      engine_drive:COROLLA.drive(),redline:COROLLA.reference_redline,boost_psi:0.,tank_l:50.,fuel_position:0.20,
      gearbox_nm:340.,differential_nm:6000.,halfshaft_nm:1900.,clutch_nm:230.,base_price:135,
      fit:Fitment{engine_mount:EngineMount::Toyota2ZrFe,gearcase:Gearcase::ToyotaCvtiS,wheel_bolts:5,bolt_circle_mm:100,rim_inches:17,rim_width_mm:178,brake_diameter_mm:275}},
    // Hyundai publishes 1275–1340 kg for 2.0 trims; individual trim masses are estimates.
    elantra(ModelId::ElantraEssential,"elantra-2024-essential","Elantra Essential · IVT",1275.,15,152,0.31725,1.02,false,145),
    elantra(ModelId::ElantraPreferred,"elantra-2024-preferred","Elantra Preferred · IVT",1300.,16,165,0.31595,1.05,false,160),
    elantra(ModelId::ElantraLuxury,"elantra-2024-luxury","Elantra Luxury · IVT",1340.,17,178,0.31715,1.15,false,180),
    elantra(ModelId::ElantraNLine,"elantra-2024-n-line","Elantra N Line Ultimate · 7DCT",1370.,18,190,0.3226,1.24,true,255),
    accord(ModelId::Accord18LxManual,"accord-2018-lx-mt","Accord LX 2018 · 6MT",1408.,true,false,false,175),
    accord(ModelId::Accord18SportManual,"accord-2018-sport-15-mt","Accord Sport 1.5T 2018 · 6MT",1447.,true,true,false,190),
    accord(ModelId::Accord18Sport20Manual,"accord-2018-sport-20-mt","Accord Sport 2.0T 2018 · 6MT",1501.,true,true,true,285),
    accord(ModelId::Accord24Ex,"accord-2024-ex","Accord EX 2024 · CVT",1493.,false,false,false,235),
    vw(ModelId::JettaComfortline19,"jetta-2019-comfortline-mt","Jetta Comfortline 2019 · 6MT",1310.,true,false,false,150),
    vw(ModelId::GolfComfortline19,"golf-2019-comfortline-mt","Golf Comfortline 2019 · 6MT",1303.,false,false,false,150),
    vw(ModelId::GolfGtiRabbit19,"golf-gti-2019-rabbit-mt","Golf GTI Rabbit 2019 · 6MT",1389.,false,true,false,270),
    vw(ModelId::GolfR19,"golf-r-2019-mt","Golf R 2019 · AWD 6MT",1497.,false,false,true,340),
    focus(ModelId::FocusSeSport16,"focus-2016-se-sport-mt","Focus SE Sport 2016 · 5MT",1337.,false,140),
    focus(ModelId::FocusTitanium16,"focus-2016-titanium-dct","Focus Titanium 2016 · 6DCT",3043.*0.45359237,true,158),
    m6(ModelId::Mazda6Sport18,"mazda6-2018-sport-mt","Mazda6 Sport 2018 · 6MT",3326.*0.45359237,true,false,175),
    m6(ModelId::Mazda6Touring18,"mazda6-2018-touring-at","Mazda6 Touring 2018 · 6AT",3427.*0.45359237,false,false,195),
    m6(ModelId::Mazda6GrandTouring18,"mazda6-2018-gt-turbo","Mazda6 Grand Touring 2018 · 6AT",3560.*0.45359237,false,true,265),
    mx5(ModelId::Mx5Sport19,"mx5-2019-sport-mt","MX-5 Sport 2019 · 6MT",2339.*0.45359237,true,false,190),
    mx5(ModelId::Mx5Club19,"mx5-2019-club-mt","MX-5 Club 2019 · 6MT",1068.,true,true,216),
    mx5(ModelId::Mx5RfGt19,"mx5-2019-rf-gt-at","MX-5 RF Grand Touring 2019 · 6AT",2493.*0.45359237,false,true,235),
    boxer_coupe(ModelId::BrzTs24,"brz-2024-ts-mt","BRZ tS 2024 · 6MT",2850.*0.45359237,true,true,true,280),
    boxer_coupe(ModelId::Gr86Base24,"gr86-2024-base-mt","GR86 2024 · 6MT",2811.*0.45359237,false,true,false,250),
    boxer_coupe(ModelId::Gr86Premium24,"gr86-2024-premium-at","GR86 Premium 2024 · 6AT",2868.*0.45359237,false,false,true,265),
    impreza(ModelId::ImprezaBase24,"impreza-2024-base-cvt","Impreza Base 2024 · AWD CVT",3171.*0.45359237,false,false,175),
    impreza(ModelId::ImprezaSport24,"impreza-2024-sport-cvt","Impreza Sport 2024 · AWD CVT",3249.*0.45359237,true,false,190),
    impreza(ModelId::ImprezaRs24,"impreza-2024-rs-cvt","Impreza RS 2024 · AWD CVT",3275.*0.45359237,true,true,220),
    wrx(ModelId::WrxBase21,"wrx-2021-base-mt","WRX 2021 · AWD 6MT",3294.*0.45359237,false,285),
    wrx(ModelId::WrxPremium21,"wrx-2021-premium-mt","WRX Premium 2021 · AWD 6MT",3340.*0.45359237,true,300),
    mustang(ModelId::MustangV615,"mustang-2015-v6-mt","Mustang V6 2015 · 6MT",3526.*0.45359237,0,310),
    mustang(ModelId::MustangEco15,"mustang-2015-ecoboost-mt","Mustang EcoBoost 2015 · 6MT",3532.*0.45359237,1,325),
    mustang(ModelId::MustangGt15,"mustang-2015-gt-mt","Mustang GT 2015 · 6MT",3705.*0.45359237,2,420),
    challenger(ModelId::ChallengerRt15,"challenger-2015-rt-mt","Challenger R/T 2015 · 6MT",1852.,false,400),
    challenger(ModelId::ChallengerScat15,"challenger-2015-scat-mt","Challenger Scat Pack 2015 · 6MT",1928.,true,450),
    cruze(ModelId::CruzeL16,"cruze-2016-l-mt","Cruze L 2016 · 6MT",1285.,true,145),
    cruze(ModelId::CruzeLs16,"cruze-2016-ls-at","Cruze LS 2016 · 6AT",1305.,false,160),
    camaro(ModelId::CamaroLtTurbo16,"camaro-2016-lt-turbo-mt","Camaro LT 2.0T 2016 · 6MT",1515.,true,305),
    camaro(ModelId::CamaroLtV616,"camaro-2016-lt-v6-mt","Camaro LT V6 2016 · 6MT",1565.,false,320),
    bmw(ModelId::Bmw323i11,"bmw-3-2011-323i-mt","BMW 323i 2011 · 6MT",false,200),
    bmw(ModelId::Bmw328i11,"bmw-3-2011-328i-mt","BMW 328i 2011 · 6MT",true,220),
    camry(ModelId::CamryLe17,"camry-2017-le-at","Camry LE 2017 · 6AT",false,175),
    camry(ModelId::CamryXleV617,"camry-2017-xle-v6-at","Camry XLE V6 2017 · 6AT",true,245),
    altima(ModelId::AltimaS16,"altima-2016-s-cvt","Altima 2.5 S 2016 · CVT",false,165),
    altima(ModelId::AltimaSlV616,"altima-2016-sl-v6-cvt","Altima 3.5 SL 2016 · CVT",true,235),
    lancer(ModelId::LancerEsMt17,"lancer-2017-es-mt","Lancer ES 2017 · 5MT",true,145),
    lancer(ModelId::LancerEsCvt17,"lancer-2017-es-cvt","Lancer ES 2017 · CVT",false,155),
    Model{id:ModelId::Legacy25Mt17,key:"legacy-2017-25-mt",name:"Legacy 2.5i 2017 · AWD 6MT",drive:DriveLayout::AllWheel,gearbox:GearboxFamily::Manual,forward_gears:6,
        ratios:[3.545,1.888,1.296,1.029,0.825,0.738],final_drive:4.111,curb_kg:1538.,wheelbase_m:2.751,cg_height_m:0.53,front_weight:0.57,
        tire_radius_m:0.33965,wheel_inertia:1.18,grip:1.43,engine_drive:LEGACY25.drive(),redline:LEGACY25.reference_redline,boost_psi:0.,
        tank_l:70.,fuel_position:0.20,gearbox_nm:420.,differential_nm:7200.,halfshaft_nm:2400.,clutch_nm:340.,base_price:188,
        fit:Fitment{engine_mount:EngineMount::SubaruLegacyFb25,gearcase:Gearcase::Legacy6Mt,wheel_bolts:5,bolt_circle_mm:114,rim_inches:17,rim_width_mm:178,brake_diameter_mm:295}},
];
const fn identity_m(body:&'static str,trim:&'static str,engine:EngineMap,source:&'static str)->TrimIdentity{
    TrimIdentity{family:"Mazda3 BP",year:2025,body,trim,displacement_cc:2488,engine,rear_brake_mm:265,source}
}
const fn identity_k(trim:&'static str)->TrimIdentity{
    TrimIdentity{family:"Kia Forte BD",year:2024,body:"Sedan",trim,displacement_cc:1999,engine:FORTE_NA,rear_brake_mm:262,source:FORTE_SOURCE}
}
const IDENTITIES:[TrimIdentity;64]=[
    identity_m("Sedan","GX",MAZDA_NA,MAZDA_SOURCE),identity_m("Sedan","GS AWD",MAZDA_NA,MAZDA_SOURCE),
    identity_m("Sedan","GT Turbo AWD",MAZDA_TURBO,MAZDA_SOURCE),
    identity_m("Hatchback","GX",MAZDA_NA,SPORT_SOURCE),identity_m("Hatchback","GT 6MT",MAZDA_NA,SPORT_SOURCE),
    identity_m("Hatchback","GT Turbo AWD",MAZDA_TURBO,SPORT_SOURCE),
    identity_k("LX"),identity_k("EX"),identity_k("GT-Line"),
    TrimIdentity{family:"Kia Forte BD",year:2024,body:"Sedan",trim:"GT Limited",displacement_cc:1591,engine:FORTE_TURBO,rear_brake_mm:262,source:FORTE_SOURCE},
    identity_h("LX-B",CIVIC_NA,1996,false),identity_h("EX",CIVIC_NA,1996,false),
    identity_h("Sport",CIVIC_NA,1996,false),identity_h("Touring",CIVIC_TURBO,1498,false),identity_h("Si",CIVIC_SI,1498,true),
    identity_n("SV"),identity_n("SR"),
    TrimIdentity{family:"Toyota Corolla E170",year:2019,body:"Sedan",trim:"SE Upgrade CVT",displacement_cc:1798,engine:COROLLA,rear_brake_mm:259,source:COROLLA_SOURCE},
    identity_e("Essential",false),identity_e("Preferred",false),identity_e("Luxury",false),identity_e("N Line Ultimate",true),
    identity_a("LX 6MT",true,false),identity_a("Sport 1.5T 6MT",true,false),identity_a("Sport 2.0T 6MT",true,true),identity_a("EX CVT",false,false),
    TrimIdentity{family:"Volkswagen Jetta A7",year:2019,body:"Sedan",trim:"Comfortline 6MT",displacement_cc:1395,engine:VW14,rear_brake_mm:272,source:JETTA19_SOURCE},
    TrimIdentity{family:"Volkswagen Golf Mk7",year:2019,body:"Hatchback",trim:"Comfortline 6MT",displacement_cc:1395,engine:VW14,rear_brake_mm:272,source:GOLF19_SOURCE},
    TrimIdentity{family:"Volkswagen Golf Mk7",year:2019,body:"Hatchback",trim:"GTI Rabbit 6MT",displacement_cc:1984,engine:VW_GTI,rear_brake_mm:310,source:GTI19_SOURCE},
    TrimIdentity{family:"Volkswagen Golf Mk7",year:2019,body:"Hatchback",trim:"R 6MT AWD",displacement_cc:1984,engine:VW_R,rear_brake_mm:310,source:R19_SOURCE},
    TrimIdentity{family:"Ford Focus Mk3",year:2016,body:"Hatchback",trim:"SE Sport package 5MT",displacement_cc:1999,engine:FOCUS20,rear_brake_mm:272,source:FOCUS16_SOURCE},
    TrimIdentity{family:"Ford Focus Mk3",year:2016,body:"Hatchback",trim:"Titanium 6DCT",displacement_cc:1999,engine:FOCUS20,rear_brake_mm:272,source:FOCUS16_SOURCE},
    TrimIdentity{family:"Mazda6 GJ",year:2018,body:"Sedan",trim:"Sport 6MT",displacement_cc:2488,engine:M6_NA,rear_brake_mm:277,source:MAZDA6_SOURCE},
    TrimIdentity{family:"Mazda6 GJ",year:2018,body:"Sedan",trim:"Touring 6AT",displacement_cc:2488,engine:M6_NA,rear_brake_mm:277,source:MAZDA6_SOURCE},
    TrimIdentity{family:"Mazda6 GJ",year:2018,body:"Sedan",trim:"Grand Touring 2.5T 6AT",displacement_cc:2488,engine:M6_T,rear_brake_mm:277,source:MAZDA6_SOURCE},
    TrimIdentity{family:"Mazda MX-5 ND",year:2019,body:"Roadster",trim:"Sport 6MT",displacement_cc:1998,engine:MX5,rear_brake_mm:279,source:MX5_SOURCE},
    TrimIdentity{family:"Mazda MX-5 ND",year:2019,body:"Roadster",trim:"Club 6MT",displacement_cc:1998,engine:MX5,rear_brake_mm:279,source:MX5_SOURCE},
    TrimIdentity{family:"Mazda MX-5 ND",year:2019,body:"RF",trim:"Grand Touring 6AT",displacement_cc:1998,engine:MX5,rear_brake_mm:279,source:MX5_SOURCE},
    TrimIdentity{family:"Subaru BRZ ZD8",year:2024,body:"Coupe",trim:"tS 6MT",displacement_cc:2387,engine:FA24,rear_brake_mm:315,source:BRZ_SOURCE},
    TrimIdentity{family:"Toyota GR86 ZN8",year:2024,body:"Coupe",trim:"Base 6MT",displacement_cc:2387,engine:FA24,rear_brake_mm:290,source:GR86_SOURCE},
    TrimIdentity{family:"Toyota GR86 ZN8",year:2024,body:"Coupe",trim:"Premium 6AT",displacement_cc:2387,engine:FA24,rear_brake_mm:290,source:GR86_SOURCE},
    TrimIdentity{family:"Subaru Impreza GU",year:2024,body:"Hatchback",trim:"Base CVT AWD",displacement_cc:1995,engine:FB20,rear_brake_mm:284,source:IMPREZA_SOURCE},
    TrimIdentity{family:"Subaru Impreza GU",year:2024,body:"Hatchback",trim:"Sport CVT AWD",displacement_cc:1995,engine:FB20,rear_brake_mm:284,source:IMPREZA_SOURCE},
    TrimIdentity{family:"Subaru Impreza GU",year:2024,body:"Hatchback",trim:"RS CVT AWD",displacement_cc:2498,engine:FB25,rear_brake_mm:284,source:IMPREZA_SOURCE},
    TrimIdentity{family:"Subaru WRX VA",year:2021,body:"Sedan",trim:"Base 6MT AWD",displacement_cc:1998,engine:FA20T,rear_brake_mm:287,source:WRX_SOURCE},
    TrimIdentity{family:"Subaru WRX VA",year:2021,body:"Sedan",trim:"Premium 6MT AWD",displacement_cc:1998,engine:FA20T,rear_brake_mm:287,source:WRX_SOURCE},
    TrimIdentity{family:"Ford Mustang S550",year:2015,body:"Fastback",trim:"V6 6MT",displacement_cc:3727,engine:MUSTANG_V6,rear_brake_mm:320,source:MUSTANG_SOURCE},
    TrimIdentity{family:"Ford Mustang S550",year:2015,body:"Fastback",trim:"EcoBoost 6MT",displacement_cc:2300,engine:MUSTANG_ECO,rear_brake_mm:320,source:MUSTANG_SOURCE},
    TrimIdentity{family:"Ford Mustang S550",year:2015,body:"Fastback",trim:"GT 6MT",displacement_cc:4951,engine:MUSTANG_GT,rear_brake_mm:330,source:MUSTANG_SOURCE},
    TrimIdentity{family:"Dodge Challenger LA",year:2015,body:"Coupe",trim:"R/T 6MT",displacement_cc:5654,engine:HEMI57,rear_brake_mm:320,source:CHALLENGER_SOURCE},
    TrimIdentity{family:"Dodge Challenger LA",year:2015,body:"Coupe",trim:"R/T Scat Pack 6MT",displacement_cc:6417,engine:HEMI64,rear_brake_mm:350,source:CHALLENGER_SOURCE},
    TrimIdentity{family:"Chevrolet Cruze D2XX",year:2016,body:"Sedan",trim:"L 6MT",displacement_cc:1399,engine:CRUZE,rear_brake_mm:264,source:CRUZE_SOURCE},
    TrimIdentity{family:"Chevrolet Cruze D2XX",year:2016,body:"Sedan",trim:"LS 6AT",displacement_cc:1399,engine:CRUZE,rear_brake_mm:264,source:CRUZE_SOURCE},
    TrimIdentity{family:"Chevrolet Camaro Alpha",year:2016,body:"Coupe",trim:"1LT 2.0T 6MT",displacement_cc:1998,engine:CAMARO_T,rear_brake_mm:315,source:CAMARO_SOURCE},
    TrimIdentity{family:"Chevrolet Camaro Alpha",year:2016,body:"Coupe",trim:"1LT V6 6MT",displacement_cc:3649,engine:CAMARO_V6,rear_brake_mm:315,source:CAMARO_SOURCE},
    TrimIdentity{family:"BMW 3 Series E90",year:2011,body:"Sedan",trim:"323i 6MT",displacement_cc:2497,engine:BMW25,rear_brake_mm:300,source:BMW_SOURCE},
    TrimIdentity{family:"BMW 3 Series E90",year:2011,body:"Sedan",trim:"328i 6MT",displacement_cc:2996,engine:BMW30,rear_brake_mm:300,source:BMW_SOURCE},
    TrimIdentity{family:"Toyota Camry XV50",year:2017,body:"Sedan",trim:"LE 6AT",displacement_cc:2494,engine:CAMRY25,rear_brake_mm:279,source:CAMRY_SOURCE},
    TrimIdentity{family:"Toyota Camry XV50",year:2017,body:"Sedan",trim:"XLE V6 6AT",displacement_cc:3456,engine:CAMRY35,rear_brake_mm:279,source:CAMRY_SOURCE},
    TrimIdentity{family:"Nissan Altima L33",year:2016,body:"Sedan",trim:"2.5 S CVT",displacement_cc:2488,engine:ALTIMA25,rear_brake_mm:292,source:ALTIMA_SOURCE},
    TrimIdentity{family:"Nissan Altima L33",year:2016,body:"Sedan",trim:"3.5 SL CVT",displacement_cc:3498,engine:ALTIMA35,rear_brake_mm:292,source:ALTIMA_SOURCE},
    TrimIdentity{family:"Mitsubishi Lancer CY",year:2017,body:"Sedan",trim:"ES 5MT",displacement_cc:1998,engine:LANCER20,rear_brake_mm:262,source:LANCER_SOURCE},
    TrimIdentity{family:"Mitsubishi Lancer CY",year:2017,body:"Sedan",trim:"ES CVT",displacement_cc:1998,engine:LANCER20,rear_brake_mm:262,source:LANCER_SOURCE},
    TrimIdentity{family:"Subaru Legacy BN",year:2017,body:"Sedan",trim:"2.5i AWD 6MT",displacement_cc:2498,engine:LEGACY25,rear_brake_mm:300,source:LEGACY_SOURCE},
];
pub(super) fn identity(id:ModelId)->Option<&'static TrimIdentity>{IDENTITIES.get((id as usize).checked_sub(8)?)}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{platform_workshop::SpecialistWorkshop,vehicle_platform::PlatformDrive};
    #[test] fn wave5_real_gears_boxer_layout_and_awd_center(){
        use crate::{audio::EngineLayout,race::{Race,Action,Phase}};
        for id in &ModelId::ALL[42..53]{
            let m=id.model();let c=m.factory_spec();
            assert_eq!(c.clutch.inertia,id.engine_inertia());
            assert_eq!(PlatformDrive::new(*id).unwrap().race_spec().clutch.inertia,c.clutch.inertia);
            let acoustics=id.engine_acoustics().unwrap();
            if matches!(id,ModelId::Mx5Sport19|ModelId::Mx5Club19|ModelId::Mx5RfGt19){assert_eq!(acoustics.layout,EngineLayout::InlineFour);}
            else{assert_eq!(acoustics.layout,EngineLayout::BoxerFour);assert_eq!(acoustics.order,&[0,2,1,3]);assert_eq!(&acoustics.banks[..4],&[0,1,0,1]);}
            if m.gearbox!=GearboxFamily::Cvt{
                let physical=c.gears.finite();let c=crate::race::CarSpec{gears:physical,..c};
                for n in 1..=6{let expected=m.ratios[n-1]*m.final_drive;
                    assert!((crate::race::axle_reduction(c,n)/expected-1.).abs()<0.0001,"{id:?} gear {n}");}
            }else{
                let stock=c.gears.finite().transmission.variator;
                assert_eq!((stock.min_pulley,stock.max_pulley),(0.503,4.066));
                let mut d=PlatformDrive::new(*id).unwrap();assert!(d.fit_new_specialist(167));
                assert!(d.gears().transmission.variator.max_pulley>=stock.max_pulley);
                assert!(d.fit_new_specialist(166));assert_eq!(d.gears().transmission.variator,stock);
            }
            if m.drive==DriveLayout::AllWheel{
                let max=if m.gearbox==GearboxFamily::Cvt{4.066}else{m.ratios[0]};
                assert!(c.gears.center.input_nm>=m.clutch_nm*max);
                assert!(c.gears.center.input_nm>1000.);
                let mechanical=id.mechanical_center();
                assert_eq!(c.gears.center.mode,if mechanical{crate::driveline::CenterMode::MechanicalLsd}else{crate::driveline::CenterMode::ElectronicAuto});
                if mechanical{assert_eq!(c.gears.center.front_share,0.5);}
                let mut r=Race::new(77,c,30.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
                let mut green=0;let mut completed=false;
                for _ in 0..12000{
                    let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},
                        Phase::Racing if m.gearbox==GearboxFamily::Manual&&f.gear<6&&f.rpm>c.redline*0.858=>Action::Shift,_=>Action::None};
                    let f=r.step_controlled(cmd,1.);
                    if let Some(result)=f.result{assert_eq!(result.foul,0,"{id:?}");assert!(result.et>0.);completed=true;break}
                }
                let stress=r.gear_state();assert!(completed&&stress.multi_axle&&stress.center_peak_nm>100.&&stress.rear_peak_nm>100.,"{id:?} {stress:?}");
                assert_eq!(stress.center_overload_s,0.,"{id:?} {stress:?}");
            }
        }
        assert_eq!(ModelId::Mx5Sport19.model().factory_spec().gears.bias,1.);
        assert_eq!(ModelId::Mx5Club19.model().factory_spec().gears.bias,2.5);
        assert_eq!(ModelId::BrzTs24.model().factory_spec().gears.bias,2.5);
        assert_ne!(ModelId::ImprezaBase24.model().fit.engine_mount,ModelId::ImprezaRs24.model().fit.engine_mount);
    }
    #[test] fn wave6_exact_acoustics_and_high_torque_driveline(){
        use crate::{audio::EngineLayout,race::{Race,Action,Phase},driveline::PropShaftPart};
        let mut times=Vec::new();
        for id in &ModelId::ALL[53..62]{
            let m=id.model();let mut d=PlatformDrive::new(*id).unwrap();let c=d.race_spec();
            let set=c.gears.exact_gearset.expect("real six ratios");
            assert!(set.valid_for_count(6));assert_eq!(c.gears.finite().exact_gearset,Some(set));
            for g in 1..=6{assert_eq!(crate::race::axle_reduction(c,g),m.ratios[g-1]*m.final_drive);}
            let p=id.engine_acoustics().unwrap();assert!(p.valid());
            match id {
                ModelId::MustangV615=>{assert_eq!(p.layout,EngineLayout::EvenFireV6);assert_eq!(p.order,&[0,3,1,4,2,5]);}
                ModelId::CamaroLtV616=>{assert_eq!(p.layout,EngineLayout::EvenFireV6);assert_eq!(p.order,&[0,1,2,3,4,5]);}
                ModelId::MustangGt15=>{assert_eq!(p.layout,EngineLayout::CrossPlaneV8);assert_eq!(p.order,&[0,4,3,7,5,2,6,1]);}
                ModelId::ChallengerRt15|ModelId::ChallengerScat15=>{assert_eq!(p.layout,EngineLayout::CrossPlaneV8);assert_eq!(p.order,&[0,7,3,2,5,4,6,1]);}
                _=>assert_eq!(p.layout,EngineLayout::InlineFour)
            }
            assert_eq!(c.clutch.inertia,id.engine_inertia());
            if m.drive==DriveLayout::Rear{
                let stock=c.gears.prop;
                assert!(stock.rating_nm>=m.clutch_nm*m.ratios[0]);
                assert!(d.fit_new_specialist(PropShaftPart::Street as u16));assert!(d.gears().prop.rating_nm>stock.rating_nm);
                assert!(d.fit_new_specialist(PropShaftPart::Stock as u16));assert_eq!(d.gears().prop,stock);
            }
            let mut r=Race::new(77,c,45.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
            let mut green=0;let mut result=None;
            for _ in 0..12000{
                let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},
                    Phase::Racing if f.gear<6&&f.rpm>c.redline*0.90=>Action::Shift,_=>Action::None};
                let f=r.step_controlled(cmd,1.);if f.result.is_some(){result=f.result;break}
            }
            let pass=result.expect("completed actual pass");assert_eq!(pass.foul,0,"{id:?} {pass:?}");assert!(pass.et>0.);times.push((*id,pass.et,r.fuel_used_l()));
            let stress=r.gear_state();
            if m.drive==DriveLayout::Rear{assert!(stress.prop_active&&stress.prop_peak_nm>100.,"{id:?}");assert_eq!(stress.prop_overload_s,0.,"{id:?} {stress:?}");}
        }
        let et=|id|times.iter().find(|x|x.0==id).unwrap().1;
        let fuel=|id|times.iter().find(|x|x.0==id).unwrap().2;
        assert!(et(ModelId::MustangGt15)<et(ModelId::MustangV615),"{times:?}");
        assert!(et(ModelId::ChallengerScat15)<et(ModelId::ChallengerRt15),"{times:?}");
        assert!(fuel(ModelId::MustangGt15)>fuel(ModelId::CruzeL16),"{times:?}");
        eprintln!("wave 6 stock physical quarter-mile et/fuel: {times:?}");
    }
    #[test] fn wave7_roster_coverage_and_physical_gearing(){
        use crate::{audio::EngineLayout,race::{Race,Action,Phase}};
        let mut classes=[0;5];let mut families=std::collections::HashSet::new();
        for id in ModelId::ALL.into_iter().skip(7){classes[id.factory_class() as usize]+=1;families.insert(if id.market_family().starts_with("Honda Accord"){"Honda Accord"}else{id.market_family()});}
        assert_eq!(classes,[0,0,41,19,4]);assert_eq!(families.len(),25);
        for id in &ModelId::ALL[62..]{
            let m=id.model();let factory=m.factory_spec();let gears=factory.gears.finite();
            let p=id.engine_acoustics().unwrap();assert!(p.valid());
            match id{
                ModelId::Bmw323i11|ModelId::Bmw328i11=>{assert_eq!(p.layout,EngineLayout::InlineSix);assert_eq!(p.order,&[0,4,2,5,1,3]);assert_eq!(p.banks,[0;8]);assert_eq!(gears.bias,1.);}
                ModelId::CamryXleV617|ModelId::AltimaSlV616=>assert_eq!(p.layout,EngineLayout::EvenFireV6),
                ModelId::Legacy25Mt17=>{assert_eq!(p.layout,EngineLayout::BoxerFour);assert_eq!(gears.center.mode,crate::driveline::CenterMode::MechanicalLsd);assert_eq!(gears.center.front_share,0.5);}
                _=>assert_eq!(p.layout,EngineLayout::InlineFour),
            }
            if m.gearbox==GearboxFamily::Cvt{
                let stock=gears.transmission.variator;let (lo,hi)=cvt_range(*id).unwrap();
                assert_eq!((stock.min_pulley,stock.max_pulley,stock.final_drive),(lo,hi,m.final_drive));
                let mut d=PlatformDrive::new(*id).unwrap();assert!(d.fit_new_specialist(167));
                assert!(d.fit_new_specialist(166));assert_eq!(d.gears().transmission.variator,stock);
            }else{
                let c=crate::race::CarSpec{gears,..factory};
                for g in 1..=m.forward_gears as usize{assert!((crate::race::axle_reduction(c,g)/(m.ratios[g-1]*m.final_drive)-1.).abs()<1e-4);}
            }
            let mut r=Race::new(77,factory,45.,1.);r.configure_launch(true,0);r.configure_strict_launch_motion(true);r.configure_traction_feedback();
            let mut green=0;let mut completed=false;
            for _ in 0..12000{
                let f=r.frame();let cmd=match f.phase{Phase::Ready=>Action::Stage,Phase::Staged if f.green&&f.gear==0=>{green+=1;if green>=14{Action::Launch}else{Action::None}},
                    Phase::Racing if m.gearbox!=GearboxFamily::Cvt&&f.gear<(m.forward_gears as u32)&&f.rpm>factory.redline*0.9=>Action::Shift,_=>Action::None};
                let f=r.step_controlled(cmd,1.);if let Some(result)=f.result{assert_eq!(result.foul,0,"{id:?}");assert!(result.et>0.);completed=true;break}
            }
            assert!(completed,"{id:?}");
            if id==&ModelId::Legacy25Mt17{let stress=r.gear_state();assert!(stress.center_peak_nm>100.&&stress.rear_peak_nm>100.);assert_eq!(stress.center_overload_s,0.);}
        }
        assert_ne!(ModelId::CamryXleV617.engine_acoustics().unwrap().primary_m,ModelId::AltimaSlV616.engine_acoustics().unwrap().primary_m);
    }
    #[test] fn factory_converter_shift_assist_respects_road_speed_during_slip(){
        use crate::race::{Race,Action,Phase};
        let c=PlatformDrive::new(ModelId::CruzeLs16).unwrap().healthy_spec();
        let mut r=Race::new(123,c,30.,1.);r.configure_traction_feedback();r.configure_shift_assist(true);
        r.configure_launch(true,0);r.configure_strict_launch_motion(true);
        let mut green=None;let mut previous_gear=0;let mut first_shift_speed=None;
        for _ in 0..(96*crate::race::TICK_HZ){
            let f=r.frame();if f.event==2{green=Some(f.tick)}
            let action=if f.phase==Phase::Ready{Action::Stage}else if f.phase==Phase::Staged&&f.gear==0&&green.is_some_and(|g|f.tick-g>=14){Action::Launch}else{Action::None};
            let frame=r.step_controlled(action,1.);
            if frame.gear==2&&previous_gear==1{first_shift_speed=Some(frame.speed*3.6);}
            previous_gear=frame.gear;
            if let Some(end)=frame.result{
                assert_eq!(end.foul,0);assert!(first_shift_speed.unwrap()>35.,"premature shift: {first_shift_speed:?}");
                assert!(end.et-end.reaction<18.5,"unreasonable stock converter performance {end:?}");
                return
            }
        }
        panic!("stock automatic did not finish");
    }
    #[test] fn factory_turbo_has_charge_cooling_before_any_aftermarket_parts(){
        use crate::{race::{Race,Action,Phase},powertrain_thermal::Hardware};
        for (na,turbo) in [(ModelId::CivicLxB,ModelId::CivicTouring),(ModelId::Mazda3GsAwd,ModelId::Mazda3GtTurbo)] {
            let pass=|m:ModelId| {
                let c=PlatformDrive::new(m).unwrap().healthy_spec();
                let mut r=Race::new(123,c,30.,1.);r.configure_traction_feedback();r.configure_shift_assist(true);
                r.configure_launch(true,0);r.configure_strict_launch_motion(true);
                let mut green=None;
                for _ in 0..(96*crate::race::TICK_HZ) {
                    let f=r.frame();if f.event==2{green=Some(f.tick);}
                    let a=if f.phase==Phase::Ready{Action::Stage}else if f.phase==Phase::Staged&&f.gear==0&&green.is_some_and(|g|f.tick-g>=14){Action::Launch}else{Action::None};
                    if let Some(end)=r.step_controlled(a,1.).result{
                        assert_eq!(end.foul,0);return (end.et-end.reaction,r.peak_temperatures().intake);
                    }
                }
                panic!("no completed pass");
            };
            assert_eq!(na.model().factory_spec().cooling.charge,Hardware::STOCK.charge);
            assert!(turbo.model().factory_spec().cooling.charge>2.);
            let mut d=PlatformDrive::new(turbo).unwrap();
            assert_eq!(d.induction_service_surcharge(),0);
            assert!(d.fit_upgrade(crate::platform_upgrade::Upgrade{target:19,grade:2},1.));
            // An upgraded high-pressure turbo is no longer a factory tune.
            assert_eq!(d.induction_service_surcharge(),2);

            let (na_et,_)=pass(na);let (turbo_et,charge)=pass(turbo);
            assert!(charge<75.,"{turbo:?} charge reached {charge}");
            assert!(turbo_et<na_et,"{turbo:?} {turbo_et} vs {na:?} {na_et}");
        }
    }
    #[test] fn source_anchors_are_used_by_actual_powertrain(){
        for &id in &ModelId::ALL[7..]{
            let spec=id.model().factory_spec();
            let map=spec.engine_map.unwrap();
            assert_eq!(map,id.identity().unwrap().engine);
            let (torque,ratio)=crate::race::dyno_third_uncapped(spec,map.peak_rpm,1.);
            let crank_torque=torque/ratio;
            let (torque,ratio)=crate::race::dyno_third_uncapped(spec,map.power_rpm,1.);
            let hp=torque/ratio*map.power_rpm*std::f32::consts::TAU/60./745.7;
            assert!((crank_torque-map.peak_nm).abs()<0.02*map.peak_nm,"{id:?} peak {crank_torque}");
            assert!((hp-map.rated_hp).abs()<0.02*map.rated_hp,"{id:?} rated power {hp}");
        }
        let n=ModelId::Mazda3GsAwd.model().factory_spec();
        let t=ModelId::Mazda3GtTurbo.model().factory_spec();
        let crank=|c,rpm|{let (t,g)=crate::race::dyno_third_uncapped(c,rpm,1.);t/g};
        assert!(crank(t,2000.)>1.6*crank(n,2000.));
    }
    #[test] fn every_source_backed_stock_curve_stays_inside_oem_peak_anchors(){
        for &id in &ModelId::ALL[7..]{
            let spec=id.model().factory_spec();let map=spec.engine_map.unwrap();
            for rpm in (700..=spec.redline as u32).step_by(25){
                let (axle,ratio)=crate::race::dyno_third_uncapped(spec,rpm as f32,1.);
                let crank=axle/ratio;let hp=crank*rpm as f32*std::f32::consts::TAU/60./745.7;
                assert!(crank<=map.peak_nm*1.02,"{id:?}: {rpm}: {crank} exceeds rated {}",map.peak_nm);
                assert!(hp<=map.rated_hp*1.02,"{id:?}: {rpm}: {hp} exceeds rated {}",map.rated_hp);
            }
        }
        let a=ModelId::Bmw323i11.model();let b=ModelId::Bmw328i11.model();
        assert_eq!((a.fit.rim_inches,b.fit.rim_inches),(16,17));
        assert_eq!((a.fit.rim_width_mm,b.fit.rim_width_mm),(178,203));
        assert!((b.tire_radius_m-(17.*0.0254/2.+225.*0.45/1000.)).abs()<1e-5);
        for (id,final_drive,third,redline) in [
            (ModelId::Mazda3Gx,3.422,1.347,6500.),(ModelId::Mazda3GsAwd,3.626,1.347,6500.),
            (ModelId::Mazda3SportGx,3.422,1.347,6500.),(ModelId::Mazda3SportGtManual,3.850,1.300,6500.),
            (ModelId::Mazda3GtTurbo,3.583,1.449,6300.),(ModelId::Mazda3SportGtTurbo,3.583,1.449,6300.)
        ]{let m=id.model();assert_eq!((m.final_drive,m.ratios[2],m.redline),(final_drive,third,redline));}

    }
    #[test] fn forte_seven_speed_has_both_final_drives_and_a_valid_reference_pass(){
        let id=ModelId::ForteGtLimited;let spec=id.model().factory_spec();
        assert_eq!(spec.gears.transmission.forward_gears,7);
        let set=spec.gears.exact_gearset.unwrap();assert!(set.valid());
        assert!(set.internal[5]>set.internal[4]); // 6th has a shorter internal ratio...
        assert!(set.axle_ratio(6).unwrap()<set.axle_ratio(5).unwrap()); // ...but taller effective ratio.
        for gear in 1..=7{
            assert_eq!(crate::race::axle_reduction(spec,gear),set.axle_ratio(gear).unwrap());
        }
        let normal=crate::civic::reference_pass_with_traction(45,spec,7,true).unwrap();
        assert_eq!(normal.result.foul,0);
        let mut malformed=spec.gears;let mut invalid=set;invalid.internal[6]=0.;
        malformed.exact_gearset=Some(invalid);
        let clean=malformed.finite();assert!(clean.exact_gearset.is_none());assert_eq!(clean.transmission.forward_gears,6);
        let mut d=PlatformDrive::new(id).unwrap();
        assert!(d.fit_new_specialist(165));
        assert_eq!(d.race_spec().gears.exact_gearset,Some(set));assert_eq!(d.gears().transmission.forward_gears,7);
        assert!(d.fit_new_specialist(163));assert_eq!(d.gears().transmission.dual,spec.gears.transmission.dual);
        assert!(SpecialistWorkshop::quote(id,163).is_some());assert!(SpecialistWorkshop::quote(id,166).is_none());
    }
    #[test] fn wave4_dual_final_six_speed_is_not_an_invented_seventh(){
        for id in [ModelId::GolfGtiRabbit19,ModelId::GolfR19]{
            let m=id.model();let spec=m.factory_spec();let set=spec.gears.exact_gearset.unwrap();
            assert!(set.valid_for_count(6));assert!(!set.valid());assert!(set.axle_ratio(7).is_none());
            assert!(set.internal[4]>set.internal[3]);assert!(set.axle_ratio(5).unwrap()<set.axle_ratio(4).unwrap());
            assert_eq!(spec.gears.finite(),spec.gears);
            for g in 1..=6{assert_eq!(crate::race::axle_reduction(spec,g),set.axle_ratio(g).unwrap());}
            let mut invalid=set;invalid.final_drive[6]=1.;let mut hardware=spec.gears;hardware.exact_gearset=Some(invalid);
            assert!(hardware.finite().exact_gearset.is_none());
            let mut d=PlatformDrive::new(id).unwrap();assert!(d.fit_upgrade(crate::platform_upgrade::Upgrade::from_id(307).unwrap(),1.));
            assert_eq!(d.gears().exact_gearset,Some(set));assert_eq!(d.gears().transmission.forward_gears,6);
        }
        let r=ModelId::GolfR19.model().factory_spec();assert_eq!(r.wheels.layout,DriveLayout::AllWheel);
        assert_eq!(r.gears.center.mode,crate::driveline::CenterMode::ElectronicAuto);
        assert_eq!(ModelId::GolfGtiRabbit19.model().fit.bolt_circle_mm,112);
        assert_eq!(ModelId::FocusTitanium16.model().fit.bolt_circle_mm,108);
        assert_eq!(ModelId::FocusTitanium16.model().gearbox,GearboxFamily::DualClutch);
        assert!(SpecialistWorkshop::quote(ModelId::FocusTitanium16,163).is_some());
        assert!(SpecialistWorkshop::quote(ModelId::FocusSeSport16,163).is_none());
        assert!(SpecialistWorkshop::quote(ModelId::Mazda6GrandTouring18,156).is_some());
        assert!(SpecialistWorkshop::quote(ModelId::Mazda6Sport18,156).is_none());
    }
    #[test] fn wave3_preserves_distinct_fitment_and_factory_gearset(){
        let hy=ModelId::ElantraNLine.model();let kia=ModelId::ForteGtLimited.model();
        let spec=hy.factory_spec();
        assert_eq!(spec.gears.exact_gearset,kia.factory_spec().gears.exact_gearset);
        assert_ne!(hy.fit.gearcase,kia.fit.gearcase);
        assert_ne!(hy.fit.engine_mount,kia.fit.engine_mount);
        let mut d=PlatformDrive::new(hy.id).unwrap();
        assert!(d.fit_new_specialist(165));assert_eq!(d.race_spec().gears.exact_gearset,spec.gears.exact_gearset);
        assert_eq!(d.gears().transmission.forward_gears,7);
        assert!(d.fit_new_specialist(163));assert_eq!(d.gears().transmission.dual,spec.gears.transmission.dual);
        let l=ModelId::Accord18LxManual.model();let t=ModelId::Accord18Sport20Manual.model();
        assert_ne!(l.fit.gearcase,t.fit.gearcase);assert_ne!(l.fit.engine_mount,t.fit.engine_mount);
        assert!(t.factory_spec().boost_psi>20.);assert!(t.factory_spec().engine_map.unwrap().rated_hp>l.factory_spec().engine_map.unwrap().rated_hp);
        let m=ModelId::Accord24Ex.model();let mut d=PlatformDrive::new(m.id).unwrap();
        let stock=d.gears().transmission.variator;
        assert!((stock.final_drive-5.363).abs()<1e-5);
        assert!(d.fit_new_specialist(168));assert_eq!(d.gears().transmission.variator.final_drive,stock.final_drive);
        assert!(d.fit_new_specialist(166));assert_eq!(stock,d.gears().transmission.variator);
    }
    #[test] fn wave2_distinct_cvt_ranges_and_real_stock_restoration(){
        for id in [ModelId::CivicLxB,ModelId::CivicTouring,ModelId::SentraSv,ModelId::CorollaSeUpgrade]{
            let model=id.model();let mut drive=PlatformDrive::new(id).unwrap();
            let stock=drive.gears().transmission.variator;
            let range=cvt_range(id).unwrap();
            assert_eq!((stock.min_pulley,stock.max_pulley),range);
            assert_eq!(stock.final_drive,model.final_drive);
            assert!(drive.fit_new_specialist(167));
            assert_eq!(drive.gears().transmission.variator.final_drive,stock.final_drive);
            assert!(drive.fit_new_specialist(166));assert_eq!(drive.gears().transmission.variator,stock);
            assert!(SpecialistWorkshop::quote(id,163).is_none());
        }
        let si=ModelId::CivicSi.model();
        assert_eq!(si.factory_spec().gears.bias,2.5);
        assert_eq!(si.gearbox,GearboxFamily::Manual);
        assert!(SpecialistWorkshop::quote(si.id,166).is_none());
        assert_ne!(si.fit.engine_mount,ModelId::CivicSport.model().fit.engine_mount);
        assert_ne!(ModelId::SentraSv.model().fit.gearcase,ModelId::CivicLxB.model().fit.gearcase);
        assert_ne!(ModelId::CorollaSeUpgrade.model().fit.bolt_circle_mm,ModelId::CivicSport.model().fit.bolt_circle_mm);
    }
    #[test] fn trim_identity_and_real_hardware_differ_without_universal_parts(){
        let gx=ModelId::Mazda3Gx.model();
        let gs=ModelId::Mazda3GsAwd.model();
        let turbo=ModelId::Mazda3GtTurbo.model();
        let gt=ModelId::Mazda3SportGtManual.model();
        assert_eq!(gx.id.market_family(),gs.id.market_family());
        assert_ne!(gx.id,gs.id);assert_ne!(gx.fit.gearcase,gs.fit.gearcase);
        assert_ne!(gx.fit.engine_mount,turbo.fit.engine_mount);
        assert_ne!(gt.fit.gearcase,gx.fit.gearcase);
        assert_eq!(gt.gearbox,GearboxFamily::Manual);
        assert_eq!(gs.factory_spec().gears.center.mode,crate::driveline::CenterMode::ElectronicAuto);
        assert!(SpecialistWorkshop::quote(gx.id,156).is_some());
        assert!(SpecialistWorkshop::quote(gt.id,156).is_none());
        assert!(SpecialistWorkshop::quote(gs.id,174).is_some());
        assert!(SpecialistWorkshop::quote(gx.id,174).is_none());
        assert!(SpecialistWorkshop::quote(ModelId::ForteLx,166).is_some());
        assert!(SpecialistWorkshop::quote(gx.id,166).is_none());
        let mut forte=PlatformDrive::new(ModelId::ForteEx).unwrap();
        let stock=forte.gears().transmission.variator;
        assert_eq!((stock.min_pulley,stock.max_pulley,stock.final_drive),(0.385,2.680,4.892));
        assert!(forte.fit_new_specialist(168));
        assert_eq!(forte.gears().transmission.variator.final_drive,stock.final_drive);
        assert!(forte.fit_new_specialist(166));
        assert_eq!(forte.gears().transmission.variator,stock);
        let mut mazda=PlatformDrive::new(turbo.id).unwrap();let stock=mazda.gears().transmission.converter;
        assert!(mazda.fit_new_specialist(158));assert!(mazda.gears().transmission.converter.rating_nm>stock.rating_nm);
        assert!(mazda.fit_new_specialist(156));assert_eq!(mazda.gears().transmission.converter,stock);
    }
}
