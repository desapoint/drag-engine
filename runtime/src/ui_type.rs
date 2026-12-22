//! Bundled reference typography. Original web CSS used system-ui and
//! ui-monospace, so the selected OS could vary. These are the actual fonts
//! inspected in the isolated 1920×1080 legacy Chromium capture; both targets
//! now use them, not the earlier condensed Barlow / custom hero substitutes.
use super::*;
#[derive(Copy,Clone,Debug,PartialEq,Eq)]
pub(super) enum Role{Body,Strong,Display,Mono}
impl Role{fn family(self)->FontFamily{match self{Self::Body=>FontFamily::Proportional,Self::Strong=>FontFamily::Name("strong".into()),Self::Display=>FontFamily::Name("display".into()),Self::Mono=>FontFamily::Monospace}}}
/// Authored reference typography tokens. CSS sizes are logical pixels at
/// 1920×1080, with explicitly preserved spacing. Other controls may compose
/// a TypeStyle with different size without creating a new font or renderer.
#[derive(Copy,Clone)]
pub(super) struct TypeStyle{pub role:Role,pub size:f32,pub tracking:f32}
impl TypeStyle{
    pub const HERO:Self=Self{role:Role::Display,size:192.,tracking:-0.09};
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
        ("legacy-display",include_bytes!("../assets/type/NotoSans-BoldItalic.ttf").as_slice()),
        ("legacy-mono",include_bytes!("../assets/type/DejaVuSansMono-Bold.ttf").as_slice())]{
        f.font_data.insert(name.into(),FontData::from_static(bytes).into());
    }
    let fallback=f.families[&FontFamily::Proportional].clone();
    let mono_fallback=f.families[&FontFamily::Monospace].clone();
    for (family,first,rest) in [(FontFamily::Proportional,"legacy-body",fallback.clone()),(Role::Strong.family(),"legacy-strong",fallback.clone()),(Role::Display.family(),"legacy-display",fallback),(FontFamily::Monospace,"legacy-mono",mono_fallback)]{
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
    // The browser's system font at weight 950 was synthetically emboldened.
    // Keep its logical 192px style and recreate the heavier face at the
    // common renderer. Small offsets avoid altering the glyph outline shape.
    let style=TypeStyle::HERO;
    let g=galley(p,l,text,style.size,style.role,style.tracking,color);let size=g.size();
    for offset in [vec2(-1.3,0.),vec2(1.3,0.),vec2(0.,-0.7),vec2(0.,0.7)]{p.galley(at+offset*l.scale,g.clone(),color);}
    p.galley(at,g,color);size
}
/// Reference: display headings are italic, while small bold labels are not.
pub(super) fn legacy_role(size:f32,bold:bool)->Role{if !bold{Role::Body}else if size>=28.{Role::Display}else if size<=19.{Role::Mono}else{Role::Strong}}
#[cfg(test)]mod tests{use super::*;#[test]fn roles_do_not_alias(){let f=fonts();assert_eq!(f.families[&Role::Body.family()][0],"legacy-body");assert_eq!(f.families[&Role::Strong.family()][0],"legacy-strong");assert_eq!(f.families[&Role::Display.family()][0],"legacy-display");assert_eq!(f.families[&Role::Mono.family()][0],"legacy-mono");assert_eq!(legacy_role(15.,true),Role::Mono);assert_eq!(legacy_role(64.,true),Role::Display);}}
