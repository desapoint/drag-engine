//! Cosmetic paint controls. The color picker edits a provisional RGB value;
//! only Apply updates the save. Favorites live outside game progression.
use super::*;
use profile::{custom_paint,paint_rgb,valid_paint};
const FAVORITES_KEY:&str="drag-runtime-paint-favorites-v1";
const MAX_FAVORITES:usize=10;
const PALETTE_COUNT:u32=5;

#[derive(Default)]
pub(super) struct PaintUi { pub(super) editor:Option<ColorEditor>,favorites:Vec<u32> }
pub(super) struct ColorEditor { trim:usize,panel:usize,rgb:[u8;3],hex:String,channels:[String;3],valid:bool }
impl ColorEditor{
    fn new(trim:usize,panel:usize,current:u32)->Self{
        let rgb=paint_rgb(current);
        Self{trim,panel,rgb,hex:hex(rgb),channels:rgb.map(|v|v.to_string()),valid:true}
    }
    fn reset(&mut self,rgb:[u8;3]){self.rgb=rgb;self.hex=hex(rgb);self.channels=rgb.map(|v|v.to_string());self.valid=true;}
    fn update_hex(&mut self){if let Some(rgb)=parse_hex(&self.hex){self.rgb=rgb;self.channels=rgb.map(|v|v.to_string());self.valid=true;}else{self.valid=false;}}
    fn update_rgb(&mut self){if let [Ok(r),Ok(g),Ok(b)]=self.channels.each_ref().map(|s|s.trim().parse::<u8>()){self.rgb=[r,g,b];self.hex=hex(self.rgb);self.valid=true;}else{self.valid=false;}}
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
    let q=|x:f32,y:f32|r.center()+vec2(x,y)*l.scale;
    let stroke=Stroke::new(2.*l.scale,c);
    let outline=[q(-10.,10.),q(-10.,4.),q(4.,-10.),q(10.,-4.),q(-4.,10.),q(-10.,10.)];
    p.add(Shape::line(outline.to_vec(),stroke));p.line_segment([q(0.,-6.),q(6.,0.)],stroke);
    p.line_segment([q(3.,-11.),q(7.,-15.)],stroke);p.line_segment([q(11.,-3.),q(15.,-7.)],stroke);
}
impl Runtime {
    pub(super) fn paint_panel(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,trim:usize,palette:[u32;8]){
        for (i,name) in sprite::PANEL_NAMES.iter().enumerate(){
            let x=1270.+(i%2)as f32*285.;let y=310.+(i/2)as f32*104.;
            p.rect_stroke(l.rect(x,y,270.,89.),3.*l.scale,Stroke::new(l.scale,Color32::from_rgb(54,73,87)),StrokeKind::Inside);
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
    }
    pub(super) fn paint_modal(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        let Some(editor)=self.paint.editor.as_mut()else{return};
        // Modal sits over the paint list; the vehicle remains visible for preview.
        ui_style::modal(ctx,p,l,l.rect(1235.,200.,630.,760.),GREEN,78);
        txt(p,l,1270.,228.,30.,"Couleur personnalisée",WHITE,TextRole::Strong);
        txt(p,l,1270.,273.,17.,sprite::PANEL_NAMES[editor.panel],DIM,TextRole::Body);
        let color=rgb_color(editor.rgb);
        p.rect_filled(l.rect(1270.,312.,560.,72.),8.*l.scale,color);
        p.rect_stroke(l.rect(1270.,312.,560.,72.),8.*l.scale,Stroke::new(l.scale,WHITE),StrokeKind::Inside);
        for i in 0..3 {
            let y=406.+i as f32*65.;let channel=["R","V","B"][i];
            txt(p,l,1270.,y+11.,20.,channel,WHITE,TextRole::Strong);
            if let Some(v)=ui_style::slider(ui,p,l,l.rect(1315.,y+6.,375.,36.),Id::new(("paint-rgb-slider",i)),editor.rgb[i] as f32/255.,true,1./255.,false){
                let mut rgb=editor.rgb;rgb[i]=(v*255.).round()as u8;editor.reset(rgb);
            }
            let prev=editor.channels[i].clone();
            Self::field(ui,p,l,l.rect(1710.,y,120.,43.),&mut editor.channels[i],3,["paint-r","paint-g","paint-b"][i]);
            if editor.channels[i]!=prev{editor.update_rgb();}
        }
        txt(p,l,1270.,611.,18.,"HEX",DIM,TextRole::Strong);
        let prev=editor.hex.clone();
        Self::field(ui,p,l,l.rect(1355.,602.,230.,48.),&mut editor.hex,7,"paint-hex");
        if editor.hex!=prev{editor.update_hex();}
        let color_value=custom_paint(editor.rgb);let valid=editor.valid;
        let is_favorite=self.paint.favorites.contains(&color_value);
        let favorite_click=garage_ui::small(ui,p,l,l.rect(1600.,602.,230.,48.),"paint-favorite",if is_favorite{"★ Retirer favori"}else{"☆ Ajouter favori"},valid,is_favorite);
        if !valid{txt(p,l,1270.,656.,16.,"RGB : 0–255 · HEX : 6 caractères",Color32::from_rgb(242,158,139),TextRole::Body);}
        txt(p,l,1270.,691.,18.,"Favoris",DIM,TextRole::Strong);
        for (i,c) in self.paint.favorites.iter().copied().enumerate(){
            if swatch(ui,p,l,l.rect(1270.+(i%10)as f32*56.,726.,46.,46.),Id::new(("paint-fav-recall",i)),rgb_color(paint_rgb(c)),color_value==c){editor.reset(paint_rgb(c));}
        }
        if self.paint.favorites.is_empty(){txt(p,l,1270.,739.,16.,"Aucune couleur favorite",DIM,TextRole::Body);}
        let cancel=garage_ui::small(ui,p,l,l.rect(1270.,878.,260.,48.),"paint-cancel","Annuler",true,false);
        let apply=garage_ui::small(ui,p,l,l.rect(1570.,878.,260.,48.),"paint-apply","Appliquer",editor.valid,true);
        let target=(editor.trim,editor.panel,editor.rgb);
        if favorite_click{self.paint.favorite(color_value);if !self.fixture{if let Some(s)=frame.storage_mut(){self.paint.save(s);s.flush();}}}
        if apply{if let Some(save)=self.current.and_then(|i|self.saves.get_mut(i)){if paint_rgb(save.paint[target.0][target.1])!=target.2{save.paint[target.0][target.1]=custom_paint(target.2);}self.store(frame);}self.paint.close_modal();}
        if cancel{self.paint.close_modal();}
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
    #[test]fn bounded_favorite_toggle_and_recall(){let mut p=PaintUi::default();for i in 0..12{p.favorite(custom_paint([i,0,0]));}assert_eq!(p.favorites.len(),MAX_FAVORITES);assert_eq!(paint_rgb(p.favorites[0]),[11,0,0]);p.favorite(custom_paint([11,0,0]));assert_eq!(p.favorites.len(),MAX_FAVORITES-1);}
}
