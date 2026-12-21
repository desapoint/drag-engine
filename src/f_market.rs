//! Seeded rolling shelf for the F playtest; all prices are illustrative.
pub const SLOTS: usize = 4;
pub const CAR_ID: u8 = 6;
pub const REFRESH_COST: u32 = 8;
const PRICES: [u32; 6] = [49,38,23,18,10,96];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Listing { pub id: u8, pub price: u32 }

pub struct Market { slots: [Option<Listing>; SLOTS], tick: usize, rng: u32 }

impl Market {
    pub fn new(seed: u32) -> Self {
        let mut m = Self {slots:[None;SLOTS],tick:0,rng:seed ^ 0xa511e9b3};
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
    pub fn rotate(&mut self, weak: Option<usize>, owns_second: bool) {
        let slot = self.tick % SLOTS;
        self.tick = self.tick.wrapping_add(1);
        if self.rand() % 8 == 0 { self.slots[slot]=None; return; }
        let mut pool=Vec::new();
        for (i,&price) in PRICES.iter().enumerate() {
            let id=1+i as u8;
            if (id==CAR_ID && owns_second) ||
                self.slots.iter().flatten().any(|s|s.id==id) {continue;}
            let weight=if i==5 {1} else if weak==Some(i) {5} else {3};
            pool.extend(std::iter::repeat_n(Listing{id,price}, weight));
        }
        if !pool.is_empty() { self.slots[slot]=Some(pool[self.rand() as usize%pool.len()]); }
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
