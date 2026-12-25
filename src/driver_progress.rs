//! Race-derived driver skill progression. No bonuses from a win alone.
//! Manual scoring uses only accepted physical actions, never button presses.
pub const MAX_XP:u32=1_000_000;
pub const LEVELS:[u32;3]=[50,150,300];
pub const ASSIST_XP:u32=5;
pub const SKILLS:usize=4;
pub const MANUAL_LAUNCH:usize=0;
pub const MANUAL_SHIFT:usize=1;
pub const ASSIST_LAUNCH:usize=2;
pub const ASSIST_SHIFT:usize=3;
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct DriverProgress{xp:[u32;SKILLS],last:[u32;SKILLS]}
impl DriverProgress{
    pub fn with_start(xp:[u32;SKILLS])->Option<Self>{
        xp.iter().all(|&x|x<=MAX_XP).then_some(Self{xp,last:[0;SKILLS]})
    }
    pub fn xp(&self,i:usize)->u32{self.xp.get(i).copied().unwrap_or(0)}
    pub fn last(&self,i:usize)->u32{self.last.get(i).copied().unwrap_or(0)}
    pub fn level(&self,i:usize)->usize{LEVELS.iter().filter(|&&threshold|self.xp(i)>=threshold).count()}
    pub fn finish(&mut self,pass:PassSkills,valid:bool,reaction:f32,assists:u32){
        self.last=[0;SKILLS];
        if !valid{return}
        if assists&1==0{self.last[MANUAL_LAUNCH]=launch_score(reaction)}
        else if pass.assisted_launch{self.last[ASSIST_LAUNCH]=ASSIST_XP}
        if assists&2==0&&pass.manual_shifts>0{
            self.last[MANUAL_SHIFT]=(pass.manual_shift_points+pass.manual_shifts/2)/pass.manual_shifts;
        }else if assists&2!=0&&pass.assisted_shift{self.last[ASSIST_SHIFT]=ASSIST_XP}
        for i in 0..SKILLS{let before=self.xp[i];self.xp[i]=before.saturating_add(self.last[i]).min(MAX_XP);self.last[i]=self.xp[i]-before;}
    }
    /// Frozen race-to-race assist progression. Preserve the established
    /// alpha's level-zero timing. Levels narrow both mean delay and jitter.
    pub fn launch_delay(&self,seed:u32)->u32{
        let (min,max)=[(15,24),(14,20),(11,17),(8,12)][self.level(ASSIST_LAUNCH)];
        min+seed.rotate_left(15)%(max-min+1)
    }
    pub fn assisted_shift_target(&self,base:f32,optimum:f32)->f32{
        base+(optimum-base)*[0.,0.35,0.70,1.][self.level(ASSIST_SHIFT)]
    }
}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct PassSkills{pub assisted_launch:bool,pub assisted_shift:bool,manual_shifts:u32,manual_shift_points:u32}
impl PassSkills{
    pub fn shift(&mut self,rpm:f32,target:f32,assisted:bool){
        if assisted{self.assisted_shift=true;return}
        self.manual_shifts=self.manual_shifts.saturating_add(1);
        self.manual_shift_points=self.manual_shift_points.saturating_add(shift_score(rpm,target));
    }
}
pub fn launch_score(s:f32)->u32{if !s.is_finite()||s<0. {0}else if s<=0.15+1e-6{10}else if s<=0.30+1e-6{5}else{0}}
pub fn shift_score(rpm:f32,target:f32)->u32{
    if !rpm.is_finite()||!target.is_finite()||rpm<0.||target<=0.{return 0}
    let frac=(rpm-target).abs()/target;
    if frac<=0.03+1e-6{10}else if frac<=0.07+1e-6{5}else{0}
}
#[cfg(test)]mod tests{
 use super::*;
 #[test]fn threshold_boundaries(){for (x,n) in [(0.,10),(0.15,10),(0.151,5),(0.30,5),(0.301,0),(-0.01,0),(f32::NAN,0)]{assert_eq!(launch_score(x),n);}for (x,n) in [(5000.,10),(4850.,10),(5350.,5),(5351.,0),(f32::NAN,0)]{assert_eq!(shift_score(x,5000.),n);}}
 #[test]fn scoring_normalizes_shifts_and_fouls_never_award(){
   let mut p=DriverProgress::default();let mut a=PassSkills::default();a.shift(5000.,5000.,false);a.shift(4000.,5000.,false);p.finish(a,true,0.12,0);
   assert_eq!(p.xp,[10,5,0,0]);let mut b=PassSkills::default();for _ in 0..3{b.shift(5000.,5000.,false);}for _ in 0..3{b.shift(4000.,5000.,false);}p.finish(b,true,0.12,0);assert_eq!(p.last,[10,5,0,0]);p.finish(b,false,0.12,0);assert_eq!(p.last,[0;4]);assert_eq!(p.xp,[20,10,0,0]);
 }
 #[test]fn assists_pay_once_only_if_used_and_improve_at_levels(){
   let mut p=DriverProgress::default();let mut a=PassSkills{assisted_launch:true,..Default::default()};
   a.shift(5000.,5000.,true);a.shift(5000.,5000.,true);for _ in 0..9{p.finish(a,true,0.2,3);}assert_eq!(p.xp,[0,0,45,45]);assert_eq!(p.level(ASSIST_SHIFT),0);
   p.finish(a,true,0.2,3);assert_eq!(p.xp,[0,0,50,50]);assert_eq!(p.level(ASSIST_SHIFT),1);assert_eq!(p.assisted_shift_target(6000.,6500.),6175.);
   p.finish(PassSkills::default(),true,0.2,3);assert_eq!(p.last,[0;4]);assert_eq!(p.xp,[0,0,50,50]);assert!(p.launch_delay(55)<=20);
 }
}
