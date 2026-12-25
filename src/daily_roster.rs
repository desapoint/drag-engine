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
const MAZDA_NA:EngineMap=EngineMap{peak_nm:186.*1.3558179,peak_rpm:4000.,rated_hp:191.,power_rpm:6000.,reference_redline:6500.,stock_boost_psi:0.};
const MAZDA_TURBO:EngineMap=EngineMap{peak_nm:310.*1.3558179,peak_rpm:2000.,rated_hp:227.,power_rpm:5000.,reference_redline:6200.,stock_boost_psi:14.};
const FORTE_NA:EngineMap=EngineMap{peak_nm:132.*1.3558179,peak_rpm:4500.,rated_hp:147.,power_rpm:6200.,reference_redline:6500.,stock_boost_psi:0.};
const fn mazda(id:ModelId,key:&'static str,name:&'static str,curb:f32,awd:bool,turbo:bool,manual:bool,gt_wheels:bool,price:u32)->Model{
    let e=if turbo{MAZDA_TURBO}else{MAZDA_NA};
    Model{id,key,name,drive:if awd{DriveLayout::AllWheel}else{DriveLayout::Front},
      gearbox:if manual{GearboxFamily::Manual}else{GearboxFamily::ConverterAutomatic},forward_gears:6,
      // Representative fourth-generation 2019 manufacturer gearset; 2025
      // brochure confirms gearbox family/count but not individual ratios.
      ratios:if manual{[3.700,1.947,1.300,1.029,0.837,0.680]}else{[3.552,2.022,1.347,1.000,0.745,0.599]},
      final_drive:if manual{3.850}else{3.626},curb_kg:curb,wheelbase_m:2.725,cg_height_m:0.52,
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
pub(super) const MODELS:[Model;9]=[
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
];
const fn identity_m(body:&'static str,trim:&'static str,engine:EngineMap,source:&'static str)->TrimIdentity{
    TrimIdentity{family:"Mazda3 BP",year:2025,body,trim,displacement_cc:2488,engine,rear_brake_mm:265,source}
}
const fn identity_k(trim:&'static str)->TrimIdentity{
    TrimIdentity{family:"Kia Forte BD",year:2024,body:"Sedan",trim,displacement_cc:1999,engine:FORTE_NA,rear_brake_mm:262,source:FORTE_SOURCE}
}
const IDENTITIES:[TrimIdentity;9]=[
    identity_m("Sedan","GX",MAZDA_NA,MAZDA_SOURCE),identity_m("Sedan","GS AWD",MAZDA_NA,MAZDA_SOURCE),
    identity_m("Sedan","GT Turbo AWD",MAZDA_TURBO,MAZDA_SOURCE),
    identity_m("Hatchback","GX",MAZDA_NA,SPORT_SOURCE),identity_m("Hatchback","GT 6MT",MAZDA_NA,SPORT_SOURCE),
    identity_m("Hatchback","GT Turbo AWD",MAZDA_TURBO,SPORT_SOURCE),
    identity_k("LX"),identity_k("EX"),identity_k("GT-Line"),
];
pub(super) fn identity(id:ModelId)->Option<&'static TrimIdentity>{IDENTITIES.get((id as usize).checked_sub(8)?)}

#[cfg(test)]
mod tests{
    use super::*;
    use crate::{platform_workshop::SpecialistWorkshop,vehicle_platform::PlatformDrive};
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
