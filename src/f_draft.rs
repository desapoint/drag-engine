//! Run-local reward offers. The caller provides eligible cards for each offer.
//! The current reward model supplies rarity weights for ownership-eligible variants.
use std::collections::{BTreeSet,BTreeMap};

pub type CardId = u16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limits { pub choices: usize, pub bans: u8, pub rerolls: u8 }
pub const BASE_LIMITS: Limits = Limits { choices: 3, bans: 3, rerolls: 1 };

#[derive(Debug, Eq, PartialEq)]
pub enum Error { OfferPending, NoOffer, NoCharges, NotOffered, EmptyPool, LastChoice }

struct Offer { pool: Vec<CardId>, visible: Vec<CardId> }
pub struct Draft {
    seed: u64,
    draw_no: u64,
    limits: Limits,
    banned: BTreeSet<CardId>,
    bans_used: u8,
    rerolls_used: u8,
    offer: Option<Offer>,
    grouped: bool,
    weights:Option<BTreeMap<CardId,u32>>,
}

impl Draft {
    pub fn new(seed: u64, limits: Limits) -> Self {
        Self { seed, draw_no: 0, limits, banned: BTreeSet::new(), bans_used: 0, rerolls_used: 0, offer: None, grouped:false,weights:None }
    }
    pub fn prefer_families(&mut self){self.grouped=true;}
    pub fn set_weights(&mut self,weights:&[(CardId,u32)]){self.weights=Some(weights.iter().copied().filter(|&(_,w)|w>0).collect());}
    fn identity(&self,id:CardId)->CardId{if self.weights.is_some(){crate::card_rewards::base_id(id)}else{id}}
    pub fn is_banned(&self,id:CardId)->bool{self.banned.contains(&self.identity(id))}
    pub fn limits(&self) -> Limits { self.limits }
    pub fn set_limits(&mut self, limits: Limits) { self.limits = limits; }
    pub fn bans_left(&self) -> u8 { self.limits.bans.saturating_sub(self.bans_used) }
    pub fn rerolls_left(&self) -> u8 { self.limits.rerolls.saturating_sub(self.rerolls_used) }
    pub fn visible(&self) -> Option<&[CardId]> { self.offer.as_ref().map(|o| o.visible.as_slice()) }
    pub fn open(&mut self, eligible: &[CardId]) -> Result<&[CardId], Error> {
        if self.offer.is_some() { return Err(Error::OfferPending); }
        let pool = self.available(eligible);
        if pool.is_empty() || self.limits.choices == 0 { return Err(Error::EmptyPool); }
        let visible = self.draw(pool.clone());
        let view = self.offer.insert(Offer { pool, visible });
        Ok(&view.visible)
    }
    pub fn ban(&mut self, card: CardId) -> Result<(), Error> {
        if self.bans_left() == 0 { return Err(Error::NoCharges); }
        let identity=self.identity(card);
        let offer = self.offer.as_mut().ok_or(Error::NoOffer)?;
        let position = offer.visible.iter().position(|&c| c == card).ok_or(Error::NotOffered)?;
        // Never consume a ban and strand the reward when the fixture pool is exhausted.
        if offer.visible.len() == 1 { return Err(Error::LastChoice); }
        offer.visible.remove(position);
        self.banned.insert(identity);
        self.bans_used += 1;
        Ok(())
    }
    pub fn reroll(&mut self) -> Result<&[CardId], Error> {
        if self.rerolls_left() == 0 { return Err(Error::NoCharges); }
        let current = self.offer.as_ref().ok_or(Error::NoOffer)?;
        let pool = self.available(&current.pool);
        if pool.is_empty() || self.limits.choices == 0 { return Err(Error::EmptyPool); }
        let visible = self.draw(pool);
        self.rerolls_used += 1;
        let view = self.offer.as_mut().expect("verified open offer");
        view.visible = visible;
        Ok(&view.visible)
    }
    pub fn choose(&mut self, card: CardId) -> Result<CardId, Error> {
        if !self.visible().ok_or(Error::NoOffer)?.contains(&card) { return Err(Error::NotOffered); }
        self.offer = None;
        Ok(card)
    }
    fn available(&self, pool: &[CardId]) -> Vec<CardId> {
        let distinct: BTreeSet<_> = pool.iter().filter(|c| !self.banned.contains(&self.identity(**c))).copied().collect();
        distinct.into_iter().collect()
    }
    fn draw(&mut self, mut pool: Vec<CardId>) -> Vec<CardId> {
        fn mix(mut x: u64) -> u64 {
            x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
            x ^ (x >> 31)
        }
        let mut sequence = self.seed.wrapping_add(self.draw_no.wrapping_mul(0x9e3779b97f4a7c15));
        self.draw_no = self.draw_no.wrapping_add(1);
        if let Some(weights)=self.weights.as_ref(){
            let mut visible=Vec::new();
            while !pool.is_empty()&&visible.len()<self.limits.choices{
                sequence=sequence.wrapping_add(0x9e3779b97f4a7c15);
                // Choose a card identity first, then its legal rarity
                // variant. An extra promotion possibility never gives a
                // card identity extra tickets in the draw.
                let mut bases=BTreeMap::<u16,u32>::new();
                for &id in &pool{
                    let base=crate::card_rewards::base_id(id);
                    let weight=weights.get(&id).copied().unwrap_or(1);
                    bases.entry(base).and_modify(|w|*w=(*w).max(weight)).or_insert(weight);
                }
                let total=bases.values().map(|&w|u64::from(w)).sum::<u64>();
                let mut roll=mix(sequence)%total;
                let mut base=*bases.keys().next().unwrap();
                for (&id,&w) in &bases{let w=u64::from(w);if roll<w{base=id;break}roll-=w;}
                let variants=pool.iter().copied().filter(|&id|crate::card_rewards::base_id(id)==base).collect::<Vec<_>>();
                let subtotal=variants.iter().map(|id|u64::from(weights.get(id).copied().unwrap_or(1))).sum::<u64>();
                let mut roll=mix(sequence^0x67af03c1a58dda2d)%subtotal;
                let mut chosen=variants[0];
                for &id in &variants{let w=u64::from(weights.get(&id).copied().unwrap_or(1));if roll<w{chosen=id;break}roll-=w;}
                visible.push(chosen);let base=crate::card_rewards::base_id(chosen);
                pool.retain(|&id|crate::card_rewards::base_id(id)!=base);
            }
            return visible
        }
        let n = self.limits.choices.min(pool.len());
        for i in 0..n {
            sequence = sequence.wrapping_add(0x9e3779b97f4a7c15);
            let new_families=if self.grouped {
                (i..pool.len()).filter(|&j| !pool[..i].iter().any(|&k| k.saturating_sub(9)/3==pool[j].saturating_sub(9)/3)).collect::<Vec<_>>()
            } else {Vec::new()};
            let j=if new_families.is_empty(){i+(mix(sequence)%(pool.len()-i) as u64) as usize}
                else{new_families[(mix(sequence)%new_families.len() as u64) as usize]};
            pool.swap(i,j);
        }
        pool.truncate(n);
        pool
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const POOL: [CardId; 7] = [8, 5, 1, 3, 2, 4, 4];

    #[test]
    fn ban_shrinks_current_offer_only_and_does_not_leak_into_new_run() {
        let mut d = Draft::new(9, BASE_LIMITS);
        let first = d.open(&POOL).unwrap().to_vec();
        let blocked = first[0];
        d.ban(blocked).unwrap();
        assert_eq!(d.visible(), Some(&first[1..]));
        assert_eq!(d.choose(blocked), Err(Error::NotOffered));
        d.choose(first[1]).unwrap();
        assert_eq!(d.choose(first[1]), Err(Error::NoOffer));
        let next = d.open(&POOL).unwrap();
        assert_eq!(next.len(), 3);
        assert!(!next.contains(&blocked));
        let mut new = Draft::new(9, BASE_LIMITS);
        assert_eq!(new.open(&POOL).unwrap(), first);
        assert_eq!(new.bans_left(), 3);
    }
    #[test]
    fn changes_to_limits_are_independent_and_reroll_is_seeded() {
        let sequence = |pool: &[CardId]| {
            let mut d = Draft::new(76, BASE_LIMITS);
            d.open(pool).unwrap();
            let second = d.reroll().unwrap().to_vec();
            assert_eq!(d.reroll(), Err(Error::NoCharges));
            d.set_limits(Limits { choices: 4, bans: 5, rerolls: 2 });
            assert_eq!(d.bans_left(), 5);
            assert_eq!(d.reroll().unwrap().len(), 4);
            assert_eq!(d.rerolls_left(), 0);
            second
        };
        let mut reversed = POOL;
        reversed.reverse();
        assert_eq!(sequence(&POOL), sequence(&reversed));
    }
    #[test]
    fn variant_count_does_not_bias_identity_and_ban_covers_all_rarities(){
        let pool=[1,201,301,2,3,4,5];let weights=pool.map(|id|(id,1));
        let mut count=0;
        for seed in 0..500{
            let mut d=Draft::new(seed,BASE_LIMITS);d.set_weights(&weights);
            let first=d.open(&pool).unwrap().to_vec();
            if crate::card_rewards::base_id(first[0])==1{count+=1;}
            assert_eq!(first.iter().map(|&id|crate::card_rewards::base_id(id)).collect::<BTreeSet<_>>().len(),3);
            if let Some(&same)=first.iter().find(|&&id|crate::card_rewards::base_id(id)==1){d.ban(same).unwrap();assert!(d.is_banned(301));}else{d.ban(first[0]).unwrap();}
            let rerolled=d.reroll().unwrap().to_vec();assert!(rerolled.iter().all(|&id|!d.is_banned(id)));
            assert_eq!(rerolled.len(),3);
        }
        assert!((70..130).contains(&count),"equal weight identity 1 first slots: {count}");
    }
    #[test]
    fn small_pools_and_invalid_actions_do_not_consume_bans() {
        let mut d = Draft::new(0, BASE_LIMITS);
        assert_eq!(d.open(&[]), Err(Error::EmptyPool));
        assert_eq!(d.open(&[8, 8]), Ok(&[8][..]));
        assert_eq!(d.open(&POOL), Err(Error::OfferPending));
        assert_eq!(d.ban(1), Err(Error::NotOffered));
        assert_eq!(d.ban(8), Err(Error::LastChoice));
        assert_eq!(d.bans_left(), 3);
    }
}
