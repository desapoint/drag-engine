//! Cosmetic paint controls. The color picker edits a provisional RGB value;
//! only Apply updates the save. Favorites live outside game progression.
use super::*;
use profile::{custom_paint,paint_rgb,valid_paint};
const FAVORITES_KEY:&str="drag-runtime-paint-favorites-v1";
const MAX_FAVORITES:usize=10;
const PALETTE_COUNT:u32=5;

#[derive(Default)]
pub(super) struct PaintUi { pub(super) editor:Option<ColorEditor>,favorites:Vec<u32> }
pub(super) struct ColorEditor { trim:usize,panel:usize,rgb:[u8;3],hex:String,channels:[String;3],valid:bool,hue:f32,sv:[f32;2] }
impl ColorEditor{
    fn new(trim:usize,panel:usize,current:u32)->Self{
        let rgb=paint_rgb(current);
        let (hue,sat,val)=rgb_to_hsv(rgb);Self{trim,panel,rgb,hex:hex(rgb),channels:rgb.map(|v|v.to_string()),valid:true,hue,sv:[sat,val]}
    }
    fn reset(&mut self,rgb:[u8;3]){self.rgb=rgb;self.hex=hex(rgb);self.channels=rgb.map(|v|v.to_string());self.valid=true;self.sync_hsv();}
    fn sync_hsv(&mut self){let (h,s,v)=rgb_to_hsv(self.rgb);if s>0.&&v>0.{self.hue=h;}self.sv=[s,v];}
    fn set_hsv(&mut self,h:f32,s:f32,v:f32){self.hue=h.clamp(0.,1.);self.sv=[s.clamp(0.,1.),v.clamp(0.,1.)];self.rgb=hsv_to_rgb(self.hue,self.sv[0],self.sv[1]);self.hex=hex(self.rgb);self.channels=self.rgb.map(|n|n.to_string());self.valid=true;}
    fn update_hex(&mut self){if let Some(rgb)=parse_hex(&self.hex){self.rgb=rgb;self.channels=rgb.map(|v|v.to_string());self.valid=true;self.sync_hsv();}else{self.valid=false;}}
    fn update_rgb(&mut self){if let [Ok(r),Ok(g),Ok(b)]=self.channels.each_ref().map(|s|s.trim().parse::<u8>()){self.rgb=[r,g,b];self.hex=hex(self.rgb);self.valid=true;self.sync_hsv();}else{self.valid=false;}}
}
/// sRGB byte color controls; retain hue at neutral colors for intuitive
/// adjustment. These values affect paint only, not the car simulation.
fn rgb_to_hsv(rgb:[u8;3])->(f32,f32,f32){
    let [r,g,b]=rgb.map(|v|v as f32/255.);let max=r.max(g).max(b);let min=r.min(g).min(b);let d=max-min;
    let h=if d<=f32::EPSILON{0.}else if max==r{((g-b)/d).rem_euclid(6.)/6.}else if max==g{((b-r)/d+2.)/6.}else{((r-g)/d+4.)/6.};
    (h,if max==0.{0.}else{d/max},max)
}
fn hsv_to_rgb(h:f32,s:f32,v:f32)->[u8;3]{
    let h=h.rem_euclid(1.)*6.;let s=s.clamp(0.,1.);let v=v.clamp(0.,1.);let c=v*s;let x=c*(1.-(h.rem_euclid(2.)-1.).abs());let m=v-c;
    let rgb=match h.floor() as u32{0=>[c,x,0.],1=>[x,c,0.],2=>[0.,c,x],3=>[0.,x,c],4=>[x,0.,c],_=>[c,0.,x]};
    rgb.map(|f|((f+m)*255.).round().clamp(0.,255.)as u8)
}
fn color_quad(p:&Painter,r:Rect,colors:[Color32;4]){
    let mut m=Mesh::default();for (point,color) in [r.left_top(),r.right_top(),r.right_bottom(),r.left_bottom()].into_iter().zip(colors){m.colored_vertex(point,color);}
    m.add_triangle(0,1,2);m.add_triangle(0,2,3);p.add(Shape::mesh(m));
}
/// GPU-drawn visual selector: saturation/value plane and hue spectrum.
/// The mouse selects any point; horizontal keyboard/controller input adjusts
/// hue or saturation, and RGB fields also allow exact keyboard-only entry.
fn visual_color(ui:&mut Ui,p:&Painter,l:Layout,editor:&mut ColorEditor){
    let sv=l.rect(1270.,301.,430.,184.);let hue=l.rect(1270.,498.,430.,22.);
    let sv_hit=nav_ui::adjust(ui,sv,Id::new("paint-sv"),Sense::click_and_drag());
    let hue_hit=nav_ui::adjust(ui,hue,Id::new("paint-hue"),Sense::click_and_drag());
    let dir=nav_ui::direction(ui.ctx());let key_delta=match dir{input::Direction::Left=>-0.01,input::Direction::Right=>0.01,_=>0.};
    if (sv_hit.dragged()||sv_hit.clicked())&&sv_hit.interact_pointer_pos().is_some(){let q=sv_hit.interact_pointer_pos().unwrap();editor.set_hsv(editor.hue,(q.x-sv.left())/sv.width(),1.-(q.y-sv.top())/sv.height());}
    else if sv_hit.has_focus()&&key_delta!=0.{editor.set_hsv(editor.hue,editor.sv[0]+key_delta,editor.sv[1]);}
    if (hue_hit.dragged()||hue_hit.clicked())&&hue_hit.interact_pointer_pos().is_some(){let q=hue_hit.interact_pointer_pos().unwrap();editor.set_hsv((q.x-hue.left())/hue.width(),editor.sv[0],editor.sv[1]);}
    else if hue_hit.has_focus()&&key_delta!=0.{editor.set_hsv((editor.hue+key_delta).rem_euclid(1.),editor.sv[0],editor.sv[1]);}
    let saturated=rgb_color(hsv_to_rgb(editor.hue,1.,1.));
    color_quad(p,sv,[WHITE,saturated,saturated,WHITE]);
    color_quad(p,sv,[Color32::TRANSPARENT,Color32::TRANSPARENT,Color32::BLACK,Color32::BLACK]);
    for i in 0..6{let a=rgb_color(hsv_to_rgb(i as f32/6.,1.,1.));let b=rgb_color(hsv_to_rgb((i+1)as f32/6.,1.,1.));let r=Rect::from_min_size(pos2(hue.left()+i as f32*hue.width()/6.,hue.top()),vec2(hue.width()/6.,hue.height()));color_quad(p,r,[a,b,b,a]);}
    p.rect_stroke(sv,0.,Stroke::new(l.scale,if sv_hit.has_focus(){GREEN}else{DIM}),StrokeKind::Inside);
    p.rect_stroke(hue,0.,Stroke::new(l.scale,if hue_hit.has_focus(){GREEN}else{DIM}),StrokeKind::Inside);
    let at=pos2(sv.left()+sv.width()*editor.sv[0],sv.bottom()-sv.height()*editor.sv[1]);let clip=p.with_clip_rect(sv.expand(2.*l.scale));clip.circle_stroke(at,7.*l.scale,Stroke::new(4.*l.scale,Color32::BLACK));clip.circle_stroke(at,7.*l.scale,Stroke::new(2.*l.scale,WHITE));
    let hx=hue.left()+editor.hue*hue.width();let marker=Rect::from_center_size(pos2(hx,hue.center().y),vec2(8.,26.)*l.scale);p.rect_stroke(marker,1.,Stroke::new(3.*l.scale,Color32::BLACK),StrokeKind::Middle);p.rect_stroke(marker,1.,Stroke::new(l.scale,WHITE),StrokeKind::Inside);
}
fn hex(rgb:[u8;3])->String{format!("#{:02X}{:02X}{:02X}",rgb[0],rgb[1],rgb[2])}
fn parse_hex(value:&str)->Option<[u8;3]>{
    let value=value.trim();let value=value.strip_prefix('#').unwrap_or(value);
    if value.len()!=6||!value.bytes().all(|c|c.is_ascii_hexdigit()){return None}
    Some([(u8::from_str_radix(&value[0..2],16).ok()?),(u8::from_str_radix(&value[2..4],16).ok()?),(u8::from_str_radix(&value[4..6],16).ok()?)])
}
fn rgb_color(value:[u8;3])->Color32{Color32::from_rgb(value[0],value[1],value[2])}
impl PaintUi {
    pub(super) fn load(storage:Option<&dyn eframe::Storage>)->Self{
        let values:Vec<u32>=storage.and_then(|s|s.get_string(FAVORITES_KEY)).and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default();
        let mut favorites=Vec::new();
        for v in values.into_iter().filter(|v|valid_paint(*v)){if !favorites.contains(&v)&&favorites.len()<MAX_FAVORITES{favorites.push(v);}}
        Self{editor:None,favorites}
    }
    pub(super) fn save(&self,storage:&mut dyn eframe::Storage){storage.set_string(FAVORITES_KEY,serde_json::to_string(&self.favorites).unwrap_or_default());}
    pub(super) fn open_fixture(&mut self,trim:usize,panel:usize,value:u32){self.editor=Some(ColorEditor::new(trim,panel,value));}
    pub(super) fn has_modal(&self)->bool{self.editor.is_some()}
    pub(super) fn close_modal(&mut self)->bool{self.editor.take().is_some()}
    fn favorite(&mut self,color:u32){if let Some(i)=self.favorites.iter().position(|v|*v==color){self.favorites.remove(i);}else{if self.favorites.len()==MAX_FAVORITES{self.favorites.pop();}self.favorites.insert(0,color);}}
    pub(super) fn preview(&self,trim:usize,mut palette:[u32;8])->[u32;8]{
        if let Some(e)=self.editor.as_ref().filter(|e|e.trim==trim){if paint_rgb(palette[e.panel])!=e.rgb{palette[e.panel]=custom_paint(e.rgb);}}palette
    }
}
/// Rounded swatch with explicit reusable geometry and game navigation.
fn swatch(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:Id,color:Color32,selected:bool)->bool{
    let hit=nav_ui::interact(ui,r,id,Sense::click());
    let radius=r.width().min(r.height())*0.5;
    p.circle_filled(r.center(),radius-1.*l.scale,color);
    p.circle_stroke(r.center(),radius-1.*l.scale,Stroke::new(if selected||hit.hovered()||hit.has_focus(){3.*l.scale}else{1.*l.scale},if selected||hit.hovered()||hit.has_focus(){WHITE}else{DARK}));
    if selected{p.circle_stroke(r.center(),radius-6.*l.scale,Stroke::new(l.scale,DARK));}
    hit.clicked()
}
fn pipette(p:&Painter,r:Rect,l:Layout,c:Color32){
    let q=|x:f32,y:f32|r.center()+vec2(x,y)*l.scale*0.74;
    let stroke=Stroke::new(1.65*l.scale,c);
    let outline=[q(-10.,10.),q(-10.,4.),q(4.,-10.),q(10.,-4.),q(-4.,10.),q(-10.,10.)];
    p.add(Shape::line(outline.to_vec(),stroke));p.line_segment([q(0.,-6.),q(6.,0.)],stroke);
    p.line_segment([q(3.,-11.),q(7.,-15.)],stroke);p.line_segment([q(11.,-3.),q(15.,-7.)],stroke);
}
impl Runtime {
    pub(super) fn paint_panel(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,trim:usize,palette:[u32;8])->Option<usize>{
        let modal=self.paint.has_modal();
        let pointer=ctx.input(|i|i.pointer.hover_pos());
        let focused=nav_ui::focused_rect(ctx);
        let mut hovered=None;
        let mut navigated=None;
        for (i,name) in sprite::PANEL_NAMES.iter().enumerate(){
            let x=1270.+(i%2)as f32*285.;let y=310.+(i/2)as f32*104.;
            let row=l.rect(x,y,270.,89.);
            if !modal{
                if pointer.is_some_and(|q|row.contains(q)){hovered=Some(i);}
                if focused.is_some_and(|q|row.contains(q.center())){navigated=Some(i);}
            }
            p.rect_stroke(row,3.*l.scale,Stroke::new(l.scale,Color32::from_rgb(54,73,87)),StrokeKind::Inside);
            txt(p,l,x+10.,y+5.,15.2,name,DIM,TextRole::Body);
            for j in 0..PALETTE_COUNT{
                let rr=l.rect(x+10.+j as f32*43.,y+36.,37.,37.);
                if swatch(ui,p,l,rr,Id::new(("paint",i,j)),rgb_color(paint_rgb(j)),palette[i]==j){
                    if let Some(save)=self.current.and_then(|idx|self.saves.get_mut(idx)){save.paint[trim][i]=j;self.store(frame);ctx.request_repaint();}
                }
            }
            let rr=l.rect(x+10.+PALETTE_COUNT as f32*43.,y+36.,37.,37.);
            let selected=palette[i]>=PALETTE_COUNT;
            if swatch(ui,p,l,rr,Id::new(("paint-custom",i)),if selected{rgb_color(paint_rgb(palette[i]))}else{Color32::from_rgb(40,57,67)},selected){
                self.paint.editor=Some(ColorEditor::new(trim,i,palette[i]));
            }
            pipette(p,rr,l,if selected&&paint_rgb(palette[i]).iter().map(|v|u32::from(*v)).sum::<u32>()>410{DARK}else{WHITE});
        }
        if self.paint.has_modal(){None}else{hovered.or(navigated)}
    }
    pub(super) fn paint_modal(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        let Some(editor)=self.paint.editor.as_mut()else{return};
        // Modal sits over the paint list; the vehicle remains visible for preview.
        let panel=l.rect(1235.,150.,630.,872.);ui_style::modal(ctx,p,l,panel,GREEN,78);
        txt(p,l,1270.,176.,30.,"Couleur personnalisée",WHITE,TextRole::Strong);
        let close=ui_style::close_button(ui,p,l,panel,"paint-close");
        txt(p,l,1270.,220.,17.,sprite::PANEL_NAMES[editor.panel],DIM,TextRole::Body);
        txt(p,l,1270.,268.,14.,"Couleur",DIM,TextRole::Strong);
        visual_color(ui,p,l,editor);
        let preview=l.rect(1720.,301.,110.,184.);
        p.rect_filled(preview,4.*l.scale,rgb_color(editor.rgb));p.rect_stroke(preview,4.*l.scale,Stroke::new(l.scale,DIM),StrokeKind::Inside);
        p.text(l.pos(1775.,500.),Align2::CENTER_TOP,"Aperçu",l.font(13.,TextRole::Body),DIM);
        for i in 0..3 {
            let y=542.+i as f32*50.;let channel=["R","V","B"][i];
            txt(p,l,1270.,y+11.,20.,channel,WHITE,TextRole::Strong);
            if let Some(v)=ui_style::slider(ui,p,l,l.rect(1315.,y+6.,375.,36.),Id::new(("paint-rgb-slider",i)),editor.rgb[i] as f32/255.,true,1./255.,false){
                let mut rgb=editor.rgb;rgb[i]=(v*255.).round()as u8;editor.reset(rgb);
            }
            let prev=editor.channels[i].clone();
            Self::field(ui,p,l,l.rect(1710.,y,120.,43.),&mut editor.channels[i],3,["paint-r","paint-g","paint-b"][i]);
            if editor.channels[i]!=prev{editor.update_rgb();}
        }
        txt(p,l,1270.,711.,18.,"HEX",DIM,TextRole::Strong);
        let prev=editor.hex.clone();
        Self::field(ui,p,l,l.rect(1355.,702.,230.,42.),&mut editor.hex,7,"paint-hex");
        if editor.hex!=prev{editor.update_hex();}
        let color_value=custom_paint(editor.rgb);let valid=editor.valid;
        let is_favorite=self.paint.favorites.contains(&color_value);
        let favorite_click=garage_ui::small(ui,p,l,l.rect(1600.,702.,230.,42.),"paint-favorite",if is_favorite{"★ Retirer favori"}else{"☆ Ajouter favori"},valid,is_favorite);
        if !valid{txt(p,l,1270.,751.,16.,"RGB : 0–255 · HEX : 6 caractères",Color32::from_rgb(242,158,139),TextRole::Body);}
        txt(p,l,1270.,790.,18.,"Favoris",DIM,TextRole::Strong);
        for (i,c) in self.paint.favorites.iter().copied().enumerate(){
            if swatch(ui,p,l,l.rect(1270.+(i%10)as f32*56.,827.,46.,46.),Id::new(("paint-fav-recall",i)),rgb_color(paint_rgb(c)),color_value==c){editor.reset(paint_rgb(c));}
        }
        if self.paint.favorites.is_empty(){txt(p,l,1270.,840.,16.,"Aucune couleur favorite",DIM,TextRole::Body);}
        let apply=garage_ui::small(ui,p,l,l.rect(1270.,946.,260.,48.),"paint-apply","Appliquer",editor.valid,true);
        let cancel=garage_ui::small(ui,p,l,l.rect(1570.,946.,260.,48.),"paint-cancel","Annuler",true,false);
        let target=(editor.trim,editor.panel,editor.rgb);
        if favorite_click{self.paint.favorite(color_value);if !self.fixture{if let Some(s)=frame.storage_mut(){self.paint.save(s);s.flush();}}}
        // Cancel and top-right close deliberately share the exact path.
        // Saving a favorite is a separate action, not a paint commit.
        if cancel||close{self.paint.close_modal();ctx.request_repaint();}
        else if apply{if let Some(save)=self.current.and_then(|i|self.saves.get_mut(i)){if paint_rgb(save.paint[target.0][target.1])!=target.2{save.paint[target.0][target.1]=custom_paint(target.2);}self.store(frame);}self.paint.close_modal();ctx.request_repaint();}
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn parses_hex_and_rgb_without_replacing_last_valid_preview(){
        let mut e=ColorEditor::new(1,2,0);e.hex="#01aB02".into();e.update_hex();assert_eq!(e.rgb,[1,171,2]);assert_eq!(e.channels,["1","171","2"]);
        e.hex="#f".into();e.update_hex();assert!(!e.valid);assert_eq!(e.rgb,[1,171,2]);
        e.channels=["255".into(),"0".into(),"64".into()];e.update_rgb();assert!(e.valid);assert_eq!(e.hex,"#FF0040");
        for bad in ["#00000","0000000","１２３","ffxxff"]{assert_eq!(parse_hex(bad),None);}
        let mut p=PaintUi::default();p.editor=Some(e);let base=[0;8];let result=p.preview(1,base);assert_eq!(result[2],custom_paint([255,0,64]));assert_eq!(p.preview(0,base),base);assert_eq!(result.iter().filter(|v|**v!=0).count(),1);
    }
    #[test]fn favorites_persist_independently_of_saves(){
        #[derive(Default)]struct Storage(std::collections::HashMap<String,String>);
        impl eframe::Storage for Storage{
            fn get_string(&self,key:&str)->Option<String>{self.0.get(key).cloned()}
            fn set_string(&mut self,key:&str,value:String){self.0.insert(key.to_owned(),value);}
            fn flush(&mut self){}
        }
        let mut storage=Storage::default();let mut p=PaintUi::load(Some(&storage));
        p.favorite(custom_paint([16,82,254]));p.save(&mut storage);
        assert_eq!(PaintUi::load(Some(&storage)).favorites,p.favorites);
        eframe::Storage::set_string(&mut storage,FAVORITES_KEY,"[5,16777216,16777216,4294967295]".into());
        assert_eq!(PaintUi::load(Some(&storage)).favorites,vec![custom_paint([0;3])]);
    }
    #[test]fn visual_hsv_roundtrip_and_hue_retained(){
        for r in (0..=255).step_by(17){for g in (0..=255).step_by(17){for b in (0..=255).step_by(17){let rgb=[r,g,b];let(h,s,v)=rgb_to_hsv(rgb);assert_eq!(hsv_to_rgb(h,s,v),rgb);}}}
        let mut e=ColorEditor::new(0,0,0);e.set_hsv(0.67,1.,1.);assert_eq!(e.rgb,[5,0,255]);e.set_hsv(0.67,0.,1.);assert_eq!(e.rgb,[255;3]);assert_eq!(e.hue,0.67);e.set_hsv(0.67,1.,1.);assert!(e.valid);
    }
    #[test]fn closing_paint_editor_discards_preview_but_preserves_favorites(){
        let mut p=PaintUi::default();let base=[0;8];let rgb=[42,173,215];
        p.open_fixture(0,2,0);p.editor.as_mut().unwrap().reset(rgb);
        p.favorite(custom_paint(rgb));assert_eq!(p.preview(0,base)[2],custom_paint(rgb));
        assert!(p.close_modal());assert!(!p.has_modal());assert_eq!(p.preview(0,base),base);
        assert_eq!(p.favorites,vec![custom_paint(rgb)]);assert!(!p.close_modal());
    }
    #[test]fn bounded_favorite_toggle_and_recall(){let mut p=PaintUi::default();for i in 0..12{p.favorite(custom_paint([i,0,0]));}assert_eq!(p.favorites.len(),MAX_FAVORITES);assert_eq!(paint_rgb(p.favorites[0]),[11,0,0]);p.favorite(custom_paint([11,0,0]));assert_eq!(p.favorites.len(),MAX_FAVORITES-1);}
}
