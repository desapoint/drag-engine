//! First-release F tree rules, independent of the old browser career.
//! Content and reward amounts come from data; the tree only exposes reward
//! types until a race is won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RewardKind {
    Credits,
    PartCards,
    Challenge,
    Mystery,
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

// Route generation is separately versioned from the race simulation. IDs,
// links, and rewards depend on the seed, not the browser or wall clock.
pub(crate) fn seeded_tree(seed: u32, base: u16, shortcut_reputation: u32) -> TreeSpec {
    use RewardKind::{Credits, PartCards};
    fn draw(state: &mut u32, bound: usize) -> usize {
        *state = state.wrapping_add(0x9e37_79b9);
        let mut z = *state;
        z = (z ^ (z >> 16)).wrapping_mul(0x21f0_aaad);
        z = (z ^ (z >> 15)).wrapping_mul(0x735a_2d97);
        ((z ^ (z >> 15)) as usize) % bound
    }
    let mut rng = seed ^ u32::from(base).wrapping_mul(0x85eb_ca6b) ^ 0xa2d1_6eb4;
    let mut widths = [1,1,1,1,1];
    for w in &mut widths[1..] { *w = 1 + draw(&mut rng,4); }
    // Keep one starter race. The route also has a later pinch point and
    // at least two stages in which the path may branch.
    if !widths[2..].contains(&1) { widths[2 + draw(&mut rng,3)] = 1; }
    while widths.iter().filter(|&&w|w>1).count() < 2 {
        let preserve = widths[2..].iter().filter(|&&w|w==1).count()==1;
        let eligible:Vec<_>=(1..5).filter(|&i|widths[i]==1 && (i==1 || !preserve)).collect();
        let i=eligible[draw(&mut rng,eligible.len())];
        widths[i]=2 + draw(&mut rng,3);
    }
    let mut stages:Vec<Vec<RaceNode>> = widths.into_iter().enumerate().map(|(i,n)| {
        let first_cards=draw(&mut rng,2)==0;
        (0..n).map(|j| {
            let cards = i!=0 && match j {0=>first_cards,1=>!first_cards,_=>draw(&mut rng,2)==0};
            let id=if i==0 {base+1} else {200+base*20+(i*4+j) as u16};
            RaceNode {id, reward_kind:if cards {PartCards}else{Credits}}
        }).collect()
    }).collect();
    let mut links=Vec::new();
    for pair in stages.windows(2) {
        let (left,right)=(&pair[0],&pair[1]);
        let (l,r)=(left.len(),right.len());
        let mut edge=[[false;4];4];
        // A contiguous base cover leaves no stranded node. Distribute
        // extras to seeded groups instead of repeating equally spaced forks.
        let mut sizes=[1;4];
        let groups=l.min(r);
        for _ in groups..l.max(r) {sizes[draw(&mut rng,groups)]+=1;}
        let mut cursor=0;
        for i in 0..groups {
            for _ in 0..sizes[i] {
                let (j,k)=if l<=r {(i,cursor)}else{(cursor,i)};
                edge[j][k]=true;
                cursor+=1;
            }
        }
        let single:Vec<usize>=(0..l).filter(|&j|edge[j][..r].iter().filter(|&&e|e).count()==1).collect();
        let reserve=if single.is_empty(){None}else{Some(single[draw(&mut rng,single.len())])};
        let density=2+draw(&mut rng,3);
        for j in 0..l {
            if Some(j)==reserve {continue;}
            // Only join a neighboring lane to limit crossings and spaghetti.
            let current=edge[j];
            for k in 0..r {
                let adjacent=k>0&&current[k-1]||k+1<r&&current[k+1];
                if !current[k] && adjacent && draw(&mut rng,10)<density {
                    // With fixed top-to-bottom order in both columns, two
                    // straight edges cross exactly when their endpoints invert.
                    // Shared endpoints are allowed. The monotone base cover
                    // already connects every node; only noncrossing extras
                    // can be added, so rejecting one cannot strand a node.
                    let crosses=(0..l).any(|a| (0..r).any(|b|
                        edge[a][b] && ((a<j && b>k) || (a>j && b<k))));
                    if !crosses { edge[j][k]=true; }
                }
            }
        }
        for j in 0..l {for k in 0..r {
            if edge[j][k] {links.push((left[j].id,right[k].id));}
        }}
    }
    // One occasional challenge, only where every incoming path also has
    // a normal alternative. No forced challenge on a single-link branch.
    const CHALLENGE_ONE_IN:usize=3;
    if draw(&mut rng,CHALLENGE_ONE_IN)==0 {
        let candidates:Vec<_>=stages.iter().enumerate().skip(1).flat_map(|(stage,nodes)|
            nodes.iter().enumerate().map(move |(index,node)|(stage,index,node.id)))
            .filter(|&(_,_,id)|links.iter().filter(|&&(_,to)|to==id)
                .all(|&(from,_)|links.iter().filter(|&&(f,_)|f==from).count()>1))
            .collect();
        if !candidates.is_empty(){
            let (stage,index,_)=candidates[draw(&mut rng,candidates.len())];
            stages[stage][index].reward_kind=RewardKind::Challenge;
        }
    }
    // Separate occasional non-race reward. Replacing a race may not force
    // either the mystery tile or the existing challenge on any incoming path.
    const MYSTERY_ONE_IN:usize=10;
    if draw(&mut rng,MYSTERY_ONE_IN)==0 {
        let ordinary=|node:&RaceNode|matches!(node.reward_kind,Credits|PartCards);
        let mut candidates=Vec::new();
        for stage in 1..stages.len(){
            for (index,node) in stages[stage].iter().enumerate(){
                if !ordinary(node){continue;}
                let safe=stages[stage-1].iter().all(|from|
                    stages[stage].iter().any(|to|to.id!=node.id && ordinary(to) && links.contains(&(from.id,to.id))));
                if safe{candidates.push((stage,index));}
            }
        }
        if !candidates.is_empty(){
            let (stage,index)=candidates[draw(&mut rng,candidates.len())];
            stages[stage][index].reward_kind=RewardKind::Mystery;
        }
    }
    TreeSpec {stages,links,rival_id:base+8,shortcut_reputation}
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
            || spec.stages.iter().any(|stage| stage.is_empty() || stage.len() > 4)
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

    pub fn claim_mystery(&mut self,id:u16)->Result<(),TreeError>{
        let node=self.options().into_iter().find(|n|n.id==id&&n.reward_kind==RewardKind::Mystery).ok_or(TreeError::Unavailable)?;
        self.path.push(node);
        Ok(())
    }

    pub fn begin(&mut self, id: u16, reputation: u32) -> Result<(), TreeError> {
        if let Some(node) = self.options().into_iter().find(|n| n.id == id) {
            if node.reward_kind==RewardKind::Mystery{return Err(TreeError::Unavailable);}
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
    fn seeded_maps_vary_width_and_topology_without_stranding_nodes() {
        use std::collections::{BTreeMap, BTreeSet};
        let mut widths_seen=BTreeSet::new();
        let mut layouts=BTreeMap::<Vec<usize>,BTreeSet<Vec<(u16,u16)>>>::new();
        let mut forced_branch=false;
        for seed in 0..1024 {
            for base in [0,30] {
                let s=seeded_tree(seed,base,50);
                assert_eq!(s,seeded_tree(seed,base,50));
                assert!(FTree::new(s.clone()).is_ok());
                assert_eq!(s.stages.len(),5);
                assert_eq!(s.stages[0],vec![RaceNode{id:base+1,reward_kind:C}]);
                assert!(s.stages[2..].iter().any(|stage|stage.len()==1));
                assert!(s.stages.iter().filter(|stage|stage.len()>1).count()>=2);
                let widths=s.stages.iter().map(Vec::len).collect::<Vec<_>>();
                widths_seen.extend(widths.iter().copied());
                if base==0 {layouts.entry(widths).or_default().insert(s.links.clone());}
                for pair in s.stages.windows(2) {
                    // Exhaustively compare every pair of actual links. The
                    // test uses the same column order as the renderer.
                    let mut links=Vec::new();
                    for (a,from) in pair[0].iter().enumerate() {
                        for (b,to) in pair[1].iter().enumerate() {
                            if s.links.contains(&(from.id,to.id)){links.push((a,b));}
                        }
                    }
                    for &(a,b) in &links { for &(c,d) in &links {
                        assert!(!(a<c && b>d), "crossing seed={seed} base={base}: {a}->{b} vs {c}->{d}");
                    }}
                    let exits:Vec<_>=pair[0].iter().map(|n|s.links.iter().filter(|&&(from,_)|from==n.id).count()).collect();
                    forced_branch|=pair[1].len()>1 && exits.contains(&1) && exits.iter().any(|&n|n>1);
                }
            }
        }
        assert_eq!(widths_seen,BTreeSet::from([1,2,3,4]));
        assert!(layouts.len()>30);
        assert!(layouts.values().any(|links|links.len()>1));
        assert!(forced_branch);
    }

    #[test]
    fn a_single_link_is_enforced_even_with_other_races_next_stage() {
        let s=seeded_tree(6,0,50);
        let (left,right)=(&s.stages[1],&s.stages[2]);
        assert_eq!((left.len(),right.len()),(4,3));
        let node=left.iter().find(|n|s.links.iter().filter(|&&(from,_)|from==n.id).count()==1).unwrap();
        let mut tree=FTree::new(s.clone()).unwrap();
        for id in [s.stages[0][0].id,node.id] {
            tree.begin(id,0).unwrap();
            tree.report(id,true).unwrap();
        }
        assert_eq!(tree.options().len(),1);
        let only=tree.options()[0].id;
        let blocked=right.iter().find(|n|n.id!=only).unwrap().id;
        assert_eq!(tree.begin(blocked,0),Err(TreeError::Unavailable));
        assert!(tree.begin(only,0).is_ok());
    }

    #[test]
    fn rare_mystery_tiles_preserve_a_normal_route_and_never_start_a_race(){
        let mut hits=0;
        for seed in 0..10000{
            let spec=seeded_tree(seed,0,50);
            let mut n=0;
            for (stage,nodes) in spec.stages.iter().enumerate(){
                for node in nodes{
                    if !matches!(node.reward_kind,RewardKind::Mystery|RewardKind::Challenge){continue;}
                    assert!(stage>0);
                    for from in &spec.stages[stage-1]{
                        if !spec.links.contains(&(from.id,node.id)){continue;}
                        assert!(nodes.iter().any(|sibling|matches!(sibling.reward_kind,C|P)&&spec.links.contains(&(from.id,sibling.id))));
                    }
                    if node.reward_kind==RewardKind::Mystery{n+=1;}
                }
            }
            assert!(n<=1);hits+=n;
        }
        assert!((700..=1100).contains(&hits),"observed {hits}/10000 mystery trees");
        // Explicit linked fixture confirms that only the non-racing action
        // can advance the path, and no second collection is possible.
        let mut s=spec();s.stages[1][0].reward_kind=RewardKind::Mystery;
        let id=s.stages[1][0].id;
        let mut t=FTree::new(s).unwrap();assert!(t.claim_mystery(id).is_err());
        t.begin(1,0).unwrap();t.report(1,true).unwrap();
        assert!(t.begin(id,0).is_err());t.claim_mystery(id).unwrap();
        assert_eq!(t.path().len(),2);assert!(t.claim_mystery(id).is_err());
        assert!(!t.options().is_empty());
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
