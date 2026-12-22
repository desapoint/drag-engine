//! Seeded route presentation. Nodes, links, availability and rewards are read
//! from the existing engine; no generator or balancing logic is duplicated.
use super::*;
use garage_ui::{rank,small,status};
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub(super) enum NodeState{Done,Skipped,Locked,Open}
#[derive(Clone,Debug)] pub(super) struct Node{pub id:u32,pub title:String,pub reward:u32,pub level:u32,pub state:NodeState,pub col:usize,pub y:f32,pub rival:bool,pub start:bool}
#[derive(Clone,Debug)] pub(super) struct Route{pub nodes:Vec<Node>,pub links:Vec<(usize,usize)>,pub last:usize,pub cols:usize,pub rank:u32,pub highest:u32,pub preference:u32}
impl Route{
    pub fn read()->Self{
        let steps=status(48)as usize;let current=status(5)as usize;
        let open:Vec<u32>=(0..status(2)).map(|i|de_f_status(3,i)).collect();
        let mut nodes=vec![Node{id:0,title:"Départ".into(),reward:0,level:0,state:NodeState::Done,col:0,y:50.,rival:false,start:true}];
        let mut columns=vec![vec![0]];let mut last=0;
        for stage in 0..steps{
            let n=de_f_status(49,stage as u32)as usize;let completed=de_f_status(54,stage as u32);
            let mut col=vec![];
            for j in 0..n{
                let k=(stage*4+j)as u32;let id=de_f_status(64,k);let reward=de_f_status(65,k);let level=de_f_status(139,k);
                let kind=match reward{3=>"Défi",4=>"Mystère",_=>"Course"};
                let suffix=if n==1{"".into()}else{char::from(b'A'+j as u8).to_string()};
                let state=if id==completed{NodeState::Done}else if stage<current{NodeState::Skipped}else if open.contains(&id){NodeState::Open}else{NodeState::Locked};
                let y=match n{1=>50.,2=>[32.,68.][j],3=>[14.,50.,86.][j],_=>[14.,38.,62.,86.][j]};
                let index=nodes.len();if state==NodeState::Done{last=index}
                col.push(index);nodes.push(Node{id,title:format!("{kind} {}{suffix}",stage+1),reward,level,state,col:stage+1,y,rival:false,start:false});
            }
            columns.push(col);
        }
        columns.push(vec![nodes.len()]);
        nodes.push(Node{id:status(47),title:format!("Rival {}",status(47)),reward:0,level:3,state:if status(55)!=0{NodeState::Done}else if status(6)!=0{NodeState::Open}else{NodeState::Locked},col:steps+1,y:50.,rival:true,start:false});
        let mut links=vec![];
        for i in 0..columns.len()-1{
            for (j,&from)in columns[i].iter().enumerate(){for(k,&to)in columns[i+1].iter().enumerate(){
                if i>0&&i<columns.len()-2&&de_f_status(66,((i-1)*16+j*4+k)as u32)==0{continue}
                links.push((from,to));
            }}
        }
        Self{nodes,links,last,cols:columns.len(),rank:status(44),highest:status(137),preference:status(138)}
    }
    fn point(&self,l:Layout,i:usize)->Pos2{let n=&self.nodes[i];l.pos(64.+(n.col as f32+0.5)*1792./self.cols as f32,242.+6.6*n.y)}
}
#[derive(Clone,Copy)]pub(super) struct Drive{from:usize,to:usize,pub elapsed:f32,duration:f32}
fn color(n:&Node)->Color32{if n.start{return Color32::from_rgb(112,176,173)}if n.rival{return Color32::from_rgb(207,128,154)}match n.reward{3=>Color32::from_rgb(229,177,107),4=>Color32::from_rgb(192,143,222),1=>if n.state==NodeState::Open{GREEN}else{DIM},_=>DIM}}
fn reward(n:&Node)->&'static str{if n.rival{return "Fin du parcours"}match n.reward{1=>"Crédits",2=>"Cartes de pièces",3=>"Crédits + carte",4=>"Récompense aléatoire",_=>""}}
fn difficulty(level:u32)->(&'static str,Color32){match level{1=>("FACILE",Color32::from_rgb(117,193,158)),2=>("NORMAL",DIM),3=>("DIFFICILE",Color32::from_rgb(231,186,111)),4=>("EXTRÊME",Color32::from_rgb(224,133,132)),_=>("",DIM)}}
fn icon(p:&Painter,c:Pos2,s:f32,n:&Node,col:Color32){
    let line=|pairs:&[(f32,f32)]|{p.add(Shape::line(pairs.iter().map(|(x,y)|c+vec2(*x*s,*y*s)).collect(),Stroke::new(1.8*s,col)));};
    if n.start{p.add(Shape::convex_polygon(vec![c+vec2(-6.,-10.)*s,c+vec2(10.,0.)*s,c+vec2(-6.,10.)*s],col,Stroke::NONE));}
    else if n.rival{line(&[(-10.,-10.),(10.,10.)]);line(&[(10.,-10.),(-10.,10.)]);line(&[(-10.,-10.),(-10.,-2.),(-2.,-5.)]);line(&[(10.,-10.),(10.,-2.),(2.,-5.)]);}
    else if n.reward==4{let r=Rect::from_center_size(c+vec2(0.,3.)*s,vec2(20.,15.)*s);p.rect_stroke(r,1.,Stroke::new(2.*s,col),StrokeKind::Inside);line(&[(-11.,-5.),(11.,-5.)]);line(&[(0.,-6.),(0.,10.)]);line(&[(0.,-6.),(-8.,-12.),(-7.,-5.),(0.,-6.),(8.,-12.),(7.,-5.),(0.,-6.)]);}
    else if n.reward==1{for y in [-6.,0.,6.]{p.add(Shape::ellipse_stroke(c+vec2(0.,y)*s,vec2(9.,4.)*s,Stroke::new(1.5*s,col)));}}
    else if n.reward==3{line(&[(0.,-12.),(10.,-6.),(10.,6.),(0.,12.),(-10.,6.),(-10.,-6.),(0.,-12.)]);line(&[(2.,-8.),(-4.,0.),(1.,0.),(-1.,8.),(6.,-2.),(0.,-2.),(2.,-8.)]);}
    else{let r=Rect::from_center_size(c,vec2(14.,21.)*s);p.rect_stroke(r,2.,Stroke::new(2.*s,col),StrokeKind::Inside);line(&[(-10.,-7.),(-13.,-5.),(-9.,11.),(-5.,11.)]);line(&[(-3.,-3.),(3.,-3.)]);line(&[(-3.,3.),(3.,3.)]);}
}
impl Runtime{
    pub(super) fn map(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,dt:f32){
        if self.route.is_none(){self.route=Some(std::sync::Arc::new(Route::read()));}
        let route=self.route.as_ref().unwrap().clone();
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,Color32::from_rgb(16,26,38));
        let mut bg=Mesh::default();let (cols,rows)=(24,14);
        for y in 0..=rows{for x in 0..=cols{let u=x as f32/cols as f32;let v=y as f32/rows as f32;
            let g=(1.-(((u-0.5)/0.77).powi(2)+((v-0.51)/0.7).powi(2)).sqrt()).clamp(0.,1.);
            let c=mix(Color32::from_rgb(16,26,38),Color32::from_rgb(38,53,67),g*g);bg.colored_vertex(l.pos(u*1920.,v*1080.),c);
        }}
        for y in 0..rows{for x in 0..cols{let a=(y*(cols+1)+x)as u32;let b=a+cols as u32+1;bg.add_triangle(a,a+1,b);bg.add_triangle(a+1,b+1,b);}}p.add(Shape::mesh(bg));
        for i in 0..=7{p.line_segment([l.pos(64.+256.*i as f32,242.),l.pos(64.+256.*i as f32,902.)],Stroke::new(l.scale,Color32::from_white_alpha(1)));}
        for i in 0..=14{p.line_segment([l.pos(64.,242.+47.*i as f32),l.pos(1856.,242.+47.*i as f32)],Stroke::new(l.scale,Color32::from_white_alpha(1)));}
        p.rect_filled(l.rect(0.,0.,1920.,63.),0.,Color32::from_rgb(15,25,36));
        p.line_segment([l.pos(0.,63.),l.pos(1920.,63.)],Stroke::new(l.scale,Color32::from_rgb(44,60,72)));
        if Self::back_at(ui,p,l,l.rect(40.,10.,44.,44.),self.drive.is_none()&&self.map_modal.is_none()&&!self.mystery_reveal){self.change(Scene::Garage);return}
        txt(p,l,110.,10.,34.,"PARCOURS",WHITE,TextRole::Display);
        p.text(l.pos(1465.,31.),Align2::RIGHT_CENTER,format!("RANG {}",rank(route.rank)),l.font(16.,TextRole::Mono),DIM);
        for i in 0..8{
            let value=if i==7{0}else{i+1};let allowed=self.drive.is_none()&&self.map_modal.is_none()&&!self.mystery_reveal&&status(0)==0&&(value==0||value<route.highest);
            let r=l.rect(1490.+i as f32*45.,11.,if i==7{65.}else{44.},39.);
            let res=nav_ui::interact(ui,r,Id::new(("rank",i)),if allowed{Sense::click()}else{Sense::hover()});
            let active=route.preference==value;let col=if active{GREEN}else if res.hovered()&&allowed{Color32::from_rgb(56,78,79)}else{Color32::from_rgb(29,43,54)};
            let verts=vec![r.left_top()+vec2(10.*l.scale,0.),r.right_top(),r.right_bottom()-vec2(if i==7{0.}else{10.*l.scale},0.),r.left_bottom()];
            p.add(Shape::convex_polygon(verts,col,Stroke::new(l.scale,Color32::from_rgb(49,65,77))));
            p.text(r.center(),Align2::CENTER_CENTER,if i==7{"Auto"}else{rank(value)},l.font(16.,TextRole::Mono),if active{DARK}else if allowed{WHITE}else{Color32::from_rgb(96,111,123)});
            if res.clicked()&&allowed&&self.run_action(frame,33,value){self.route=Some(std::sync::Arc::new(Route::read()));}
        }
        for &(a,b)in &route.links{
            let from=&route.nodes[a];let to=&route.nodes[b];let c=if from.state==NodeState::Done&&matches!(to.state,NodeState::Done|NodeState::Open){GREEN}else{Color32::from_rgb(66,84,99)};
            p.line_segment([route.point(l,a),route.point(l,b)],Stroke::new(1.8*l.scale,c));
        }
        // One miniature sprite follows the exact authored graph edge beneath
        // the nodes. This uses the active car's paint and wheels without
        // rebuilding their textures at each frame.
        let mut arrive=None;
        if let Some(d)=self.drive.as_mut(){
            d.elapsed+=dt;let t=(d.elapsed/d.duration).clamp(0.,1.);
            let a=route.point(l,d.from);let b=route.point(l,d.to);let pos=a+(b-a)*smooth(t);
            let dir=b-a;let heading=dir.y.atan2(dir.x);
            let alpha=(t/0.15).min(1.)*((1.-t)/0.12).min(1.);
            let size=vec2(112.,112.*357./963.)*l.scale;
            self.art.vehicle(p,Rect::from_center_size(pos,size),status(41)==1,t*6.28,heading,Color32::from_white_alpha((alpha*255.)as u8));
            if t>=1.{arrive=Some(d.to);}else{ctx.request_repaint();}
        }
        if let Some(i)=arrive{
            self.drive=None;
            let n=&route.nodes[i];
            if n.reward==4{self.map_modal=Some(i);}
            else if self.run_action(frame,1,n.id){self.enter_race(ctx);return}
        }
        let mut hovered=None;
        for (i,n)in route.nodes.iter().enumerate(){
            let c=route.point(l,i);let r=Rect::from_center_size(c,vec2(43.,43.)*l.scale);
            let touch=Rect::from_center_size(c+vec2(0.,20.)*l.scale,vec2(125.,91.)*l.scale);
            let can=n.state==NodeState::Open&&self.drive.is_none()&&self.map_modal.is_none()&&!self.mystery_reveal;
            let response=nav_ui::preferred(ui,touch,Id::new(("route",n.id)),if can{Sense::click()}else{Sense::hover()});
            if response.hovered()&&!n.start&&self.map_modal.is_none(){hovered=Some(i);}
            let col=color(n);let selected=n.state==NodeState::Open;
            p.rect_filled(r,4.*l.scale,if selected{mix(DARK,col,0.15)}else{Color32::from_rgb(19,30,42)});
            p.rect_stroke(r,4.*l.scale,Stroke::new(if response.hovered()||selected{2.*l.scale}else{l.scale},if selected||n.rival||n.reward>=3{col}else{Color32::from_rgb(86,104,119)}),StrokeKind::Inside);
            icon(p,c,1.1*l.scale,n,col);
            let text_col=if selected||n.rival||n.reward>=3||n.start{col}else{DIM};
            p.text(c+vec2(0.,26.*l.scale),Align2::CENTER_TOP,&n.title,l.font(16.,TextRole::Strong),text_col);
            if !n.start{
                p.text(c+vec2(0.,50.*l.scale),Align2::CENTER_TOP,reward(n),l.font(12.,TextRole::Body),DIM);
                let (label,cc)=difficulty(n.level);if !label.is_empty(){let badge=Rect::from_center_size(c+vec2(0.,73.*l.scale),vec2(78.,19.)*l.scale);p.rect_filled(badge,1.,DARK);p.rect_stroke(badge,1.,Stroke::new(l.scale,cc),StrokeKind::Inside);p.text(badge.center(),Align2::CENTER_CENTER,label,l.font(11.2,TextRole::Mono),cc);}
            }
            if response.clicked()&&can{if n.rival&&!route.links.contains(&(route.last,i)){if self.run_action(frame,1,n.id){self.enter_race(ctx);return}}else{let span=(route.point(l,i)-route.point(l,route.last)).length()/l.scale;self.drive=Some(Drive{from:route.last,to:i,elapsed:0.,duration:(0.465+span*0.00093).clamp(0.55,0.92)});ctx.request_repaint();}}
        }
        if let Some(i)=hovered{
            let n=&route.nodes[i];let point=route.point(l,i);let x=((point.x-l.origin.x)/l.scale-145.).clamp(12.,1595.);let y=((point.y-l.origin.y)/l.scale-151.).max(72.);
            let r=l.rect(x,y,290.,109.);p.rect_filled(r,4.*l.scale,DARK);p.rect_stroke(r,4.*l.scale,Stroke::new(l.scale,DIM),StrokeKind::Inside);
            txt(p,l,x+12.,y+9.,24.,&n.title,color(n),TextRole::Strong);
            txt(p,l,x+12.,y+43.,17.,format!("{} · {}",rank(route.rank),match n.state{NodeState::Open=>"Disponible",NodeState::Done=>"Terminé",NodeState::Skipped=>"Non choisie",NodeState::Locked=>"Verrouillé"}),WHITE,TextRole::Body);
            txt(p,l,x+12.,y+69.,17.,if n.reward==4{"Sans course · Récompense aléatoire"}else{"¼ de mille · Récompense annoncée"},DIM,TextRole::Body);
        }
        if let Some(i)=self.map_modal{
            let n=&route.nodes[i];ui_style::modal(ctx,p,l,l.rect(610.,375.,700.,330.),color(n),177);
            txt(p,l,660.,410.,58.,&n.title,color(n),TextRole::Display);txt(p,l,660.,490.,27.,reward(n),DIM,TextRole::Body);
            if n.reward==4{
                if small(ui,p,l,l.rect(660.,610.,280.,55.),"mystery","Révéler la récompense",true,true){
                    if self.run_action(frame,34,n.id){let award=de_f_status(141,n.id);self.message=match award{1|2=>format!("+{} crédits",de_f_status(142,award-1)),3=>"Kit de réparation complet".into(),4=>format!("+{} crédits",de_f_status(142,2)),_=>"Récompense reçue".into()};self.route=Some(std::sync::Arc::new(Route::read()));self.map_modal=None;self.mystery_reveal=true;}
                }
            }else{
                if small(ui,p,l,l.rect(660.,610.,280.,55.),"launch-race","Engager",true,true)&&self.run_action(frame,1,n.id){self.enter_race(ctx);return}
            }
            if small(ui,p,l,l.rect(990.,610.,265.,55.),"map-close","Retour",true,false){self.map_modal=None;}
        }
        if self.mystery_reveal{
            ui_style::modal(ctx,p,l,l.rect(610.,375.,700.,330.),Color32::from_rgb(192,143,222),177);
            let accent=Color32::from_rgb(192,143,222);
            p.text(l.pos(960.,416.),Align2::CENTER_CENTER,"RÉCOMPENSE MYSTÈRE",ui_type::font(l,18.,ui_type::Role::Mono),accent);
            let c=l.pos(960.,474.);let r=Rect::from_center_size(c,vec2(48.,34.)*l.scale);p.rect_stroke(r,3.*l.scale,Stroke::new(2.*l.scale,accent),StrokeKind::Inside);
            p.line_segment([c-vec2(12.,0.)*l.scale,c+vec2(12.,0.)*l.scale],Stroke::new(2.*l.scale,accent));p.line_segment([c-vec2(0.,12.)*l.scale,c+vec2(0.,12.)*l.scale],Stroke::new(2.*l.scale,accent));
            if self.message.contains("Kit"){p.text(l.pos(960.,515.),Align2::CENTER_CENTER,"JACKPOT",ui_type::font(l,15.,ui_type::Role::Mono),accent);}
            p.text(l.pos(960.,555.),Align2::CENTER_CENTER,&self.message,ui_type::font(l,27.,ui_type::Role::Strong),WHITE);
            if small(ui,p,l,l.rect(660.,610.,595.,55.),"reveal-close","Continuer",true,true){self.mystery_reveal=false;self.message.clear();}
        }
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn reference_route_450(){
        assert!(profile::Save::new("test".into(),450,1,0).restore());let r=Route::read();assert_eq!(r.cols,7);assert!(r.nodes.iter().any(|n|n.title=="Mystère 2A"));assert_eq!(r.nodes.iter().filter(|n|n.state==NodeState::Open).count(),1);
        for &(a,b)in &r.links{assert_eq!(r.nodes[a].col+1,r.nodes[b].col);}
    }
}
