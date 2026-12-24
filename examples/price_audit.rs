//! All currently modeled parts, actual initial career order quotes and a
//! reproducible seeded used-market study. No values for unimplemented parts.
use drag_engine::{session::*,f_garage::{ClutchKind,RunningPartKind},workshop};
use std::collections::BTreeMap;
fn st(k:u32,i:u32)->u32{de_f_status(k,i)}
fn init(seed:u32){
    assert_eq!(de_f_configure_route(seed,0,3,2),1);
    assert_eq!(de_f_reward_model(3),1);
    assert_eq!(de_f_action(45,0),1);
    assert_eq!(de_f_action(53,0),1);assert_eq!(de_f_action(54,0),1);assert_eq!(de_f_action(57,0),1);assert_eq!(de_f_action(58,0),1);assert_eq!(de_f_action(63,0),1);assert_eq!(de_f_action(64,0),1);assert_eq!(de_f_action(65,0),1);assert_eq!(de_f_action(66,0),1);assert_eq!(de_f_action(67,0),1);assert_eq!(de_f_action(70,0),1);assert_eq!(de_f_action(71,0),1);assert_eq!(de_f_action(77,0),1);
}
#[derive(Default)]struct Observed{count:u32,min:u32,max:u32,arbitrage:u32}
fn main(){
    let n=std::env::args().nth(1).and_then(|x|x.parse::<u32>().ok()).unwrap_or(256);
    let mut observed=BTreeMap::<u32,Observed>::new();
    for seed in 0..n{
        init(seed+24100);
        for step in 0..5 {
            for slot in 0..4{
                let kind=st(113,slot);let id=st(38,slot);
                let key=if kind>0{200+kind}else if id==3{100+st(76,slot)}else if (1..=5).contains(&id){id-1}else{continue};
                let price=if kind>0{st(114,slot)}else if id==3{st(78,slot)}else{st(39,slot)};
                let resale=st(208,slot);
                let o=observed.entry(key).or_default();o.count+=1;o.min=if o.count==1{price}else{o.min.min(price)};o.max=o.max.max(price);o.arbitrage+=u32::from(resale>price);
            }
            if step==0{de_f_action(20,0);}
            if de_f_action(12,0)!=1{break}
        }
    }
    init(123);
    println!("key,type,model,compatible,order_initial,standard,express,labor,standard_fitted,express_fitted,pro_ticks,diy_ticks,xp_required,observed_offers,market_min,market_max,positive_resale_offers,nominal_mechanical_effect");
    for key in (0..=4).chain(101..=105).chain(201..=355).chain(380..=405).chain(410..=412){
        let q=workshop::catalogue_quote(key);let compatible=q.is_some();
        let (ty,name,standard,express,orderable)=if key<5{
            ("generic",["Engine","Gearbox","Clutch","Tires","Fluids"][key as usize].to_owned(),st(22,key),st(28,key),true)
        }else if key<200{
            ("clutch",format!("{:?}",ClutchKind::from_id(key-100).unwrap()),st(96,key-100),st(97,key-100),compatible)
        }else{
            ("running",format!("{:?}",RunningPartKind::from_id(key-200).unwrap()),st(111,key-200),st(112,key-200),st(209,key-200)!=0)
        };
        let (labor,pro,diy,xp)=q.map_or((0,0,0,0),|q|(q.labor,q.professional_ticks,q.self_ticks,q.expertise_required));
        let o=observed.get(&key);let (count,min,max,arb)=o.map_or((0,0,0,0),|o|(o.count,o.min,o.max,o.arbitrage));
        let spec=if !compatible{"Incompatible".to_owned()}else if key<5{"Restores component condition".to_owned()}else if key<200{
            let id=key-100;format!("capacity {} Nm; service wear {} pts; shift lag {} ms",st(90,id),st(94,id),st(95,id))
        }else{
            let id=key-200;let kind=RunningPartKind::from_id(id).unwrap();match kind.family(){
                0=>format!("grip scale {:.3}; wear {} pts",st(118,id)as f32/1000.,st(119,id)),
                1=>format!("bite {:.3}; fade {:.3}; cooling {:.3}; wear {} pts",st(120,id)as f32/1000.,st(121,id)as f32/1000.,st(122,id)as f32/1000.,st(123,id)),
                2=>format!("nominal boost {:.1} psi; wear {} pts",st(169,id)as f32/10.,st(170,id)),
                3|4=>format!("fuel capacity {} percent reference",st(173,id)),
                5..=7=>format!("cooling capacity {} percent reference",st(176,id)),
                8=>format!("mass {:.1} kg; inertia {:.4} kg m2",st(180,id)as f32/10.,st(181,id)as f32/10000.),
                9=>format!("input rating {} Nm; mesh efficiency {:.3}; ratio set {}-{}-{}-{}-{} permille",st(182,id),st(183,id)as f32/1000.,st(186,id),st(187,id),st(188,id),st(189,id),st(190,id)),
                10=>format!("ring rating {} Nm; ratio {:.3}; coupling {}",st(182,id),st(184,id)as f32/1000.,if kind.locked(){"solid lock".into()}else{format!("TBR {:.1}",st(185,id)as f32/10.)}),
                11..=16=>format!("axle {} component {} grade {}",(kind.family()-11)/3,(kind.family()-11)%3,kind.brake_grade()),
                17=>format!("pitch response {:?} (rad/s damping CG m camber deg)",kind.suspension_profile()).replace(',',"/"),
                18=>format!("rim mass and inertia {:?}",kind.rim_profile()).replace(',',"/"),
                19|20=>format!("rating {} Nm; RPM limit {}",st(214,id),st(215,id)),
                21=>format!("rating {} Nm; stroke {:.3}; inertia {:.4} kg m2",st(214,id),st(217,id)as f32/1000.,st(218,id)as f32/10000.),
                22=>format!("head relative flow {:.3}; RPM rating {}",kind.head_profile().0,kind.head_profile().1),
                23=>format!("cam charge profile {:?}; RPM rating {}",kind.cam_profile().0,kind.cam_profile().1).replace(',',"/"),
                24=>"ECU hardware and calibration access".to_owned(),25=>format!("relative pressure {:.2}; recharge RPM {}",kind.ignition_profile().0,kind.ignition_profile().1),
                45..=52=>format!("mass delta {:.1} kg; tank {:.1} L",kind.chassis_delta_kg(),st(285,id)),
                38=>format!("per side CV axle rating {} Nm",st(259,id)),
                35..=37=>format!("boost control / consumable assembly {:?}: {}",kind,id),
                30..=34=>format!("service assembly {:?}: {}",kind,id),
                27..=29=>format!("relative flow {:.2}",drag_engine::powertrain_airpath::Hardware::nominal_flow(id as u8)),
                26=>format!("runner profile {:?}; flow {:.2}; relative pressure {:.2}",kind.intake_profile().0,kind.intake_profile().1,kind.intake_profile().2).replace(',',"/"),
                _=>unreachable!()
            }
        };
        println!("{key},{ty},{name},{compatible},{orderable},{standard},{express},{labor},{},{},{pro},{diy},{xp},{count},{min},{max},{arb},{spec}",if compatible{standard+labor}else{0},if compatible{express+labor}else{0});
    }
}
