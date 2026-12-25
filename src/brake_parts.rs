//! Synthetic alpha fixture brake parts, sold as left/right pairs per axle.
//! Pressure, friction, thermal mass and dissipation are distinct constraints.
//! These are gameplay parameters, not measured OEM component specifications.
use crate::f_garage::RunningPart;

pub fn fitted_price(slot:usize, grade:usize)->u32 {
    // Total fitted stock set = legacy 30; sprint = 42; endurance = 38.
    const BASE:[u32;6]=[5,5,6,4,4,6];
    const SPRINT:[u32;6]=[2,2,3,1,1,3];
    const ENDURANCE:[u32;6]=[1,2,1,1,2,1];
    BASE[slot]+match grade{1=>SPRINT[slot],2=>ENDURANCE[slot],_=>0}
}
#[derive(Clone,Copy,Debug)]
pub struct Axle {pub bite:f32,pub fade:f32,pub cooling:f32,pub heat_capacity:f32,pub clamp:f32,pub pad_wear:f32,pub rotor_wear:f32}
impl Axle {
    pub fn new(parts:[RunningPart;3],card_bite:f32,card_fade:f32,card_cooling:f32)->Self {
        let [pad,rotor,caliper]=parts;
        let g=|p:RunningPart|p.kind.brake_grade();
        let life=|p:RunningPart|f32::from(p.health)/100.;
        Self{
            bite:[1.,1.20,0.95,1.15][g(pad)]*(0.34+0.66*life(pad))*card_bite,
            fade:([0.60,0.72,0.30,0.35][g(pad)]+card_fade-0.60).clamp(0.,0.96),
            cooling:[1.,1.05,1.30,1.45][g(rotor)]*card_cooling,
            heat_capacity:[1.,1.08,1.32,1.65][g(rotor)]*(0.55+0.45*life(rotor)),
            clamp:[1.,1.15,1.10,1.22][g(caliper)]*(rotor.kind.rotor_diameter()/if rotor.kind.brake_slot().is_some_and(|s|s>=3){240.}else{262.})*(0.35+0.65*life(caliper)),
            pad_wear:[3.,5.,2.,3.][g(pad)],
            rotor_wear:[0.85,0.9,0.55,0.65][g(rotor)],
        }
    }
    pub fn capacity(self,rotor:f32,boiling:f32)->f32{
        8.5*self.clamp.min(1.5)*self.bite*(1.-self.fade*((rotor-0.32)/0.67).clamp(0.,1.))*(1.-boiling)
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    use crate::{f_garage::RunningPartKind,f_shutdown::{self,Hardware,Thermal},powertrain_wheels};
    fn axle(a:usize,grades:[usize;3],health:[u8;3])->Axle{
        Axle::new(std::array::from_fn(|i|RunningPart{id:i as u16,kind:RunningPartKind::from_id(43+9*a as u32+3*i as u32+grades[i]as u32).unwrap(),health:health[i]}),1.,0.60,1.)
    }
    fn stop(v:f32,parts:[Axle;2],heat:[Thermal;2])->f_shutdown::Runoff{
        let wheels=powertrain_wheels::Hardware::FWD;
        let mut drive=powertrain_wheels::State::new(wheels,4000.);
        drive.speed=v;for t in &mut drive.driven{t.omega=v/wheels.radius_m;}
        let h=Hardware{grip:0.88,health:1.,fluid_health:1.,bite:1.,fade:0.60,cooling:1.,wear:3};
        f_shutdown::simulate_axles(v,Thermal::default(),h,400.,wheels,drive,[22.;2],0.,f_shutdown::CoastEngine::default(),Some((parts,heat)))
    }
    #[test]fn independent_rotor_capacity_and_component_wear(){
        let a=[axle(0,[0;3],[100;3]),axle(1,[0;3],[100;3])];
        let stock=stop(63.,a,[Thermal::default();2]);
        assert!(stock.component_wear[0]>stock.component_wear[3]);
        assert!(stock.component_wear[0]>stock.component_wear[1]&&stock.component_wear[1]>stock.component_wear[2]);
        let endurance=stop(63.,[axle(0,[0,2,0],[100;3]),a[1]],[Thermal::default();2]);
        assert!(endurance.axle_thermal.unwrap()[0].rotor<stock.axle_thermal.unwrap()[0].rotor);
        assert_eq!(stock,stop(63.,a,[Thermal::default();2]));
        let weak=stop(80.,[axle(0,[0;3],[20,100,20]),a[1]],[Thermal::default();2]);
        let good=stop(80.,a,[Thermal::default();2]);
        assert!(weak.samples.last().unwrap().x>good.samples.last().unwrap().x&&weak.entry>good.entry);
    }
    #[test]fn large_rotor_heat_and_clamp_change_real_shutdown(){
        let stock=axle(0,[0;3],[100;3]);let rear=axle(1,[0;3],[100;3]);
        let big=Axle::new([RunningPart{id:1,kind:RunningPartKind::BigFrontPad,health:100},RunningPart{id:2,kind:RunningPartKind::BigFrontRotor,health:100},RunningPart{id:3,kind:RunningPartKind::BigFrontCaliper,health:100}],1.,0.60,1.);
        assert!(big.heat_capacity>stock.heat_capacity&&big.capacity(0.,0.)>stock.capacity(0.,0.));
        let a=stop(80.,[stock,rear],[Thermal::default();2]);let b=stop(80.,[big,rear],[Thermal::default();2]);
        assert!(b.axle_thermal.unwrap()[0].rotor<a.axle_thermal.unwrap()[0].rotor);
    }
    #[test]fn prices_preserve_package_totals(){
        for (grade,total) in [30,42,38].into_iter().enumerate(){assert_eq!((0..6).map(|slot|fitted_price(slot,grade)).sum::<u32>(),total);}
    }
}
