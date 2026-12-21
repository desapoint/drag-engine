//! Scoring for the first F edition. Vehicle eligibility and scheduling the
//! edition in the campaign are separate from scoring the six head-to-heads.
use crate::race::ResultSlip;

pub const DRIVERS: usize = 4;
pub const HEATS: [(usize, usize); 6] = [(0, 1), (2, 3), (0, 2), (1, 3), (0, 3), (1, 2)];

/// Microseconds from green to finish (reaction included). A false start or
/// failure to finish has no valid time and cannot win against a legal pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PassTime {
    Finished(std::num::NonZeroU32),
    NoTime,
}

impl PassTime {
    pub fn from_seconds(seconds: f32) -> Option<Self> {
        if !seconds.is_finite() || !(0.000_001..=180.).contains(&seconds) {
            return None;
        }
        std::num::NonZeroU32::new((f64::from(seconds) * 1_000_000.).round() as u32)
            .map(Self::Finished)
    }

    pub fn from_slip(slip: ResultSlip) -> Option<Self> {
        if slip.foul != 0 {
            return Some(Self::NoTime);
        }
        Self::from_seconds(slip.et)
    }

    pub fn micros(self) -> Option<u32> {
        match self {
            Self::Finished(n) => Some(n.get()),
            Self::NoTime => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Standing {
    pub driver: usize,
    pub points: u8,
    pub best_micros: Option<u32>,
    /// Ties share a place. No hidden sorting rule decides tied qualification.
    pub place: usize,
    pub qualified: Option<bool>,
}

#[derive(Clone, Copy, Default)]
pub struct ChampionshipF {
    results: [Option<(PassTime, PassTime)>; HEATS.len()],
}

impl ChampionshipF {
    pub fn record(&mut self, heat: usize, first: PassTime, second: PassTime) -> bool {
        match self.results.get_mut(heat) {
            Some(slot) if slot.is_none() => {
                *slot = Some((first, second));
                true
            }
            _ => false,
        }
    }

    pub fn completed(&self) -> bool {
        self.results.iter().all(Option::is_some)
    }

    /// Provisional standings are visible during an edition; qualification is
    /// awarded only once all the scheduled head-to-heads have been recorded.
    pub fn standings(&self) -> Vec<Standing> {
        let mut points = [0; DRIVERS];
        let mut wins_against = [[false; DRIVERS]; DRIVERS];
        let mut best = [None; DRIVERS];
        for ((a, b), (x, y)) in HEATS.into_iter().zip(self.results).filter_map(|(p, r)| r.map(|r| (p, r))) {
            let x = x.micros();
            let y = y.micros();
            for (i, seconds) in [(a, x), (b, y)] {
                if let Some(t) = seconds {
                    best[i] = Some(best[i].map_or(t, |old: u32| old.min(t)));
                }
            }
            let winner = match (x, y) {
                (Some(x), Some(y)) if x < y => Some((a, b)),
                (Some(x), Some(y)) if y < x => Some((b, a)),
                (Some(_), None) => Some((a, b)),
                (None, Some(_)) => Some((b, a)),
                _ => None,
            };
            if let Some((winner, loser)) = winner {
                points[winner] += 1;
                wins_against[winner][loser] = true;
            }
        }

        let mut drivers = [0, 1, 2, 3];
        let key = |a: usize| {
            let direct = (0..DRIVERS)
                .filter(|&b| points[b] == points[a] && wins_against[a][b])
                .count();
            (std::cmp::Reverse(points[a]), std::cmp::Reverse(direct), best[a].unwrap_or(u32::MAX))
        };
        drivers.sort_by_key(|&driver| key(driver));
        let mut out = Vec::with_capacity(DRIVERS);
        let mut offset = 0;
        while offset < DRIVERS {
            let end = (offset + 1..DRIVERS)
                .find(|&i| key(drivers[i]) != key(drivers[offset]))
                .unwrap_or(DRIVERS);
            let qualified = if !self.completed() || (offset < 2 && end > 2) {
                None
            } else {
                Some(end <= 2)
            };
            out.extend(drivers[offset..end].iter().map(|&driver| Standing {
                driver, points: points[driver], best_micros: best[driver],
                place: offset + 1, qualified,
            }));
            offset = end;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn valid(us: u32) -> PassTime {
        PassTime::Finished(std::num::NonZeroU32::new(us).unwrap())
    }
    fn play(times: [(u32,u32); 6]) -> ChampionshipF {
        let mut e = ChampionshipF::default();
        for (i,(a,b)) in times.into_iter().enumerate() {
            let convert = |v| if v == 0 { PassTime::NoTime } else { valid(v) };
            assert!(e.record(i,convert(a),convert(b)));
        }
        e
    }
    #[test]
    fn round_robin_has_three_distinct_opponents_per_driver() {
        for driver in 0..4 {
            let mut opponents = HEATS.into_iter().filter_map(|(a,b)| {
                if a == driver { Some(b) } else if b == driver { Some(a) } else { None }
            }).collect::<Vec<_>>();
            opponents.sort_unstable();
            assert_eq!(opponents, (0..4).filter(|&i| i != driver).collect::<Vec<_>>());
        }
    }
    #[test]
    fn one_loss_can_still_qualify_and_fastest_losing_pass_gains_no_bonus() {
        let e=play([(18,17),(18,21),(18,19),(17,20),(18,20),(17,16)]);
        let s=e.standings();
        assert_eq!(s.iter().map(|a|a.driver).collect::<Vec<_>>(), vec![2,1,0,3]);
        assert_eq!(s.iter().map(|a|a.points).collect::<Vec<_>>(),vec![2,2,2,0]);
        // Three-way circular tie: best time separates all three.
        assert_eq!(s[0].best_micros,Some(16));
        assert_eq!(s[2].qualified,Some(false));
        assert_eq!(s[1].qualified,Some(true));
    }
    #[test]
    fn head_to_head_beats_faster_best_time_in_two_way_tie() {
        // Driver 1 beat 0 directly; both have two points, but 0 has
        // the quicker best time.
        let e=play([(20,19),(0,0),(16,19),(21,22),(18,20),(0,0)]);
        let s2=e.standings();
        assert_eq!((s2[0].driver,s2[1].driver), (1,0));
        assert!(s2[0].best_micros>s2[1].best_micros);
    }
    #[test]
    fn all_no_times_are_not_arbitrarily_qualified() {
        let e=play([(0,0);6]);
        assert!(e.standings().iter().all(|s|s.place==1 && s.qualified.is_none()));
    }
    #[test]
    fn missing_or_duplicate_heats_do_not_award_extra_points() {
        let mut e=ChampionshipF::default();
        assert!(e.record(0, valid(18), PassTime::NoTime));
        assert!(!e.record(0, PassTime::NoTime, valid(19)));
        assert!(!e.record(HEATS.len(), valid(18), valid(19)));
        assert!(!e.completed());
        assert_eq!(e.standings()[0].points,1);
        assert_eq!(e.standings()[0].qualified,None);
        assert!(PassTime::from_seconds(f32::NAN).is_none());
    }
    #[test]
    fn actual_civic_pass_scoring_uses_green_to_finish_and_accepts_fouls() {
        let slip=crate::civic::reference_pass(crate::civic::SEED).unwrap().result;
        let x=PassTime::from_slip(slip).unwrap();
        assert!(x.micros().unwrap() > ((slip.et-slip.reaction)*1e6).round() as u32);
        assert_eq!(PassTime::from_slip(ResultSlip { foul: 1, ..slip }), Some(PassTime::NoTime));
    }
}
