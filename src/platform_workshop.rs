//! Model-qualified specialist orders/workshop using the existing run wallet
//! and clock. The career journal integration must call these same methods;
//! no invisible free upgrade or Civic-specific part masquerades as a fit.
use crate::{
    driveline::{DriveLayout, GearboxFamily, PropShaft, TransferCase},
    f_garage::{Component, Garage,RunningPartKind},
    powertrain_transmission::{Controller, Converter, DualClutchPack, Part, Variator},
    vehicle_platform::{Fleet,ModelId,PlatformDrive},
    workshop::FitQuote,
    platform_upgrade::{Upgrade,TARGETS},
};
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub enum Slot{Converter,AutoClutches,Controller,Dct,Cvt,Center,Prop,Chassis(u8),Upgrade(u8)}
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Payload{
    Converter(Converter),AutoClutches{capacity:f32,health:f32,temp:f32},
    Controller(Controller),Dct(DualClutchPack),Cvt(Variator),Center(TransferCase),Prop(PropShaft),Chassis(RunningPartKind),Upgrade{part:Upgrade,health:f32},
}
impl Slot{
    fn read(self,d:PlatformDrive)->Payload{
        let h=d.gears();let t=h.transmission;
        match self{
            Self::Converter=>Payload::Converter(t.converter),
            Self::AutoClutches=>Payload::AutoClutches{capacity:t.internal_clutch_nm,health:t.internal_health,temp:t.internal_temp},
            Self::Controller=>Payload::Controller(t.controller),Self::Dct=>Payload::Dct(t.dual),Self::Cvt=>Payload::Cvt(t.variator),Self::Center=>Payload::Center(h.center),Self::Prop=>Payload::Prop(h.prop),Self::Chassis(slot)=>Payload::Chassis(d.chassis_part(slot as usize)),Self::Upgrade(target)=>Payload::Upgrade{part:Upgrade{target,grade:d.upgrade_grade(target)},health:d.service_health(target as u32).unwrap_or(0.)},
        }
    }
    fn catalog(id:u16)->Option<Self>{
        Some(match id{156..=158=>Self::Converter,159..=161=>Self::AutoClutches,162=>Self::Controller,163..=165=>Self::Dct,166..=168=>Self::Cvt,172..=175=>Self::Center,176..=179=>Self::Prop,180..=198=>Self::Chassis((RunningPartKind::from_id(id.into())?.family()-45)as u8),300..=crate::platform_upgrade::LAST=>Self::Upgrade(Upgrade::from_id(id)?.target),_=>return None})
    }
    fn defaults(model:ModelId)->Vec<(Self,u16)>{
        let m=model.model();let mut parts=match m.gearbox{
            GearboxFamily::ConverterAutomatic=>vec![(Self::Converter,156),(Self::AutoClutches,159),(Self::Controller,0)],
            GearboxFamily::DualClutch=>vec![(Self::Dct,163),(Self::Controller,0)],
            GearboxFamily::Cvt=>vec![(Self::Cvt,166),(Self::Controller,0)],
            _=>vec![],
        };
        if m.drive==DriveLayout::AllWheel{parts.push((Self::Center,model.stock_center_id()));}
        if m.drive!=DriveLayout::Front{parts.push((Self::Prop,176));}
        parts.extend(PlatformDrive::stock_chassis().into_iter().enumerate().map(|(i,k)|(Self::Chassis(i as u8),k as u16)));
        parts.extend((0..TARGETS as u8).map(|target|Upgrade{target,grade:0}).filter(|p|p.supported(model)).map(|p|(Self::Upgrade(p.target),p.id())));parts
    }
}
impl Payload{
    fn install(self,d:&mut PlatformDrive){
        if let Self::Chassis(kind)=self{assert!(d.fit_chassis(kind));return}
        if let Self::Upgrade{part,health}=self{assert!(d.fit_upgrade(part,health));return}
        let h=d.gears_mut();let t=&mut h.transmission;
        match self{
            Self::Converter(v)=>t.converter=v,Self::AutoClutches{capacity,health,temp}=>{t.internal_clutch_nm=capacity;t.internal_health=health;t.internal_temp=temp;},
            Self::Controller(v)=>t.controller=v,Self::Dct(v)=>t.dual=v,Self::Cvt(v)=>t.variator=Variator{final_drive:t.variator.final_drive,..v},
            Self::Center(v)=>h.center=TransferCase{final_ratio:h.center.final_ratio,..v},Self::Prop(v)=>h.prop=v,Self::Chassis(_)|Self::Upgrade{..}=>unreachable!(),
        }
    }
    pub fn condition(self)->f32{match self{
        Self::Converter(x)=>x.health,Self::AutoClutches{health,..}=>health,Self::Controller(_)=>1.,Self::Dct(x)=>x.health[0].min(x.health[1]),Self::Cvt(x)=>x.health,Self::Center(x)=>x.health,Self::Prop(x)=>x.health,Self::Chassis(_)=>1.,Self::Upgrade{health,..}=>health,
    }}
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Instance{
    pub id:u16,pub catalog:u16,pub fit:ModelId,pub slot:Slot,pub payload:Payload,
}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Order{pub part:Instance,pub ready_at:u64}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Job{pub car:u16,pub part:Instance,pub ready_at:u64,pub diy:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct ServiceJob{pub car:u16,pub target:u32,pub ready_at:u64,pub diy:bool}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Error{Vehicle,Incompatible,Unavailable,Busy,Expertise,Funds,Full}
#[derive(Clone,Debug,PartialEq,Default)]
pub struct SpecialistWorkshop{
    next:u32,registered:Vec<u16>,installed:Vec<(u16,Instance)>,spares:Vec<Instance>,orders:Vec<Order>,jobs:Vec<Job>,services:Vec<ServiceJob>,
}
impl SpecialistWorkshop{
    pub fn spares(&self)->&[Instance]{&self.spares}
    pub fn orders(&self)->&[Order]{&self.orders}
    pub fn jobs(&self)->&[Job]{&self.jobs}
    pub fn services(&self)->&[ServiceJob]{&self.services}
    pub fn next_due(&self)->Option<u64>{self.jobs.iter().map(|j|j.ready_at).chain(self.orders.iter().map(|o|o.ready_at)).chain(self.services.iter().map(|j|j.ready_at)).min()}
    pub fn complete_count(&self,now:u64)->u32{(self.jobs.iter().filter(|j|j.diy&&j.ready_at<=now).count()+self.services.iter().filter(|j|j.diy&&j.ready_at<=now).count())as u32}
    /// Reconditioning retains the installed housing/grade. Consumables and
    /// friction-only manual clutches require a full replacement material cost.
    /// A severely damaged unit needs all replacement materials; routine
    /// overhaul requires a minimum service kit plus the full labor quote.
    fn recondition_material(material:u32,health:f32,target:u32,family:GearboxFamily)->u32{
        let rebuildable=matches!(target,0|1|8|11|12..=26)
            ||target==2&&matches!(family,GearboxFamily::ConverterAutomatic|GearboxFamily::DualClutch|GearboxFamily::Cvt);
        if !rebuildable{return material}
        let fraction=((1.-health)/0.8).clamp(0.35,1.);
        ((material as f32*fraction).ceil()as u32).min(material)
    }
    /// Reconditioning preserves existing hardware, unlike replacing a part.
    /// DollarV1 scales only rebuildable partial repairs by missing condition;
    /// consumables and replacement parts still require the full price/labor.
    fn service_cash_quote(material:u32,fit:FitQuote,health:f32,target:u32,family:GearboxFamily,version:crate::economy::EconomyVersion)->(u32,FitQuote){
        let rebuildable=matches!(target,0|1|8|11|12..=26)
            ||target==2&&matches!(family,GearboxFamily::ConverterAutomatic|GearboxFamily::DualClutch|GearboxFamily::Cvt);
        if version!=crate::economy::EconomyVersion::DollarV1||!rebuildable{
            return (Self::recondition_material(material,health,target,family),fit)
        }
        let missing=(1.-health).clamp(0.,1.);
        let material=((material as f32*(missing/0.8).clamp(0.15,1.)).ceil()as u32).min(material);
        let labor=((fit.labor as f32*(missing/0.65).clamp(0.30,1.)).ceil()as u32).min(fit.labor);
        (material,FitQuote{labor,..fit})
    }
    /// Real quoted materials and labor. Specialist rebuilds use the actually
    /// installed grade; only repairable assemblies have condition-sized kits.
    pub fn service_quote(&self,fleet:&Fleet,garage:&Garage,car:u16,target:u32)->Option<(u32,FitQuote)>{
        let d=fleet.car(car)?.drivetrain?;let h=d.service_health(target)?;
        if h>=1.{return None}
        let m=d.model().model();
        let quote=|(material,q)| Self::service_cash_quote(material,q,h,target,m.gearbox,garage.economy());
        let slot=match target{
            2=>match m.gearbox{GearboxFamily::ConverterAutomatic=>Some(Slot::AutoClutches),GearboxFamily::DualClutch=>Some(Slot::Dct),GearboxFamily::Cvt=>Some(Slot::Cvt),_=>None},
            16=>Some(Slot::Center),17=>Some(Slot::Prop),18=>Some(Slot::Converter),19..=26=>Some(Slot::Upgrade(target as u8)),_=>None,
        };
        if let Some(slot)=slot{
            let p=self.installed.iter().find(|(c,p)|*c==car&&p.slot==slot)?.1;
            return Self::quote_for_economy(m.id,p.catalog,garage.economy()).map(quote);
        }
        let upgrade=Upgrade{target:target as u8,grade:if target<TARGETS{d.upgrade_grade(target as u8)}else{0}};
        if upgrade.grade>0&&upgrade.supported(m.id){return Self::quote_for_economy(m.id,upgrade.id(),garage.economy()).map(quote)}
        let component=match target{0=>Some(Component::Engine),1=>Some(Component::Gearbox),2=>Some(Component::Clutch),3=>Some(Component::Tires),4=>Some(Component::Fluids),_=>None};
        if let Some(c)=component{
            let q=garage.generic_fit_quote(c);let (mut material,_)=garage.quote_order(c,false);
            if target==3{material=(material*u32::from(m.fit.rim_width_mm)).div_ceil(178);}
            return Some(quote((material,q)))
        }
        if target==5{
            let damage=(1.-h)*100.;
            let material=if garage.economy()==crate::economy::EconomyVersion::DollarV1{120+(damage.ceil() as u32)*35}else{(damage/3.).ceil()as u32};
            return Some((material,FitQuote{labor:0,professional_ticks:1,self_ticks:2,expertise_required:4}))
        }
        let k=match target{6=>RunningPartKind::FrontPadsStock,7=>RunningPartKind::FrontRotorStock,8=>RunningPartKind::FrontCaliperStock,9=>RunningPartKind::RearPadsStock,10=>RunningPartKind::RearRotorStock,11=>RunningPartKind::RearCaliperStock,12|14=>RunningPartKind::StockDifferential,13|15=>RunningPartKind::StockHalfshafts,_=>return None};
        let q=garage.running_fit_quote(k);
        if garage.economy()==crate::economy::EconomyVersion::DollarV1{
            let mut material=crate::economy::parts::running_material(k);
            if (6..=11).contains(&target){let diameter=if target>=9{m.id.identity().map_or(m.fit.brake_diameter_mm,|i|i.rear_brake_mm)}else{m.fit.brake_diameter_mm};material=(material*u32::from(diameter)).div_ceil(280);}
            return Some(quote((material,q)))
        }
        let mut total=k.price(if matches!(target,12|14){38}else{0});
        if (6..=11).contains(&target){let diameter=if target>=9{m.id.identity().map_or(m.fit.brake_diameter_mm,|i|i.rear_brake_mm)}else{m.fit.brake_diameter_mm};total=(total*u32::from(diameter)).div_ceil(262);}
        Some(quote((crate::workshop::part_only(total,q.labor,true),q)))
    }
    pub fn start_service(&mut self,fleet:&Fleet,garage:&mut Garage,car:u16,target:u32,diy:bool,xp:u32)->Result<u32,Error>{
        if !self.available_for_race(car){return Err(Error::Busy)}
        let (material,q)=self.service_quote(fleet,garage,car,target).ok_or(Error::Unavailable)?;
        if diy&&!q.self_available(xp){return Err(Error::Expertise)}
        let cost=material.saturating_add(if diy{0}else{q.labor});
        garage.debit(cost).map_err(|_|Error::Funds)?;
        let ticks=if diy{q.self_ticks}else{q.professional_ticks};
        // Service is a timed job on a stable owned car, not a free heal.
        self.services.push(ServiceJob{car,target,ready_at:garage.time().saturating_add(u64::from(ticks)),diy});
        Ok(ticks)
    }
    /// Lazily allocate identities to the factory components exactly once
    /// for each acquired car. No cost or wear change.
    pub fn register(&mut self,fleet:&Fleet,car:u16)->Result<(),Error>{
        if self.registered.contains(&car){return Ok(())}
        let v=fleet.car(car).ok_or(Error::Vehicle)?;let d=v.drivetrain.ok_or(Error::Vehicle)?;
        let mut defaults=Slot::defaults(v.model);
        let initial=d.initial_used_part();
        if let Some(slot)=Slot::catalog(initial){if let Some(entry)=defaults.iter_mut().find(|(s,_)|*s==slot){entry.1=initial;}else{return Err(Error::Incompatible)}}
        // Added stock slots use reserved per-car IDs so the old journal
        // allocation order for purchases and existing factory parts is unchanged.
        if self.next.max(1)+defaults.iter().filter(|(s,_)|!matches!(s,Slot::Upgrade(24..=26))).count() as u32>65000{return Err(Error::Full)}
        self.next=self.next.max(1);
        for (slot,catalog) in defaults{
            let id=if let Slot::Upgrade(t @ 24..=26)=slot{65000+3*(car-1)+u16::from(t-24)}else{let id=self.next as u16;self.next+=1;id};
            self.installed.push((car,Instance{id,catalog,fit:v.model,slot,payload:slot.read(d)}));
        }
        self.registered.push(car);Ok(())
    }
    pub fn installed(&self,fleet:&Fleet,car:u16)->Vec<Instance>{
        let Some(d)=fleet.car(car).and_then(|v|v.drivetrain)else{return vec![]};
        self.installed.iter().filter(|(id,_)|*id==car).map(|(_,p)|Instance{payload:p.slot.read(d),..*p}).collect()
    }
    pub fn quote(fit:ModelId,catalog:u16)->Option<(u32,FitQuote)>{
        let slot=Slot::catalog(catalog)?;
        if let Slot::Upgrade(_)=slot{return Upgrade::from_id(catalog)?.quote(fit)}
        if matches!(slot,Slot::Chassis(_)){
            if fit==ModelId::CivicLegacy{return None}
            let kind=RunningPartKind::from_id(catalog.into())?;let q=crate::workshop::running_quote(kind);
            return Some((crate::workshop::part_only(kind.price(0),q.labor,true),q))
        }
        if !fit.model().accepts_specialist(catalog){return None}
        if let Some(p)=Part::from_id(catalog){return Some(p.quote())}
        if let Some(p)=crate::driveline::TransferPart::from_id(catalog){return Some(p.quote())}
        crate::driveline::PropShaftPart::from_id(catalog).map(|p|p.quote())
    }
    pub fn quote_for_economy(fit:ModelId,catalog:u16,version:crate::economy::EconomyVersion)->Option<(u32,FitQuote)>{
        if version==crate::economy::EconomyVersion::DollarV1{crate::economy::parts::specialist_quote(fit,catalog)}else{Self::quote(fit,catalog)}
    }
    pub fn order_quote(garage:&Garage,fit:ModelId,catalog:u16,express:bool)->Option<(u32,u32)>{
        let (material,_)=Self::quote_for_economy(fit,catalog,garage.economy())?;
        let (_,delay)=garage.quote_order(Component::Engine,express);
        let shipping=if garage.economy()==crate::economy::EconomyVersion::DollarV1{
            if express{crate::economy::parts::express_shipping(material)}else{0}
        }else{garage.quote_order(Component::Engine,express).0.saturating_sub(garage.quote_order(Component::Engine,false).0)};
        Some((material.saturating_add(shipping),delay))
    }
    pub fn order(&mut self,garage:&mut Garage,fit:ModelId,catalog:u16,express:bool)->Result<u16,Error>{
        let (price,delay)=Self::order_quote(garage,fit,catalog,express).ok_or(Error::Incompatible)?;
        let slot=Slot::catalog(catalog).ok_or(Error::Incompatible)?;
        let mut factory=PlatformDrive::new(fit).ok_or(Error::Vehicle)?;
        if let Slot::Chassis(_)=slot{if !factory.fit_chassis(RunningPartKind::from_id(catalog.into()).ok_or(Error::Incompatible)?){return Err(Error::Incompatible)}}else if let Slot::Upgrade(_)=slot{if !factory.fit_upgrade(Upgrade::from_id(catalog).ok_or(Error::Incompatible)?,1.){return Err(Error::Incompatible)}}else if !factory.fit_new_specialist(catalog){return Err(Error::Incompatible)}
        if self.next.max(1)>=65000||self.orders.len()+self.spares.len()+self.jobs.len()>=512{return Err(Error::Full)}
        // Use the ordinary market's existing delivery surcharge and delay,
        // not a second set of progression/economy rules.
        garage.debit(price).map_err(|_|Error::Funds)?;
        self.next=self.next.max(1);let id=self.next as u16;self.next+=1;
        self.orders.push(Order{part:Instance{id,catalog,fit,slot,payload:slot.read(factory)},ready_at:garage.time().saturating_add(u64::from(delay))});Ok(id)
    }
    pub fn available_for_race(&self,car:u16)->bool{!self.jobs.iter().any(|j|j.car==car||j.diy)&&!self.services.iter().any(|j|j.car==car||j.diy)}
    pub fn start_fit(&mut self,fleet:&Fleet,garage:&mut Garage,car:u16,id:u16,diy:bool,xp:u32)->Result<u32,Error>{
        if !self.available_for_race(car){return Err(Error::Busy)}
        let v=fleet.car(car).ok_or(Error::Vehicle)?;
        let at=self.spares.iter().position(|p|p.id==id).ok_or(Error::Unavailable)?;
        let part=self.spares[at];if part.fit!=v.model||part.payload.condition()<=0.{return Err(Error::Incompatible)}
        // Factory stock control modules are reclaimable with same labor as programmable controllers.
        let quote_id=if part.catalog==0{162}else{part.catalog};
        let (_,quote)=Self::quote_for_economy(v.model,quote_id,garage.economy()).ok_or(Error::Incompatible)?;
        if diy&&!quote.self_available(xp){return Err(Error::Expertise)}
        // Register factory identities only after validation; wallet charge is
        // atomic with the job and removed spare.
        let mut next=self.clone();next.register(fleet,car)?;
        if !next.installed.iter().any(|(c,p)|*c==car&&p.slot==part.slot){return Err(Error::Incompatible)}
        garage.debit(if diy{0}else{quote.labor}).map_err(|_|Error::Funds)?;
        let ticks=if diy{quote.self_ticks}else{quote.professional_ticks};
        next.spares.remove(at);next.jobs.push(Job{car,part,ready_at:garage.time().saturating_add(u64::from(ticks)),diy});*self=next;Ok(ticks)
    }
    /// A race-window tire swap uses an already delivered, model-qualified
    /// tire assembly. Retain the exact removal condition and identity.
    pub(crate) fn pit_fit_tire(&mut self,fleet:&mut Fleet,garage:&mut Garage,car:u16,id:u16,remaining:u32)->Result<u32,Error>{
        if !self.available_for_race(car){return Err(Error::Busy)}
        let v=fleet.car(car).ok_or(Error::Vehicle)?;
        let d=v.drivetrain.ok_or(Error::Vehicle)?;
        let at=self.spares.iter().position(|p|p.id==id).ok_or(Error::Unavailable)?;
        let part=self.spares[at];
        if part.fit!=v.model||part.slot!=Slot::Upgrade(3)||part.payload.condition()<=0.{return Err(Error::Incompatible)}
        let (_,quote)=Self::quote_for_economy(v.model,part.catalog,garage.economy()).ok_or(Error::Incompatible)?;
        let installed=self.installed.iter().position(|(c,p)|*c==car&&p.slot==part.slot).ok_or(Error::Incompatible)?;
        let old=self.installed[installed].1;
        let left=garage.named_pit_paid(false,quote.labor,remaining).map_err(|_|Error::Funds)?;
        self.spares.remove(at);
        self.spares.push(Instance{payload:old.slot.read(d),..old});
        part.payload.install(fleet.drive_mut(car).expect("validated owned platform"));
        self.installed[installed]=(car,part);
        Ok(left)
    }
    /// Advance due deliveries/work on the same calendar as the career. Jobs
    /// belong to a stable vehicle ID, never the currently selected car.
    pub fn settle(&mut self,fleet:&mut Fleet,now:u64){
        let mut i=0;while i<self.orders.len(){if self.orders[i].ready_at<=now{self.spares.push(self.orders.remove(i).part);}else{i+=1}}
        let mut i=0;while i<self.jobs.len(){
            let job=self.jobs[i];if job.ready_at>now{i+=1;continue}
            let Some(d)=fleet.drive_mut(job.car)else{i+=1;continue};
            let Some(at)=self.installed.iter().position(|(c,p)|*c==job.car&&p.slot==job.part.slot)else{i+=1;continue};
            let old=self.installed[at].1;self.spares.push(Instance{payload:old.slot.read(*d),..old});
            job.part.payload.install(d);self.installed[at]=(job.car,job.part);self.jobs.remove(i);
        }
        let mut i=0;while i<self.services.len(){
            let job=self.services[i];if job.ready_at>now{i+=1;continue}
            let Some(d)=fleet.drive_mut(job.car)else{i+=1;continue};
            d.service(job.target);self.services.remove(i);
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;use crate::f_garage::Policy;
    fn wallet()->Garage{Garage::new(Policy{starting_credits:1000,job_credits:12,job_ticks:2,ticks_per_day:8,service_ticks:2,prices:[10;5],standard_ticks:7,express_ticks:2,express_cost:5,wear_per_pass:[1;5]}).unwrap()}
    #[test]fn dollar_specialist_material_express_and_labor_debit_once(){
        use crate::economy::{EconomyVersion::DollarV1,parts};
        let model=ModelId::Mazda3GtTurbo;
        let mut g=Garage::new_with_economy(Policy{starting_credits:10_000,job_credits:30,job_ticks:2,ticks_per_day:8,service_ticks:2,prices:[10;5],standard_ticks:7,express_ticks:2,express_cost:5,wear_per_pass:[1;5]},DollarV1).unwrap();
        let mut f=Fleet::default();g.award(DollarV1.factory_price(model));
        let car=f.buy(&mut g,model as u16).unwrap();let mut w=SpecialistWorkshop::default();w.register(&f,car).unwrap();
        let catalog=Upgrade{target:3,grade:1}.id();
        let (m,q)=SpecialistWorkshop::quote_for_economy(model,catalog,DollarV1).unwrap();
        let cash=g.credits();let (p,delay)=SpecialistWorkshop::order_quote(&g,model,catalog,true).unwrap();
        assert_eq!(p,m+parts::express_shipping(m));let id=w.order(&mut g,model,catalog,true).unwrap();assert_eq!(g.credits(),cash-p);
        g.workshop_elapsed(delay);w.settle(&mut f,g.time());
        let ticks=w.start_fit(&f,&mut g,car,id,false,0).unwrap();assert_eq!(ticks,q.professional_ticks);assert_eq!(g.credits(),cash-p-q.labor);
        g.workshop_elapsed(ticks);w.settle(&mut f,g.time());
        assert_eq!(f.car(car).unwrap().drivetrain.unwrap().upgrade_grade(3),1);
        let catalog=Upgrade{target:3,grade:2}.id();
        let p=SpecialistWorkshop::order_quote(&g,model,catalog,false).unwrap().0;let cash=g.credits();let id=w.order(&mut g,model,catalog,false).unwrap();
        g.workshop_elapsed(7);w.settle(&mut f,g.time());
        let (_,q)=SpecialistWorkshop::quote_for_economy(model,catalog,DollarV1).unwrap();
        assert_eq!(w.start_fit(&f,&mut g,car,id,true,u32::MAX).unwrap(),q.self_ticks);
        assert_eq!(g.credits(),cash-p);
    }
    #[test]fn top_end_defaults_do_not_shift_existing_journal_part_ids(){
        let mut g=wallet();let mut f=Fleet::starter(ModelId::RearCoupe).unwrap();let mut w=SpecialistWorkshop::default();
        w.register(&f,1).unwrap();
        let old_count=Slot::defaults(ModelId::RearCoupe).iter().filter(|(s,_)|!matches!(s,Slot::Upgrade(24..=26))).count() as u16;
        let head=w.installed(&f,1).into_iter().find(|p|p.slot==Slot::Upgrade(24)).unwrap();
        assert_eq!(head.id,65000);
        let id=w.order(&mut g,ModelId::RearCoupe,374,false).unwrap();
        assert_eq!(id,old_count+1);
        g.workshop_elapsed(7);w.settle(&mut f,g.time());
        let ticks=w.start_fit(&f,&mut g,1,id,false,0).unwrap();
        g.workshop_elapsed(ticks);w.settle(&mut f,g.time());
        assert!(w.spares().iter().any(|p|p.id==head.id));
        assert_eq!(f.car(1).unwrap().drivetrain.unwrap().upgrade_grade(24),2);
        assert!(w.spares().iter().any(|p|p.catalog==372));
    }
    #[test]fn model_sized_upgrades_charge_once_and_retain_worn_stock(){
        let mut g=wallet();let mut f=Fleet::starter(ModelId::RearCoupe).unwrap();let mut w=SpecialistWorkshop::default();w.register(&f,1).unwrap();
        let other=f.buy(&mut g,ModelId::RearAutomatic as u16).unwrap();w.register(&f,other).unwrap();
        let starting=f.car(1).unwrap().drivetrain.unwrap();let other_before=f.car(other).unwrap().drivetrain.unwrap();let cash=g.credits();
        let part=Upgrade{target:3,grade:1};let id=part.id();let (material,q)=part.quote(ModelId::RearCoupe).unwrap();
        assert!(Upgrade{target:2,grade:1}.quote(ModelId::RearAutomatic).is_none());
        let stock=w.installed(&f,1).iter().find(|p|p.slot==Slot::Upgrade(3)).unwrap().id;
        let p=w.order(&mut g,ModelId::RearCoupe,id,false).unwrap();assert_eq!(g.credits(),cash-material);
        g.workshop_elapsed(7);w.settle(&mut f,g.time());
        assert_eq!(w.start_fit(&f,&mut g,other,p,false,0),Err(Error::Incompatible));
        let ticks=w.start_fit(&f,&mut g,1,p,false,0).unwrap();assert_eq!(g.credits(),cash-material-q.labor);
        g.workshop_elapsed(ticks);w.settle(&mut f,g.time());
        let updated=f.car(1).unwrap().drivetrain.unwrap();
        assert!(updated.race_spec().wheels.peak_mu>starting.race_spec().wheels.peak_mu);
        assert_eq!(updated.service_health(3),Some(1.));assert_eq!(f.car(other).unwrap().drivetrain.unwrap(),other_before);
        assert_eq!(w.spares().iter().find(|p|p.id==stock).unwrap().payload.condition(),starting.service_health(3).unwrap());
        let t=w.start_fit(&f,&mut g,1,stock,false,0).unwrap();g.workshop_elapsed(t);w.settle(&mut f,g.time());
        assert_eq!(f.car(1).unwrap().drivetrain.unwrap().service_health(3),starting.service_health(3));
    }
    #[test]fn reconditioning_scales_material_but_not_consumable_replacement(){
        use crate::driveline::GearboxFamily::*;
        for target in [0,1,12,16,18,23]{
            assert_eq!(SpecialistWorkshop::recondition_material(100,0.,target,Cvt),100);
            assert_eq!(SpecialistWorkshop::recondition_material(100,0.2,target,Cvt),100);
            assert_eq!(SpecialistWorkshop::recondition_material(100,0.6,target,Cvt),50);
            assert_eq!(SpecialistWorkshop::recondition_material(100,0.9,target,Cvt),35);
        }
        for target in [3,4,6,7,9,10]{assert_eq!(SpecialistWorkshop::recondition_material(100,0.9,target,Cvt),100);}
        assert_eq!(SpecialistWorkshop::recondition_material(100,0.9,2,Manual),100);
        assert_eq!(SpecialistWorkshop::recondition_material(100,0.9,2,Cvt),35);
    }
    #[test]fn dollar_partial_service_prices_only_condition_sized_rebuilds(){
        use crate::economy::EconomyVersion::{DollarV1,LegacyCredits};
        use crate::driveline::GearboxFamily::Cvt;
        let fit=FitQuote{labor:950,professional_ticks:4,self_ticks:7,expertise_required:3};
        let (material,quote)=SpecialistWorkshop::service_cash_quote(2400,fit,0.8,0,Cvt,DollarV1);
        assert!((599..=601).contains(&material));assert!((292..=293).contains(&quote.labor));
        assert_eq!((quote.professional_ticks,quote.self_ticks,quote.expertise_required),(4,7,3));
        let legacy=SpecialistWorkshop::service_cash_quote(2400,fit,0.8,0,Cvt,LegacyCredits);
        assert_eq!(legacy.0,840);assert_eq!(legacy.1.labor,950);
        for target in [3,4,6,7,9,10]{
            let (m,q)=SpecialistWorkshop::service_cash_quote(420,fit,0.8,target,Cvt,DollarV1);
            assert_eq!((m,q.labor),(420,950));
        }
        let (m,q)=SpecialistWorkshop::service_cash_quote(2400,fit,0.,0,Cvt,DollarV1);
        assert_eq!((m,q.labor),(2400,950));
    }
    #[test]fn service_preserves_part_grade_and_is_timed_and_paid(){
        let mut g=wallet();let mut f=Fleet::starter(ModelId::RearAutomatic).unwrap();let mut w=SpecialistWorkshop::default();w.register(&f,1).unwrap();
        let b=f.buy(&mut g,ModelId::RearCoupe as u16).unwrap();
        let initial=g.credits();let d=f.car(1).unwrap().drivetrain.unwrap();
        let grade=d.gears().transmission.converter.rating_nm;
        let (material,q)=w.service_quote(&f,&g,1,18).unwrap();
        assert!(w.start_service(&f,&mut g,1,18,true,0).is_err());assert_eq!(g.credits(),initial);
        let ticks=w.start_service(&f,&mut g,1,18,false,0).unwrap();
        assert_eq!(g.credits(),initial-material-q.labor);
        assert_eq!(w.start_service(&f,&mut g,1,18,false,0),Err(Error::Busy));
        assert!(!w.available_for_race(1)&&w.available_for_race(b));
        g.workshop_elapsed(ticks-1);w.settle(&mut f,g.time());assert_eq!(f.car(1).unwrap().drivetrain.unwrap().service_health(18),d.service_health(18));
        g.workshop_elapsed(1);w.settle(&mut f,g.time());
        let healed=f.car(1).unwrap().drivetrain.unwrap();assert_eq!(healed.service_health(18),Some(1.));assert_eq!(healed.gears().transmission.converter.rating_nm,grade);
        assert_eq!(healed.condition().fuel_l,d.condition().fuel_l);assert_eq!(healed.service_health(2),d.service_health(2));
        assert!(w.service_quote(&f,&g,1,18).is_none());
    }
    #[test]fn paid_specialist_delivery_fit_and_old_part_reuse(){
        let mut g=wallet();let mut f=Fleet::default();let a=f.buy(&mut g,ModelId::RearAutomatic as u16).unwrap();let b=f.buy(&mut g,ModelId::RearCoupe as u16).unwrap();
        let mut w=SpecialistWorkshop::default();let initial=g.credits();
        assert_eq!(w.order(&mut g,ModelId::RearCoupe,158,false),Err(Error::Incompatible));assert_eq!(g.credits(),initial);
        let p=w.order(&mut g,ModelId::RearAutomatic,158,true).unwrap();assert_eq!(g.credits(),initial-113);
        assert_eq!(w.start_fit(&f,&mut g,a,p,false,0),Err(Error::Unavailable));
        g.workshop_elapsed(2);w.settle(&mut f,g.time());
        assert_eq!(w.start_fit(&f,&mut g,b,p,false,0),Err(Error::Incompatible));
        assert_eq!(w.start_fit(&f,&mut g,a,p,true,0),Err(Error::Expertise));
        w.register(&f,a).unwrap();
        let d=f.drive_mut(a).unwrap();d.gears_mut().transmission.converter.health=0.64;d.gears_mut().transmission.internal_health=0.88;
        let stock=w.installed(&f,a).into_iter().find(|p|p.slot==Slot::Converter).unwrap();
        let ticks=w.start_fit(&f,&mut g,a,p,false,0).unwrap();assert_eq!(ticks,6);assert_eq!(g.credits(),initial-121);
        assert!(!w.available_for_race(a)&&w.available_for_race(b));
        f.switch(&mut g,b).unwrap();g.workshop_elapsed(ticks);w.settle(&mut f,g.time());
        assert_eq!(f.active().id,b);let gears=f.car(a).unwrap().drivetrain.unwrap().gears();
        assert_eq!(gears.transmission.converter.rating_nm,850.);assert_eq!(gears.transmission.internal_health,0.88);
        assert_eq!(w.spares().iter().find(|x|x.id==stock.id).unwrap().payload.condition(),0.64);
        let ticks=w.start_fit(&f,&mut g,a,stock.id,true,6).unwrap();assert!(!w.available_for_race(a)&&!w.available_for_race(b));assert_eq!(g.credits(),initial-121);
        g.workshop_elapsed(ticks);w.settle(&mut f,g.time());
        assert_eq!(f.car(a).unwrap().drivetrain.unwrap().gears().transmission.converter.health,0.64);
        assert!(w.available_for_race(a)&&w.available_for_race(b));assert_eq!(w.spares().iter().find(|x|x.id==p).unwrap().payload.condition(),1.);
    }
}

#[cfg(test)]
mod safety_tests {
    use super::*;
    #[test]
    fn qualified_safety_parts_apply_only_to_their_model() {
        use RunningPartKind::*;
        for id in ModelId::ALL.into_iter().skip(1) {
            let mut d=PlatformDrive::new(id).unwrap();
            let start=d.race_spec();
            assert_eq!(d.safety_missing(7),31);
            assert!(d.fit_chassis(RaceCage));assert!(d.fit_chassis(RaceSeat));assert!(d.fit_chassis(RaceHarness));
            assert_eq!(d.safety_missing(5),0);assert_eq!(d.safety_missing(7),24);
            assert!(d.fit_chassis(FuelCell));assert!(d.fit_chassis(DragParachute));
            assert_eq!(d.safety_missing(7),0);
            let c=d.race_spec();assert_eq!(d.tank_capacity(),12.);assert_eq!(c.wheels.fuel_l,12.);assert_eq!(c.wheels.parachute_cda,4.2);
            assert!((c.wheels.mass_kg-start.wheels.mass_kg-(38.-7.+2.+4.+8.-18.*crate::chassis::FUEL_KG_L)).abs()<0.01);
            let before=d.race_spec();assert!(d.fit_chassis(StrippedInterior));
            assert!((d.race_spec().wheels.mass_kg-before.wheels.mass_kg+48.).abs()<0.01);
            d.restore();assert_eq!(d.safety_missing(7),0);assert_eq!(d.race_spec().wheels.fuel_l,12.);
            assert!(SpecialistWorkshop::quote(id,RaceCage as u16).is_some());
        }
        assert!(SpecialistWorkshop::quote(ModelId::CivicLegacy,RaceCage as u16).is_none());
    }
}
