//! Seeded rolling shelf for the F playtest; all prices are illustrative.
pub const SLOTS: usize = 4;
pub const CAR_ID: u8 = 6;
pub const BRAKE_ID:u8=7;
pub const REFRESH_COST: u32 = 8;
const PRICES: [u32; 7] = [49,38,23,18,10,96,25];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Listing { pub id: u8, pub price: u32, pub clutch_kind:u8, pub clutch_health:u8, pub running_kind:u8, pub running_health:u8 }
impl Listing {
    pub fn part_price(self)->u32{
        if let Some(kind)=crate::f_garage::RunningPartKind::from_id(self.running_kind.into()) {
            return (kind.price(self.price)*u32::from(self.running_health)/100).max(3);
        }
        if self.id!=3{return self.price;}
        let kind=crate::f_garage::ClutchKind::from_id(self.clutch_kind.into()).unwrap();
        (kind.price(self.price)*u32::from(self.clutch_health)/100).max(3)
    }
}

pub struct Market { slots: [Option<Listing>; SLOTS], tick: usize, rng: u32, running:bool, induction:bool }

impl Market {
    pub fn new(seed: u32) -> Self {
        Self::for_model(seed,false)
    }
    pub fn for_model(seed:u32,running:bool)->Self {
        Self::with_induction(seed,running,false)
    }
    pub fn with_induction(seed:u32,running:bool,induction:bool)->Self{
        let mut m = Self {slots:[None;SLOTS],tick:0,rng:seed ^ 0xa511e9b3,running,induction};
        if m.rng == 0 {m.rng=1;}
        for _ in 0..SLOTS {m.rotate(None,false);}
        m
    }
    pub fn listing(&self, slot: usize) -> Option<Listing> {
        self.slots.get(slot).copied().flatten()
    }
    pub fn remove(&mut self, slot: usize) {
        if let Some(s)=self.slots.get_mut(slot) {*s=None;}
    }
    fn rand(&mut self) -> u32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng
    }
    /// Replaces at most one listing. Bias toward the weakest compatible
    /// component, without reserving a slot or ensuring availability.
    pub fn rotate(&mut self, weak: Option<usize>, owns_second: bool) {self.rotate_weighted(weak,owns_second,1);}
    pub fn rotate_weighted(&mut self, weak: Option<usize>, owns_second: bool, car_weight:usize) {
        let slot = self.tick % SLOTS;
        self.tick = self.tick.wrapping_add(1);
        if self.rand() % 8 == 0 { self.slots[slot]=None; return; }
        let mut pool=Vec::new();
        for (i,&price) in PRICES.iter().enumerate() {
            let id=1+i as u8;
            if (id==BRAKE_ID&&!self.running) || (id==CAR_ID && owns_second) ||
                self.slots.iter().flatten().any(|s|s.id==id) {continue;}
            let weight=if i==5 {car_weight} else if weak==Some(i) {5} else {3};
            pool.extend(std::iter::repeat_n(Listing{id,price,clutch_kind:1,clutch_health:100,running_kind:0,running_health:100}, weight));
        }
        if !pool.is_empty() {
            let pick=self.rand() as usize%pool.len();
            let mut listing=pool[pick];
            // Derive detail from the already-selected RNG state, without an extra
            // draw: historical slot IDs, prices and replay events remain stable.
            if listing.id==3 {
                let detail=self.rng.rotate_left(13)^((self.tick as u32).wrapping_mul(0x9e3779b9));
                listing.clutch_kind=match detail%8{0=>3,1..=3=>2,_=>1};
                listing.clutch_health=if (detail>>8)%3==0{45+((detail>>16)%48) as u8}else{100};
            }
            if self.running && matches!(listing.id,4|BRAKE_ID){
                let detail=self.rng.rotate_left(7)^((self.tick as u32).wrapping_mul(0x9e3779b9));
                let variant=match detail%12{0=>3,1..=3=>2,4..=6=>1,_=>0};
                listing.running_kind=if listing.id==BRAKE_ID{5}else{1}+variant;
                listing.running_health=if (detail>>8)%3==0{48+((detail>>16)%45) as u8}else{100};
            }
            if self.induction&&self.tick>SLOTS&&(self.rng.rotate_left(5)^self.tick as u32)%9==0&&!self.slots.iter().flatten().any(|s|s.id==8){
                listing.id=8;listing.price=28;listing.clutch_kind=1;listing.clutch_health=100;
                let detail=self.rng.rotate_left(9)^((self.tick as u32).wrapping_mul(0x9e3779b9));
                listing.running_kind=match detail%8{0=>12,1..=3=>11,_=>10};
                listing.running_health=if (detail>>8)%3==0{55+((detail>>16)%38) as u8}else{100};
            }
            self.slots[slot]=Some(listing);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seeded_rotation_changes_at_most_one_slot() {
        let mut a=Market::new(123);
        let mut b=Market::new(123);
        let mut ever_car=false;
        for i in 0..30 {
            let before=a.slots;
            a.rotate(Some(i%5),false);
            b.rotate(Some(i%5),false);
            assert_eq!(a.slots,b.slots);
            assert!(before.iter().zip(a.slots).filter(|(x,y)| **x!=*y).count()<=1);
            ever_car |= a.slots.iter().flatten().any(|s|s.id==CAR_ID);
        }
        assert!(ever_car);
        assert_ne!(Market::new(123).slots, Market::new(456).slots);
    }
}
