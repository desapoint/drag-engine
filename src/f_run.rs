//! First-release F progression controller. It deliberately does not use the
//! old 24-race prototype. UI, garage and edition calendar supply their own data.
use crate::{
    championship::{ChampionshipF, PassTime, Standing, HEATS},
    f_tree::{FTree, Outcome, RaceNode, TreeError, TreeSpec},
    vehicle_rank::Rank,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Free,
    TreePass,
    Championship { heats_done: usize },
    ChampionshipTie,
    Qualified(Rank),
    RunLost,
    Final { wins:u8, losses:u8 },
    Completed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error { WrongState, Ineligible, Tree(TreeError) }

pub struct FRun {
    tree: FTree,
    championship: Option<ChampionshipF>,
    state: State,
    edition_rank: Rank,
}

impl FRun {
    pub fn new(tree: TreeSpec) -> Result<Self, Error> {
        Ok(Self { tree: FTree::new(tree).map_err(Error::Tree)?, championship: None, state: State::Free, edition_rank: Rank::F })
    }

    pub fn path_signature(&self, day_tick: u64) -> u32 {
        self.tree.path().iter().fold(day_tick as u32, |acc,n| acc.rotate_left(5).wrapping_add(u32::from(n.id)*31))
    }
    pub fn rival_id(&self) -> u16 { self.tree.layout().rival_id }
    pub fn stage(&self, index: usize) -> &[RaceNode] {
        self.tree.layout().stages.get(index).map(Vec::as_slice).unwrap_or(&[])
    }
    pub fn stage_count(&self) -> usize { self.tree.layout().stages.len() }

    pub fn completed_node(&self, index: usize) -> Option<u16> {
        self.tree.path().get(index).map(|node| node.id)
    }
    pub fn rival_won(&self) -> bool { self.tree.rival_won() }
    pub fn stages_done(&self) -> usize { self.tree.path().len() }
    pub fn rival_available(&self, reputation: u32) -> bool {
        self.state == State::Free && self.tree.rival_available(reputation)
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn tree_options(&self) -> Vec<RaceNode> {
        if self.state == State::Free { self.tree.options() } else { Vec::new() }
    }
    pub fn linked(&self, stage:usize, from:usize, to:usize)->bool {
        match (self.stage(stage).get(from), self.stage(stage+1).get(to)) {
            (Some(a),Some(b))=>self.tree.linked(a.id,b.id),
            _=>false,
        }
    }

    pub fn claim_mystery(&mut self,id:u16)->Result<(),Error>{
        if self.state!=State::Free{return Err(Error::WrongState);}
        self.tree.claim_mystery(id).map_err(Error::Tree)
    }

    pub fn begin_tree_pass(&mut self, race_id: u16, reputation: u32) -> Result<(), Error> {
        if self.state != State::Free {
            return Err(Error::WrongState);
        }
        self.tree.begin(race_id, reputation).map_err(Error::Tree)?;
        self.state = State::TreePass;
        Ok(())
    }

    pub fn report_tree_pass(&mut self, race_id: u16, won: bool) -> Result<Outcome, Error> {
        if self.state != State::TreePass {
            return Err(Error::WrongState);
        }
        let outcome = self.tree.report(race_id, won).map_err(Error::Tree)?;
        self.state = if outcome == Outcome::RunLost { State::RunLost } else { State::Free };
        Ok(outcome)
    }

    /// Return from a qualified championship without discarding the route.
    pub fn resume_after_qualification(&mut self) -> Result<(), Error> {
        if !matches!(self.state,State::Qualified(_)) {return Err(Error::WrongState);}
        self.state=State::Free;
        self.championship=None;
        Ok(())
    }

    /// Start on demand if the edition and tech inspection accept the car.
    /// No dependency on tree completion or the optional rival.
    #[cfg(test)]
    pub fn start_championship(&mut self, rank: Rank, passes_tech: bool) -> Result<(), Error> {
        self.start_rank_edition(Rank::F, rank, passes_tech)
    }
    pub fn start_rank_edition(&mut self, edition: Rank, car: Rank, passes_tech: bool) -> Result<(), Error> {
        if self.state != State::Free {
            return Err(Error::WrongState);
        }
        if car != edition || !passes_tech {
            return Err(Error::Ineligible);
        }
        self.edition_rank = edition;
        self.championship = Some(ChampionshipF::default());
        self.state = State::Championship { heats_done: 0 };
        Ok(())
    }

    pub fn next_pairing(&self) -> Option<(usize, usize)> {
        let State::Championship { heats_done } = self.state else { return None };
        HEATS.get(heats_done).copied()
    }

    pub fn report_next_heat(&mut self, first: PassTime, second: PassTime) -> Result<State, Error> {
        let State::Championship { heats_done } = self.state else { return Err(Error::WrongState) };
        let e = self.championship.as_mut().ok_or(Error::WrongState)?;
        if !e.record(heats_done, first, second) {
            return Err(Error::WrongState);
        }
        self.state = if !e.completed() {
            State::Championship { heats_done: heats_done + 1 }
        } else {
            match e.standings().iter().find(|r| r.driver == 0).and_then(|r| r.qualified) {
                Some(true) => State::Qualified(self.edition_rank),
                Some(false) => State::Free,
                None => State::ChampionshipTie,
            }
        };
        Ok(self.state)
    }

    /// The final is separate from rank events and never qualifies by points.
    pub fn start_final(&mut self, has_s_medal:bool, car:Rank)->Result<(),Error>{
        if self.state!=State::Free{return Err(Error::WrongState)}
        if !has_s_medal||car!=Rank::S{return Err(Error::Ineligible)}
        self.championship=None;self.state=State::Final{wins:0,losses:0};Ok(())
    }
    pub fn report_final(&mut self,won:bool)->Result<State,Error>{
        let State::Final{mut wins,mut losses}=self.state else{return Err(Error::WrongState)};
        if won{wins+=1}else{losses+=1}
        self.state=if wins==2{State::Completed}else if losses==2{State::RunLost}else{State::Final{wins,losses}};
        Ok(self.state)
    }
    pub fn dismiss_tie(&mut self)->Result<(),Error>{
        if self.state!=State::ChampionshipTie{return Err(Error::WrongState)}
        self.championship=None;self.state=State::Free;Ok(())
    }
    pub fn standings(&self) -> Option<Vec<Standing>> {
        self.championship.as_ref().map(ChampionshipF::standings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::f_tree::RewardKind::{Credits, PartCards};
    fn tree() -> TreeSpec {
        let n=|id, reward_kind| RaceNode {id, reward_kind};
        TreeSpec {
            stages: vec![
                vec![n(1,Credits)],
                vec![n(2,Credits),n(3,PartCards)],
                vec![n(4,PartCards)],
                vec![n(5,Credits),n(6,PartCards)],
                vec![n(7,Credits)],
            ],
            links: Vec::new(), rival_id: 8, shortcut_reputation: 50,
        }
    }
    fn t(sec: f32) -> PassTime {
        PassTime::from_seconds(sec).unwrap()
    }

    #[test]
    fn player_can_qualify_without_beating_tree_rival_and_one_lost_heat() {
        let mut r = FRun::new(tree()).unwrap();
        assert_eq!(r.start_championship(Rank::S,true), Err(Error::Ineligible));
        assert_eq!(r.start_championship(Rank::F,false), Err(Error::Ineligible));
        r.start_championship(Rank::F,true).unwrap();
        assert_eq!(r.begin_tree_pass(1,0), Err(Error::WrongState));
        let pass=crate::civic::reference_pass(crate::civic::SEED).unwrap().result;
        let player=PassTime::from_slip(pass).unwrap();
        assert_eq!(r.next_pairing(),Some((0,1)));
        assert_eq!(r.report_next_heat(player,t(16.)).unwrap(), State::Championship {heats_done:1});
        r.report_next_heat(t(18.),t(19.)).unwrap();
        r.report_next_heat(player,t(18.)).unwrap();
        r.report_next_heat(t(16.),t(19.)).unwrap();
        r.report_next_heat(player,t(19.)).unwrap();
        assert_eq!(r.report_next_heat(t(16.),t(18.)).unwrap(),State::Qualified(Rank::F));
        assert_eq!(r.standings().unwrap()[1].points,2);
        assert_eq!(r.next_pairing(),None);
    }
    #[test]
    fn championship_loss_returns_to_tree_but_ordinary_loss_ends_run() {
        let mut r=FRun::new(tree()).unwrap();
        r.begin_tree_pass(1,0).unwrap();
        r.report_tree_pass(1,true).unwrap();
        r.start_championship(Rank::F,true).unwrap();
        for (a,b) in [(0.,16.),(18.,19.),(0.,18.),(16.,19.),(0.,19.),(16.,18.)] {
            r.report_next_heat(if a==0. {PassTime::NoTime} else {t(a)},t(b)).unwrap();
        }
        assert_eq!(r.state(),State::Free);
        assert_eq!(r.tree_options()[0].id,2);
        r.begin_tree_pass(2,0).unwrap();
        r.report_tree_pass(2,false).unwrap();
        assert_eq!(r.state(),State::RunLost);
        assert_eq!(r.start_championship(Rank::F,true),Err(Error::WrongState));
    }
    #[test]
    fn finale_requires_two_wins_or_two_losses_and_s_medal_and_car(){
        let mut r=FRun::new(tree()).unwrap();
        assert_eq!(r.start_final(false,Rank::S),Err(Error::Ineligible));
        assert_eq!(r.start_final(true,Rank::A),Err(Error::Ineligible));
        r.start_final(true,Rank::S).unwrap();
        assert_eq!(r.report_final(true),Ok(State::Final{wins:1,losses:0}));
        assert_eq!(r.report_final(false),Ok(State::Final{wins:1,losses:1}));
        assert_eq!(r.report_final(true),Ok(State::Completed));
        assert_eq!(r.report_final(true),Err(Error::WrongState));
        let mut r=FRun::new(tree()).unwrap();r.start_final(true,Rank::S).unwrap();
        assert_eq!(r.report_final(false),Ok(State::Final{wins:0,losses:1}));
        assert_eq!(r.report_final(false),Ok(State::RunLost));
    }
    #[test]
    fn unresolved_tie_does_not_silently_promote() {
        let mut r = FRun::new(tree()).unwrap();
        r.start_championship(Rank::F,true).unwrap();
        for _ in HEATS {
            r.report_next_heat(PassTime::NoTime,PassTime::NoTime).unwrap();
        }
        assert_eq!(r.state(),State::ChampionshipTie);
    }
}
