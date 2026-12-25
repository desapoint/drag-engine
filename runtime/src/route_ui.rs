//! Seeded route presentation. Nodes, links, availability and rewards are read
//! from the existing engine; no generator or balancing logic is duplicated.
use super::*;
use garage_ui::{rank,status};
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub(super) enum NodeState{Done,Skipped,Locked,Open}
#[derive(Clone,Debug)] pub(super) struct Node{pub id:u32,pub title:String,pub reward:u32,pub level:u32,pub points:u32,pub state:NodeState,pub col:usize,pub y:f32,pub rival:bool,pub start:bool}
#[derive(Clone,Debug)] pub(super) struct Route{pub nodes:Vec<Node>,pub links:Vec<(usize,usize)>,pub last:usize,pub cols:usize,pub rank:u32,pub highest:u32,pub preference:u32}
impl Route{
    pub fn read()->Self{
        let steps=status(48)as usize;let current=status(5)as usize;
        let open:Vec<u32>=(0..status(2)).map(|i|de_f_status(3,i)).collect();
        let mut nodes=vec![Node{id:0,title:"Départ".into(),reward:0,level:0,points:0,state:NodeState::Done,col:0,y:50.,rival:false,start:true}];
        let mut columns=vec![vec![0]];let mut last=0;
        for stage in 0..steps{
            let n=de_f_status(49,stage as u32)as usize;let completed=de_f_status(54,stage as u32);
            let mut col=vec![];
            for j in 0..n{
                let k=(stage*4+j)as u32;let id=de_f_status(64,k);let reward=de_f_status(65,k);let level=de_f_status(139,k);let points=de_f_status(166,k);
                let kind=match reward{3=>"Défi",4=>"Mystère",_=>"Course"};
                let suffix=if n==1{"".into()}else{char::from(b'A'+j as u8).to_string()};
                let state=if id==completed{NodeState::Done}else if stage<current{NodeState::Skipped}else if open.contains(&id){NodeState::Open}else{NodeState::Locked};
                let y=match n{1=>50.,2=>[32.,68.][j],3=>[14.,50.,86.][j],_=>[14.,38.,62.,86.][j]};
                let index=nodes.len();if state==NodeState::Done{last=index}
                col.push(index);nodes.push(Node{id,title:format!("{kind} {}{suffix}",stage+1),reward,level,points,state,col:stage+1,y,rival:false,start:false});
            }
            columns.push(col);
        }
        columns.push(vec![nodes.len()]);
        nodes.push(Node{id:status(47),title:format!("Rival {}",status(47)),reward:0,level:3,points:status(167),state:if status(55)!=0{NodeState::Done}else if status(6)!=0{NodeState::Open}else{NodeState::Locked},col:steps+1,y:50.,rival:true,start:false});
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
#[derive(Clone,Copy,PartialEq,Eq)]enum Info{Node(u32),Rank(u32)}
fn info_key()->Id{Id::new("route-touch-info")}
fn info(ctx:&Context)->Option<Info>{ctx.data(|d|d.get_temp(info_key()))}
fn set_info(ctx:&Context,value:Info){ctx.data_mut(|d|d.insert_temp(info_key(),value));ctx.request_repaint();}
pub(super) fn info_open(ctx:&Context)->bool{info(ctx).is_some()}
pub(super) fn close_info(ctx:&Context)->bool{let open=info_open(ctx);ctx.data_mut(|d|d.remove::<Info>(info_key()));if open{ctx.request_repaint();}open}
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
// Logical dimensions are shared by painting and the layout test. The node
// grows in place, without altering its seeded centre or interaction target.
const NODE_SIZE:f32=55.;
const NODE_TITLE_Y:f32=33.;
const NODE_REWARD_Y:f32=61.;
const NODE_BADGE_Y:f32=95.;
const NODE_TEXT_WIDTH:f32=136.;
const NODE_TITLE_HEIGHT:f32=25.;
const NODE_REWARD_HEIGHT:f32=20.;
fn node_label(p:&Painter,l:Layout,at:Pos2,label:&str,size:f32,role:TextRole,color:Color32,height:f32)->Rect{
    // Keep the longest translated reward (including the completed checkmark)
    // within the existing hit rectangle. Font fitting is reserved for labels
    // that actually exceed the allotted width/height.
    let max=vec2(NODE_TEXT_WIDTH,height)*l.scale;
    let mut font_size=size;
    let mut g=ui_type::galley(p,l,label,font_size,role,0.,color);
    let fit=(max.x/g.size().x.max(1.)).min(max.y/g.size().y.max(1.)).min(1.);
    if fit<1.{font_size*=fit*0.97;g=ui_type::galley(p,l,label,font_size,role,0.,color);}
    let at=at-vec2(g.size().x*0.5,0.);
    let bounds=Rect::from_min_size(at,g.size()+vec2(0.,1.2)*l.scale);
    // Subtle text shadow keeps characters legible over diagonal connections
    // without adding opaque label boxes or breaking the graph lines.
    let shadow=Color32::from_black_alpha(170);
    p.galley(at+vec2(0.,1.2)*l.scale,ui_type::galley(p,l,label,font_size,role,0.,shadow),shadow);
    p.galley(at,g,color);
    bounds
}
fn badge(p:&Painter,l:Layout,center:Pos2,label:&str,col:Color32)->Rect{
    let g=ui_type::galley(p,l,label,12.8,TextRole::Mono,0.03,col);
    let r=Rect::from_center_size(center,g.size()+vec2(14.,6.)*l.scale);
    p.rect_filled(r,2.*l.scale,rgb(0x121e29));p.rect_stroke(r,2.*l.scale,Stroke::new(1.15*l.scale,col),StrokeKind::Inside);p.galley(r.center()-g.size()*0.5,g,col);
    r
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum LinkState{Locked,Done,Reachable,Driving}
fn link_state(route:&Route,a:usize,b:usize,drive:Option<Drive>)->LinkState{
    if drive.is_some_and(|d|d.from==a&&d.to==b){LinkState::Driving}
    else if route.nodes[a].state==NodeState::Done&&route.nodes[b].state==NodeState::Done{LinkState::Done}
    else if route.nodes[a].state==NodeState::Done&&route.nodes[b].state==NodeState::Open{LinkState::Reachable}
    else{LinkState::Locked}
}
fn paint_link(p:&Painter,l:Layout,ends:[Pos2;2],state:LinkState){
    let (color,width)=match state{
        LinkState::Locked=>(rgb(0x71859c).gamma_multiply(0.46),1.35),
        LinkState::Done=>(rgb(0x82a9ac),3.45),
        LinkState::Reachable=>(rgb(0xf0dfaa),3.85),
        LinkState::Driving=>(rgb(0xffedbb),4.4),
    };
    if matches!(state,LinkState::Reachable|LinkState::Driving){
        p.line_segment(ends,Stroke::new((width+3.)*l.scale,Color32::from_rgba_unmultiplied(240,223,170,36)));
    }
    p.line_segment(ends,Stroke::new(width*l.scale,color));
}
/// Place a measured tooltip outside the hovered node; prefer the least
/// obstructed neighbouring area, and keep the panel inside the map.
fn node_hit(c:Pos2,l:Layout)->Rect{
    // 12% larger interaction area; even the closest four-row centres
    // are 158.4 logical px apart, so no two vertical targets overlap.
    Rect::from_center_size(c+vec2(0.,39.)*l.scale,vec2(140.,142.)*l.scale)
}
fn tooltip_rect(route:&Route,l:Layout,i:usize,w:f32,h:f32)->Rect{
    let point=route.point(l,i)-l.origin;let c=vec2(point.x/l.x_scale,point.y/l.scale);
    let candidates=[(c.x-w/2.,c.y-h-43.),(c.x-w/2.,c.y+124.),(c.x+85.,c.y-h/2.),(c.x-w-85.,c.y-h/2.)];
    let mut best=None::<(f32,Rect)>;
    for (k,(x,y)) in candidates.into_iter().enumerate(){
        let r=l.rect(x.clamp(16.,1920.-w-16.),y.clamp(76.,1080.-h-16.),w,h);
        let overlap=route.nodes.iter().enumerate().map(|(j,n)|{let node=node_hit(route.point(l,j),l).expand(8.*l.scale);let area=r.intersect(node);area.width().max(0.)*area.height().max(0.)*if j==i{30.}else if n.state==NodeState::Open{8.}else{1.}}).sum::<f32>();
        let score=overlap/(l.scale*l.scale)+k as f32*10.;
        if best.is_none_or(|(value,_)|score<value){best=Some((score,r));}
    }best.unwrap().1
}
fn node_tooltip(p:&Painter,l:Layout,route:&Route,i:usize,units:display_prefs::Display){
    let n=&route.nodes[i];let style=node_style(n);let (level,cc)=difficulty(n.level);
    let state=match n.state{NodeState::Open=>"Disponible",NodeState::Done=>"Terminé",NodeState::Skipped=>"Non choisie",NodeState::Locked=>"Verrouillé"};
    let reward_label=if n.reward==4&&n.state==NodeState::Done{let award=de_f_status(141,n.id);mystery_heading(award)}else{reward(n).to_owned()};
    let rows=(if n.reward==4{1}else if level.is_empty(){2}else{3})+u32::from(n.points>0);
    let hint=if n.rival{Some("Défaite : fin de run.")}else if n.reward==3{Some("Défi facultatif · adversaire plus rapide.")}else if n.reward==4{Some("Avance une étape sans temps de jeu.")}else{None};
    let w=340.;let h=89.+rows as f32*34.+if hint.is_some(){31.}else{0.};let r=tooltip_rect(route,l,i,w,h);let x=(r.left()-l.origin.x)/l.x_scale;let y=(r.top()-l.origin.y)/l.scale;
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
    row(cy,if n.rival{"Épreuve"}else{"Récompense"},&reward_label,style.fg);cy+=34.;
    if n.points>0{row(cy,"Progression",&format!("+{} pts",n.points),GREEN);cy+=34.;}
    if n.reward!=4{row(cy,"Distance",&units.distance(402.336),WHITE);}
    if let Some(t)=hint{ui_layout::divider(p,l,x+16.,x+w-16.,y+h-41.,rgb(0x354754));p.text(l.pos(x+16.,y+h-21.),Align2::LEFT_CENTER,t,l.font(13.4,TextRole::Body),DIM);}
}
fn mystery_heading(award:u32)->String{match award{
    1|2=>format!("{} crédits",de_f_status(142,award-1)),
    3=>"Kit secours complet".into(),4=>format!("{} crédits",de_f_status(142,2)),
    1001..=1420=>reward_ui::card_name(award-1000).into(),
    _=>"Récompense reçue".into(),
}}
/// A real bundled image, loaded once per context and reused. Uses the exact
/// approved transparent rescue case from the reward-card catalogue.
fn rescue_art(ctx:&Context,p:&Painter,c:Pos2,s:f32){
    let key=Id::new("mystery-rescue-webp");
    let existing=ctx.data(|d|d.get_temp::<TextureHandle>(key));
    let art=existing.unwrap_or_else(||{
        let img=image::load_from_memory(include_bytes!("../assets/rewards/rescue-kit.webp")).expect("bundled rescue artwork").into_rgba8();
        let tex=sprite::texture(ctx,"mystery-rescue-webp",img);
        ctx.data_mut(|d|d.insert_temp(key,tex.clone()));tex
    });
    p.image(art.id(),Rect::from_center_size(c,vec2(132.,132.)*s),Rect::from_min_max(pos2(0.,0.),pos2(1.,1.)),WHITE);
}
/// Isometric grooved metal tokens with stepped cel lighting, bevelled edges
/// and a stamped inset. No external asset or runtime rasterization needed.
fn credit_art(p:&Painter,c:Pos2,s:f32,award:u32){
    let pt=|x:f32,y:f32|c+vec2(x,y)*s;
    p.add(Shape::ellipse_filled(pt(0.,36.),vec2(53.,10.)*s,Color32::from_black_alpha(86)));
    let coin=|x:f32,y:f32,r:f32|{
        let ry=r*0.43;let h=6.;let thickness=1.3;
        // Projected cylindrical edge, darker towards the right.
        let mut side=Mesh::default();
        for i in 0..=32{
            let a=std::f32::consts::PI*i as f32/32.;
            let light=(0.50-0.46*a.cos()+0.17*a.sin()).clamp(0.,1.);
            let color=mix(rgb(0x68431d),rgb(0xe2af4e),light);
            let pos=pt(x+r*a.cos(),y+ry*a.sin());
            side.colored_vertex(pos,color);side.colored_vertex(pos+vec2(0.,h)*s,mix(color,rgb(0x543516),0.24));
            if i>0{let j=i*2;side.add_triangle(j-2,j-1,j);side.add_triangle(j-1,j+1,j);}
        }
        p.add(Shape::mesh(side));
        for i in 1..32{
            let a=std::f32::consts::PI*i as f32/32.;
            let q=pt(x+r*a.cos(),y+ry*a.sin()+thickness);
            p.line_segment([q,q+vec2(0.,h-2.*thickness)*s],Stroke::new(0.9*s,Color32::from_black_alpha(66)));
        }
        let top=pt(x,y);
        p.add(Shape::ellipse_filled(top,vec2(r,ry)*s,rgb(0xd8a442)));
        p.add(Shape::ellipse_stroke(top,vec2(r,ry)*s,Stroke::new(1.3*s,rgb(0x80571d))));
        p.add(Shape::ellipse_filled(top,vec2(r-3.,ry-1.4)*s,rgb(0xe8be62)));
        p.add(Shape::ellipse_stroke(top,vec2(r-5.,ry-2.3)*s,Stroke::new(1.0*s,rgb(0xb47d2d))));
        p.add(Shape::ellipse_stroke(top+vec2(-0.8,-0.9)*s,vec2(r-6.,ry-3.2)*s,Stroke::new(0.85*s,rgb(0xffdf92))));
        // Embossed central hexagon recalls the game's unbranded token.
        let hex:Vec<_>=(0..6).map(|i|{let a=std::f32::consts::TAU*i as f32/6.;pt(x+r*0.28*a.cos(),y+ry*0.33*a.sin())}).collect();
        p.add(Shape::convex_polygon(hex,rgb(0xc89536),Stroke::new(0.8*s,rgb(0xffdf93))));
    };
    let stack=|x:f32,y:f32,r:f32,count:u32|{for j in 0..count{coin(x,y-j as f32*5.8,r);}};
    // Back stack first; all objects share the same projection and lighting.
    stack(21.,12.,23.,if award==4{8}else if award==2{5}else{3});
    stack(-21.,23.,26.,if award==4{6}else if award==2{4}else{2});
    if award>=2{stack(18.,30.,22.,if award==4{3}else{1});}
}
fn mystery_tier(award:u32)->(&'static str,Color32){match award{3|4=>("JACKPOT",rgb(0xefc97e)),1001..=1420=>("BONUS DE RUN",rgb(0xc9b3ed)),2=>("RÉCOMPENSE",rgb(0xc9b3ed)),_=>("PETIT BUTIN",rgb(0xc9b3ed))}}
impl Runtime{
    // One action path is shared by the original desktop click and the
    // separately confirmed touch preview. No journal entry on opening info.
    fn start_route_node(&mut self,ctx:&Context,frame:&mut eframe::Frame,l:Layout,route:&Route,i:usize)->bool{
        let n=&route.nodes[i];
        if n.state!=NodeState::Open||self.drive.is_some()||self.mystery_reveal{return false}
        if n.rival&&!route.links.contains(&(route.last,i)){
            if self.run_action(frame,1,n.id){self.enter_race(ctx);return true}
        }else{let span=(route.point(l,i)-route.point(l,route.last)).length()/l.scale;self.drive=Some(Drive{from:route.last,to:i,elapsed:0.,duration:(0.465+span*0.00093).clamp(0.55,0.92)});ctx.request_repaint();}
        false
    }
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
        if self.session_header(ctx,ui,p,l,None){return}
        txt(p,l,68.,113.,34.,"PARCOURS",WHITE,TextRole::Display);
        txt(p,l,68.,164.,18.,format!("Arbre {} · {} / {} étapes",rank(route.rank),status(5),status(48)),DIM,TextRole::Body);
        if !l.compact(){self.session_budget(p,l,200.);}else{txt(p,l,560.,164.,22.,"Toucher une épreuve pour ses détails.",DIM,TextRole::Body);}
        let rank_label=ui_type::galley(p,l,&format!("RANG {}",rank(route.rank)),14.4,TextRole::Mono,-0.035,rgb(0xbdcad9));
        p.galley(l.pos(if l.compact(){1100.}else{1535.},142.)-vec2(rank_label.size().x,rank_label.size().y*0.5),rank_label,rgb(0xbdcad9));
        for i in 0..8{
            let value=if i==7{0}else{i+1};let allowed=self.drive.is_none()&&!self.mystery_reveal&&status(0)==0&&(value==0||value<route.highest);
            let r=if l.compact(){l.rect(1120.+i as f32*96.,108.,88.,80.)}else{l.rect(1560.+i as f32*35.,120.,if i==7{65.}else{44.},39.)};
            let hit=if l.compact(){r}else{l.rect(1565.+i as f32*35.,120.,if i==7{60.}else{35.},39.)};let preview=l.compact()&&self.drive.is_none()&&!self.mystery_reveal;let res=nav_ui::interact(ui,hit,Id::new(("rank",i)),if allowed||preview{Sense::click()}else{Sense::hover()});
            let active=route.preference==value;let (col,edge,fg)=if active{(0xd4e4a7,0xe5efc3,0x182329)}else if !allowed{(0x222c36,0x3b4853,0x667682)}else if res.hovered(){(0x3b505c,0xb4c3c9,0xffffff)}else{(0x263b49,0x617887,0xd5e0e7)};
            let verts=vec![r.left_top()+vec2(10.*l.scale,0.),r.right_top(),r.right_bottom()-vec2(if i==7{0.}else{10.*l.scale},0.),r.left_bottom()];
            p.add(Shape::convex_polygon(verts,rgb(col),Stroke::new(l.scale,rgb(edge))));
            p.text(r.center(),Align2::CENTER_CENTER,if i==7{"Auto"}else{rank(value)},l.font(if l.compact(){27.}else{16.},TextRole::Mono),rgb(fg));
            if !l.compact()&&res.hovered(){res.clone().on_hover_text(if value==0{format!("Prochain arbre : rang maximal {}",rank(route.highest))}else{format!("Prochain arbre : rang maximal {}",rank(value))});}
            if res.clicked(){if preview{set_info(ctx,Info::Rank(value));}else if allowed&&self.run_action(frame,33,value){self.route=Some(std::sync::Arc::new(Route::read()));}}
        }
        // Draw low-priority connections first, so the reachable and currently
        // driven edges stay distinct where they meet other links at a node.
        for pass in [LinkState::Locked,LinkState::Done,LinkState::Reachable,LinkState::Driving]{
            for &(a,b)in &route.links{
                let state=link_state(&route,a,b,self.drive);
                if state==pass{paint_link(p,l,[route.point(l,a),route.point(l,b)],state);}
            }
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
            let c=route.point(l,i);let r=Rect::from_center_size(c,vec2(NODE_SIZE,NODE_SIZE)*l.scale);
            let touch=node_hit(c,l);
            let can=n.state==NodeState::Open&&self.drive.is_none()&&!self.mystery_reveal;
            let preview=l.compact()&&!n.start&&self.drive.is_none()&&!self.mystery_reveal;
            let response=nav_ui::preferred(ui,touch,Id::new(("route",n.id)),if can||preview{Sense::click()}else{Sense::hover()});
            let hot=(response.hovered()||fixture_hover==Some(i))&&!n.start&&self.drive.is_none()&&!self.mystery_reveal;
            if hot&&!l.compact(){hovered=Some(i);}
            let style=node_style(n);
            let edge=if hot{rgb(0xf1e6bc)}else{style.edge};
            p.rect_filled(r,6.*l.scale,style.bg);
            if n.state==NodeState::Skipped{
                let dash=5.*l.scale;let gap=3.*l.scale;let stroke=Stroke::new(l.scale,edge);
                for (a,b)in [(r.left_top(),r.right_top()),(r.right_top(),r.right_bottom()),(r.right_bottom(),r.left_bottom()),(r.left_bottom(),r.left_top())]{
                    let delta=b-a;let len=delta.length();let unit=delta/len;let mut t=4.*l.scale;
                    while t<len-4.*l.scale{p.line_segment([a+t*unit,a+(t+dash).min(len-4.*l.scale)*unit],stroke);t+=dash+gap;}
                }
            }else{p.rect_stroke(r,6.*l.scale,Stroke::new(if can{1.4*l.scale}else{l.scale},edge),StrokeKind::Inside);}
            icon(p,c,1.64*l.scale,n,style.fg);
            node_label(p,l,c+vec2(0.,NODE_TITLE_Y*l.scale),&n.title,18.,TextRole::Heavy,style.label,NODE_TITLE_HEIGHT);
            if !n.start{
                let detail=if n.state==NodeState::Done{format!("✓ {}",reward(n))}else{reward(n).to_string()};
                let detail_col=if n.state==NodeState::Open{rgb(0xe1d9c5)}else{rgb(0xb2bfd3)};
                node_label(p,l,c+vec2(0.,NODE_REWARD_Y*l.scale),&detail,13.8,TextRole::Body,detail_col,NODE_REWARD_HEIGHT);
                let (label,cc)=difficulty(n.level);if !label.is_empty(){
                    badge(p,l,c+vec2(0.,NODE_BADGE_Y*l.scale),label,cc);
                }
            }
            if response.clicked(){if preview{set_info(ctx,Info::Node(n.id));}else if can&&self.start_route_node(ctx,frame,l,&route,i){return;}}
        }
        if let Some(i)=hovered{node_tooltip(p,l,&route,i,self.units);}
        if let Some(selection)=info(ctx){
            use ui_style::InfoChoice;
            match selection{
                Info::Node(id)=>{if let Some(i)=route.nodes.iter().position(|n|n.id==id&&!n.start){
                    let n=&route.nodes[i];let can=n.state==NodeState::Open&&self.drive.is_none()&&!self.mystery_reveal;
                    let state=match n.state{NodeState::Open=>"Disponible",NodeState::Done=>"Terminé",NodeState::Skipped=>"Non choisie",NodeState::Locked=>"Verrouillé"};
                    let level=difficulty(n.level);let mut rows=Vec::new();
                    if n.reward!=4&&!level.0.is_empty(){rows.push(("Difficulté",level.0.to_owned(),level.1));}
                    let reward_text=if n.reward==4&&n.state==NodeState::Done{mystery_heading(de_f_status(141,n.id))}else{reward(n).to_owned()};
                    rows.push(("Récompense",reward_text,node_style(n).fg));
                    if n.points>0{rows.push(("Progression",format!("+{} pts",n.points),GREEN));}
                    if n.reward!=4{rows.push(("Distance",self.units.distance(402.336),WHITE));}
                    let hint=if n.rival{"Défaite : fin de run."}else if n.reward==3{"Défi facultatif : adversaire plus rapide."}else if n.reward==4{"Avance une étape sans temps de jeu."}else{""};
                    let subtitle=format!("Rang {} · {}",rank(route.rank),state);
                    let confirm=can.then_some(if n.reward==4{"Révéler"}else{"Lancer la course"});
                    match ui_style::info_dialog(ctx,ui,p,l,&n.title,&subtitle,&rows,hint,confirm){
                        InfoChoice::Close=>{close_info(ctx);},
                        InfoChoice::Confirm=>{close_info(ctx);if can&&self.start_route_node(ctx,frame,l,&route,i){return;}},
                        InfoChoice::None=>{}
                    }
                }else{close_info(ctx);}},
                Info::Rank(value)=>{
                    let allowed=self.drive.is_none()&&!self.mystery_reveal&&status(0)==0&&(value==0||value<route.highest);
                    let selected=value==route.preference;
                    let title=if value==0{"Rang automatique".to_owned()}else{format!("Rang {}",rank(value))};
                    let rows=[("Rang maximal",rank(if value==0{route.highest}else{value}).to_owned(),WHITE),("Rang débloqué",rank(route.highest).to_owned(),GREEN)];
                    let hint=if allowed{"S’applique au prochain arbre. Des rangs inférieurs peuvent apparaître."}else{"Ce rang n’est pas disponible pour le prochain arbre."};
                    match ui_style::info_dialog(ctx,ui,p,l,&title,if selected{"Choix actif"}else if allowed{"Disponible"}else{"Verrouillé"},&rows,hint,(allowed&&!selected).then_some("Appliquer")){
                        InfoChoice::Close=>{close_info(ctx);},
                        InfoChoice::Confirm=>{close_info(ctx);if allowed&&!selected&&self.run_action(frame,33,value){self.route=Some(std::sync::Arc::new(Route::read()));}},
                        InfoChoice::None=>{}
                    }
                }
            }
        }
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
            if award_id==3{rescue_art(ctx,p,l.pos(960.,459.),l.scale);}else if award_id>=1000{reward_ui::mystery_art(ctx,p,l.pos(960.,459.),l.scale,award_id-1000);}else{credit_art(p,l.pos(960.,463.),l.scale,award_id);}
            center(525.,tier,11.52,TextRole::Mono,0.13,accent);
            let heading=if award_id==0{self.message.clone()}else{mystery_heading(award_id)};
            center(559.,&heading,32.,TextRole::Heavy,-0.035,rgb(0xeff2f5));
            if award_id==3{center(602.,"Ajouté à ton inventaire. Répare entièrement",13.6,TextRole::Body,0.,rgb(0xb8c7d5));center(620.,"la voiture quand tu le souhaites.",13.6,TextRole::Body,0.,rgb(0xb8c7d5));}
            else if award_id>=1000{let id=award_id-1000;let level=de_f_status(151,id);let rarity=drag_engine::card_rewards::Rarity::from_id(de_f_status(152,id)as u8);center(608.,&format!("{} · Niv. {level}{}",rarity.name(),if de_f_status(153,id)==2{" · Inactif"}else{""}),13.6,TextRole::Body,0.,rgb(0xb8c7d5));}
            else{center(608.,"Ajoutés à ton solde.",13.6,TextRole::Body,0.,rgb(0xb8c7d5));}
            let r=l.rect(888.,657.,144.,40.);
            let spec=ui_style::ControlSpec::new(ui_style::ButtonRole::Primary);
            if let Some(btn)=ui_style::control(ui,p,r,Id::new("reveal-close"),spec){
                let hot=btn.state.hot;let pressed=btn.state.pressed;
                let fill=if pressed{mix(purple,rgb(0x221b31),0.16)}else if hot{rgb(0xead9ff)}else{purple};
                p.rect_filled(r,3.*l.scale,fill);
                p.rect_stroke(r,3.*l.scale,Stroke::new(l.scale,rgb(0xdcccfa)),StrokeKind::Inside);
                ui_style::control_text(p,l,r,"Continuer",16.,TextRole::Heavy,rgb(0x221b31));
                if btn.clicked(){self.mystery_reveal=false;self.message.clear();}
            }
        }
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn enlarged_node_labels_fit_unchanged_hit_targets(){
        let ctx=Context::default();ctx.set_fonts(ui_type::fonts());
        let _=ctx.run(eframe::egui::RawInput::default(),|ctx|{
            let p=ctx.layer_painter(eframe::egui::LayerId::background());
            let l=Layout::uniform(pos2(0.,0.),1.);
            // A four-node stage is the tightest allowed vertical layout.
            let centers=[14.,38.,62.,86.].map(|y|l.pos(960.,242.+6.6*y));
            for &c in &centers{
                let hit=node_hit(c,l);
                let tile=Rect::from_center_size(c,vec2(NODE_SIZE,NODE_SIZE));
                let title=node_label(&p,l,c+vec2(0.,NODE_TITLE_Y),"Mystère 5D",18.,TextRole::Heavy,WHITE,NODE_TITLE_HEIGHT);
                let details=node_label(&p,l,c+vec2(0.,NODE_REWARD_Y),"✓ Récompense aléatoire",13.8,TextRole::Body,WHITE,NODE_REWARD_HEIGHT);
                let badge=badge(&p,l,c+vec2(0.,NODE_BADGE_Y),"DIFFICILE",WHITE);
                for r in [tile,title,details,badge]{assert!(hit.contains_rect(r),"{r:?} not in {hit:?}");}
                assert!(tile.bottom()<title.top()&&title.bottom()<details.top()&&details.bottom()<badge.top());
                for &other in &centers{if c!=other{assert!(!hit.intersects(node_hit(other,l)));}}
            }
        });
    }
    #[test]fn reference_route_450(){
        assert!(profile::Save::new("test".into(),450,1,0).restore());let r=Route::read();assert_eq!(r.cols,7);assert!(r.nodes.iter().any(|n|n.title=="Mystère 2A"));assert_eq!(r.nodes.iter().filter(|n|n.state==NodeState::Open).count(),1);
        for &(a,b)in &r.links{assert_eq!(r.nodes[a].col+1,r.nodes[b].col);}
        assert_eq!(mystery_tier(3),("JACKPOT",rgb(0xefc97e)));
        assert_eq!(mystery_tier(4),("JACKPOT",rgb(0xefc97e)));
        let l=Layout::uniform(pos2(0.,0.),1.);
        // Larger node interactions still fit between the nearest columns
        // and the densest possible rows; tooltip doesn't cover its target.
        for i in 0..r.nodes.len(){for j in 0..i{
            let a=node_hit(r.point(l,i),l);let b=node_hit(r.point(l,j),l);
            let overlap=a.intersect(b);assert!(overlap.width()<=0.||overlap.height()<=0.);
        }}
        for i in 1..r.nodes.len(){
            let t=tooltip_rect(&r,l,i,340.,222.);
            let area=t.intersect(node_hit(r.point(l,i),l));
            assert!(area.width()<=0.||area.height()<=0.);
            assert!(t.left()>=16.&&t.right()<=1904.&&t.top()>=76.&&t.bottom()<=1064.);
        }
    }
}
