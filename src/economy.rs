//! Versioned cash pricing. Monetary amounts are whole dollars in DollarV1
//! and historical credits in LegacyCredits. Never use these for meta points.
//! DollarV1 is not selected by existing sessions/journals until every
//! quote, transaction and replay path has explicitly been migrated.
use crate::vehicle_platform::{ModelId, StarterOffer, STARTER_BUDGET};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u32)]
pub enum EconomyVersion {
    #[default]
    LegacyCredits = 0,
    DollarV1 = 1,
}
impl EconomyVersion {
    pub fn from_id(id: u32) -> Option<Self> {
        match id { 0 => Some(Self::LegacyCredits), 1 => Some(Self::DollarV1), _ => None }
    }
    pub const fn starter_budget(self) -> u32 {
        match self { Self::LegacyCredits => STARTER_BUDGET, Self::DollarV1 => 10_000 }
    }
    pub const fn job_pay(self,legacy:u32)->u32{match self{Self::LegacyCredits=>legacy,Self::DollarV1=>240}}
    pub fn starter_price(self, offer: StarterOffer) -> u32 {
        if self == Self::LegacyCredits { return offer.price; }
        // Used offers are curated, not depreciated from a universal multiplier.
        // The existing wear, upgraded part, actual output and eligibility stay intact.
        use ModelId::*;
        match offer.model {
            CivicLegacy => 4_800, RearCoupe => 5_900, RearAutomatic => 7_900,
            AllWheelSport => 7_300, DualClutchHatch => 8_400, CvtCompact => 3_400,
            LancerEsMt17 => 4_300, CruzeL16 => 4_950, ForteEx => 3_600,
            SentraSv => 4_250, CorollaSeUpgrade => 5_900, CivicLxB => 6_650,
            Mazda3Gx => 7_850, CamryLe17 => 5_550, CruzeLs16 => 5_250,
            ImprezaBase24 => 6_100, Legacy25Mt17 => 6_250, Bmw323i11 => 5_600,
            FocusTitanium16 => 5_800,
            // A future starter offer needs an explicit table entry.
            _ => self.starter_budget(),
        }
    }
    pub fn starter_remaining(self, offer: StarterOffer) -> Option<u32> {
        self.starter_budget().checked_sub(self.starter_price(offer))
    }
    pub fn factory_price(self, model: ModelId) -> u32 {
        if self == Self::LegacyCredits { return model.model().base_price; }
        // Deliberately fictional game asking prices, shaped by model age,
        // trim and market/rank class. Not live CAD retail valuations.
        use ModelId::*;
        match model {
            CivicLegacy => 6_500, RearCoupe => 19_000, RearAutomatic => 23_000,
            AllWheelSport => 35_000, DualClutchHatch => 31_500, CvtCompact => 17_500,
            SequentialCoupe => 54_000,
            Mazda3Gx => 25_000, Mazda3GsAwd => 30_000, Mazda3GtTurbo => 37_500,
            Mazda3SportGx => 26_000, Mazda3SportGtManual => 32_000, Mazda3SportGtTurbo => 39_000,
            ForteLx => 20_000, ForteEx => 23_000, ForteGtLine => 25_000, ForteGtLimited => 30_000,
            CivicLxB => 25_500, CivicEx => 28_500, CivicSport => 30_500, CivicTouring => 34_000, CivicSi => 37_000,
            SentraSv => 24_000, SentraSr => 27_500, CorollaSeUpgrade => 20_500,
            ElantraEssential => 21_500, ElantraPreferred => 24_000, ElantraLuxury => 28_000, ElantraNLine => 32_500,
            Accord18LxManual => 18_500, Accord18SportManual => 21_000, Accord18Sport20Manual => 28_500, Accord24Ex => 34_500,
            JettaComfortline19 => 17_000, GolfComfortline19 => 18_500, GolfGtiRabbit19 => 29_000, GolfR19 => 42_500,
            FocusSeSport16 => 12_500, FocusTitanium16 => 15_500,
            Mazda6Sport18 => 18_000, Mazda6Touring18 => 20_500, Mazda6GrandTouring18 => 26_500,
            Mx5Sport19 => 25_000, Mx5Club19 => 28_000, Mx5RfGt19 => 32_500,
            BrzTs24 => 39_500, Gr86Base24 => 33_000, Gr86Premium24 => 37_000,
            ImprezaBase24 => 26_000, ImprezaSport24 => 29_500, ImprezaRs24 => 33_500,
            WrxBase21 => 31_000, WrxPremium21 => 35_000,
            MustangV615 => 24_000, MustangEco15 => 26_000, MustangGt15 => 40_000,
            ChallengerRt15 => 42_000, ChallengerScat15 => 52_000,
            CruzeL16 => 11_000, CruzeLs16 => 12_250, CamaroLtTurbo16 => 26_000, CamaroLtV616 => 29_500,
            Bmw323i11 => 12_750, Bmw328i11 => 16_000, CamryLe17 => 19_000, CamryXleV617 => 26_000,
            AltimaS16 => 14_000, AltimaSlV616 => 21_500, LancerEsMt17 => 13_000,
            LancerEsCvt17 => 13_500, Legacy25Mt17 => 18_000,
        }
    }
    pub fn format(self, amount: u32) -> String {
        if self == Self::LegacyCredits { return format!("{amount} cr"); }
        let digits = amount.to_string();
        let mut out=String::from("$");
        for (index, digit) in digits.chars().enumerate(){
            if index>0 && (digits.len()-index)%3==0 {out.push(',');}
            out.push(digit);
        }
        out
    }
}

/// Distinct service fees; legacy values are the historical journal contract.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum ServiceFee {
    WheelPair, BrakeTrio, CrankPair, WeldShop, WeldMaterial, DifferentialTune,
    ManualBuildLabor, ManualBuildMaterial, SuspensionTune, SuspensionPreset,
    EcuTune, EcuDiagnostic, TcuTune, MarketRefresh,
}
impl ServiceFee {
    pub fn amount(self,version:EconomyVersion)->u32{
        use ServiceFee::*;
        let (legacy,dollars)=match self {
            WheelPair=>(crate::workshop::wheel_pair_quote().labor,130),
            BrakeTrio=>(crate::workshop::brake_trio_quote().labor,260),
            CrankPair=>(crate::workshop::crank_pair_quote().labor,1850),
            WeldShop=>(crate::workshop::differential_quote(true).labor,490),
            WeldMaterial=>(crate::workshop::WELD_DIY_MATERIAL,75),
            DifferentialTune=>(crate::workshop::differential_quote(false).labor,180),
            ManualBuildLabor=>(crate::workshop::manual_build_quote().labor,1200),
            ManualBuildMaterial=>(crate::workshop::MANUAL_BUILD_MATERIAL,1700),
            SuspensionTune=>(crate::workshop::suspension_tune_quote().labor,220),
            SuspensionPreset=>(3,140),
            EcuTune=>(crate::powertrain_ecu::PRESET_FEE,450),
            EcuDiagnostic=>(5,95),
            TcuTune=>(crate::powertrain_transmission::TCU_PRESET_FEE,290),
            MarketRefresh=>(crate::f_market::REFRESH_COST,80),
        };
        if version==EconomyVersion::DollarV1{dollars}else{legacy}
    }
}

/// Separate material, labor and shipping; an item may not be debited twice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CashQuote {
    pub material: u32,
    pub labor: u32,
    pub shipping: u32,
}
impl CashQuote {
    pub fn total(self) -> Option<u32> {
        self.material.checked_add(self.labor)?.checked_add(self.shipping)
    }
    pub fn diy(self) -> Self { Self{labor:0,..self} }
}
/// Used price based on the condition already stored with an individual part.
/// A seller cannot immediately profit from resale at the same market quote.
pub fn used_material(new_price:u32, health:u8) -> u32 {
    let health=health.min(100) as u64;
    // Retain a small core value even when worn. Whole-dollar ceil rounding.
    ((new_price as u64*(30+70*health/100)).div_ceil(100)) as u32
}
pub fn resale(material_value:u32, health:u8) -> u32 {
    // 50% dealer bid of the condition-adjusted replacement value.
    used_material(material_value, health)/2
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vehicle_platform::{STARTERS, USED_STARTERS, starter_offers};
    #[test]
    fn legacy_prices_and_seeded_offers_are_unchanged(){
        let e=EconomyVersion::LegacyCredits;
        for offer in STARTERS.into_iter().chain(USED_STARTERS) {
            assert_eq!(e.starter_price(offer),offer.price);
            assert_eq!(e.starter_remaining(offer),Some(offer.remaining_credits()));
        }
        for m in ModelId::ALL { assert_eq!(e.factory_price(m),m.model().base_price); }
    }
    #[test]
    fn every_actual_used_offer_is_affordable_but_preserves_choice(){
        let e=EconomyVersion::DollarV1;
        for offer in STARTERS.into_iter().chain(USED_STARTERS) {
            assert!((3_000..=8_500).contains(&e.starter_price(offer)));
            assert!(e.starter_remaining(offer).unwrap()>=1_500);
            assert!(e.factory_price(offer.model)>e.starter_price(offer));
        }
        for seed in 0..1024 {
            let prices=starter_offers(seed).map(|o|e.starter_price(o));
            assert!(prices.iter().max().unwrap()-prices.iter().min().unwrap()>=1_000);
        }
    }
    #[test]
    fn new_money_format_and_checked_quote(){
        let e=EconomyVersion::DollarV1;
        assert_eq!(e.format(0),"$0");assert_eq!(e.format(10_000),"$10,000");
        assert_eq!(e.format(u32::MAX),"$4,294,967,295");
        assert_eq!(EconomyVersion::from_id(0),Some(EconomyVersion::LegacyCredits));
        assert_eq!(EconomyVersion::from_id(1),Some(e));assert_eq!(EconomyVersion::from_id(2),None);
        let q=CashQuote{material:700,labor:90,shipping:30};
        assert_eq!(q.total(),Some(820));assert_eq!(q.diy().total(),Some(730));
        assert_eq!(CashQuote{material:u32::MAX,labor:1,shipping:0}.total(),None);
    }
    #[test]
    fn used_quote_and_resale_are_monotonic_and_non_arbitrage(){
        for p in [1,10,400,1200,5000,u32::MAX] {
            let mut previous=0;
            for h in 0..=100 {
                let q=used_material(p,h);
                assert!(q>=previous && q<=p && resale(p,h)<q);
                previous=q;
            }
            assert_eq!(previous,p);
        }
    }
}

#[path = "economy_parts.rs"]
pub mod parts;
