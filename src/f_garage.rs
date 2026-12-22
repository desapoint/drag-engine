//! Run-local garage rules. All balance values are supplied by the caller.
use crate::race::CarSpec;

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
pub enum ClutchKind { Standard=1, Reinforced=2, OtherGearbox=3 }
impl ClutchKind {
    pub fn from_id(id:u32)->Option<Self>{match id{1=>Some(Self::Standard),2=>Some(Self::Reinforced),3=>Some(Self::OtherGearbox),_=>None}}
    pub fn compatible(self)->bool { self!=Self::OtherGearbox }
    pub fn capacity_nm(self)->u32{match self{Self::Standard=>180,Self::Reinforced=>250,Self::OtherGearbox=>320}}
    pub fn price(self,base:u32)->u32{match self{Self::Standard=>base,Self::Reinforced=>base+8,Self::OtherGearbox=>base+19}}
    pub fn wear_reduction(self)->u8{if self==Self::Reinforced{3}else{0}}
    fn loss_scale(self)->f32{ClutchKind::Standard.capacity_nm() as f32/self.capacity_nm() as f32}
    pub fn engagement_lag(self)->f32{if self==Self::Reinforced{0.025}else{0.}}
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClutchPart { pub id:u16, pub kind:ClutchKind, pub health:u8 }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClutchOrder { pub part:ClutchPart, pub ready_at:u64 }
const MAX_CLUTCH_INVENTORY:usize=512;


#[derive(Debug, Eq, PartialEq)]
pub enum Error { InvalidPolicy, InEvent, InsufficientCredits, NoReplacement, InventoryFull }

pub struct Garage {
    policy: Policy,
    credits: u32,
    now: u64,
    health: [u8; COMPONENTS],
    stock: [u16; COMPONENTS],
    orders: Vec<Order>,
    in_event: bool,
    fitted_clutch:ClutchPart, parked_clutch:ClutchPart,
    clutch_spares:Vec<ClutchPart>, clutch_orders:Vec<ClutchOrder>, next_clutch_id:u32,

}

impl Garage {
    pub fn new(policy: Policy) -> Result<Self, Error> {
        if policy.job_ticks == 0 || policy.job_ticks >= policy.ticks_per_day
            || policy.service_ticks == 0 || policy.service_ticks >= policy.ticks_per_day
            || policy.express_ticks == 0 || policy.express_ticks >= policy.standard_ticks
        {
            return Err(Error::InvalidPolicy);
        }
        Ok(Self { policy, credits: policy.starting_credits, now: 0, health: [100; COMPONENTS],
            stock: [0; COMPONENTS], orders: Vec::new(), in_event: false,
            fitted_clutch:ClutchPart{id:1,kind:ClutchKind::Standard,health:100},
            parked_clutch:ClutchPart{id:2,kind:ClutchKind::Standard,health:100},
            clutch_spares:Vec::new(),clutch_orders:Vec::new(),next_clutch_id:3 })
    }
    pub fn credits(&self) -> u32 { self.credits }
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
        self.clutch_spares.len()+self.clutch_orders.len()<MAX_CLUTCH_INVENTORY && self.next_clutch_id<=u16::MAX as u32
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
        let removed=self.fitted_clutch();
        self.clutch_spares.push(removed);
        self.fitted_clutch=next;
        self.health[Component::Clutch as usize]=next.health;
        self.advance(self.policy.service_ticks);Ok(())
    }
    pub fn clutch_resale(&self,id:u16)->Option<u32>{
        self.clutch_spares.iter().find(|p|p.id==id).map(|p|{
            let full=p.kind.price(self.policy.prices[Component::Clutch as usize])/2;
            3+(full.saturating_sub(3))*u32::from(p.health)/100
        })
    }
    pub fn sell_clutch(&mut self,id:u16)->Result<(),Error>{
        self.ensure_free()?;
        let price=self.clutch_resale(id).ok_or(Error::NoReplacement)?;
        self.clutch_spares.retain(|p|p.id!=id);
        self.award(price);Ok(())
    }
    pub fn healthy_clutch_lag(&self)->f32 {self.fitted_clutch.kind.engagement_lag()}
    pub fn clutch_wear(&self)->u8{self.policy.wear_per_pass[Component::Clutch as usize].saturating_sub(self.fitted_clutch.kind.wear_reduction())}
    pub fn service_ticks(&self)->u32{self.policy.service_ticks}
    pub fn can_start_pass(&self) -> bool { self.health.iter().all(|&x| x > 0) }
    pub fn current_setup(&self, healthy: CarSpec) -> Option<CarSpec> {
        if !self.can_start_pass() { return None; }
        let wear = |c| 1. - self.condition(c) as f32 / 100.;
        // Simplified mapping; wear doesn't mutate or re-rank the healthy setup.
        Some(CarSpec {
            drive: healthy.drive * (1. - 0.20 * wear(Component::Engine)
                - 0.12 * wear(Component::Clutch) * self.fitted_clutch.kind.loss_scale() - 0.07 * wear(Component::Fluids)),
            grip: healthy.grip - 0.10 * wear(Component::Tires),
            shift_lag: healthy.shift_lag + 0.10 * wear(Component::Gearbox),
            ..healthy
        })
    }
    pub fn record_pass(&mut self) {
        self.record_pass_with([0;COMPONENTS]);
    }
    pub fn record_pass_with(&mut self, extra:[u8;COMPONENTS]) {
        let mut policy_wear=self.policy.wear_per_pass;
        policy_wear[Component::Clutch as usize]=self.clutch_wear();
        for (i,(state, wear)) in self.health.iter_mut().zip(policy_wear).enumerate() {
            let wear=wear.saturating_add(extra[i]);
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
    /// One rescue kit restores all components without touching supplies or time.
    pub fn emergency_restore(&mut self) -> bool {
        if self.health.iter().all(|&v|v==100) {return false;}
        self.health.fill(100);
        true
    }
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
        let surcharge = if express { self.policy.express_cost } else { 0 };
        let delay = if express { self.policy.express_ticks } else { self.policy.standard_ticks };
        (self.policy.prices[component as usize].saturating_add(surcharge), delay)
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
        self.ensure_free()?;
        let i = component as usize;
        self.stock[i] = self.stock[i].checked_sub(1).ok_or(Error::NoReplacement)?;
        self.health[i] = 100;
        self.advance(self.policy.service_ticks);
        Ok(())
    }
    /// Quick service only: event controls the length of the available window.
    pub fn pit_service(&mut self, component: Component, remaining: u32) -> Result<u32,Error> {
        if !self.in_event || !matches!(component,Component::Tires|Component::Fluids) ||
            remaining < self.policy.service_ticks {return Err(Error::InEvent);}
        let i=component as usize;
        self.stock[i]=self.stock[i].checked_sub(1).ok_or(Error::NoReplacement)?;
        self.health[i]=100;
        self.advance(self.policy.service_ticks);
        Ok(remaining-self.policy.service_ticks)
    }
    fn ensure_free(&self) -> Result<(), Error> {
        if self.in_event { Err(Error::InEvent) } else { Ok(()) }
    }
    fn advance(&mut self, ticks: u32) {
        self.now = self.now.saturating_add(u64::from(ticks));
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
    fn fixture() -> Garage {
        Garage::new(Policy { starting_credits: 20, job_credits: 15, job_ticks: 2,
            ticks_per_day: 8, service_ticks: 1, prices: [60, 50, 25, 20, 10],
            standard_ticks: 16, express_ticks: 8, express_cost: 15,
            wear_per_pass: [10, 3, 35, 8, 2] }).unwrap()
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
        assert!(g.current_setup(crate::civic::STOCK).unwrap().drive>worn.drive);
        let mut parked=[100;5];g.swap_condition(&mut parked);assert_eq!(g.fitted_clutch().id,2);
        g.swap_condition(&mut parked);assert_eq!(g.fitted_clutch(),spare);
        g.record_pass();assert_eq!(g.fitted_clutch().health,65);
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
