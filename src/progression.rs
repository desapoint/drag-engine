//! Versioned, platform-independent progression for a single-route, 24-pass career.
pub const PARTS: [(&str, [f32; 4]); 7] = [
    ("Street tune", [0.09, 0.0, 0.0, 0.0]),
    ("Drag radials", [0.0, 0.11, 0.0, 0.0]),
    ("Shift light", [0.0, 0.0, 220.0, 0.0]),
    ("Launch control", [0.0, 0.0, 0.0, 0.13]),
    ("Weight cut", [0.05, 0.06, 0.0, 0.0]),
    ("Tuned intake", [0.07, 0.0, 60.0, 0.0]),
    ("Clutch pack", [0.03, 0.0, 85.0, 0.075]),
];
pub const RIVALS: [f32; 24] = [
    15.0, 14.85, 14.60, 14.50, 14.40, 14.25,
    14.22, 14.15, 14.07, 13.99, 13.90, 13.82,
    13.78, 13.70, 13.62, 13.54, 13.48, 13.42,
    13.37, 13.32, 13.27, 13.22, 13.17, 13.12,
];
pub const RIVAL_NAMES: [&str; 24] = [
    "Kite", "Patch", "Switch", "Relay", "Signal", "Sparrow",
    "Slip", "Harbor", "Driftwood", "Marker", "Boreal", "Breakwater",
    "Junction", "Boiler", "Copper", "Crane", "Forge", "Carbon",
    "Vector", "Floodlight", "Specter", "Wedge", "Ion", "The Warden",
];
pub const DISTRICTS: [&str; 4] = ["City Strip", "Harbor Road", "Foundry Mile", "Floodlight Finals"];
const NUM_PICKS: usize = RIVALS.len() - 1;
pub const PERK_COST: u32 = 20;
pub const MAX_PERK: u32 = 5;
pub const SPONSOR_BONUS: u32 = 12;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Campaign {
    /// 0: ready for a race, 1: draft, 2: lost, 3: circuit clear, 4: choose a fork.
    pub state: u32,
    pub round: u32,
    pub car: u32,
    pub chips: u32,
    pub rerolls: u32,
    pub perk_rank: u32,
    seed: u32,
    redraw: u32,
    branch: u32,
    picks: [Option<u32>; NUM_PICKS],
}

impl Campaign {
    pub fn new(seed: u32, car: u32) -> Self {
        Self {
            state: 0, round: 0, car, chips: 0, rerolls: 1, perk_rank: 0,
            seed, redraw: 0, branch: 0, picks: [None; NUM_PICKS],
        }
    }

    fn fork(round: u32) -> bool { matches!(round, 3 | 9 | 15 | 21) }

    pub fn branch_options(&self) -> [(&'static str, f32, f32); 2] {
        const PAIRS: [[(&str, f32); 2]; 4] = [
            [("Side Street / Beacon", 1.035), ("Service Road / Spark", 0.970)],
            [("Dock Straight / Anchorage", 1.030), ("Pier Dash / Tidal", 0.965)],
            [("Mill Lane / Grit", 1.040), ("Rail Cut / Ember", 0.975)],
            [("Outer Loop / Halogen", 1.030), ("Short Cut / Neon", 0.965)],
        ];
        let raw = self.seed ^ self.round.wrapping_mul(0x9e37_79b9);
        let mix = (raw ^ (raw >> 16)).wrapping_mul(0x45d9_f3b);
        let jitter = ((mix >> 24) % 5) as f32 * 0.02;
        let base = RIVALS[self.round.min(RIVALS.len() as u32 - 1) as usize];
        let [(safer, a), (riskier, b)] = PAIRS[self.district() as usize];
        [(safer, base + 0.22 + jitter, a), (riskier, base - 0.03 + jitter, b)]
    }

    pub fn choose_branch(&mut self, index: u32) -> bool {
        if self.state != 4 || index > 1 { return false; }
        self.branch = index + 1;
        self.state = 0;
        true
    }

    pub fn rival_name(&self) -> &'static str {
        if self.branch != 0 { self.branch_options()[(self.branch - 1) as usize].0 }
        else { RIVAL_NAMES[self.round.min(RIVALS.len() as u32 - 1) as usize] }
    }

    pub fn rival_et(&self) -> f32 {
        if self.branch != 0 { self.branch_options()[(self.branch - 1) as usize].1 }
        else { RIVALS[self.round.min(RIVALS.len() as u32 - 1) as usize] }
    }

    pub fn surface_grip(&self) -> f32 {
        if self.branch != 0 { return self.branch_options()[(self.branch - 1) as usize].2; }
        if self.round == 0 || self.round as usize == NUM_PICKS { return 1.0; }
        let raw = self.seed.wrapping_mul(0x85eb_ca6b) ^ self.round.wrapping_mul(0x9e37_79b9);
        [0.985, 0.995, 1.005, 1.015][(raw >> 30) as usize]
    }

    pub fn district(&self) -> u32 { (self.round / 6).min(3) }

    /// A negative ET represents a foul; timed near-losses still pay a small reward.
    pub fn report(&mut self, won: bool, et: f32) -> bool {
        if self.state != 0 || !et.is_finite() || (won && et <= 0.0) {
            return false;
        }
        let final_race = self.round as usize + 1 == RIVALS.len();
        let prize = if won {
            10 + 3 * self.round + if final_race { 12 } else if self.branch == 2 { 8 } else { 0 }
        } else if et > 0.0 && et <= self.rival_et() + 1.25 {
            3
        } else {
            0
        };
        self.chips = self.chips.saturating_add(prize);
        self.state = match (won, final_race) {
            (false, _) => 2,
            (true, true) => 3,
            (true, false) => 1,
        };
        true
    }

    /// Distinct card IDs. Read only while a draft is open.
    pub fn offers(&self) -> [u32; 3] {
        let mut pool = [0, 1, 2, 3, 4, 5, 6];
        let mut rng = self.seed.wrapping_add(0x9e37_79b9_u32.wrapping_mul(self.round + 1));
        let mut offer = [0; 3];
        for (i, item) in offer.iter_mut().enumerate() {
            rng = rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let j = i + (rng >> 8) as usize % (pool.len() - i);
            pool.swap(i, j);
            *item = pool[i];
        }
        if self.redraw == 0 { offer } else { [pool[3], pool[4], pool[5]] }
    }

    pub fn reroll(&mut self) -> bool {
        if self.state != 1 || self.rerolls == 0 {
            return false;
        }
        self.rerolls -= 1;
        self.redraw = 1;
        true
    }

    pub fn draft(&mut self, choice: u32) -> bool {
        if self.state != 1 || self.round as usize >= self.picks.len() || choice >= 3 {
            return false;
        }
        self.picks[self.round as usize] = Some(self.offers()[choice as usize]);
        self.advance_reward();
        true
    }

    /// 1: sponsor bonus; 2: pit supplies. A part uses draft(choice) instead.
    /// Service is useful only after the free district reroll has been used.
    pub fn take_reward(&mut self, kind: u32) -> bool {
        if self.state != 1 { return false; }
        match kind {
            1 => self.chips = self.chips.saturating_add(SPONSOR_BONUS),
            2 if self.rerolls == 0 && (self.round + 1) % 6 != 0 => self.rerolls = 1,
            _ => return false,
        }
        self.advance_reward();
        true
    }

    fn advance_reward(&mut self) {
        self.round += 1;
        if self.round % 6 == 0 { self.rerolls = 1; }
        self.redraw = 0;
        self.branch = 0;
        self.state = if Self::fork(self.round) { 4 } else { 0 };
    }

    /// Acquire one permanent rank only between runs, never during an active race.
    pub fn spend(&mut self) -> bool {
        if !matches!(self.state, 2 | 3) || self.chips < PERK_COST || self.perk_rank >= MAX_PERK {
            return false;
        }
        self.chips -= PERK_COST;
        self.perk_rank += 1;
        true
    }

    /// A defeat or a clear starts back at the first rival; only the permanent garage carries over.
    pub fn next_run(&mut self, seed: u32, car: u32) {
        if matches!(self.state, 2 | 3) {
            let (chips, rank) = (self.chips, self.perk_rank);
            *self = Self::new(seed, car);
            self.chips = chips;
            self.perk_rank = rank;
        }
    }

    /// [power, grip, shift-window RPM padding, launch].
    pub fn tuning(&self) -> [f32; 4] {
        let mut t = [0.018 * self.perk_rank as f32, 0.0, 25.0 * self.perk_rank as f32, 0.0];
        for id in self.picks.iter().flatten() {
            for (v, delta) in t.iter_mut().zip(PARTS[*id as usize].1) {
                *v += delta;
            }
        }
        [t[0].min(0.63), t[1].min(0.45), t[2].min(900.0), t[3].min(0.50)]
    }

    pub fn export(&self) -> String {
        let picks: String = self.picks.iter().map(|p| char::from(b'0' + p.map_or(0, |i| i as u8 + 1))).collect();
        format!("drag2,{},{},{},{},{},{},{},{},{},{}", self.seed, self.car,
            self.state, self.round, self.chips, self.perk_rank, self.rerolls,
            self.redraw, self.branch, picks)
    }

    pub fn import(s: &str) -> Option<Self> {
        if s.len() > 128 { return None; }
        let mut it = s.split(',');
        let version = it.next()?;
        if !matches!(version, "drag1" | "drag2") { return None; }
        let mut a = [0_u32; 8];
        for v in &mut a {
            let field = it.next()?;
            if !field.bytes().all(|b| b.is_ascii_digit()) { return None; }
            *v = field.parse().ok()?;
        }
        let [seed,car,state,round,chips,perk_rank,rerolls,redraw] = a;
        let branch: u32 = if version == "drag2" { it.next()?.parse().ok()? } else { 0 };
        let raw = it.next()?;
        if it.next().is_some() || raw.len() != NUM_PICKS
            || state > 4 || round as usize >= RIVALS.len()
            || branch > 2 || (branch > 0 && (!Self::fork(round) || state == 4 || state == 3))
            || (state == 4 && (!Self::fork(round) || version == "drag1")) || perk_rank > MAX_PERK
            || rerolls > 1 || redraw > 1 || (redraw == 1 && (state != 1 || rerolls != 0))
            || (state == 1 && round as usize == NUM_PICKS)
            || (state == 3 && round as usize != NUM_PICKS)
        {
            return None;
        }
        let mut picks = [None; NUM_PICKS];
        for (i, v) in raw.bytes().enumerate() {
            let id = v.checked_sub(b'0')? as u32;
            if id as usize > PARTS.len() || (id != 0 && i >= round as usize) || (version == "drag1" && (id != 0) != (i < round as usize)) { return None; }
            picks[i] = id.checked_sub(1);
        }
        Some(Self {seed,car,state,round,chips,perk_rank,rerolls,redraw,branch,picks})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stable_offer_and_single_rewards() {
        let mut c = Campaign::new(8, 1);
        assert!(c.report(true, 14.7));
        assert!(!c.report(true, 14.7));
        assert_eq!(c.chips, 10);
        let first = c.offers();
        assert!(c.reroll());
        assert!(!c.reroll());
        assert!(c.offers().into_iter().all(|id| !first.contains(&id)));
        c = Campaign::import(&c.export()).unwrap();
        assert!(c.offers().into_iter().all(|id| !first.contains(&id)));
        let restored = Campaign::import(&c.export()).unwrap();
        assert_eq!(restored, c);
        assert_eq!(restored.offers(), c.offers());
        assert!(c.draft(1));
        assert!(!c.draft(1));
        assert_eq!(c.round, 1);
        assert!(c.tuning().iter().any(|x| *x > 0.0));
    }

    #[test]
    fn loss_and_clear_bank_without_carrying_drafts() {
        let mut c = Campaign::new(2, 0);
        assert!(c.report(false, -1.0));
        assert_eq!(c.chips, 0);
        assert_eq!(c.state, 2);
        c.next_run(9, 1);
        for _ in 0..NUM_PICKS {
            if c.state == 4 { assert!(c.choose_branch(0)); }
            assert!(c.report(true, 13.0)); assert!(c.draft(0));
        }
        assert!(c.report(true, 14.0));
        assert_eq!(c.state, 3);
        assert!(!c.report(true, 14.0));
        assert!(c.spend());
        let chips = c.chips;
        c.next_run(10, 0);
        assert_eq!((c.chips, c.perk_rank, c.round, c.state), (chips, 1, 0, 0));
        assert_eq!(c.tuning(), [0.018, 0.0, 25.0, 0.0]);
    }

    #[test]
    fn late_loss_resets_to_first_rival_and_keeps_the_garage() {
        let mut c = Campaign::new(44, 1);
        for _ in 0..7 {
            if c.state == 4 { assert!(c.choose_branch(0)); }
            assert!(c.report(true, 13.0));
            assert!(c.draft(0));
        }
        assert!(c.report(false, 14.5));
        assert!(c.spend());
        let chips = c.chips;
        c.next_run(55, 0);
        assert_eq!((c.chips, c.perk_rank, c.round, c.state), (chips, 1, 0, 0));
        assert_eq!(c.rerolls, 1);
        assert_eq!(c.tuning(), [0.018, 0.0, 25.0, 0.0]);
    }

    #[test]
    fn seeded_fork_is_saved_and_rejoins_after_one_rival() {
        let mut a = Campaign::new(22, 0);
        for _ in 0..3 { assert!(a.report(true, 14.)); assert!(a.draft(0)); }
        assert_eq!((a.round, a.state), (3, 4));
        let mut b = Campaign::import(&a.export()).unwrap();
        assert_eq!(a.branch_options(), b.branch_options());
        assert!(!a.report(true, 14.));
        assert!(a.choose_branch(0));
        assert!(b.choose_branch(1));
        assert_ne!(a.rival_name(), b.rival_name());
        assert!(a.rival_et() > b.rival_et() && a.surface_grip() > b.surface_grip());
        assert_eq!(Campaign::import(&b.export()).unwrap(), b);
        assert!(a.report(true, 14.) && b.report(true, 14.));
        assert_eq!(b.chips - a.chips, 8);
        assert!(a.draft(0) && b.draft(0));
        assert_eq!((a.round, a.rival_name(), a.surface_grip()), (b.round, b.rival_name(), b.surface_grip()));
    }

    #[test]
    fn alternative_reward_consumes_the_same_pick_and_persists() {
        let mut c = Campaign::new(55, 0);
        assert!(c.report(true, 14.));
        assert!(!c.take_reward(2));
        assert!(c.take_reward(1));
        assert_eq!(c.chips, 10 + SPONSOR_BONUS);
        assert!(!c.draft(0) && !c.take_reward(1));
        assert_eq!(Campaign::import(&c.export()).unwrap(), c);
        assert_eq!(c.tuning(), [0.; 4]);
        assert!(c.report(true, 14.));
        assert!(c.reroll() && c.take_reward(2));
        assert_eq!((c.round, c.rerolls, c.state), (2, 1, 0));
        assert_eq!(Campaign::import(&c.export()).unwrap(), c);
    }

    #[test]
    fn rejects_broken_saves_and_non_finite_results() {
        for sample in ["drag0,1", "drag1,1,0,1,2,0,0,1,0,1,1",
            "drag1,1,0,0,1,0,0,1,0,0,0", "drag1,1,0,0,0,0,0,1,0,0,0,x"] {
            assert!(Campaign::import(sample).is_none(), "{sample}");
        }
        assert!(!Campaign::new(0, 0).report(true, f32::NAN));
    }
}
