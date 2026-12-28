//! Existing alpha market and inventory views; all transactions go through
//! session opcodes, with a snapshot checked at confirmation. No stock,
//! prices, part performance or wear are calculated by presentation.
use super::*;
use garage_ui::{small,status,rank,condition_color,cash,economy};
const CATEGORIES:[(u32,&str);13]=[(99,"Toutes"),(0,"Moteur"),(1,"Boîte"),(2,"Embrayage"),(3,"Pneus"),(4,"Fluides"),(6,"Freins"),(5,"Véhicules"),(8,"Suralimentation"),(10,"Carburant"),(11,"Refroidissement"),(12,"Différentiel"),(13,"Châssis / suspension")];
pub(super) const CATEGORY_SLOT:f32=42.;
const ROW_STEP:f32=67.;
// A single table geometry for inventory, market and deliveries. Headers
// and values share anchors; separate clips prevent a long name/spec from
// entering the next logical column.
const LIST_NAME_X:f32=438.;
const LIST_STATUS_X:f32=824.;
const LIST_HEALTH_RIGHT:f32=1087.;
const LIST_TRAILING_RIGHT:f32=1208.;
const LIST_NAME_WIDTH:f32=LIST_STATUS_X-LIST_NAME_X-18.;
const ART_PAD:f32=12.;
const TABLE_LINE:Color32=Color32::from_rgb(55,73,85);
const STATUS_GOOD:Color32=Color32::from_rgb(215,232,175);
const STATUS_WARN:Color32=Color32::from_rgb(224,193,138);
const STATUS_NEUTRAL:Color32=Color32::from_rgb(185,204,207);
const BASE:[&str;5]=["Moteur","Boîte","Embrayage","Pneus","Fluides"];
const CLUTCH:[&str;6]=["","Embrayage origine","Embrayage renforcé","Embrayage incompatible","Embrayage compétition","Embrayage drag"];
const CLUTCH_SPEC:[&str;6]=["","Organique","Organique renforcé","Céramique · autre boîte","Céramétallique","Multidisque"];
const CLUTCH_ENG:[&str;6]=["","Progressif","Plus ferme","Brusque","Ferme","Très ferme"];
const ROLL:[&str;43]=["","Pneus route","Pneus drag tendres","Pneus endurance","Pneus · jante incompatible","Freins origine","Freins sprint","Freins endurance","Freins · fixation incompatible","Admission origine","Turbo route","Compresseur Roots","Turbo · collecteur incompatible","Pompe origine","Pompe haut débit","Pompe incompatible","Injecteurs origine","Injecteurs haut débit","Injecteurs incompatibles","Radiateur origine","Radiateur haute capacité","Circuit huile origine","Refroidisseur huile","Échangeur du kit","Intercooler haut débit","Radiateur incompatible","Refroidisseur incompatible","Échangeur incompatible","Volant moteur origine","Volant moteur allégé","Volant moteur lourd","Volant moteur incompatible","Boîte origine","Boîte renforcée","Boîte rapports rapprochés","Boîte drag","Boîte incompatible","Différentiel ouvert","Différentiel hélicoïdal","Différentiel à disques","Pont court hélicoïdal","Pont long ouvert","Différentiel incompatible"];
const ROLL_SPEC:[&str;43]=["","Gomme route · jeu complet","Gomme tendre · départs","Gomme durable · jeu complet","Diamètre incompatible","Disques / plaquettes route","Mordant élevé · circuit court","Résistance thermique","Fixation incompatible","Atmosphérique","Kit complet · turbo","Kit complet · entraînement courroie","Collecteur incompatible","Pompe électrique","Pompe électrique renforcée","Autre raccord","Jeu 4 injecteurs","Jeu 4 injecteurs haut débit","Autre montage","Circuit liquide moteur","Radiateur élargi","Refroidissement passif","Circuit huile externe","Circuit de suralimentation","Échangeur air-air","Fixation incompatible","Raccord incompatible","Montage incompatible","Acier · masse standard","Acier usiné · faible inertie","Acier · forte inertie","Autre fixation","5 MT · origine","5 MT · pignons renforcés","5 MT · étagement rapproché","5 MT · haute capacité","Autre carter","Ouvert · pont standard","Autobloquant hélicoïdal","Autobloquant à disques","Pont +12 % · hélicoïdal","Pont -10 % · ouvert","Autre pont"];
fn st(k:u32,i:u32)->u32{de_f_status(k,i)}
fn day_text(t:u32)->String{display_prefs::day_text(t,status(30))}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]pub enum View{Inventory,Market,Orders}
#[derive(Clone,Copy,PartialEq,Eq,Debug)]enum Where{Installed,Spare,Stock,Order,Delivery}
#[derive(Clone,PartialEq,Eq,Debug)]struct Part{key:String,cat:u32,kind:u32,id:u32,slot:u32,at:Where,health:Option<u32>,price:u32,express:u32,due:u32,legacy:bool,spec:String,name:String}
impl Part{
    fn generic(key:String,cat:u32,at:Where)->Self{Self{key,cat,kind:0,id:0,slot:0,at,health:Some(100),price:0,express:0,due:0,legacy:false,spec:"Remplacement neuf".into(),name:if cat==5{"Civic EK bricolée".into()}else{BASE.get(cat as usize).copied().unwrap_or("Freins").into()}}}
    fn clutch(key:String,kind:u32,at:Where)->Self{let mut p=Self::generic(key,2,at);p.kind=kind;p.name=CLUTCH.get(kind as usize).copied().unwrap_or("Embrayage").into();p.spec=format!("{} · {} · {:.1} kN",CLUTCH_SPEC.get(kind as usize).copied().unwrap_or(""),CLUTCH_ENG.get(kind as usize).copied().unwrap_or(""),st(179,kind)as f32/1000.);p}
    fn rolling(key:String,kind:u32,at:Where)->Self{let mut p=Self::generic(key,if (199..=202).contains(&kind){3}else if (203..=205).contains(&kind){6}else if (180..=198).contains(&kind){13}else if kind>=147{12}else if kind>=68{0}else if (61..=63).contains(&kind){13}else if kind>=64{3}else if kind>=43{6}else if kind<5{3}else if kind<9{6}else if kind<13{8}else if kind<19{10}else if kind<28{11}else if kind<32{2}else if kind<37{1}else{12},at);p.kind=kind;p.name=ROLL.get(kind as usize).copied().unwrap_or("Pièce").into();p.spec=ROLL_SPEC.get(kind as usize).copied().unwrap_or("").into();if (43..=60).contains(&kind){let slot=(kind-43)/3;let group=["Plaquettes","Disques","Étriers"][(slot%3)as usize];let axle=if slot<3{"avant"}else{"arrière"};let level=["Origine","Sprint","Endurance"][((kind-43)%3)as usize];p.name=format!("{group} {axle} · {level}");p.spec=format!("Paire {axle} · {level}");}if (61..=67).contains(&kind){let (name,spec)=match kind{
        61=>("Suspension origine","Ressorts / amortisseurs fixes"),62=>("Combinés filetés sport","Réglages guidés · sport"),63=>("Combinés filetés drag","Réglages guidés · départ"),64=>("Jantes origine","15 × 6 · 7,5 kg / roue"),65=>("Jantes forgées","15 × 6 · 5,4 kg / roue"),66=>("Jantes acier","15 × 6 · 9,5 kg / roue"),_=>("Jantes incompatibles","17 po · autre monte")};p.name=name.into();p.spec=spec.into();if at==Where::Installed&&(62..=63).contains(&kind){p.spec=format!("{} · {}",spec,["Origine","Départ","Sport"][status(212).min(2) as usize]);}}if kind>=68{let (name,spec)=match kind{
        68=>("Bloc moteur origine","Bloc compatible · fonte/alu origine"),69=>("Bloc moteur renforcé","Chemises et renforts adaptés"),70=>("Bloc moteur drag","Préparation haute pression"),71=>("Bloc incompatible","Autre famille moteur"),72=>("Pistons et bielles origine","Ensemble 4 cylindres"),73=>("Pistons et bielles forgés","Ensemble forgé · 4 cylindres"),74=>("Pistons et bielles drag","Ensemble haute charge · 4 cylindres"),76=>("Vilebrequin origine","Course origine · coussinets inclus"),77=>("Vilebrequin forgé","Course origine · renforcé"),78=>("Vilebrequin drag allégé","Course origine · faible inertie"),79=>("Vilebrequin stroker","Course +15 % · kit apparié"),80=>("Pistons et bielles stroker","Géométrie longue course appariée"),81=>("Vilebrequin incompatible","Autre famille moteur"),82=>("Culasse origine","Soupapes, ressorts et guides inclus"),83=>("Culasse sport","Conduits et ressorts préparés"),84=>("Culasse drag","Haut débit et ressorts renforcés"),85=>("Culasse incompatible","Autre famille moteur"),86=>("Arbre à cames origine","Profil constructeur"),87=>("Arbre à cames couple","Bas régime"),88=>("Arbre à cames polyvalent","Mi et haut régime"),89=>("Arbre à cames haut régime","Débit haut régime · couple réduit en bas"),90=>("Arbre à cames incompatible","Autre famille moteur"),_=>("Ensemble incompatible","Autre famille moteur")};p.name=name.into();p.spec=spec.into();}if (91..=93).contains(&kind){let (name,spec)=match kind{91=>("ECU origine","Cartographie fixe / reprogrammable"),92=>("ECU programmable","Réglage libre · limites mécaniques inchangées"),_=>("ECU incompatible","Autre faisceau / moteur")};p.name=name.into();p.spec=spec.into();}if (94..=97).contains(&kind){let (name,spec)=match kind{94=>("Allumage origine","Bougies, bobines et câblage"),95=>("Allumage sport","Kit renforcé · forte charge"),96=>("Allumage drag","Kit haute charge et haut régime"),_=>("Allumage incompatible","Autre moteur / faisceau")};p.name=name.into();p.spec=spec.into();}if (98..=102).contains(&kind){let (name,spec)=match kind{98=>("Collecteur admission origine","Conduits et plénum · origine"),99=>("Collecteur admission couple","Conduits longs · bas régime"),100=>("Collecteur admission polyvalent","Mi-régime et haut régime"),101=>("Collecteur admission drag","Conduits courts · haut régime"),_=>("Collecteur incompatible","Autre famille moteur")};p.name=name.into();p.spec=spec.into();}if kind==23&&at==Where::Installed&&status(172)==0{p.name="Admission sans échangeur".into();p.spec="Inactif sans boost".into();}if (103..=114).contains(&kind){let (name,spec)=match kind{
103=>("Admission externe origine","Boîtier et filtre origine"),104=>("Admission air frais","Filtre et conduit isolés"),105=>("Admission drag","Filtre et conduit grand débit"),107=>("Collecteur échappement origine","Collecteur standard"),108=>("Collecteur échappement couple","Accord bas régime"),109=>("Collecteur échappement drag","Accord haut régime"),111=>("Ligne échappement origine","Ligne complète"),112=>("Ligne échappement sport","Débit intermédiaire"),113=>("Ligne échappement drag","Grand débit"),_=>("Pièce incompatible","Autre famille moteur")};p.name=name.into();p.spec=spec.into();}if (115..=134).contains(&kind){let (name,spec)=match kind{
115=>("Pompe huile origine","Débit normal"),116=>("Pompe huile sport","Haut débit"),117=>("Pompe huile drag","Très haut débit"),
119=>("Carter huile origine","4 L · standard"),120=>("Carter huile cloisonné","4,3 L · anti-déjaugeage"),121=>("Carter huile drag","5,6 L · cloisonné"),
123=>("Pompe eau origine","Débit normal"),124=>("Pompe eau haut débit","Mécanique renforcée"),125=>("Pompe eau électrique","Haut débit"),
127=>("Circuit liquide origine","Thermostat 86 °C"),128=>("Circuit liquide sport","Thermostat 82 °C"),129=>("Circuit liquide drag","Thermostat 78 °C"),
131=>("Distribution origine","Kit · 7 800 tr/min"),132=>("Distribution sport","Kit · 9 200 tr/min"),133=>("Distribution drag","Kit · 11 000 tr/min"),_=>("Pièce incompatible","Autre famille moteur")};p.name=name.into();p.spec=spec.into();}if (135..=146).contains(&kind){let (name,spec)=match kind{
135=>("Wastegate origine","9 psi · recirculée"),136=>("Wastegate sport","16 psi · externe"),137=>("Wastegate drag","24 psi · externe"),
139=>("Soupape recirculée","Relâchement standard"),140=>("Soupape atmosphérique","Décharge rapide"),141=>("Soupape flutter","Décharge retardée · risque de pompage"),
143=>("Sans nitrous","Aucun kit"),144=>("Kit nitrous street","1,8 kg · activation mode choisi"),145=>("Kit nitrous drag","3,6 kg · activation mode choisi"),_=>("Pièce incompatible","Autre famille moteur")};p.name=name.into();p.spec=spec.into();}if (147..=151).contains(&kind){let name=match kind{147=>"Cardans origine",148=>"Cardans street",149=>"Cardans sport",150=>"Cardans drag",_=>"Cardans incompatibles"};p.name=name.into();p.spec=if kind==151{"Autres cannelures / montage".into()}else{format!("Paire CV · {} Nm / côté",st(259,kind))};}if (152..=155).contains(&kind){let (name,spec)=match kind{152=>("Différentiel à disques réglable","3 réglages · précharge et biais"),153=>("Spool drag","Blocage intégral · pont renforcé"),154=>("Différentiel origine soudé","Blocage intégral · résistance origine"),155=>("Pont long soudé","Blocage intégral · rapport long"),_=>("Différentiel incompatible","Autre montage")};p.name=name.into();p.spec=if kind==152&&at==Where::Installed{format!("{spec} · {}",["Route","Sport","Drag"][status(261).min(2) as usize])}else{spec.into()};}if (180..=198).contains(&kind){let (name,spec)=match kind{
180=>("Habitacle origine","Équipement complet"),181=>("Habitacle dépouillé","Retrait des garnitures non essentielles"),182=>("Habitacle léger","Ensemble compétition"),
183=>("Réservoir origine","45 L"),184=>("Petit réservoir","20 L"),185=>("Cellule carburant compétition","12 L · exigée A/S"),
186=>("Sans arceau","Structure origine"),187=>("Arceau sport","Renfort châssis"),188=>("Arceau compétition","Renfort · exigé B/A/S"),
189=>("Siège origine","Confort route"),190=>("Siège baquet compétition","Exigé B/A/S"),191=>("Ceinture origine","Fixations origine"),192=>("Harnais compétition","Exigé B/A/S"),
193=>("Carrosserie origine","Panneaux acier"),194=>("Panneaux légers","Ensemble composite"),195=>("Sans parachute","Freinage aux roues"),196=>("Parachute drag","Déploiement automatique après faisceau · S"),197=>("Aileron origine","Configuration de base"),_=>("Aileron léger","Masse seule; aérodynamique détaillée à venir")};p.name=name.into();p.spec=spec.into();}
    if (199..=205).contains(&kind){let(name,spec)=match kind{199=>("Pneus sport 16 po","205/50 R16 · jeu 4"),200=>("Pneus drag larges","225/50 R15 · jeu 4"),201=>("Jantes sport 16 po","16 × 7 · 4 × 100"),202=>("Jantes drag larges","15 × 8 · 4 × 100"),203=>("Plaquettes avant 300","Géométrie caliper 300"),204=>("Disques avant 300","Ø 300 mm · paire"),_=>("Étriers avant 300","Étriers adaptés · paire")};p.name=name.into();p.spec=spec.into();}
    if (62..=63).contains(&kind)&&at==Where::Installed&&status(287)!=u32::MAX&&status(286)!=0{p.spec="Réglage personnalisé · 6 paramètres".into();}if (210..=212).contains(&kind){p.cat=1;p.name=match kind{210=>"Boîte origine renforcée drag",211=>"Boîte rapprochée renforcée drag",_=>"Boîte street renforcée drag"}.into();p.spec="Train de rapports conservé · 1 800 Nm".into();}if (32..=35).contains(&kind)&&at==Where::Order{p.spec.push_str(&format!(" · 5e {} km/h au limiteur",st(306,kind)));if st(305,0)==kind{p.spec.push_str(" · Rapports accélération");}if st(305,1)==kind{p.spec.push_str(" · Allonge 5e");}}p}
    fn rolling_kind(&self)->bool{self.kind>0&&(self.kind>=28||matches!(self.cat,3|6|8|10|11))}
    fn family(&self)->u32{if (210..=212).contains(&self.kind){9}else if (199..=200).contains(&self.kind){0}else if (201..=202).contains(&self.kind){18}else if (203..=205).contains(&self.kind){11+self.kind-203}else if (180..=198).contains(&self.kind){match self.kind{180..=182=>45,183..=185=>46,186..=188=>47,189..=190=>48,191..=192=>49,193..=194=>50,195..=196=>51,_=>52}}else if self.kind>=152{10}else if self.kind>=147{38}else if self.kind>=135{35+(self.kind-135)/4}else if self.kind>=115{30+(self.kind-115)/4}else if self.kind>=103{27+(self.kind-103)/4}else if self.kind>=98{26}else if self.kind>=94{25}else if self.kind>=91{24}else if self.kind>=82{if self.kind<=85{22}else{23}}else if (76..=79).contains(&self.kind)||self.kind==81{21}else if self.kind>=68{if self.kind<72{19}else{20}}else if self.kind>=64{18}else if self.kind>=61{17}else if self.kind>=43{11+(self.kind-43)/3}else if self.kind>=37{10}else if self.kind>=32{9}else if self.kind>=28{8}else if self.cat==11{match self.kind{19|20|25=>5,21|22|26=>6,_=>7}}else if self.cat==10{if self.kind<16{3}else{4}}else if self.cat==8{2}else{u32::from(self.cat==6)}}
    fn compatible(&self)->bool{if self.rolling_kind(){st(116,self.kind)!=0&&!(self.cat==6&&(5..=8).contains(&self.kind)&&status(210)!=0)}else{self.cat!=2||self.kind!=3}}
    fn health_text(&self)->String{display_prefs::condition_percent(self.health)}
    // Comparison is meaningful only for a different nominal reference. An
    // installed detail or a replacement of the same reference has one value.
    fn has_comparison(&self)->bool{
        self.at!=Where::Installed&&self.kind>0&&self.kind!=(if self.rolling_kind(){st(105,self.family())}else{status(85)})
    }
    fn chips(&self)->Vec<(String,Color32)>{
        let condition=(self.health_text(),condition_color(self.health));
        match self.at{
            Where::Installed=>vec![("Installée".into(),STATUS_GOOD),condition],
            Where::Delivery=>vec![("En livraison".into(),STATUS_NEUTRAL),(format!("Arrivée · {}",day_text(self.due)),STATUS_GOOD)],
            _=>{let compatible=self.compatible();vec![((if compatible{"Montage direct"}else{"Incompatible"}).into(),if compatible{STATUS_GOOD}else{STATUS_WARN}),condition]}
        }
    }
    fn loc(&self)->&'static str{match self.at{Where::Installed=>"Véhicule",Where::Spare=>"Atelier",Where::Stock=>"En stock",Where::Order=>"Sur commande",Where::Delivery=>"En livraison"}}
}
fn installed_family(family:u32)->Part{let mut p=Part::rolling(format!("installed-running-{family}"),st(105,family),Where::Installed);p.id=st(104,family);p.health=if if family>=3{st(174,family)!=0}else if family==2{status(168)!=0}else if family==1{status(117)!=0}else{st(74,3)!=0}{Some(st(106,family))}else{None};p}
fn installed_rolling(cat:u32)->Part{installed_family(if cat==8{2}else{u32::from(cat==6)})}
fn inventory()->Vec<Part>{
    let mut c=Part::clutch("fitted".into(),status(85),Where::Installed);c.id=status(84);c.health=(st(74,2)!=0).then(||st(20,2));
    let mut out=vec![c,installed_rolling(3),installed_rolling(8),installed_family(3),installed_family(4),installed_family(5),installed_family(6),installed_family(7)];
    if status(210)!=0{for family in 11..=16{out.push(installed_family(family));}}else{out.insert(2,installed_rolling(6));}
    for i in 0..status(100){let id=st(101,i);let mut p=Part::rolling(format!("rolling-{id}"),st(102,i),Where::Spare);p.id=id;p.health=Some(st(103,i));out.push(p);}
    for i in 0..status(80){let id=st(81,i);let mut p=Part::clutch(format!("clutch-{id}"),st(82,i),Where::Spare);p.id=id;p.health=Some(st(83,i));out.push(p);}
    out.push(installed_family(8));out.push(installed_family(9));out.push(installed_family(10));if status(200)!=0{out.push(installed_family(17));out.push(installed_family(18));}if status(213)!=0{out.push(installed_family(19));out.push(installed_family(20));}if status(216)!=0{out.push(installed_family(21));}if status(225)!=0{out.push(installed_family(22));out.push(installed_family(23));}if status(231)!=0{out.push(installed_family(24));}if status(241)!=0{out.push(installed_family(25));}if status(244)!=0{out.push(installed_family(26));}if status(250)!=0{for family in 27..30{out.push(installed_family(family));}}if status(252)!=0{for family in 30..35{out.push(installed_family(family));}}if status(253)!=0{for family in 35..38{out.push(installed_family(family));}}if status(258)!=0{out.push(installed_family(38));}
    if status(276)!=0{for family in 45..=52{out.push(installed_family(family));}}
    for i in 0..5{if !matches!(i,1|2|3){let mut p=Part::generic(format!("installed-{i}"),i,Where::Installed);p.spec="Montage actuel".into();p.health=(st(74,i)!=0).then(||st(20,i));out.push(p);}
        let count=st(21,i);if count>0{let key=format!("legacy-{i}");let mut p=match i{2=>Part::clutch(key,1,Where::Spare),3=>Part::rolling(key,1,Where::Spare),_=>Part::generic(key,i,Where::Spare)};p.legacy=true;p.spec=format!("{count} × Remplacement neuf");out.push(p);}
    }out
}
fn market()->Vec<Part>{
    let mut out=Vec::new();for i in 0..4{let id=st(38,i);if id==0||id==7&&status(210)!=0{continue}let key=format!("offer-{i}");
        let mut p=match id{3=>{let mut p=Part::clutch(key,st(76,i),Where::Stock);p.health=Some(st(77,i));p.price=st(78,i);p},4|7|8=>{let mut p=Part::rolling(key,st(113,i),Where::Stock);p.health=Some(st(115,i));p.price=st(114,i);p},_=>{let mut p=Part::generic(key,id-1,Where::Stock);p.price=st(39,i);if id==6{p.spec="Véhicule complet".into();}p}};
        p.slot=i;out.push(p);
    }
    for family in 0..8{if family==1&&status(210)!=0{continue}let mut p=installed_family(family);p.key=format!("reorder-family-{family}");p.at=Where::Order;p.health=Some(100);if p.kind==23{p.name="Échangeur du kit".into();}p.spec="Même référence · Neuf".into();p.price=st(111,p.kind);p.express=st(112,p.kind);out.push(p);}
    for kind in [13,14,16,17]{if st(105,if kind<16{3}else{4})!=kind{let mut p=Part::rolling(format!("fuel-upgrade-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    for kind in [19,20,21,22,23,24]{let family=5+(kind-19)/2;if st(105,family)!=kind{let mut p=Part::rolling(format!("cooling-upgrade-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    for kind in [1,2,4,5]{let mut p=Part::clutch(format!("clutch-catalogue-{kind}"),kind,Where::Order);p.price=st(96,kind);p.express=st(97,kind);out.push(p);}
    if status(200)!=0{for kind in 43..=66{let mut p=Part::rolling(format!("axle-brake-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(258)!=0{for kind in 147..=150{let mut p=Part::rolling(format!("shaft-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(253)!=0{for kind in (135..=146).filter(|k|(k-135)%4!=3){let mut p=Part::rolling(format!("boost-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(252)!=0{for kind in (115..=134).filter(|k|(k-115)%4!=3){let mut p=Part::rolling(format!("service-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(250)!=0{for kind in [103,104,105,107,108,109,111,112,113]{let mut p=Part::rolling(format!("airpath-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(244)!=0{for kind in 98..=101{let mut p=Part::rolling(format!("intake-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(241)!=0{for kind in [94,95,96]{let mut p=Part::rolling(format!("ignition-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(231)!=0{for kind in [91,92]{let mut p=Part::rolling(format!("ecu-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(225)!=0{for kind in [82,83,84,86,87,88,89]{let mut p=Part::rolling(format!("valvetrain-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(216)!=0{for kind in [76,77,78,79,80]{let mut p=Part::rolling(format!("crank-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(213)!=0{for kind in [68,69,70,72,73,74]{let mut p=Part::rolling(format!("engine-internal-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(276)!=0{for kind in 180..=205{let mut p=Part::rolling(format!("chassis-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}
    if status(260)!=0{for kind in [152,153]{let mut p=Part::rolling(format!("diff-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}}for kind in [28,29,30,32,33,34,35,37,38,39,40,41]{let mut p=Part::rolling(format!("flywheel-catalogue-{kind}"),kind,Where::Order);p.price=st(111,kind);p.express=st(112,kind);out.push(p);}out
}
fn orders()->Vec<Part>{
    let mut out=Vec::new();for i in 0..status(86){let mut p=Part::clutch(format!("delivery-c-{i}"),st(87,i),Where::Delivery);p.due=st(88,i);out.push(p);}
    for i in 0..5{let due=st(29,i);if due>0{let mut p=Part::generic(format!("delivery-b-{i}"),i,Where::Delivery);p.due=due;out.push(p);}}
    for i in 0..status(107){let mut p=Part::rolling(format!("delivery-r-{i}"),st(108,i),Where::Delivery);p.due=st(109,i);out.push(p);}out
}
pub(super) fn maintenance_stock(cat:u32)->(u32,Option<u32>){
    let mut n=if cat<5{st(21,cat)}else{0};
    for p in inventory(){if p.cat==cat&&p.at==Where::Spare&&!p.legacy&&p.compatible()&&p.health.unwrap_or(0)>0{n+=1;}}
    let due=orders().into_iter().filter(|p|p.cat==cat&&p.due>0).map(|p|p.due).min();(n,due)
}
fn parts(v:View)->Vec<Part>{match v{View::Inventory=>inventory(),View::Market=>market(),View::Orders=>orders()}}
#[derive(Clone)]struct Action{label:String,op:u32,arg:u32,enabled:bool,price:u32}
fn action(label:impl Into<String>,op:u32,arg:u32,enabled:bool,price:u32)->Action{Action{label:label.into(),op,arg,enabled,price}}
fn actions(p:&Part,v:View)->Vec<Action>{
    let free=status(73)!=0;let credits=status(18);let usable=p.health.unwrap_or(0)>0&&p.compatible();let mut out=Vec::new();
    if v==View::Inventory&&p.at==Where::Spare{
        let (op,arg)=if p.rolling_kind(){if p.legacy{(7,3)}else{(27,p.id)}}else if p.cat==2{(23,p.id)}else{(7,p.cat)};
        if status(200)!=0{
            let key=if p.rolling_kind(){if p.legacy{3}else{200+p.kind}}else if p.cat==2{if p.legacy{2}else{100+p.kind}}else{p.cat};
            let op=if p.rolling_kind(){39}else if p.cat==2{41}else{43};
            let labor=st(193,key);
            let arg=if p.rolling_kind()||p.cat==2{p.id}else{p.cat};
            let allowed=free&&usable&&status(199)==0&&!(status(210)!=0&&(5..=8).contains(&p.kind)&&p.cat==6);
            let geometry=if status(276)!=0&&matches!(p.family(),0|11..=16|18){st(220,p.kind)!=0}else{p.family()<20||st(220,p.kind)!=0};
            if !geometry&&matches!(p.family(),0|18){
                let pair=st(296,p.id)!=0;let labor=status(298);
                out.push(action(format!("Monter jantes + pneus · {}",cash(labor)),90,arg,allowed&&pair&&credits>=labor,labor));
                out.push(action("Monter ensemble soi-même",91,arg,allowed&&pair&&status(197)>=status(322),0));
            }else if !geometry&&(11..=13).contains(&p.family()){
                let pair=st(297,p.id)!=0;let labor=status(299);
                out.push(action(format!("Monter conversion frein · {}",cash(labor)),92,arg,allowed&&pair&&credits>=labor,labor));
                out.push(action("Monter conversion soi-même",93,arg,allowed&&pair&&status(197)>=status(325),0));
            }else if p.family()==21&&!geometry {
                let pair=st(219,p.id)!=0;let labor=status(221);
                out.push(action(format!("Monter ensemble apparié · {}",cash(labor)),55,arg,allowed&&pair&&credits>=labor,labor));
                out.push(action("Monter ensemble soi-même",56,arg,allowed&&pair&&status(197)>=status(224),0));
            }else{
                out.push(action(format!("Garage · {}",cash(labor)),op,arg,allowed&&geometry&&credits>=labor,labor));
                out.push(action("Installer soi-même",op+1,arg,allowed&&geometry&&status(197)>=st(196,key),0));
            }
        }else{let key=if p.rolling_kind(){if p.legacy{3}else{200+p.kind}}else if p.cat==2{if p.legacy{2}else{100+p.kind}}else{p.cat};let labor=if economy()==drag_engine::economy::EconomyVersion::DollarV1{st(193,key)}else{0};out.push(action(if labor>0{format!("Installer la pièce · {}",cash(labor))}else{"Installer la pièce".into()},op,arg,free&&usable&&credits>=labor,labor));}
        if p.id!=0{let (op,resale)=if p.rolling_kind(){(29,st(110,p.id))}else{(25,st(89,p.id))};out.push(action(format!("Revendre · {}",cash(resale)),op,p.id,free,resale));}
        if (p.cat==3||p.cat==4)&&p.family()==0&&status(43)>0&&status(1)==0{let(op,arg)=if p.rolling_kind()&&!p.legacy{(30,p.id)}else{(15,p.cat)};let labor=if op==30{st(451,arg)}else{st(450,arg)};out.push(action(if labor>0{format!("Installer aux puits · {}",cash(labor))}else{"Installer aux puits".into()},op,arg,usable&&credits>=labor,labor));}
    }else if v==View::Inventory&&p.at==Where::Installed&&p.family()==46{let cost=status(279);if cost>0{out.push(action(format!("Ajouter jusqu’à 5 L · {}",cash(cost)),78,0,free&&status(199)==0&&credits>=cost,cost));}}else if v==View::Inventory&&p.at==Where::Installed&&p.family()==37&&status(255)>0{
        let cost=status(257);
        if cost>0{out.push(action(format!("Remplir bouteille · {}",cash(cost)),69,0,free&&status(199)==0&&credits>=cost,cost));}
        let auto=status(256)!=0;
        out.push(action(if auto{"Mode manuel · N / LB"}else{"Mode automatique"},68,u32::from(!auto),free&&status(199)==0,0));
    }else if v==View::Inventory&&p.at==Where::Installed&&p.family()==9&&status(300)!=0{
        let allowed=free&&status(199)==0;
        let fee=status(301);let material=status(302);
        out.push(action(format!("Renforcer 1 800 Nm · {}",cash(fee)),81,0,allowed&&credits>=fee,fee));
        if status(197)>=status(304){out.push(action(format!("Renforcer soi-même · {}",cash(material)),82,0,allowed&&credits>=material,material));}
    }else if v==View::Inventory&&p.at==Where::Installed&&p.family()==10&&status(260)!=0&&(p.kind==152||status(262)!=0){
        let allowed=free&&status(199)==0;
        if p.kind==152{for (preset,name) in [(0,"Route"),(1,"Sport"),(2,"Drag")]{if preset!=status(261){let fee=st(264,0);out.push(action(format!("Réglage {name} · {}",cash(fee)),72,preset,allowed&&credits>=fee,fee));if status(197)>=st(267,0){out.push(action(format!("Réglage {name} soi-même"),73,preset,allowed,0));}}}}
        else{let fee=st(264,1);let material=status(268);out.push(action(format!("Souder au garage · {}",cash(fee)),74,0,allowed&&credits>=fee,fee));if status(197)>=st(267,1){out.push(action(format!("Souder soi-même · {}",cash(material)),75,0,allowed&&credits>=material,material));}}
    }else if v==View::Inventory&&p.at==Where::Installed&&(62..=63).contains(&p.kind){
        let current=status(212);
        if status(286)!=0{out.push(action("Réglage personnalisé · 6 paramètres",999,0,free&&status(199)==0,0));}
        for (preset,name) in [(0,"Origine"),(1,"Départ"),(2,"Sport")]{if preset!=current||status(287)!=u32::MAX{let fee=status(444);out.push(action(format!("Réglage {name} · {}",cash(fee)),52,preset,free&&status(199)==0&&credits>=fee,fee));if status(197)>=4{out.push(action(format!("Réglage {name} soi-même"),52,4+preset,free&&status(199)==0,0));}}}
    }else if v==View::Inventory&&p.cat==6&&status(117)==0{out.push(action("Contrôler les freins",31,0,free,0));}
    else if v==View::Inventory&&p.cat==8&&status(168)==0{out.push(action("Contrôler la suralimentation",31,1,free,0));}
    else if v==View::Inventory&&p.at==Where::Installed&&p.cat==10&&st(174,p.family())==0{out.push(action("Contrôler le débit",31,p.family()-1,free,0));}
    else if v==View::Inventory&&p.at==Where::Installed&&p.rolling_kind()&&p.family()==8&&st(174,8)==0{out.push(action("Contrôler le volant",31,7,free,0));}
    else if v==View::Inventory&&p.at==Where::Installed&&p.rolling_kind()&&p.family()>=9&&st(174,p.family())==0{out.push(action("Contrôler",31,p.family()-1,free,0));}
    else if v==View::Inventory&&p.at==Where::Installed&&p.cat==11&&st(174,p.family())==0{out.push(action("Contrôler",31,p.family()-1,free,0));}
    else if v==View::Market{if p.at==Where::Order{
        if let Some(kit)=match p.kind{79=>Some(12),199|201=>Some(13),200|202=>Some(14),203..=205=>Some(15),_=>None} {
            let known=(0..status(201)).any(|j|st(202,j)==kit);
            for (op,k,label) in if known{[(48,203,"Compléter kit"),(49,204,"Kit express")]}else if kit==12{[(46,206,"Commander kit stroker"),(47,207,"Kit stroker express")]}else{[(46,206,"Commander ensemble"),(47,207,"Ensemble express")]}{
                let price=st(k,kit);out.push(action(format!("{label} · {}",cash(price)),op,kit,free&&price>0&&credits>=price,price));
            }
        }
        let op=if p.rolling_kind(){28}else{24};out.push(action(format!("Commander · {}",cash(p.price)),op,p.kind,free&&credits>=p.price,p.price));out.push(action(format!("Express · {}",cash(p.express)),op,256+p.kind,free&&credits>=p.express,p.express));}
        else{let op=if p.rolling_kind(){26}else if p.cat==2{22}else{13};out.push(action(format!("Acheter {} · {}",p.name,cash(p.price)),op,p.slot,free&&credits>=p.price&&!(p.cat==5&&status(40)!=0),p.price));}}
    out
}
struct Art([Option<TextureHandle>;7],[TextureHandle;15],[TextureHandle;2],[TextureHandle;2],[TextureHandle;3],TextureHandle,TextureHandle);
const ICONS:[&str;15]=["engine","gearbox","clutch","tire","fluid","all","brake","box","vehicle","market","induction","fuel","cooling","differential","suspension"];
/// Normalize the visible stroke bounds, not the SVG canvas. Keep each
/// symbol's aspect ratio and reserve equal optical padding inside the same slot.
fn alpha_bounds(img:&image::RgbaImage)->Option<(u32,u32,u32,u32)>{
    let (w,h)=img.dimensions();let(mut left,mut top,mut right,mut bottom)=(w,h,0,0);
    for (x,y,p) in img.enumerate_pixels(){if p[3]>=12{left=left.min(x);top=top.min(y);right=right.max(x+1);bottom=bottom.max(y+1);}}
    if left>=right||top>=bottom{return None}
    Some((left,top,right,bottom))
}
/// Crop only transparent margins from the approved art; do not resample or
/// stretch it. Detail artwork therefore shares a visible bounding box
/// regardless of the original image margins or selected workspace.
fn crop_detail_art(img:&image::RgbaImage)->image::RgbaImage{
    let Some((left,top,right,bottom))=alpha_bounds(img)else{return img.clone()};
    let pad=2;
    let left=left.saturating_sub(pad);let top=top.saturating_sub(pad);
    let right=(right+pad).min(img.width());let bottom=(bottom+pad).min(img.height());
    image::imageops::crop_imm(img,left,top,right-left,bottom-top).to_image()
}
fn detail_art_rect(area:Rect,size:Vec2,scale:f32)->Rect{
    let box_size=area.shrink(ART_PAD*scale).size();
    let k=(box_size.x/size.x.max(1.)).min(box_size.y/size.y.max(1.));
    Rect::from_center_size(area.center(),size*k)
}
fn normalize_icon(img:&image::RgbaImage)->image::RgbaImage{
    let (w,h)=img.dimensions();let(mut left,mut top,mut right,mut bottom)=(w,h,0,0);
    for (x,y,p) in img.enumerate_pixels(){if p[3]>=12{left=left.min(x);top=top.min(y);right=right.max(x+1);bottom=bottom.max(y+1);}}
    if left>=right||top>=bottom{return img.clone()}
    left=left.saturating_sub(1);top=top.saturating_sub(1);right=(right+1).min(w);bottom=(bottom+1).min(h);
    let crop=image::imageops::crop_imm(img,left,top,right-left,bottom-top).to_image();
    let scale=116./crop.width().max(crop.height())as f32;let cw=(crop.width()as f32*scale).round()as u32;let ch=(crop.height()as f32*scale).round()as u32;
    let scaled=image::imageops::resize(&crop,cw.max(1),ch.max(1),image::imageops::FilterType::Lanczos3);let mut out=image::RgbaImage::new(128,128);
    image::imageops::replace(&mut out,&scaled,((128-scaled.width())/2)as i64,((128-scaled.height())/2)as i64);out
}
fn category_icon(ctx:&Context,index:usize)->TextureHandle{
    // Same approved symbol paths, extracted to standalone Rust assets.
    let data:[&[u8];15]=[include_bytes!("../assets/part-icons/engine.svg"),include_bytes!("../assets/part-icons/gearbox.svg"),include_bytes!("../assets/part-icons/clutch.svg"),include_bytes!("../assets/part-icons/tire.svg"),include_bytes!("../assets/part-icons/fluid.svg"),include_bytes!("../assets/part-icons/all.svg"),include_bytes!("../assets/part-icons/brake.svg"),include_bytes!("../assets/part-icons/box.svg"),include_bytes!("../assets/part-icons/vehicle.svg"),include_bytes!("../assets/part-icons/market.svg"),include_bytes!("../assets/part-icons/induction.svg"),include_bytes!("../assets/part-icons/fuel.svg"),include_bytes!("../assets/part-icons/cooling.svg"),include_bytes!("../assets/part-icons/differential.svg"),include_bytes!("../assets/part-icons/suspension.svg")];
    sprite::texture(ctx,&format!("part-icon-{}",ICONS[index]),normalize_icon(&sprite::svg(data[index],128,128)))
}
impl Art{
    fn new(ctx:&Context)->Self{let imgs:[Option<&[u8]>;7]=[Some(include_bytes!("../../web/parts-art/engine.webp")),Some(include_bytes!("../../web/parts-art/gearbox.webp")),Some(include_bytes!("../../web/parts-art/clutch.webp")),Some(include_bytes!("../../web/parts-art/tire.webp")),Some(include_bytes!("../../web/parts-art/fluid.webp")),None,Some(include_bytes!("../../web/parts-art/brake.webp"))];Self(std::array::from_fn(|i|imgs[i].map(|b|sprite::texture(ctx,&format!("part-art-{i}"),crop_detail_art(&image::load_from_memory(b).expect("bundled part artwork").into_rgba8())))),std::array::from_fn(|i|category_icon(ctx,i)),std::array::from_fn(|i|{let data:[&[u8];2]=[include_bytes!("../assets/rewards/turbo.webp"),include_bytes!("../assets/rewards/supercharger.webp")];sprite::texture(ctx,&format!("induction-part-{i}"),crop_detail_art(&image::load_from_memory(data[i]).unwrap().into_rgba8()))}),std::array::from_fn(|i|{let data:[&[u8];2]=[include_bytes!("../assets/rewards/fuel-pump.webp"),include_bytes!("../assets/rewards/fuel-injectors.webp")];sprite::texture(ctx,&format!("fuel-part-{i}"),crop_detail_art(&image::load_from_memory(data[i]).unwrap().into_rgba8()))}),std::array::from_fn(|i|{let data:[&[u8];3]=[include_bytes!("../assets/rewards/radiator.webp"),include_bytes!("../assets/rewards/oil-cooler.webp"),include_bytes!("../assets/rewards/intercooler.webp")];sprite::texture(ctx,&format!("cooling-part-{i}"),crop_detail_art(&image::load_from_memory(data[i]).unwrap().into_rgba8()))}),sprite::texture(ctx,"flywheel-part",crop_detail_art(&sprite::svg(include_bytes!("../assets/flywheel.svg"),512,512))),sprite::texture(ctx,"differential-part",crop_detail_art(&image::load_from_memory(include_bytes!("../assets/rewards/differential.webp")).expect("bundled differential artwork").into_rgba8())))}
    fn icon(&self,p:&Painter,r:Rect,cat:u32,tint:Color32){let i=match cat{99=>5,5=>8,8=>10,9=>9,10=>11,11=>12,12=>13,13=>14,_=>cat.min(7) as usize};p.image(self.1[i].id(),r,Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),tint);}
}
// Status labels are purely painted and cannot take pointer or keyboard focus.
fn stat_pill(p:&Painter,l:Layout,x:f32,y:f32,label:&str,color:Color32)->f32{
    let text=label.to_uppercase();
    let g=ui_type::galley(p,l,&text,12.,TextRole::Heavy,0.06,color);
    let w=g.size().x/l.scale+18.;
    ui_style::pill(p,l,l.rect(x,y,w,28.),&text,color);
    x+w+12.
}
fn right_text(p:&Painter,l:Layout,right:f32,y:f32,size:f32,text:&str,color:Color32,role:TextRole){
    let galley=ui_type::galley(p,l,text,size,role,role.tracking(),color);
    p.galley(l.pos(right,y)-vec2(galley.size().x,0.),galley,color);
}
fn rail_button(ui:&mut Ui,p:&Painter,l:Layout,r:Rect,id:impl std::hash::Hash,title:&str,enabled:bool,selected:bool,cat:u32,art:&Art)->bool{
    let spec=ui_style::ControlSpec::new(ui_style::ButtonRole::Rail).enabled(enabled).selected(selected);
    let Some(c)=ui_style::control(ui,p,r,Id::new(id),spec)else{return false};
    let fg=ui_style::button_frame(p,l,r,spec,c.state);
    art.icon(p,Rect::from_center_size(r.left_center()+vec2(24.*l.scale,0.),Vec2::splat(34.*l.scale)),cat,fg);
    p.text(r.left_center()+vec2(50.*l.scale,0.),Align2::LEFT_CENTER,title,ui_type::font(l,15.2,TextRole::Medium),fg);c.clicked()
}
#[derive(Clone)]struct Pending{part:Part,action:Action,view:View}
#[derive(Clone)] struct MarketReturn{category:u32,filter:u8,selected:Option<String>,list_scroll:f32,info_scroll:f32}
pub(super) struct PartsUi{pub view:View,category:u32,filter:u8,selected:Option<String>,list_scroll:f32,info_scroll:f32,art:Option<Art>,pending:Option<Pending>,market_return:Option<MarketReturn>,tune_draft:Option<drag_engine::chassis_tuning::SuspensionTune>}
impl Default for PartsUi{fn default()->Self{Self{view:View::Inventory,category:99,filter:0,selected:None,list_scroll:0.,info_scroll:0.,art:None,pending:None,market_return:None,tune_draft:None}}}
impl PartsUi{
    /// Exactly the same normalized category texture is painted on maintenance,
    /// diagnostic and inventory/market surfaces, never a substitute glyph.
    pub(super) fn category_art(&mut self,ctx:&Context,p:&Painter,r:Rect,category:u32,tint:Color32){
        if self.art.is_none(){self.art=Some(Art::new(ctx));}
        self.art.as_ref().unwrap().icon(p,r,category,tint);
    }
    pub fn contextual_market(&self)->bool{self.market_return.is_some()}
    pub fn begin_market(&mut self,view:View){
        let previous=MarketReturn{category:self.category,filter:self.filter,selected:self.selected.clone(),list_scroll:self.list_scroll,info_scroll:self.info_scroll};
        self.reset(view);
        self.market_return=Some(previous);
    }
    pub fn return_to_inventory(&mut self)->bool{
        let Some(previous)=self.market_return.take()else{return false};
        self.reset(View::Inventory);self.category=previous.category;self.filter=previous.filter;self.selected=previous.selected;
        self.list_scroll=previous.list_scroll;self.info_scroll=previous.info_scroll;true
    }
    pub fn clear_context(&mut self){self.market_return=None;}
    pub fn open_category(&mut self,category:u32){self.reset(View::Inventory);self.category=category;}pub fn fixture_intake(&mut self){self.open_category(0);self.selected=Some("installed-running-26".into());}pub fn fixture_boost_control(&mut self){self.open_category(0);self.selected=Some("installed-running-37".into());}pub fn fixture_service(&mut self){self.open_category(0);self.selected=Some("installed-running-34".into());}pub fn fixture_airpath(&mut self){self.open_category(0);self.selected=Some("installed-running-29".into());}pub fn fixture_market(&mut self){self.reset(View::Market);self.category=6;}pub fn fixture_confirmation(&mut self){self.fixture_market();if let Some(part)=market().into_iter().find(|p|p.cat==6&&p.at==Where::Stock){self.selected=Some(part.key.clone());if let Some(action)=actions(&part,View::Market).into_iter().find(|a|a.enabled){self.pending=Some(Pending{part,action,view:View::Market});}}}pub fn has_modal(&self)->bool{self.pending.is_some()||self.tune_draft.is_some()}pub fn close_modal(&mut self)->bool{self.pending.take().is_some()||self.tune_draft.take().is_some()}pub fn reset(&mut self,view:View){if view==View::Inventory{self.market_return=None;}self.view=view;self.category=99;self.filter=0;self.selected=None;self.list_scroll=0.;self.info_scroll=0.;self.pending=None;self.tune_draft=None;}}
fn spec(p:&Part,units:display_prefs::Display)->Vec<(String,String,String)>{
    let row=|a:&str,b:String,c:String|(a.into(),b,c);
    if p.rolling_kind(){let current=installed_family(p.family());let val=|k,id|if st(116,id)==0{"—".into()}else{display_prefs::value_unit(st(k,id)as f32/10.,1,"%")};
        if status(276)!=0&&matches!(p.family(),0|18|11..=16){
            let key=200+p.kind;let family=p.family();
            let mut rows=if family==0{let size=|id|format!("{}/{} R{}",st(293,id),st(294,id),st(292,id));vec![row("Dimensions",size(current.kind),size(p.kind)),row("Adhérence nominale",val(118,current.kind),val(118,p.kind))]}
            else if family==18{let size=|id|format!("{} × {:.1} po",st(292,id),st(293,id)as f32/10.);vec![row("Jante",size(current.kind),size(p.kind)),row("Diamètre du barillet",format!("{} mm",st(294,current.kind)),format!("{} mm",st(294,p.kind)))]}
            else{vec![row("Diamètre de disque associé",format!("{} mm",st(295,current.kind)),format!("{} mm",st(295,p.kind))),row("Essieu","".into(),if family<=13{"Avant"}else{"Arrière"}.into())]};
            rows.push(row("Montage actuel","".into(),if st(220,p.kind)!=0{"Direct".into()}else{"Ensemble compatible requis".into()}));
            rows.extend([row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{}",st(196,key)))]);rows
        }else if (45..=52).contains(&p.family()){
            let key=200+p.kind;let mass=|id|format!("{:+.1} kg",st(284,id) as f32/10.-100.);
            let mut rows=vec![row("Masse (écart)",mass(current.kind),mass(p.kind)),row("Masse véhicule","".into(),format!("{:.1} kg",status(281)as f32/10.)),row("Répartition avant","".into(),format!("{:.1} %",status(282)as f32/10.)),row("Hauteur CG","".into(),format!("{:.3} m",status(283)as f32/1000.))];
            if p.family()==46{rows.push(row("Capacité",format!("{} L",st(285,current.kind)),format!("{} L",st(285,p.kind))));rows.push(row("Carburant",format!("{:.2} L",status(277)as f32/1000.),"Recharge séparée".into()));}
            rows.extend([row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{}",st(196,key)))]);rows
        }else if p.family()==38{
            let key=200+p.kind;let (scale,u)=units.torque();let rating=|id|display_prefs::value_unit64(st(259,id)as f64*scale,0,u);
            vec![row("Couple admissible / côté",rating(current.kind),rating(p.kind)),row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]
        }else if (30..38).contains(&p.family()){
            let key=200+p.kind;
            let mut rows=vec![row("Configuration",current.spec.clone(),p.spec.clone()),row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))];if p.family()==37{rows.push(row("Réserve",format!("{:.2} / {:.2} kg",status(254)as f32/1000.,status(255)as f32/1000.),"Recharge séparée".into()));}if (35..37).contains(&p.family()){rows.push(row("Montage","Turbo seulement".into(),"Inactive sans turbo".into()));}rows
        }else if (27..30).contains(&p.family()){
            let key=200+p.kind;
            let ratio=|id|format!("{:.2}×",st(251,id)as f32/1000.);
            vec![row("Capacité de débit",ratio(current.kind),ratio(p.kind)),row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]
        }else if p.family()==26{
            let key=200+p.kind;let ratio=|k,id|format!("{:.2}×",st(k,id)as f32/1000.);
            vec![row("Profil bas régime",ratio(245,current.kind),ratio(245,p.kind)),row("Profil mi-régime",ratio(246,current.kind),ratio(246,p.kind)),row("Profil haut régime",ratio(247,current.kind),ratio(247,p.kind)),row("Débit relatif",ratio(248,current.kind),ratio(248,p.kind)),row("Pression nominale",ratio(249,current.kind),ratio(249,p.kind)),row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]
        }else if p.family()==25{
            let key=200+p.kind;
            vec![row("Capacité relative",format!("{:.2}×",st(242,current.kind)as f32/1000.),format!("{:.2}×",st(242,p.kind)as f32/1000.)),row("Régime nominal",format!("{} tr/min",st(243,current.kind)),format!("{} tr/min",st(243,p.kind))),row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]
        }else if p.family()==24{
            let key=200+p.kind;let mode=|k|if k==92{"Libre"}else{"Préréglages"};
            vec![row("Configuration",mode(current.kind).into(),mode(p.kind).into()),row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]
        }else if p.family()>=22{
            let key=200+p.kind;
            let pct=|k,id|format!("{:.1} %",st(k,id)as f32/10.);
            let mut rows=vec![row("Régime mécanique",format!("{} tr/min",st(227,current.kind)),format!("{} tr/min",st(227,p.kind)))];
            if p.family()==22{rows.push(row("Capacité de débit",pct(226,current.kind),pct(226,p.kind)));}
            else{for (k,name) in [(228,"Bas régime"),(229,"Mi-régime"),(230,"Haut régime")]{rows.push(row(name,pct(k,current.kind),pct(k,p.kind)));}}
            rows.extend([row("Main-d’œuvre","".into(),cash(st(193,key))),row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]);rows
        }else if p.family()>=19{
            let key=200+p.kind;let (scale,u)=units.torque();let rating=|id|display_prefs::value_unit64(st(214,id)as f64*scale,0,u);
            let rpm=|id|if st(215,id)==0{"—".into()}else{format!("{} tr/min",st(215,id))};
            let mut rows=vec![row("Couple nominal",rating(current.kind),rating(p.kind))];
            if p.family()==21{rows.push(row("Course relative",format!("{:.0} %",st(217,current.kind)as f32/10.),format!("{:.0} %",st(217,p.kind)as f32/10.)));rows.push(row("Inertie vilebrequin",format!("{:.3} kg·m²",st(218,current.kind)as f32/10000.),format!("{:.3} kg·m²",st(218,p.kind)as f32/10000.)));}else{rows.push(row("Régime mécanique",rpm(current.kind),rpm(p.kind)));}
            if p.family()>=20&&st(220,p.kind)==0{rows.push(row("Montage","".into(),"Ensemble apparié requis".into()));}
            rows.extend([
                 row("Main-d’œuvre","".into(),cash(st(193,key))),
                 row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),
                 row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]);rows
        }else if p.family()>=17{
            let key=200+p.kind;
            vec![row("Montage","".into(),p.spec.clone()),
                 row("Main-d’œuvre","".into(),cash(st(193,key))),
                 row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),
                 row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]
        }else if p.family()>=11{
            let key=200+p.kind;
            let grade=|kind:u32|if (203..=205).contains(&kind){"Conversion 300 mm"}else if (43..=60).contains(&kind){["Origine","Sprint","Endurance"][((kind-43)%3)as usize]}else{"—"};
            vec![row("Profil",grade(current.kind).into(),grade(p.kind).into()),
                 row("Quantité","".into(),"Paire par essieu".into()),
                 row("Main-d’œuvre","".into(),cash(st(193,key))),
                 row("Temps garage / soi-même","".into(),format!("{} / {}",day_text(st(194,key)),day_text(st(195,key)))),
                 row("Expertise requise","".into(),format!("{} · {}",st(196,key),if status(197)>=st(196,key){"Acquise"}else{"Non acquise"}))]
        }else if p.family()>=9{let (scale,u)=units.torque();let torque=|id|display_prefs::value_unit64(st(182,id)as f64*scale,0,u);
          let eff=|id|format!("{:.1} %",st(183,id)as f32/10.);
          if p.family()==9{let ratios=|id,start:u32,end:u32|(start..=end).map(|k|format!("{:.2}",st(k,id)as f32/1000.)).collect::<Vec<_>>().join(" / ");vec![row("Couple entrée",torque(current.kind),torque(p.kind)),row("Rendement",eff(current.kind),eff(p.kind)),row("1–3 × réf.",ratios(current.kind,186,188),ratios(p.kind,186,188)),row("4–5 × réf.",ratios(current.kind,189,190),ratios(p.kind,189,190)),row("Montage","5 MT".into(),if p.compatible(){"5 MT".into()}else{"Incompatible".into()})]}
          else{let ratio=|id|format!("{:.2} × réf.",st(184,id)as f32/1000.);let bias=|id|if st(263,id)!=0{"Verrouillé".into()}else{format!("{:.1}:1",st(185,id)as f32/10.)};vec![row("Couple couronne",torque(current.kind),torque(p.kind)),row("Rendement",eff(current.kind),eff(p.kind)),row("Rapport de pont",ratio(current.kind),ratio(p.kind)),row("Rapport de biais",bias(current.kind),bias(p.kind)),row("Précharge",display_prefs::value_unit64(st(192,current.kind)as f64*scale,0,u),display_prefs::value_unit64(st(192,p.kind)as f64*scale,0,u))]}
        }else if p.family()==8{let mass=|id|format!("{:.1} kg",st(180,id)as f32/10.);let inertia=|id|format!("{:.3} kg·m²",st(181,id)as f32/10000.);vec![row("Masse",mass(current.kind),mass(p.kind)),row("Inertie",inertia(current.kind),inertia(p.kind)),row("Montage","5 MT".into(),if p.compatible(){"5 MT".into()}else{"Incompatible".into()})]}
        else if p.cat==8{let (scale,unit)=units.boost();let pressure=|id|display_prefs::value_unit64(st(169,id) as f64/10.*scale,1,unit);vec![row("Boost nominal",pressure(current.kind),pressure(p.kind)),row("Usure/passe",format!("{} pts",st(170,current.kind)),format!("{} pts",st(170,p.kind))),row("Usure moteur +",format!("{} pts",st(171,current.kind)),format!("{} pts",st(171,p.kind))),row("Montage","I4 1,6 L".into(),if p.compatible(){"I4 1,6 L".into()}else{"Autre collecteur".into()})]}
        else if p.cat==11{let capacity=|id|format!("{} % réf.",st(176,id));vec![row("Échange thermique",capacity(current.kind),capacity(p.kind)),row("Circuit",match p.family(){5=>"Liquide",6=>"Huile",_=>"Air admis"}.into(),match p.family(){5=>"Liquide",6=>"Huile",_=>"Air admis"}.into()),row("Utilisation","".into(),if p.family()==7{"Suralimentation".into()}else{"Moteur".into()})]}
        else if p.cat==10{let capacity=|id|format!("{} % réf.",st(173,id));vec![row("Débit nominal",capacity(current.kind),capacity(p.kind)),row("Montage","I4 1,6 L".into(),if p.compatible(){"I4 1,6 L".into()}else{"Incompatible".into()}),row("Quantité",if p.family()==3{"1 pompe".into()}else{"4 injecteurs".into()},if p.family()==3{"1 pompe".into()}else{"4 injecteurs".into()})]}
        else if p.cat==3{let gum=["","Route","Tendre","Durable","Autre dimension"];vec![row("Montage",if current.kind==4{"17 po".into()}else{"195/55 R15".into()},if p.kind==4{"17 po".into()}else{"195/55 R15".into()}),row("Gomme",gum[current.kind as usize].into(),gum[p.kind as usize].into()),row("Adhérence nominale",val(118,current.kind),val(118,p.kind)),row("Usure par passe",format!("{} pts",st(119,current.kind)),if p.compatible(){format!("{} pts",st(119,p.kind))}else{"—".into()}),row("Quantité","Jeu complet".into(),"Jeu complet".into())]}
        else{vec![row("Mordant nominal",val(120,current.kind),val(120,p.kind)),row("Perte thermique max.",val(121,current.kind),val(121,p.kind)),row("Refroidissement",val(122,current.kind),val(122,p.kind)),row("Usure réf. (162 km/h)",format!("{} pts",st(123,current.kind)),if p.compatible(){format!("{} pts",st(123,p.kind))}else{"—".into()}),row("Montage","Ø 262 mm · 4 trous".into(),if p.kind==8{"Ø 300 mm · 5 trous".into()}else{"Ø 262 mm · 4 trous".into()})]}
    }else if p.cat==2&&p.kind>0{let current=status(85);let(u,label)=units.torque();let cv=|k|display_prefs::value_unit64(st(90,k)as f64*u,0,label);let lag=|k|if k==3{"—".into()}else if st(95,k)==0{"Origine".into()}else{format!("+{} ms",st(95,k))};vec![row("Couple nominal",cv(current),cv(p.kind)),row("Masse / surfaces",format!("{:.1} kg · {}",st(98,current)as f32/10.,st(99,current)),format!("{:.1} kg · {}",st(98,p.kind)as f32/10.,st(99,p.kind))),row("Usure/passe",format!("{} pts",st(94,current)),if p.compatible(){format!("{} pts",st(94,p.kind))}else{"—".into()}),row("Délai passage",lag(current),lag(p.kind))]}
    else{let fields:Vec<(&str,&str)>=match p.cat{0=>vec![("Architecture","I4"),("Cylindrée","1,6 L")],1=>vec![("Type","Manuelle"),("Rapports","5"),("Transmission","Traction")],4=>vec![("Service","Entretien des fluides"),("État","Agrégé")],5=>vec![("Architecture","I4 · 1,6 L"),("Transmission","Traction"),("Boîte","5 rapports")],_=>vec![]};let mut out:Vec<_>=fields.into_iter().map(|(a,b)|row(a,"".into(),b.into())).collect();if p.cat==0&&p.at==Where::Installed{out.push(row("Régime limite","".into(),format!("{} tr/min",status(58))));}if p.at==Where::Installed&&matches!(p.cat,0|1|3){let s=match p.cat{0=>13,1=>14,_=>9};out.push(row("Usure/passe","".into(),format!("{:.0} pts",de_f_vehicle_stat(0,s))));}if p.cat<5{out.push(row("Temps atelier","".into(),day_text(status(93))));}out}
}
impl Runtime{
    pub(super) fn market_screen(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        ui_layout::workshop_background(p,l);
        let back=self.parts.contextual_market().then_some(Scene::Garage);
        if self.session_header(ctx,ui,p,l,back){return}
        self.session_budget(p,l,125.);
        for (i,(v,name))in [(View::Market,"Offres"),(View::Orders,"Livraisons")].into_iter().enumerate(){if ui_style::session_tab(ui,p,l,l.row(ui_layout::GUTTER,99.,150.,52.,0.,i),("market-tab",i),name,self.parts.view==v){self.parts.reset(v);}}
        ui_style::tab_rule(p,l);ui_layout::workshop_divider(p,l);self.parts_screen(ctx,frame,ui,p,l);
    }
    pub(super) fn parts_screen(&mut self,ctx:&Context,frame:&mut eframe::Frame,ui:&mut Ui,p:&Painter,l:Layout){
        if self.parts.art.is_none(){self.parts.art=Some(Art::new(ctx));}
        let v=self.parts.view;let modal=self.parts.has_modal();
        let data=parts(v).into_iter().filter(|item|(self.parts.category==99||item.cat==self.parts.category)&&match (v,self.parts.filter){(View::Inventory,1)=>item.at==Where::Installed,(View::Inventory,2)=>item.at==Where::Spare,(View::Market,1)=>item.compatible(),(View::Market,2)=>item.health==Some(100),(View::Market,3)=>item.health.is_some_and(|h|h<100),_=>true}).collect::<Vec<_>>();
        if !self.parts.selected.as_ref().is_some_and(|key|data.iter().any(|i|&i.key==key)){self.parts.selected=data.first().map(|i|i.key.clone());self.parts.info_scroll=0.;}
        let selected=data.iter().find(|p|Some(&p.key)==self.parts.selected.as_ref()).cloned();
        let wide=l.wide();
        p.rect_filled(ui_layout::PARTS_DETAIL.screen(l),0.,Color32::from_rgb(19,31,41));
        if !wide{
        p.rect_filled(ui_layout::PARTS_RAIL.screen(l),0.,Color32::from_rgb(19,31,41));
        txt(p,l,70.,190.,12.16,"VÉHICULE ACTIF",GREEN,TextRole::Kicker);txt(p,l,70.,220.,32.,format!("{} · EK {}",rank(status(35)),if status(41)==1{"Bricolée"}else{"Origine"}),WHITE,TextRole::Heavy);txt(p,l,70.,263.,20.,"1,6 L · Traction · 5 MT",DIM,TextRole::Body);
        txt(p,l,70.,312.,14.,"CATÉGORIES",DIM,TextRole::TableHead);
        for(i,(cat,name))in CATEGORIES.iter().enumerate(){if v==View::Inventory&&*cat==5||*cat==13&&status(200)==0{continue}if rail_button(ui,p,l,l.rect(70.,if i<=9{348.+i as f32*49.}else{789.+(i-9)as f32*39.},254.,39.),("part-category",cat),if *cat==3&&status(200)!=0{"Pneus / jantes"}else{name},!modal,self.parts.category==*cat,*cat,self.parts.art.as_ref().unwrap()){self.parts.category=*cat;self.parts.selected=None;self.parts.list_scroll=0.;self.parts.info_scroll=0.;}}
        let shortcuts:&[(View,&str,u32)]=if v==View::Inventory{&[(View::Market,"Marché",9),(View::Orders,"Livraisons",7)]}else{&[(View::Inventory,"Pièces possédées",99)]};
        for(i,&(view,name,icon))in shortcuts.iter().enumerate(){if rail_button(ui,p,l,l.rect(70.,949.+i as f32*49.,254.,39.),("part-nav",i),name,!modal,false,icon,self.parts.art.as_ref().unwrap()){if view==View::Inventory{self.parts.clear_context();self.parts.reset(view);self.garage_tab=6;self.change(Scene::Garage);}else{self.parts.begin_market(view);self.change(Scene::Market);}return}}
        }
        let list_layout=if wide{l.remap_x(365.,1235.,68.,1200.)}else{l};
        {
        let l=list_layout;
        let title=match v{View::Inventory=>"Pièces",View::Market=>"Marché",View::Orders=>"Livraisons"};txt(p,l,365.,186.,12.16,if v==View::Inventory{"GARAGE / ATELIER"}else{"MARCHÉ / PIÈCES"},GREEN,TextRole::Kicker);txt(p,l,365.,213.,if wide{49.}else{68.},title,WHITE,TextRole::Display);
        if !wide{txt(p,l,365.,294.,15.2,match v{View::Inventory=>"Montage actuel et pièces de rechange",View::Market=>"Stock neuf et usagé · compatibilité",View::Orders=>"Pièces en attente de réception"},DIM,TextRole::Body);}
        let filters:&[&str]=match v{View::Inventory=>&["Toutes","Installées","En réserve"],View::Market=>&["Toutes","Compatibles","Neuves","Usagées"],View::Orders=>&["En cours"]};
        for(i,name)in filters.iter().enumerate(){if ui_style::nav_button(ui,p,l,l.row(365.,335.,155.,40.,15.,i),("part-filter",i),name,!modal,self.parts.filter==i as u8,None){self.parts.filter=i as u8;self.parts.selected=None;self.parts.list_scroll=0.;}}
        let list=ui_layout::PARTS_LIST.screen(l);let max=(data.len()as f32*ROW_STEP-list.height()/l.scale).max(0.);
        txt(p,l,377.,390.,12.,"PIÈCE",DIM,TextRole::TableHead);txt(p,l,LIST_STATUS_X,390.,12.,"STATUT",DIM,TextRole::TableHead);
        right_text(p,l,LIST_HEALTH_RIGHT,390.,12.,"ÉTAT",DIM,TextRole::TableHead);
        right_text(p,l,LIST_TRAILING_RIGHT,390.,12.,if v==View::Market{"PRIX"}else if v==View::Orders{"ARRIVÉE"}else{"LIEU"},DIM,TextRole::TableHead);
        if !modal{if let Some(r)=nav_ui::focused_rect(ctx).filter(|r|r.intersects(list)){let d=nav_ui::direction(ctx);if d==input::Direction::Down&&r.bottom()>list.bottom()-90.*l.scale{self.parts.list_scroll=(self.parts.list_scroll+67.).min(max);}else if d==input::Direction::Up&&r.top()<list.top()+90.*l.scale{self.parts.list_scroll=(self.parts.list_scroll-67.).max(0.);}}}
        ui_layout::divider(p,l,365.,1235.,407.,TABLE_LINE);
        // The scrollbar is outside row hit-testing; scrolling never selects a row.
        let list_content=Rect::from_min_max(list.min,list.max-vec2(14.*l.scale,0.));
        ui_layout::scrollbar(ctx,ui,p,l,list,&mut self.parts.list_scroll,data.len()as f32*ROW_STEP,!modal,Id::new("parts-list-scroll"));
        let listp=p.with_clip_rect(list_content);
        for (i,item) in data.iter().enumerate(){let y=415.+i as f32*67.-self.parts.list_scroll;let row=ui_layout::PARTS_LIST.row(i,63.,4.);let r=ui_layout::Box2::new(row.x,row.y-self.parts.list_scroll,row.w-14.,row.h).screen(l);if !r.intersects(list_content){continue}let hit=nav_ui::interact(ui,r.intersect(list_content),Id::new(("part-row",&item.key)),if modal{Sense::hover()}else{Sense::click()});let chosen=Some(&item.key)==self.parts.selected.as_ref();if chosen||hit.hovered(){listp.rect_filled(r,0.,if chosen{Color32::from_rgb(43,64,55)}else{Color32::from_rgb(42,57,70)});}
            if chosen{listp.rect_filled(Rect::from_min_size(r.min,vec2(3.*l.scale,r.height())),0.,STATUS_GOOD);}
            ui_layout::divider(&listp,l,365.,1221.,y+ROW_STEP-1.,TABLE_LINE);
            self.parts.art.as_ref().unwrap().icon(&listp,l.art_rect(380.,y+10.,CATEGORY_SLOT,CATEGORY_SLOT),item.cat,if chosen{GREEN}else{DIM});let namep=listp.with_clip_rect(l.rect(LIST_NAME_X,y,LIST_NAME_WIDTH,63.));ui_type::draw(&namep,l,l.pos(LIST_NAME_X,y+8.),&item.name,if wide{20.}else{16.},ui_type::Role::Strong,0.,WHITE);let subtitle=if v==View::Market&&item.kind>0{format!("{} · {}",item.spec,if !item.compatible(){"Incompatible"}else if item.rolling_kind()&&st(220,item.kind)==0{"Ensemble requis"}else{"Montage direct"})}else{item.spec.clone()};txt(&namep,l,LIST_NAME_X,y+37.,if wide{16.}else{13.},subtitle,DIM,TextRole::Body);
            txt(&listp,l,LIST_STATUS_X,y+23.,13.,match item.at{Where::Installed=>"Installée",Where::Spare=>"En réserve",Where::Stock=>"En stock",Where::Order=>"Sur commande",Where::Delivery=>"En livraison"},DIM,TextRole::Body);
            right_text(&listp,l,LIST_HEALTH_RIGHT,y+23.,13.,&item.health_text(),condition_color(item.health),TextRole::Body);
            let last=if v==View::Market{cash(item.price)}else if v==View::Orders{day_text(item.due)}else{item.loc().into()};right_text(&listp,l,LIST_TRAILING_RIGHT,y+23.,13.,&last,WHITE,TextRole::Body);
            if hit.clicked(){self.parts.selected=Some(item.key.clone());self.parts.info_scroll=0.;ctx.request_repaint();}
        }
        if v==View::Inventory&&status(225)!=0&&status(231)==0&&status(199)==0&&small(ui,p,l,l.rect(925.,994.,308.,43.),"ecu-enable","Activer ECU (alpha)",!modal&&status(73)!=0,false){self.run_action(frame,58,0);}
        if v==View::Inventory&&status(260)!=0&&status(276)==0&&status(199)==0&&small(ui,p,l,l.rect(607.,994.,308.,43.),"chassis-enable","Activer châssis / sécurité",!modal&&status(73)!=0,false){self.run_action(frame,77,0);}
        if v==View::Inventory&&status(258)!=0&&status(260)==0&&status(199)==0&&small(ui,p,l,l.rect(607.,994.,308.,43.),"diff-enable","Activer différentiel avancé",!modal&&status(73)!=0,false){self.run_action(frame,71,0);}
        if v==View::Inventory&&status(253)!=0&&status(258)==0&&status(199)==0&&small(ui,p,l,l.rect(607.,994.,308.,43.),"shaft-enable","Activer cardans (alpha)",!modal&&status(73)!=0,false){self.run_action(frame,70,0);}
        if v==View::Inventory&&status(252)!=0&&status(253)==0&&status(199)==0&&small(ui,p,l,l.rect(607.,994.,308.,43.),"boost-enable","Activer suralimentation / nitrous",!modal&&status(73)!=0,false){self.run_action(frame,67,0);}
        if v==View::Inventory&&status(250)!=0&&status(252)==0&&status(199)==0&&small(ui,p,l,l.rect(607.,994.,308.,43.),"service-enable","Activer périphériques moteur",!modal&&status(73)!=0,false){self.run_action(frame,66,0);}
        if v==View::Inventory&&status(244)!=0&&status(250)==0&&status(199)==0&&small(ui,p,l,l.rect(607.,994.,308.,43.),"airpath-enable","Activer admission / échappement",!modal&&status(73)!=0,false){self.run_action(frame,65,0);}
        if v==View::Inventory&&status(241)!=0&&status(244)==0&&status(199)==0&&small(ui,p,l,l.rect(607.,994.,308.,43.),"intake-enable","Activer admission (alpha)",!modal&&status(73)!=0,false){self.run_action(frame,64,0);}
        if v==View::Inventory&&status(231)!=0&&status(241)==0&&status(199)==0&&small(ui,p,l,l.rect(607.,994.,308.,43.),"ignition-enable","Activer allumage (alpha)",!modal&&status(73)!=0,false){self.run_action(frame,63,0);}
        if v==View::Inventory&&status(231)!=0&&status(199)==0&&small(ui,p,l,l.rect(925.,994.,308.,43.),"ecu-open","Réglage ECU",!modal,false){self.garage_tab=11;return}
        if v==View::Inventory&&status(216)!=0&&status(225)==0&&status(199)==0&&small(ui,p,l,l.rect(925.,994.,308.,43.),"valvetrain-enable","Activer culasse / AAC (alpha)",!modal&&status(73)!=0,false){self.run_action(frame,57,0);}
        if v==View::Inventory&&status(213)!=0&&status(216)==0&&status(199)==0&&small(ui,p,l,l.rect(925.,994.,308.,43.),"crank-enable","Activer vilebrequin (alpha)",!modal&&status(73)!=0,false){self.run_action(frame,54,0);}
        if v==View::Inventory&&status(200)!=0&&status(213)==0&&status(199)==0&&small(ui,p,l,l.rect(925.,994.,308.,43.),"internals-enable","Activer bas moteur (alpha)",!modal&&status(73)!=0,false){self.run_action(frame,53,0);}
        if v==View::Inventory&&status(199)>0&&small(ui,p,l,l.rect(925.,994.,308.,43.),"workshop-wait",&format!("Attendre · {}",day_text(status(199))),!modal&&status(73)!=0,false){self.run_action(frame,50,0);}
        if v==View::Market&&small(ui,p,l,l.rect(925.,994.,308.,43.),"market-refresh",&format!("Changer une annonce · {}",cash(status(42))),!modal&&status(73)!=0&&status(18)>=status(42),false){self.run_action(frame,12,0);}
        txt(p,l,365.,999.,17.,&self.message,DIM,TextRole::Body);
        }
        if let Some(item)=selected{
            txt(p,l,1283.,192.,12.16,format!("FICHE / {}",CATEGORIES.iter().find(|(id,_)|*id==item.cat).map_or("Pièce",|(_,n)|*n).to_uppercase()),GREEN,TextRole::Kicker);
            let title_size=39.;
            let title_w=p.layout_no_wrap(item.name.clone(),l.font(title_size,TextRole::Strong),WHITE).size().x;
            let max_title=l.rect(1283.,218.,565.,56.).width();
            ui_type::subhead(p,l,l.pos(1283.,218.),&item.name,(title_size*max_title/title_w.max(max_title)).max(19.),WHITE);txt(p,l,1283.,277.,18.,&item.spec,DIM,TextRole::Body);let mut chip_x=1283.;
            for (label,color) in item.chips(){chip_x=stat_pill(p,l,chip_x,308.,&label,color);}
            let comparison=item.has_comparison();
            let area=if wide{l.rect(1283.,350.,578.,175.)}else{ui_layout::PARTS_ART.screen(l)};
            if let Some(t)=self.parts.art.as_ref().and_then(|a|if item.rolling_kind()&&item.family()==8{Some(&a.5)}else if item.family()==18{a.0[3].as_ref()}else if item.family()==17||item.family()==24||(45..=52).contains(&item.family()){None}else if item.cat==12{Some(&a.6)}else if item.cat==11{Some(&a.4[(item.family()-5)as usize])}else if item.cat==10{Some(&a.3[(item.family()-3)as usize])}else if item.cat==8{match item.kind{9=>a.0[0].as_ref(),10|12=>Some(&a.2[0]),11=>Some(&a.2[1]),_=>None}}else{a.0[item.cat.min(6)as usize].as_ref()}){p.image(t.id(),detail_art_rect(area,t.size_vec2(),l.scale),Rect::from_min_max(Pos2::ZERO,pos2(1.,1.)),WHITE);}else if item.cat==5{let w=area.width().min(area.height()*963./357.);let car=Rect::from_center_size(area.center(),vec2(w,w*357./963.));let palette=self.current.and_then(|i|self.saves.get(i)).map_or(profile::DEFAULT_PAINT[1],|s|s.paint[1]);self.art.preview_vehicle(ctx,p,car,palette,true,WHITE);}
            let mut specs=spec(&item,self.units);let acts=actions(&item,v);
            // Quote only actual workshop metadata; buying a part is still
            // separate from installation if the gameplay engine requires it.
            if wide&&v==View::Market&&item.compatible()&&item.cat!=5&&status(200)!=0{
                let key=if item.rolling_kind(){if item.legacy{3}else{200+item.kind}}else if item.cat==2{if item.legacy{2}else{100+item.kind}}else{item.cat};
                let labor=st(193,key);let req=st(196,key);
                specs.push(("Main-d’œuvre".into(),"".into(),format!("{}",cash(labor))));
                specs.push(("Temps atelier".into(),"".into(),day_text(st(194,key))));
                specs.push(("Installation personnelle".into(),"".into(),if status(197)>=req{"Expertise acquise".into()}else{"Expertise insuffisante".into()}));
            }
            let header_h=36.;
            let note_h=if item.at==Where::Delivery{0.}else{41.};
            let actions_y=9.+header_h+specs.len()as f32*41.+note_h;
            let pinned_rows=acts.len()+1;
            let action_step=if wide{52_f32.min((1042.-538.-127.-5.)/pinned_rows.max(1)as f32).max(37.)}else{52.};
            let action_height=43_f32.min(action_step-4.);
            let pinned_top=1042.-pinned_rows as f32*action_step-5.;
            let info=if wide{l.rect(1283.,538.,578.,(pinned_top-538.-12.).max(115.))}else{ui_layout::PARTS_INFO.screen(l)};
            let info_content=Rect::from_min_max(info.min,info.max-vec2(14.*l.scale,0.));let ip=p.with_clip_rect(info_content);
            let total=if wide{actions_y.max(info.height()/l.scale)}else{(actions_y+acts.len()as f32*52.+43.+12.).max(info.height()/l.scale)};
            if !modal{if let Some(r)=nav_ui::focused_rect(ctx).filter(|r|r.intersects(info)){let d=nav_ui::direction(ctx);if d==input::Direction::Down&&r.bottom()>info.bottom()-80.*l.scale{self.parts.info_scroll=(self.parts.info_scroll+52.).min((total-info.height()/l.scale).max(0.));}else if d==input::Direction::Up&&r.top()<info.top()+80.*l.scale{self.parts.info_scroll=(self.parts.info_scroll-52.).max(0.);}}}
            ui_layout::scrollbar(ctx,ui,p,l,info,&mut self.parts.info_scroll,total,!modal,Id::new("parts-info-scroll"));
            // Single comparable header row, directly over the columns.
            let mut y=if wide{547.}else{615.}-self.parts.info_scroll;
            txt(&ip,l,1283.,y,12.,"CARACTÉRISTIQUES",DIM,TextRole::TableHead);
            if comparison{right_text(&ip,l,1667.,y,12.,"INSTALLÉE",DIM,TextRole::TableHead);right_text(&ip,l,1847.,y,12.,"SÉLECTION",DIM,TextRole::TableHead);}
            ui_layout::divider(&ip,l,1283.,1847.,y+27.,TABLE_LINE);y+=header_h;
            for (label,a,b) in specs{txt(&ip,l,1283.,y,15.,label,WHITE,TextRole::Body);let ac=ip.with_clip_rect(l.rect(1496.,y,171.,32.));let bc=ip.with_clip_rect(l.rect(if comparison{1680.}else{1510.},y,if comparison{167.}else{337.},32.));if comparison{right_text(&ac,l,1667.,y,15.,&a,DIM,TextRole::Strong);}right_text(&bc,l,1847.,y,15.,&b,if comparison&&item.cat==2&&a!=b{Color32::from_rgb(174,226,245)}else{WHITE},TextRole::Strong);ui_layout::divider(&ip,l,1283.,1847.,y+32.,TABLE_LINE);y+=41.;}
            if item.at!=Where::Delivery{let note=if !item.compatible(){"Montage incompatible. Achat possible.".into()}else if item.at==Where::Order{format!("Standard : {} · Express : {}",day_text(status(33)),day_text(status(34)))}else if item.kind>0{"Caractéristiques nominales · aucun chrono estimé.".into()}else{"Remplacement d’entretien standard.".into()};txt(&ip,l,1283.,y+5.,15.,note,DIM,TextRole::Body);y+=note_h;}
            // Keep actions at the foot of the detail viewport when all content fits.
            // A long table scrolls with its actions, never with the artwork.
            let acts_empty=acts.is_empty();let market_first=v==View::Inventory&&item.rolling_kind()&&item.at==Where::Installed;
            let action_painter=if wide{p}else{&ip};
            let action_clip=if wide{l.rect(1270.,pinned_top,600.,1047.-pinned_top)}else{info_content};
            y=if wide{pinned_top}else{y.max(606.+total-acts.len()as f32*52.-55.-self.parts.info_scroll)};
            let nav_y=y;
            if market_first{y+=action_step;}
            for (i,a) in acts.into_iter().enumerate(){let r=l.rect(1283.,y,555.,action_height);if r.intersects(action_clip)&&small(ui,action_painter,l,r,("part-action",a.op,a.arg),&a.label,!modal&&a.enabled,i==0&&!market_first){if a.op==999{self.parts.tune_draft=Some(drag_engine::chassis_tuning::SuspensionTune::decode(status(287)).unwrap_or(drag_engine::chassis_tuning::SuspensionTune::NEUTRAL));}else{self.parts.pending=Some(Pending{part:item.clone(),action:a.clone(),view:v});}}y+=action_step;}
            let nav=if v==View::Inventory {if item.kind>0{Some((View::Market,if item.rolling_kind()&&item.at==Where::Installed{"Voir les pièces compatibles"}else{"Pièces compatibles"}))}else{None}}else if v==View::Orders{Some((View::Inventory,"Aller à l’atelier"))}else{Some((View::Inventory,"Voir l’inventaire"))};
            if let Some((to,label))=nav{let r=l.rect(1283.,if market_first{nav_y}else{y},555.,action_height);if r.intersects(action_clip)&&small(ui,action_painter,l,r,"part-detail-nav",label,!modal,market_first||acts_empty&&v==View::Inventory){if to==View::Market{self.parts.begin_market(to);self.parts.category=item.cat;self.parts.filter=1;self.change(Scene::Market);}else{self.parts.clear_context();self.parts.reset(to);self.garage_tab=if v==View::Orders{0}else{6};self.change(Scene::Garage);}return}}
            else if v==View::Inventory&&item.kind==0{let r=l.rect(1283.,y,555.,action_height);if r.intersects(action_clip)&&small(ui,action_painter,l,r,"part-maint-nav","Ouvrir l’entretien",!modal,true){self.garage_tab=5;self.details=false;return}}
        }else{txt(p,l,1283.,219.,31.,"Aucune pièce",WHITE,TextRole::Heavy);}
        if wide {
            // The same categories remain selectable; a dropdown replaces only
            // the desktop rail. Draw last so overlay rows are not occluded.
            let categories=CATEGORIES.iter().filter(|(id,_)|!(v==View::Inventory&&*id==5||*id==13&&status(200)==0)).collect::<Vec<_>>();
            let names=categories.iter().map(|(_,name)|*name).collect::<Vec<_>>();
            let selected_index=categories.iter().position(|(id,_)|*id==self.parts.category).unwrap_or(0);
            if let Some(i)=ui_style::dropdown(ui,p,l,l.rect(68.,278.,400.,46.),Id::new("mobile-part-category"),&names,selected_index,!modal){
                self.parts.category=categories[i].0;self.parts.selected=None;self.parts.list_scroll=0.;self.parts.info_scroll=0.;ctx.request_repaint();
            }
            let shortcut=if v==View::Inventory{(View::Market,"Marché")}else{(View::Inventory,"Pièces possédées")};
            if v==View::Inventory&&small(ui,p,l,l.rect(915.,278.,285.,46.),"part-mobile-delivery","Livraisons",!modal,false){self.parts.begin_market(View::Orders);self.change(Scene::Market);return;}
            let shortcut_rect=if v==View::Inventory{l.rect(645.,278.,258.,46.)}else{l.rect(820.,278.,380.,46.)};
            if small(ui,p,l,shortcut_rect,"part-mobile-shortcut",shortcut.1,!modal,false){
                if shortcut.0==View::Market{self.parts.begin_market(View::Market);self.change(Scene::Market);}
                else{self.parts.clear_context();self.parts.reset(View::Inventory);self.garage_tab=6;self.change(Scene::Garage);}
                return;
            }
        }
        if let Some(mut tune)=self.parts.tune_draft{
            let panel=l.rect(545.,164.,830.,750.);ui_style::modal(ctx,p,l,panel,GREEN,165);
            txt(p,l,590.,194.,18.,"ATELIER / SUSPENSION",GREEN,TextRole::Kicker);
            txt(p,l,590.,231.,40.,"Réglages indépendants",WHITE,TextRole::Display);
            let labels=[("Carrossage",["-0,15°","-1,2°","-2,4°"]),("Raideur",["Souple","Nominale","Ferme"]),("Hauteur",["-25 mm","Origine","+25 mm"]),("Compression",["Souple","Nominale","Ferme"]),("Détente",["Souple","Nominale","Ferme"]),("Précharge",["-6 mm","Origine","+6 mm"])];
            for(i,(label,values))in labels.into_iter().enumerate(){let y=307.+i as f32*69.;txt(p,l,590.,y+12.,19.,label,WHITE,TextRole::Strong);
              for j in 0..3{if small(ui,p,l,l.rect(808.+j as f32*169.,y,158.,47.),("susp-choice",i,j),values[j],true,tune.0[i]==j as u8){tune.0[i]=j as u8;}}
            }
            self.parts.tune_draft=Some(tune);
            let changed=tune.encode()!=status(287);let cost=status(288);
            txt(p,l,590.,737.,18.,format!("Garage : {} · {}   /   Soi-même : {}",cash(cost),day_text(status(289)),day_text(status(290))),DIM,TextRole::Body);
            let paid=small(ui,p,l,l.rect(590.,792.,232.,56.),"susp-paid","Garage",changed&&status(18)>=cost&&status(199)==0,true);
            let diy=small(ui,p,l,l.rect(835.,792.,232.,56.),"susp-diy","Soi-même",changed&&status(197)>=status(291)&&status(199)==0,false);
            let cancel=small(ui,p,l,l.rect(1080.,792.,232.,56.),"susp-cancel","Annuler",true,false);
            if cancel||ui_style::close_button(ui,p,l,panel,"susp-close"){self.parts.tune_draft=None;}
            if (paid||diy)&&self.run_action(frame,if paid{79}else{80},tune.encode()){self.parts.tune_draft=None;self.message=if paid{"Réglage en cours.".into()}else{"Réglage appliqué.".into()};}
        }
        if let Some(tx)=self.parts.pending.clone(){let panel=l.rect(570.,300.,780.,465.);ui_style::modal(ctx,p,l,panel,GREEN,165);let a=&tx.action;let install=matches!(a.op,7|15|23|27|30|39..=44|55|56|90..=93);let sell=matches!(a.op,25|29);let order=matches!(a.op,24|28|46..=49);
            txt(p,l,615.,340.,20.,"ATELIER / CONFIRMATION",GREEN,TextRole::Kicker);txt(p,l,615.,380.,47.,if matches!(a.op,81|82){"Renfort interne 5MT"}else if matches!(a.op,74|75){"Conversion soudée"}else if matches!(a.op,72|73){"Réglage différentiel"}else if matches!(a.op,55|56|90..=93){"Monter le kit apparié"}else if install{"Remplacer la pièce"}else if sell{"Revendre la pièce"}else if order{"Commander la pièce"}else if a.op==31{match a.arg{1=>"Contrôler le boost",2|3=>"Contrôler le débit",4..=7=>"Contrôler",_=>"Contrôler les freins"}}else{"Acheter la pièce"},WHITE,TextRole::Display);
            txt(p,l,615.,453.,28.,&tx.part.name,WHITE,TextRole::Strong);txt(p,l,615.,492.,20.,tx.part.health_text(),DIM,TextRole::Body);
            let note=if matches!(a.op,81|82){format!("Coût : {} · Temps : {}. Rapports et usure conservés.",cash(a.price),day_text(st(303,u32::from(a.op==82))))}else if a.op==78{format!("Carburant : {:.2} L / {:.0} L · Coût : {} · 1/8 j",status(277)as f32/1000.,status(278)as f32/1000.,cash(a.price))}else if (72..=75).contains(&a.op){format!("Coût : {} · Temps : {}. {}",cash(a.price),day_text(st(if a.op%2==1{266}else{265},u32::from(a.op>=74))),if a.op>=74{"Blocage permanent, résistance inchangée."}else{"Précharge et biais adaptés."})}else if (90..=93).contains(&a.op){let ticks=status(match a.op{90=>320,91=>321,92=>323,_=>324});format!("Coût : {} · Temps : {} · Ensemble apparié.",cash(a.price),day_text(ticks))}else if matches!(a.op,55|56){format!("Coût : {} · Temps : {} · Deux pièces.",cash(a.price),day_text(status(if a.op==56{223}else{222})))}else if (39..=44).contains(&a.op){
                let key=if tx.part.rolling_kind(){if tx.part.legacy{3}else{200+tx.part.kind}}else if tx.part.cat==2{if tx.part.legacy{2}else{100+tx.part.kind}}else{tx.part.cat};
                format!("Coût : {} · Temps : {}.",cash(a.price),day_text(st(if a.op%2==0{195}else{194},key)))
            }else if install{format!("Coût : {} · Temps : {} / {} j · Pièce déposée conservée.",cash(a.price),status(93),status(30))}else if sell{format!("Revente : {} · Solde : {}.",cash(a.price),cash(status(18)+a.price))}else if a.op==31{format!("Temps de contrôle : {} / {} j.",status(124),status(30))}else{format!("Prix : {} · Solde après achat : {}.",cash(a.price),cash(status(18).saturating_sub(a.price)))};txt(p,l,615.,535.,20.,note,DIM,TextRole::Body);
            if order{txt(p,l,615.,570.,20.,format!("Arrivée dans {}.",day_text(status(if a.arg>=256||matches!(a.op,47|49){34}else{33}))),DIM,TextRole::Body);}
            if !tx.part.compatible(){txt(p,l,615.,if order{605.}else{571.},20.,"Incompatible avec le véhicule actif.",Color32::from_rgb(235,174,112),TextRole::Body);}
            // All confirmation dialogs use the primary action on the left.
            // Vector close is the identical cancel path; it never executes an opcode.
            let cancel=small(ui,p,l,l.rect(956.,681.,342.,52.),"part-cancel","Annuler",true,false);
            let confirm=small(ui,p,l,l.rect(615.,681.,320.,52.),"part-confirm","Confirmer",true,true);
            let close=ui_style::close_button(ui,p,l,panel,"part-close");
            if cancel||close{self.parts.close_modal();return}
            if confirm{self.parts.pending=None;let unchanged=parts(tx.view).into_iter().find(|q|q.key==tx.part.key).is_some_and(|q|q==tx.part);if unchanged&&self.parts.view==tx.view{if self.run_action(frame,a.op,a.arg){self.message=if matches!(a.op,39|41|43|72|74|90|92){"Installation en cours.".into()}else if install{"Installation terminée.".into()}else if sell{"Pièce revendue.".into()}else if order{"Commande enregistrée.".into()}else{"Action effectuée.".into()};}}else{self.message="La sélection a changé.".into();}}
        }
    }
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn icon_bounds_are_normalized_without_stretch(){
        let mut img=image::RgbaImage::new(128,128);for y in 44..84{for x in 54..74{img.put_pixel(x,y,image::Rgba([255,255,255,255]));}}
        let out=normalize_icon(&img);let mut xs=Vec::new();let mut ys=Vec::new();for(x,y,p)in out.enumerate_pixels(){if p[3]>=128{xs.push(x);ys.push(y);}}
        let w=xs.iter().max().unwrap()-xs.iter().min().unwrap()+1;let h=ys.iter().max().unwrap()-ys.iter().min().unwrap()+1;
        assert!((w as f32/h as f32-0.5).abs()<0.04);assert!(h>=106&&h<=116);assert!((125..=129).contains(&(xs.iter().max().unwrap()+xs.iter().min().unwrap())));
    }

    #[test]fn detail_art_is_optically_centered_without_stretch(){
        let mut img=image::RgbaImage::new(100,100);
        for y in 5..25{for x in 20..80{img.put_pixel(x,y,image::Rgba([255,255,255,255]));}}
        let crop=crop_detail_art(&img);assert_eq!(crop.dimensions(),(64,24));assert_eq!(alpha_bounds(&crop),Some((2,2,62,22)));
        let a=Rect::from_min_size(pos2(10.,20.),vec2(220.,100.));
        let r=detail_art_rect(a,vec2(64.,24.),1.);
        assert_eq!(a.center(),r.center());
        assert!(a.shrink(ART_PAD).contains_rect(r));
        assert!((r.width()/r.height()-64./24.).abs()<0.001);
        assert_eq!(detail_art_rect(a,vec2(24.,64.),1.).height(),76.);
    }

    #[test]fn contextual_part_chips_and_nominal_comparison(){
        let save=Save::new("Context".into(),123,1,0);assert!(save.restore());
        let labels=|p:&Part|p.chips().into_iter().map(|(label,_)|label).collect::<Vec<_>>();
        let fitted=installed_rolling(6);assert_eq!(labels(&fitted),["Installée","Non mesuré"]);assert!(!fitted.has_comparison());
        let mut replacement=fitted.clone();replacement.at=Where::Order;replacement.health=Some(100);
        assert_eq!(labels(&replacement),["Montage direct","100 %"]);assert!(!replacement.has_comparison());
        let mut other=Part::rolling("different".into(),6,Where::Stock);other.health=Some(53);
        assert_eq!(labels(&other),["Montage direct","53 %"]);assert!(other.has_comparison());
        other.at=Where::Delivery;other.due=16;
        assert_eq!(labels(&other),["En livraison","Arrivée · 2 j"]);assert_eq!(other.health_text(),"53 %");assert!(other.has_comparison());
    }
    #[test]fn actual_used_clutch_and_standard_brake_delivery(){
        let mut s=Save::new("Clutch".into(),9,1,0);assert!(s.restore());assert!(s.action(20,0));
        let offer=market().into_iter().find(|p|p.cat==2&&p.at==Where::Stock).unwrap();assert_eq!((offer.slot,offer.health,offer.price),(3,Some(76),17));
        assert!(s.action(22,offer.slot));let part=inventory().into_iter().find(|p|p.cat==2&&p.at==Where::Spare&&!p.legacy).unwrap();assert_eq!(part.id,3);assert!(s.action(23,part.id));assert_eq!(status(84),3);
        assert!(s.restore());assert_eq!(status(84),3);assert!(inventory().iter().any(|p|p.id==1&&p.cat==2&&p.at==Where::Spare));
        let mut s=Save::new("Delivery".into(),123,1,0);assert!(s.restore());assert!(s.action(20,0));assert!(s.action(28,5));
        assert_eq!(orders()[0].due,16);assert_eq!(day_text(16),"2 j");assert_eq!(day_text(9),"1 j 1/8");
        assert!(s.action(11,0));assert_eq!(orders()[0].due,8);assert!(s.restore());assert_eq!(orders()[0].due,8);
        assert!(s.action(11,0));assert!(orders().is_empty());assert!(inventory().iter().any(|p|p.cat==6&&p.id==5&&p.at==Where::Spare));
        assert!(s.action(27,5));assert!(s.restore());assert_eq!(st(104,1),5);
    }
    #[test]fn used_brake_record_survives_purchase_fit_and_reload(){
        let mut save=Save::new("Market".into(),123,1,0);assert!(save.restore());assert!(save.action(20,0));
        let offer=market().into_iter().find(|p|p.cat==6&&p.at==Where::Stock).unwrap();assert_eq!(offer.slot,3);assert_eq!(offer.health,Some(53));assert_eq!(offer.price,13);
        assert!(save.action(26,offer.slot));let spare=inventory().into_iter().find(|p|p.cat==6&&p.at==Where::Spare).unwrap();assert_eq!(spare.id,5);assert_eq!(spare.health,Some(53));
        assert!(save.action(27,spare.id));assert_eq!(st(104,1),5);let old=inventory().into_iter().find(|p|p.cat==6&&p.at==Where::Spare).unwrap();assert_eq!(old.id,2);
        assert!(save.restore());assert_eq!(st(104,1),5);assert!(inventory().iter().any(|p|p.id==old.id&&p.cat==6&&p.at==Where::Spare));assert!(save.action(29,old.id));assert!(!inventory().iter().any(|p|p.id==old.id&&p.cat==6&&p.at==Where::Spare));
    }
}
