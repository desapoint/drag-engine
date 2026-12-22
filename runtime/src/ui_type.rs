//! Bundled reference typography. Original web CSS used system-ui and
//! ui-monospace, so the selected OS could vary. These are the actual fonts
//! inspected in the isolated 1920×1080 legacy Chromium capture; both targets
//! now use them, not the earlier condensed Barlow / custom hero substitutes.
use super::*;
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub(super) enum Role{Body,Medium,Strong,Heavy,Display,Mono,Kicker,TableHead}
impl Role{
    fn family(self)->FontFamily{match self{Self::Body=>FontFamily::Proportional,Self::Medium=>FontFamily::Name("medium".into()),Self::Strong=>FontFamily::Name("strong".into()),Self::TableHead=>FontFamily::Proportional,Self::Heavy=>FontFamily::Name("heavy".into()),Self::Display=>FontFamily::Name("display".into()),Self::Mono|Self::Kicker=>FontFamily::Monospace}}
    // Explicit semantic tracking from the approved HTML reference.
    pub fn tracking(self)->f32{match self{Self::Display=>-0.068,Self::Kicker=>0.13,Self::TableHead=>0.07,_=>0.}}
}
/// Authored reference typography tokens. CSS sizes are logical pixels at
/// 1920×1080, with explicitly preserved spacing. Other controls may compose
/// a TypeStyle with different size without creating a new font or renderer.
#[derive(Copy,Clone)]
pub(super) struct TypeStyle{pub role:Role,pub size:f32,pub tracking:f32}
impl TypeStyle{
    pub const HERO:Self=Self{role:Role::Display,size:192.,tracking:-0.105};
    pub const MENU_ACTION:Self=Self{role:Role::Strong,size:14.08,tracking:0.085};
    pub const MENU_KICKER:Self=Self{role:Role::Strong,size:10.72,tracking:0.2};
    pub const HUD_TITLE:Self=Self{role:Role::Display,size:28.8,tracking:-0.035};
    pub const RECEIPT_TITLE:Self=Self{role:Role::Mono,size:35.2,tracking:-0.05};
    pub fn paint(self,p:&Painter,l:Layout,at:Pos2,text:&str,color:Color32)->Vec2{draw(p,l,at,text,self.size,self.role,self.tracking,color)}
}
pub(super) fn fonts()->FontDefinitions{
    let mut f=FontDefinitions::default();
    for (name,bytes) in [
        ("legacy-body",include_bytes!("../assets/type/NotoSans-Regular.ttf").as_slice()),
        ("legacy-strong",include_bytes!("../assets/type/NotoSans-Bold.ttf").as_slice()),
        ("legacy-medium",include_bytes!("../assets/type/NotoSans-SemiBold.ttf").as_slice()),
        ("legacy-heavy",include_bytes!("../assets/type/NotoSans-ExtraBold.ttf").as_slice()),
        ("legacy-display",include_bytes!("../assets/type/NotoSans-BlackItalic.ttf").as_slice()),
        ("legacy-italic-fallback",include_bytes!("../assets/type/NotoSans-BoldItalic.ttf").as_slice()),
        ("legacy-mono",include_bytes!("../assets/type/DejaVuSansMono-Bold.ttf").as_slice())]{
        f.font_data.insert(name.into(),FontData::from_static(bytes).into());
    }
    let fallback=f.families[&FontFamily::Proportional].clone();
    let mono_fallback=f.families[&FontFamily::Monospace].clone();
    for (family,first,rest) in [(FontFamily::Proportional,"legacy-body",fallback.clone()),(Role::Strong.family(),"legacy-strong",fallback.clone()),(Role::Medium.family(),"legacy-medium",fallback.clone()),(Role::Heavy.family(),"legacy-heavy",fallback.clone()),(Role::Display.family(),"legacy-display",std::iter::once("legacy-italic-fallback".to_owned()).chain(fallback).collect()),(FontFamily::Monospace,"legacy-mono",mono_fallback)]{
        f.families.insert(family,std::iter::once(first.to_owned()).chain(rest).collect());
    }
    f
}
pub(super) fn font(l:Layout,size:f32,role:Role)->FontId{FontId::new(size*l.scale,role.family())}
pub(super) fn galley(p:&Painter,l:Layout,text:&str,size:f32,role:Role,tracking_em:f32,color:Color32)->std::sync::Arc<eframe::egui::Galley>{
    let mut job=eframe::egui::text::LayoutJob::default();
    job.append(text,0.,eframe::egui::TextFormat{font_id:font(l,size,role),color,extra_letter_spacing:tracking_em*size*l.scale,..Default::default()});
    p.layout_job(job)
}
pub(super) fn draw(p:&Painter,l:Layout,at:Pos2,text:&str,size:f32,role:Role,tracking_em:f32,color:Color32)->Vec2{
    let g=galley(p,l,text,size,role,tracking_em,color);let measured=g.size();p.galley(at,g,color);measured
}
pub(super) fn subhead(p:&Painter,l:Layout,at:Pos2,text:&str,size:f32,color:Color32)->Vec2{draw(p,l,at,text,size,Role::Strong,-0.045,color)}
pub(super) fn title(p:&Painter,l:Layout,at:Pos2,text:&str,size:f32,color:Color32)->Vec2{draw(p,l,at,text,size,Role::Display,-0.055,color)}
pub(super) fn hero(p:&Painter,l:Layout,at:Pos2,text:&str,color:Color32)->Vec2{
    // Actual black italic outlines instead of stamping semi-transparent
    // bold glyphs repeatedly. Tracking calibrated against original title.
    TypeStyle::HERO.paint(p,l,at,text,color)
}
/// Group large French integer readouts without changing their numeric value.
pub(super) fn grouped_integer(v:u32)->String{
    let digits=v.to_string();let mut out=String::with_capacity(digits.len()+digits.len()/3);
    for (i,c) in digits.chars().enumerate(){if i>0&&(digits.len()-i)%3==0{out.push(' ');}out.push(c);}
    out
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn grouping_is_display_only(){assert_eq!(grouped_integer(0),"0");assert_eq!(grouped_integer(6900),"6 900");assert_eq!(grouped_integer(u32::MAX),"4 294 967 295");}
    #[test]fn roles_do_not_alias(){
        let f=fonts();
        for (role,name) in [(Role::Body,"legacy-body"),(Role::Medium,"legacy-medium"),(Role::Strong,"legacy-strong"),(Role::Heavy,"legacy-heavy"),(Role::Display,"legacy-display"),(Role::Mono,"legacy-mono"),(Role::Kicker,"legacy-mono"),(Role::TableHead,"legacy-body")]{
            assert_eq!(f.families[&role.family()][0],name);
        }
        assert_eq!(Role::Strong.tracking(),0.);
        assert!(Role::Kicker.tracking()>0.);
        assert!(Role::Display.tracking()<0.);
    }
}
