//! Driver skill view. Reads canonical simulation-derived progress, never
//! awards XP or alters driver/vehicle state from a paint or hover event.
use super::*;
use drag_engine::driver_progress::LEVELS;
const NAMES:[&str;4]=["Départ manuel","Rapports manuels","Départ assisté","Rapports assistés"];
fn enabled(assists:u32)->[usize;2]{[if assists&1!=0{2}else{0},if assists&2!=0{3}else{1}]}
fn progress(xp:u32)->(u32,u32,f32){
    let level=LEVELS.iter().filter(|&&threshold|xp>=threshold).count();
    if level==LEVELS.len(){return(300,300,1.)}
    let low=if level==0{0}else{LEVELS[level-1]};let high=LEVELS[level];
    (low,high,(xp.saturating_sub(low))as f32/(high-low)as f32)
}
impl Runtime{
    pub(super) fn driver_screen(&self,p:&Painter,l:Layout){
        let assists=de_f_status(53,0);let active=enabled(assists);
        let meta=self.current.and_then(|i|self.saves.get(i)).is_some_and(|s|s.meta);
        txt(p,l,68.,207.,12.16,"GARAGE / COMPÉTENCES",GREEN,TextRole::Kicker);
        ui_type::draw(p,l,l.pos(68.,207.),"Pilote",96.8,ui_type::Role::Display,-0.075,WHITE);
        txt(p,l,68.,340.,20.,if meta{"Méta-progression active"}else{"Progression de la run"},DIM,TextRole::Body);
        let line=Color32::from_rgb(59,76,91);
        for (row,i) in active.into_iter().enumerate(){
            let y=435.+row as f32*230.;
            let xp=de_f_driver_xp(i as u32);let level=de_f_driver_level(i as u32);
            let (_,target,fraction)=progress(xp);
            ui_layout::divider(p,l,68.,1200.,y,line);
            ui_type::subhead(p,l,l.pos(68.,y+24.),NAMES[i],38.,WHITE);
            p.text(l.pos(1200.,y+42.),Align2::RIGHT_CENTER,format!("Niveau {}",level+1),l.font(24.,TextRole::Strong),GREEN);
            let bar=l.rect(68.,y+89.,1132.,12.);
            p.rect_filled(bar,1.*l.scale,Color32::from_rgb(39,56,68));
            if fraction>0.{p.rect_filled(Rect::from_min_size(bar.min,vec2(bar.width()*fraction,bar.height())),1.*l.scale,GREEN);}
            txt(p,l,68.,y+116.,20.,if level==3{format!("{} XP · Niveau max.",xp)}else{format!("{} / {} XP",xp,target)},DIM,TextRole::Strong);
            let detail=match i{
                0=>"Précision de la réaction · Aucun correctif automatique",
                1=>"Précision des changements · Aucun correctif automatique",
                2=>["Délai de départ de base","Réaction assistée améliorée","Délai et variabilité réduits","Réaction assistée maximale"][level.min(3)as usize],
                _=>["Cible automatique de base","Cible affinée · 35 %","Cible affinée · 70 %","Cible affinée · 100 %"][level.min(3)as usize],
            };
            txt(p,l,68.,y+151.,19.,detail,WHITE,TextRole::Body);
        }
        let right=p.with_clip_rect(ui_layout::garage_right().screen(l));
        txt(&right,l,1270.,207.,12.16,"BILAN",GREEN,TextRole::Kicker);
        ui_type::subhead(&right,l,l.pos(1270.,220.),"Dernière passe",48.,WHITE);
        for (row,i) in active.into_iter().enumerate(){
            let y=325.+row as f32*72.;
            ui_layout::divider(&right,l,1270.,1828.,y,line);
            txt(&right,l,1270.,y+16.,21.,NAMES[i],DIM,TextRole::Body);
            right.text(l.pos(1828.,y+30.),Align2::RIGHT_CENTER,format!("+{} XP",de_f_driver_last(i as u32)),l.font(26.,TextRole::Strong),GREEN);
        }
        ui_layout::divider(&right,l,1270.,1828.,485.,line);
        txt(&right,l,1270.,530.,25.,"Conservation des acquis",WHITE,TextRole::Strong);
        txt(&right,l,1270.,571.,20.,if meta{"Conservés dans les runs suivantes"}else{"Réinitialisés à chaque nouvelle run"},DIM,TextRole::Body);
        txt(&right,l,1270.,617.,16.,"Paliers : 50 / 150 / 300 XP",DIM,TextRole::Body);
        txt(&right,l,1270.,657.,16.,"XP uniquement sur les passes valides.",DIM,TextRole::Body);
    }
}
#[cfg(test)]mod tests{use super::*;#[test]fn active_tracks_and_level_progress(){assert_eq!(enabled(0),[0,1]);assert_eq!(enabled(3),[2,3]);assert_eq!(progress(25),(0,50,0.5));assert_eq!(progress(100),(50,150,0.5));assert_eq!(progress(300),(300,300,1.));}}
