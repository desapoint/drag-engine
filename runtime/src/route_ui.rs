//! Seeded route presentation. Nodes, links, availability and rewards are read
//! from the existing engine; no generator or balancing logic is duplicated.
use super::*;
use garage_ui::{rank,status};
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
fn rgb(v:u32)->Color32{Color32::from_rgb((v>>16)as u8,(v>>8)as u8,v as u8)}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct NodeStyle{fg:Color32,edge:Color32,bg:Color32,label:Color32}
fn node_style(n:&Node)->NodeStyle{
    let (mut fg,mut edge,mut bg,mut label)=match n.state{
        NodeState::Open=>(0xf0dfae,0xbbb081,0x2a2b23,0xeaddb3),
        NodeState::Done=>(0xb4d4d3,0x7c9c9e,0x203237,0xb9c9dc),
        NodeState::Skipped=>(0x79889a,0x617084,0x171f2d,0xb9c9dc),
        NodeState::Locked=>(0xb9c9dc,0x617084,0x171f2d,0xb9c9dc),
    };
    if n.rival{
        label=0xf8c9d3;
        if !matches!(n.state,NodeState::Done|NodeState::Open){fg=0xf8c9d3;edge=0xaa6b80;bg=0x452638;}
    }
    if n.start{fg=0xa6c5c0;}
    if n.reward==3{
        label=0xedb878;
        match n.state{NodeState::Open=>{fg=0xffca88;edge=0xd89148;bg=0x392719;},NodeState::Locked=>{fg=0xa27c58;edge=0x695746;},_=>{}}
    }
    if n.reward==4{
        label=0xc9b3ed;
        (fg,edge,bg)=match n.state{NodeState::Open=>(0xead9ff,0xc9b3ed,0x423456),NodeState::Done=>(0xacd2ca,0x7c9c9e,0x203237),_=>(0xc9b3ed,0x8e76b5,0x2b2339)};
    }
    NodeStyle{fg:rgb(fg),edge:rgb(edge),bg:rgb(bg),label:rgb(label)}
}
fn reward(n:&Node)->&'static str{if n.rival{return "Fin du parcours"}match n.reward{1=>"Crédits",2=>"Cartes de pièces",3=>"Crédits + carte",4=>"Récompense aléatoire",_=>""}}
fn difficulty(level:u32)->(&'static str,Color32){match level{1=>("FACILE",rgb(0x9bd0a4)),2=>("NORMAL",rgb(0xc1cfda)),3=>("DIFFICILE",rgb(0xeec68a)),4=>("EXTRÊME",rgb(0xf2a2a0)),_=>("",DIM)}}
fn icon(p:&Painter,c:Pos2,s:f32,n:&Node,col:Color32){
    // Authored paths match legacy SVG's 24px viewbox, rather than
    // approximate oversized line glyphs.
    let point=|x:f32,y:f32|c+vec2(x-12.,y-12.)*s;
    let stroke=Stroke::new(1.7*s,col);
    let line=|pairs:&[(f32,f32)]|{p.add(Shape::line(pairs.iter().map(|(x,y)|point(*x,*y)).collect(),stroke));};
    let arc=|y:f32,full:bool|{let (a,b)=if full{(0.,std::f32::consts::TAU)}else{(0.,std::f32::consts::PI)};p.add(Shape::line((0..=24).map(|i|{let t=a+(b-a)*i as f32/24.;point(12.+8.*t.cos(),y+4.*t.sin())}).collect(),stroke));};
    if n.start{p.add(Shape::convex_polygon(vec![point(8.,5.),point(18.,12.),point(8.,19.)],col,Stroke::NONE));}
    else if n.rival{line(&[(4.,4.),(19.,20.)]);line(&[(20.,4.),(5.,20.)]);line(&[(4.,4.),(4.,11.),(11.,8.)]);line(&[(20.,4.),(20.,11.),(13.,8.)]);}
    else if n.reward==4{
        line(&[(4.,10.),(20.,10.),(20.,20.),(4.,20.),(4.,10.)]);line(&[(3.,6.),(21.,6.),(21.,10.),(3.,10.),(3.,6.)]);line(&[(12.,6.),(12.,20.)]);
        line(&[(12.,6.),(8.,6.2),(5.,4.8),(5.4,2.6),(8.,2.),(10.,3.),(12.,6.),(16.,6.2),(19.,4.8),(18.6,2.6),(16.,2.),(14.,3.),(12.,6.)]);
    }else if n.reward==1{
        arc(8.,true);arc(12.,false);arc(16.,false);line(&[(4.,8.),(4.,16.)]);line(&[(20.,8.),(20.,16.)]);
    }else if n.reward==3{
        line(&[(12.,2.),(21.,7.),(21.,17.),(12.,22.),(3.,17.),(3.,7.),(12.,2.)]);line(&[(13.,5.),(8.,13.),(12.,13.),(11.,19.),(16.,11.),(12.,11.),(13.,5.)]);
    }else{
        line(&[(9.,4.),(19.,4.),(19.,19.),(9.,19.),(9.,4.)]);line(&[(6.,7.),(3.,8.),(6.,21.),(13.,20.)]);line(&[(12.,9.),(16.,9.)]);line(&[(12.,13.),(16.,13.)]);
    }
}
fn badge(p:&Painter,l:Layout,center:Pos2,label:&str,col:Color32){
    let g=ui_type::galley(p,l,label,11.2,TextRole::Mono,0.03,col);
    let r=Rect::from_center_size(center,g.size()+vec2(12.,6.)*l.scale);
    p.rect_filled(r,2.*l.scale,rgb(0x121e29));p.rect_stroke(r,2.*l.scale,Stroke::new(l.scale,col),StrokeKind::Inside);p.galley(r.center()-g.size()*0.5,g,col);
}
/// Place a measured tooltip outside the hovered node; prefer the least
/// obstructed neighbouring area, and keep the panel inside the map.
fn tooltip_rect(route:&Route,l:Layout,i:usize,w:f32,h:f32)->Rect{
    let c=(route.point(l,i)-l.origin)/l.scale;
    let candidates=[(c.x-w/2.,c.y-h-35.),(c.x-w/2.,c.y+113.),(c.x+75.,c.y-h/2.),(c.x-w-75.,c.y-h/2.)];
    let mut best=None::<(f32,Rect)>;
    for (k,(x,y)) in candidates.into_iter().enumerate(){
        let r=l.rect(x.clamp(16.,1920.-w-16.),y.clamp(76.,1080.-h-16.),w,h);
        let overlap=route.nodes.iter().enumerate().map(|(j,_)|{let pt=route.point(l,j);let node=Rect::from_center_size(pt+vec2(0.,36.)*l.scale,vec2(132.,126.)*l.scale);let area=r.intersect(node);area.width().max(0.)*area.height().max(0.)*if j==i{20.}else{1.}}).sum::<f32>();
        let score=overlap/(l.scale*l.scale)+k as f32*10.;
        if best.is_none_or(|(value,_)|score<value){best=Some((score,r));}
    }best.unwrap().1
}
fn node_tooltip(p:&Painter,l:Layout,route:&Route,i:usize,units:display_prefs::Display){
    let n=&route.nodes[i];let style=node_style(n);let (level,cc)=difficulty(n.level);
    let state=match n.state{NodeState::Open=>"Disponible",NodeState::Done=>"Terminé",NodeState::Skipped=>"Non choisie",NodeState::Locked=>"Verrouillé"};
    let reward_label=reward(n);let rows=if n.reward==4{1}else if level.is_empty(){2}else{3};
    let hint=if n.rival{Some("Défaite : fin de run.")}else if n.reward==3{Some("Défi facultatif · adversaire plus rapide.")}else if n.reward==4{Some("Avance une étape sans temps de jeu.")}else{None};
    let w=340.;let h=89.+rows as f32*34.+if hint.is_some(){31.}else{0.};let r=tooltip_rect(route,l,i,w,h);let x=(r.left()-l.origin.x)/l.scale;let y=(r.top()-l.origin.y)/l.scale;
    p.rect_filled(r.translate(vec2(3.,6.)*l.scale),5.*l.scale,Color32::from_black_alpha(76));
    p.rect_filled(r,4.*l.scale,rgb(0x101c27));p.rect_stroke(r,4.*l.scale,Stroke::new(l.scale,rgb(0x485d6c)),StrokeKind::Inside);
    p.rect_filled(Rect::from_min_size(r.min,vec2(r.width(),3.*l.scale)),1.*l.scale,style.edge);
    txt(p,l,x+16.,y+12.,24.,&n.title,style.label,TextRole::Strong);
    txt(p,l,x+16.,y+47.,15.2,format!("Rang {} · {}",rank(route.rank),state),DIM,TextRole::Body);
    ui_layout::divider(p,l,x+16.,x+w-16.,y+75.,rgb(0x354754));
    let row=|offset:f32,label:&str,value:&str,color:Color32|{
        p.text(l.pos(x+16.,y+offset),Align2::LEFT_CENTER,label,l.font(14.4,TextRole::Body),DIM);
        p.text(l.pos(x+w-16.,y+offset),Align2::RIGHT_CENTER,value,l.font(15.2,TextRole::Strong),color);
    };
    let mut cy=94.;
    if n.reward!=4&&!level.is_empty(){row(cy,"Difficulté",level,cc);cy+=34.;}
    row(cy,if n.rival{"Épreuve"}else{"Récompense"},reward_label,style.fg);cy+=34.;
    if n.reward!=4{row(cy,"Distance",&units.distance(402.336),WHITE);}
    if let Some(t)=hint{ui_layout::divider(p,l,x+16.,x+w-16.,y+h-41.,rgb(0x354754));p.text(l.pos(x+16.,y+h-21.),Align2::LEFT_CENTER,t,l.font(13.4,TextRole::Body),DIM);}
}
fn mystery_icon(p:&Painter,c:Pos2,s:f32,kit:bool,col:Color32){
    let pt=|x:f32,y:f32|c+vec2(x-32.,y-32.)*s;
    let line=|pairs:&[(f32,f32)],w:f32|{p.add(Shape::line(pairs.iter().map(|(x,y)|pt(*x,*y)).collect(),Stroke::new(w*s,col)));};
    if kit{
        line(&[(14.,17.),(50.,17.),(55.,26.),(55.,51.),(9.,51.),(9.,26.),(14.,17.)],2.5);
        line(&[(24.,17.),(24.,10.),(40.,10.),(40.,17.)],2.5);line(&[(9.,27.),(55.,27.)],2.5);
        line(&[(32.,33.),(32.,46.)],5.);line(&[(25.5,39.5),(38.5,39.5)],5.);
    }else{
        let arc=|y:f32,full:bool|{let b=if full{std::f32::consts::TAU}else{std::f32::consts::PI};p.add(Shape::line((0..=36).map(|i|{let t=b*i as f32/36.;pt(32.+17.*t.cos(),y+8.*t.sin())}).collect(),Stroke::new(2.5*s,col)));};
        arc(19.,true);arc(31.,false);arc(43.,false);line(&[(15.,19.),(15.,43.)],2.5);line(&[(49.,19.),(49.,43.)],2.5);
    }
}
fn mystery_tier(award:u32)->(&'static str,Color32){match award{3|4=>("JACKPOT",rgb(0xefc97e)),2=>("RÉCOMPENSE",rgb(0xc9b3ed)),_=>("PETIT BUTIN",rgb(0xc9b3ed))}}
impl Runtime{
    pub(super) fn map(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout,dt:f32){
        if self.route.is_none(){self.route=Some(std::sync::Arc::new(Route::read()));}
        let route=self.route.as_ref().unwrap().clone();
        p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,rgb(0x0b131d));
        let mut bg=Mesh::default();let (cols,rows)=(24,14);
        for y in 0..=rows{for x in 0..=cols{let u=x as f32/cols as f32;let v=y as f32/rows as f32;
            let g=(((u-0.5)/0.72).powi(2)+((v-0.55)/0.78).powi(2)).sqrt().clamp(0.,1.);
            let c=if g<=0.56{mix(rgb(0x273847),rgb(0x131d29),g/0.56)}else{mix(rgb(0x131d29),rgb(0x0b131d),(g-0.56)/0.44)};bg.colored_vertex(l.pos(u*1920.,v*1080.),c);
        }}
        for y in 0..rows{for x in 0..cols{let a=(y*(cols+1)+x)as u32;let b=a+cols as u32+1;bg.add_triangle(a,a+1,b);bg.add_triangle(a+1,b+1,b);}}p.add(Shape::mesh(bg));
        p.rect_filled(l.rect(0.,0.,1920.,63.),0.,Color32::from_rgb(15,25,36));
        p.line_segment([l.pos(0.,63.),l.pos(1920.,63.)],Stroke::new(l.scale,Color32::from_rgb(44,60,72)));
        if Self::back_at(ui,p,l,l.rect(40.,ui_layout::COMPACT_BACK_Y,44.,44.),self.drive.is_none()&&!self.mystery_reveal){self.change(Scene::Garage);return}
        txt(p,l,110.,10.,34.,"PARCOURS",WHITE,TextRole::Display);
        let rank_label=ui_type::galley(p,l,&format!("RANG {}",rank(route.rank)),14.4,TextRole::Mono,-0.035,rgb(0xbdcad9));
        p.galley(l.pos(1535.,31.)-vec2(rank_label.size().x,rank_label.size().y*0.5),rank_label,rgb(0xbdcad9));
        for i in 0..8{
            let value=if i==7{0}else{i+1};let allowed=self.drive.is_none()&&!self.mystery_reveal&&status(0)==0&&(value==0||value<route.highest);
            let r=l.rect(1560.+i as f32*35.,11.,if i==7{65.}else{44.},39.);
            let hit=l.rect(1565.+i as f32*35.,11.,if i==7{60.}else{35.},39.);let res=nav_ui::interact(ui,hit,Id::new(("rank",i)),if allowed{Sense::click()}else{Sense::hover()});
            let active=route.preference==value;let (col,edge,fg)=if active{(0xd4e4a7,0xe5efc3,0x182329)}else if !allowed{(0x222c36,0x3b4853,0x667682)}else if res.hovered(){(0x3b505c,0xb4c3c9,0xffffff)}else{(0x263b49,0x617887,0xd5e0e7)};
            let verts=vec![r.left_top()+vec2(10.*l.scale,0.),r.right_top(),r.right_bottom()-vec2(if i==7{0.}else{10.*l.scale},0.),r.left_bottom()];
            p.add(Shape::convex_polygon(verts,rgb(col),Stroke::new(l.scale,rgb(edge))));
            p.text(r.center(),Align2::CENTER_CENTER,if i==7{"Auto"}else{rank(value)},l.font(16.,TextRole::Mono),rgb(fg));
            if res.clicked()&&allowed&&self.run_action(frame,33,value){self.route=Some(std::sync::Arc::new(Route::read()));}
        }
        for &(a,b)in &route.links{
            let from=&route.nodes[a];let to=&route.nodes[b];let (c,w)=if from.state==NodeState::Done&&to.state==NodeState::Done{(rgb(0x82a9ac),2.65)}else if from.state==NodeState::Done&&to.state==NodeState::Open{(rgb(0xd2c79a),2.)}else{(rgb(0x71859c).gamma_multiply(0.52),1.35)};
            p.line_segment([route.point(l,a),route.point(l,b)],Stroke::new(w*l.scale,c));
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
            if n.reward==4{
                // The selection itself is the commitment; no second chance to skip the node.
                if self.run_action(frame,34,n.id){let award=de_f_status(141,n.id);self.message=match award{1|2=>format!("{} crédits",de_f_status(142,award-1)),3=>"Kit secours complet".into(),4=>format!("{} crédits",de_f_status(142,2)),_=>"Récompense reçue".into()};self.route=Some(std::sync::Arc::new(Route::read()));self.mystery_reveal=true;}
            }
            else if self.run_action(frame,1,n.id){self.enter_race(ctx);return}
        }
        let fixture_hover=self.fixture_route_hover.and_then(|kind|route.nodes.iter().position(|n|!n.start&&if kind==0{n.state==NodeState::Open}else{n.reward==kind}));
        let mut hovered=None;
        for (i,n)in route.nodes.iter().enumerate(){
            let c=route.point(l,i);let r=Rect::from_center_size(c,vec2(43.,43.)*l.scale);
            let touch=Rect::from_center_size(c+vec2(0.,36.)*l.scale,vec2(125.,126.)*l.scale);
            let can=n.state==NodeState::Open&&self.drive.is_none()&&!self.mystery_reveal;
            let response=nav_ui::preferred(ui,touch,Id::new(("route",n.id)),if can{Sense::click()}else{Sense::hover()});
            let hot=(response.hovered()||fixture_hover==Some(i))&&!n.start&&self.drive.is_none()&&!self.mystery_reveal;
            if hot{hovered=Some(i);}
            let style=node_style(n);
            let edge=if hot{rgb(0xf1e6bc)}else{style.edge};
            p.rect_filled(r,5.3*l.scale,style.bg);
            if n.state==NodeState::Skipped{
                let dash=5.*l.scale;let gap=3.*l.scale;let stroke=Stroke::new(l.scale,edge);
                for (a,b)in [(r.left_top(),r.right_top()),(r.right_top(),r.right_bottom()),(r.right_bottom(),r.left_bottom()),(r.left_bottom(),r.left_top())]{
                    let delta=b-a;let len=delta.length();let unit=delta/len;let mut t=4.*l.scale;
                    while t<len-4.*l.scale{p.line_segment([a+t*unit,a+(t+dash).min(len-4.*l.scale)*unit],stroke);t+=dash+gap;}
                }
            }else{p.rect_stroke(r,5.3*l.scale,Stroke::new(l.scale,edge),StrokeKind::Inside);}
            icon(p,c,1.28*l.scale,n,style.fg);
            p.text(c+vec2(0.,28.*l.scale),Align2::CENTER_TOP,&n.title,l.font(16.,TextRole::Heavy),style.label);
            if !n.start{
                let detail=if n.state==NodeState::Done{format!("✓ {}",reward(n))}else{reward(n).to_string()};
                p.text(c+vec2(0.,55.*l.scale),Align2::CENTER_TOP,detail,l.font(12.,TextRole::Body),rgb(0xb2bfd3));
                let (label,cc)=difficulty(n.level);if !label.is_empty(){
                    badge(p,l,c+vec2(0.,90.*l.scale),label,cc);
                }
            }
            if response.clicked()&&can{if n.rival&&!route.links.contains(&(route.last,i)){if self.run_action(frame,1,n.id){self.enter_race(ctx);return}}else{let span=(route.point(l,i)-route.point(l,route.last)).length()/l.scale;self.drive=Some(Drive{from:route.last,to:i,elapsed:0.,duration:(0.465+span*0.00093).clamp(0.55,0.92)});ctx.request_repaint();}}
        }
        if let Some(i)=hovered{node_tooltip(p,l,&route,i,self.units);}
        if self.mystery_reveal{
            let award_id=self.route.as_ref().and_then(|r|r.nodes.get(r.last)).map(|n|de_f_status(141,n.id)).unwrap_or(0);
            let (tier,accent)=mystery_tier(award_id);
            let purple=rgb(0xc9b3ed);let box_rect=l.rect(744.,356.,432.,368.);
            nav_ui::overlay(ctx);
            p.rect_filled(l.rect(0.,0.,1920.,1080.),0.,Color32::from_rgba_unmultiplied(7,12,18,187));
            ui_style::dialog_skin(p,l,box_rect,ui_style::DialogSkin::Mystery,accent);
            let center=|y:f32,label:&str,size:f32,role:TextRole,tracking:f32,col:Color32|{
                let g=ui_type::galley(p,l,label,size,role,tracking,col);p.galley(l.pos(960.,y)-g.size()*0.5,g,col);
            };
            center(394.,"RÉCOMPENSE MYSTÈRE",11.52,TextRole::Mono,0.13,purple);
            mystery_icon(p,l.pos(960.,462.),1.5*l.scale,award_id==3,accent);
            center(525.,tier,11.52,TextRole::Mono,0.13,accent);
            let heading=match award_id{1|2=>format!("{} crédits",de_f_status(142,award_id-1)),3=>"Kit secours complet".into(),4=>format!("{} crédits",de_f_status(142,2)),_=>self.message.clone()};
            center(559.,&heading,32.,TextRole::Heavy,-0.035,rgb(0xeff2f5));
            if award_id==3{center(602.,"Ajouté à ton inventaire. Répare entièrement",13.6,TextRole::Body,0.,rgb(0xb8c7d5));center(620.,"la voiture quand tu le souhaites.",13.6,TextRole::Body,0.,rgb(0xb8c7d5));}
            else{center(608.,"Ajoutés à ton solde.",13.6,TextRole::Body,0.,rgb(0xb8c7d5));}
            let r=l.rect(888.,657.,144.,40.);
            let btn=nav_ui::preferred(ui,r,Id::new("reveal-close"),Sense::click());
            p.rect_filled(r,3.*l.scale,if btn.hovered()||btn.has_focus(){rgb(0xead9ff)}else{purple});
            p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,rgb(0xdcccfa)),StrokeKind::Inside);
            p.text(r.center(),Align2::CENTER_CENTER,"Continuer",l.font(16.,TextRole::Heavy),rgb(0x221b31));
            if btn.clicked(){self.mystery_reveal=false;self.message.clear();}
        }
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn reference_route_450(){
        assert!(profile::Save::new("test".into(),450,1,0).restore());let r=Route::read();assert_eq!(r.cols,7);assert!(r.nodes.iter().any(|n|n.title=="Mystère 2A"));assert_eq!(r.nodes.iter().filter(|n|n.state==NodeState::Open).count(),1);
        for &(a,b)in &r.links{assert_eq!(r.nodes[a].col+1,r.nodes[b].col);}
        assert_eq!(mystery_tier(3),("JACKPOT",rgb(0xefc97e)));
        assert_eq!(mystery_tier(4),("JACKPOT",rgb(0xefc97e)));
    }
}
