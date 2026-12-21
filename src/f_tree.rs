//! First-release F tree rules, independent of the old browser career.
//! Content and reward amounts come from data; the tree only exposes reward
//! types until a race is won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewardKind {
    Credits,
    PartCards,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RaceNode {
    pub id: u16,
    pub reward_kind: RewardKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeSpec {
    pub stages: Vec<Vec<RaceNode>>,
    // Empty keeps the legacy all-to-all connections between adjacent stages.
    pub links: Vec<(u16,u16)>,
    pub rival_id: u16,
    pub shortcut_reputation: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeError {
    InvalidSpec,
    Unavailable,
    WrongRace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    StageWon(RewardKind),
    RivalWon,
    RunLost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveRace {
    Stage(RaceNode),
    Rival(u16),
}

pub struct FTree {
    spec: TreeSpec,
    path: Vec<RaceNode>,
    active: Option<ActiveRace>,
    lost: bool,
    rival_won: bool,
}

impl FTree {
    pub fn new(spec: TreeSpec) -> Result<Self, TreeError> {
        if !(5..=6).contains(&spec.stages.len())
            || spec.stages.first().map_or(true, |s| s.len() != 1)
            || spec.stages.iter().any(|stage| stage.is_empty() || stage.len() > 3)
            || spec.stages.iter().filter(|s| s.len() > 1).count() < 2
        {
            return Err(TreeError::InvalidSpec);
        }
        let mut used = std::collections::BTreeSet::from([spec.rival_id]);
        if !spec.stages.iter().flatten().all(|n| used.insert(n.id)) {
            return Err(TreeError::InvalidSpec);
        }
        if !spec.links.is_empty() {
            let mut seen=std::collections::BTreeSet::new();
            for &(from,to) in &spec.links {
                if !seen.insert((from,to)) || !spec.stages.windows(2).any(|pair|
                    pair[0].iter().any(|n|n.id==from) && pair[1].iter().any(|n|n.id==to)) {
                    return Err(TreeError::InvalidSpec);
                }
            }
            for pair in spec.stages.windows(2) {
                if pair[0].iter().any(|n| !spec.links.iter().any(|&(from,_)| from==n.id)) ||
                    pair[1].iter().any(|n| !spec.links.iter().any(|&(_,to)| to==n.id)) {
                    return Err(TreeError::InvalidSpec);
                }
            }
        }
        Ok(Self { spec, path: Vec::new(), active: None, lost: false, rival_won: false })
    }

    pub fn layout(&self) -> &TreeSpec {
        &self.spec
    }

    pub fn path(&self) -> &[RaceNode] {
        &self.path
    }

    pub fn rival_won(&self) -> bool { self.rival_won }

    pub fn linked(&self, from:u16, to:u16) -> bool {
        self.spec.links.is_empty() || self.spec.links.contains(&(from,to))
    }

    pub fn options(&self) -> Vec<RaceNode> {
        if self.lost || self.active.is_some() { return Vec::new(); }
        self.spec.stages.get(self.path.len()).into_iter().flatten().copied()
            .filter(|n|self.path.last().is_none_or(|p|self.linked(p.id,n.id))).collect()
    }

    pub fn rival_available(&self, reputation: u32) -> bool {
        !self.lost && self.active.is_none() && !self.rival_won
            && (self.path.len() == self.spec.stages.len() || reputation >= self.spec.shortcut_reputation)
    }

    pub fn begin(&mut self, id: u16, reputation: u32) -> Result<(), TreeError> {
        if let Some(node) = self.options().into_iter().find(|n| n.id == id) {
            self.active = Some(ActiveRace::Stage(node));
        } else if id == self.spec.rival_id && self.rival_available(reputation) {
            self.active = Some(ActiveRace::Rival(id));
        } else {
            return Err(TreeError::Unavailable);
        }
        Ok(())
    }

    pub fn report(&mut self, id: u16, won: bool) -> Result<Outcome, TreeError> {
        let active = self.active.ok_or(TreeError::Unavailable)?;
        let expected = match active {
            ActiveRace::Stage(n) => n.id,
            ActiveRace::Rival(rival) => rival,
        };
        if expected != id {
            return Err(TreeError::WrongRace);
        }
        self.active = None;
        if !won {
            self.lost = true;
            return Ok(Outcome::RunLost);
        }
        match active {
            ActiveRace::Stage(node) => {
                self.path.push(node);
                Ok(Outcome::StageWon(node.reward_kind))
            }
            ActiveRace::Rival(_) => {
                self.rival_won = true;
                Ok(Outcome::RivalWon)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const C: RewardKind = RewardKind::Credits;
    const P: RewardKind = RewardKind::PartCards;
    fn spec() -> TreeSpec {
        let n = |id, reward_kind| RaceNode { id, reward_kind };
        TreeSpec {
            stages: vec![
                vec![n(1,C)], vec![n(2,C),n(3,P)], vec![n(4,P)], vec![n(5,C),n(6,P)], vec![n(7,C)],
            ],
            links: Vec::new(), rival_id: 8, shortcut_reputation: 120,
        }
    }
    #[test]
    fn two_forks_keep_the_promised_reward_and_the_layout() {
        let s=spec();
        let mut t=FTree::new(s.clone()).unwrap();
        assert_eq!(t.options().iter().map(|n|n.id).collect::<Vec<_>>(),vec![1]);
        for (id,kind) in [(1,C),(3,P),(4,P),(5,C),(7,C)] {
            t.begin(id,0).unwrap();
            assert_eq!(t.report(99,true),Err(TreeError::WrongRace));
            assert_eq!(t.report(id,true),Ok(Outcome::StageWon(kind)));
            assert_eq!(t.report(id,true),Err(TreeError::Unavailable));
        }
        assert_eq!(t.layout(),&s);
        assert_eq!(t.path().iter().map(|n|n.id).collect::<Vec<_>>(),vec![1,3,4,5,7]);
        assert!(t.rival_available(0));
    }
    #[test]
    fn reputation_can_open_rival_without_finishing_tree_and_loss_ends_attempt() {
        let mut t=FTree::new(spec()).unwrap();
        assert_eq!(t.begin(8,119),Err(TreeError::Unavailable));
        t.begin(8,120).unwrap();
        assert_eq!(t.report(8,false),Ok(Outcome::RunLost));
        assert!(t.options().is_empty());
        assert!(!t.rival_available(u32::MAX));
        let t2=FTree::new(spec()).unwrap();
        assert_eq!(t2.options()[0].id,1);
    }
    #[test]
    fn invalid_configs_never_create_a_tree() {
        let mut s=spec();
        s.stages[1][0].id=s.rival_id;
        assert!(matches!(FTree::new(s),Err(TreeError::InvalidSpec)));
        let mut s=spec();
        s.stages[3].pop();
        assert!(matches!(FTree::new(s),Err(TreeError::InvalidSpec)));
    }
}
