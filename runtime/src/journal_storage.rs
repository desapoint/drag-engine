//! Checked persistence boundary for the existing journal, independent of the
//! framework's best-effort preference/window-state storage. Versioned archival.
use crate::profile::{self,Save};
const KEY:&str="drag-runtime-preview-v1";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(super) enum Failure { Read, Write }
impl Failure {
    pub fn message(self)->&'static str{match self{
        Self::Read=>"Sauvegardes inaccessibles. Redémarrer après rétablissement de l’accès.",
        Self::Write=>"Sauvegarde non enregistrée. Garder le jeu ouvert et réessayer.",
    }}
}
pub(super) struct JournalStore{
    last:Option<String>,failure:Option<Failure>,read_blocked:bool,
    #[cfg(not(target_arch="wasm32"))] path:Option<std::path::PathBuf>,
}
impl JournalStore{
    pub fn load(legacy:Option<&dyn eframe::Storage>)->(Self,Vec<Save>){
        #[cfg(not(any(target_arch="wasm32",target_os="android")))]
        let path=eframe::storage_dir("drag-engine-rust-preview").map(|p|p.join("runs.json"));
        #[cfg(target_os="android")]
        let path=crate::android::data_dir().map(|p|p.join("runs.json"));
        #[cfg(not(target_arch="wasm32"))]
        let raw=match &path{
            Some(p)=>load_native(p).map(|v|v.or_else(||legacy.and_then(|s|s.get_string(KEY)))),
            None=>Err(()),
        };
        #[cfg(target_arch="wasm32")]
        let raw={let _=legacy;read_web()};
        #[cfg(target_arch="wasm32")]
        return Self::finish_load(raw);
        #[cfg(not(target_arch="wasm32"))]
        return Self::finish_load(raw,path);
    }
    fn finish_load(raw:Result<Option<String>,()>,#[cfg(not(target_arch="wasm32"))] path:Option<std::path::PathBuf>)->(Self,Vec<Save>){
        // A failed read must not be interpreted as an empty save collection;
        // never overwrite an unreadable or malformed journal during this session.
        let (last,mut blocked)=match raw{
            Ok(Some(s)) if serde_json::from_str::<Vec<serde_json::Value>>(&s).is_ok()=>(Some(s),false),
            Ok(None)=>(None,false),
            _=>(None,true),
        };
        let saves=last.as_deref().map(profile::decode_slots).unwrap_or_default();
        // Archive the exact complete source bytes before any rewritten slot
        // can replace them. Repeated startup never overwrites an archive.
        if let Some(raw)=last.as_deref().filter(|r|needs_archive(r)){
            #[cfg(target_arch="wasm32")]
            let copied=archive_web(raw);
            #[cfg(not(target_arch="wasm32"))]
            let copied=path.as_ref().ok_or(()).and_then(|p|archive_native(p,raw));
            if copied.is_err(){blocked=true;}
        }
        // On native, even a successful legacy read should become a checked
        // journal file at the next save, rather than being skipped as unchanged.
        #[cfg(not(target_arch="wasm32"))]
        let last=if path.as_ref().is_some_and(|p|p.is_file()){last}else{None};
        (Self{last,failure:blocked.then_some(Failure::Read),read_blocked:blocked,
            #[cfg(not(target_arch="wasm32"))] path},saves)
    }
    pub fn writable(&self)->bool{!self.read_blocked}
    pub fn failure(&self)->Option<Failure>{self.failure}
    pub fn mark_write_failure(&mut self){self.failure=Some(Failure::Write);}
    #[cfg(all(test,not(target_arch="wasm32")))]
    pub(super) fn isolated_test(path:std::path::PathBuf)->Self{
        Self{last:None,failure:None,read_blocked:false,path:Some(path)}
    }
    #[cfg(test)]
    pub fn persist(&mut self,saves:&[Save])->bool{self.persist_with_archives(saves,&[])}
    pub fn persist_with_archives(&mut self,saves:&[Save],archives:&[Save])->bool{
        if self.read_blocked{return false}
        let Ok(raw)=serde_json::to_string(&saves.iter().chain(archives).collect::<Vec<_>>())else{self.failure=Some(Failure::Write);return false};
        if self.failure.is_none()&&self.last.as_deref()==Some(&raw){return true}
        #[cfg(target_arch="wasm32")]
        let wrote=write_web(&raw);
        #[cfg(not(target_arch="wasm32"))]
        let wrote=self.path.as_ref().ok_or(()).and_then(|p|write_native(p,&raw));
        match wrote{Ok(())=>{self.last=Some(raw);self.failure=None;true},Err(())=>{self.failure=Some(Failure::Write);false}}
    }
}
fn needs_archive(raw:&str)->bool{
    serde_json::from_str::<Vec<serde_json::Value>>(raw).is_ok_and(|rows|
        rows.iter().zip(profile::decode_slots(raw)).any(|(v,s)|s.archived_by_v29&&v.get("archived_by_v29").and_then(|x|x.as_bool())!=Some(true)))
}
#[cfg(target_arch="wasm32")]
fn archive_web(raw:&str)->Result<(),()>{
    let s=web_storage()?;
    for i in 0..u32::MAX{
        let key=format!("{KEY}-archive-v29-{i}");
        match s.get_item(&key).map_err(|_|())?{
            Some(v) if v==raw=>return Ok(()),Some(_)=>continue,None=>{
                s.set_item(&key,raw).map_err(|_|())?;
                return if s.get_item(&key).map_err(|_|())?.as_deref()==Some(raw){Ok(())}else{Err(())};
            }
        }
    }Err(())
}
#[cfg(not(target_arch="wasm32"))]
fn archive_native(path:&std::path::Path,raw:&str)->Result<(),()>{
    use std::{fs,io::Write};
    let parent=path.parent().ok_or(())?;fs::create_dir_all(parent).map_err(|_|())?;
    // Android app SELinux disallows hard links even in private storage. An
    // exclusive final name gives the same no-overwrite guarantee without a
    // hard link. The live journal is never replaced until the complete archive
    // is synced and verified. A crash/failed write leaves the source intact;
    // a subsequent startup skips any partial archive and allocates a new name.
    for i in 0..u32::MAX{
        let archive=parent.join(format!("runs-archive-v29-{i}.json"));
        match load_native(&archive)?{
            Some(v) if v==raw=>{
                // Recheck durability even if a previous attempt stopped after
                // writing all bytes but before syncing the directory.
                fs::OpenOptions::new().write(true).open(&archive).and_then(|f|f.sync_all()).map_err(|_|())?;
            },Some(_)=>continue,None=>{
                let mut f=match fs::OpenOptions::new().write(true).create_new(true).open(&archive){
                    Ok(f)=>f,Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>continue,Err(_)=>return Err(()),
                };
                f.write_all(raw.as_bytes()).and_then(|_|f.sync_all()).map_err(|_|())?;
                drop(f);
            }
        }
        #[cfg(unix)]
        fs::File::open(parent).and_then(|f|f.sync_all()).map_err(|_|())?;
        return if load_native(&archive)?.as_deref()==Some(raw){Ok(())}else{Err(())};
    }Err(())
}
#[cfg(target_arch="wasm32")]
fn web_storage()->Result<web_sys::Storage,()>{web_sys::window().ok_or(())?.local_storage().map_err(|_|())?.ok_or(())}
#[cfg(target_arch="wasm32")]
fn read_web()->Result<Option<String>,()>{web_storage()?.get_item(KEY).map_err(|_|())}
#[cfg(target_arch="wasm32")]
fn write_web(raw:&str)->Result<(),()>{let s=web_storage()?;s.set_item(KEY,raw).map_err(|_|())?;if s.get_item(KEY).map_err(|_|())?.as_deref()==Some(raw){Ok(())}else{Err(())}}
#[cfg(not(target_arch="wasm32"))]
fn load_native(path:&std::path::Path)->Result<Option<String>,()>{
    match std::fs::read_to_string(path){Ok(v)=>Ok(Some(v)),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(None),Err(_)=>Err(())}
}
#[cfg(not(target_arch="wasm32"))]
fn write_native(path:&std::path::Path,raw:&str)->Result<(),()>{
    use std::{fs,io::Write};
    let parent=path.parent().ok_or(())?;
    fs::create_dir_all(parent).map_err(|_|())?;
    let mut salt=[0u8;8];getrandom::fill(&mut salt).map_err(|_|())?;
    let temp=parent.join(format!(".runs-{:016x}.tmp",u64::from_le_bytes(salt)));
    let write=(||->std::io::Result<()>{
        let mut f=fs::OpenOptions::new().write(true).create_new(true).open(&temp)?;
        f.write_all(raw.as_bytes())?;f.sync_all()?;drop(f);
        // Same directory: atomic replacement of the previous successful file.
        fs::rename(&temp,path)?;
        Ok(())
    })();
    if write.is_err(){let _=fs::remove_file(&temp);}
    write.map_err(|_|())
}
#[cfg(all(test,not(target_arch="wasm32")))]
mod tests{
    use super::*;
    fn dir()->std::path::PathBuf{let mut salt=[0u8;8];getrandom::fill(&mut salt).unwrap();std::env::temp_dir().join(format!("drag-journal-{:016x}",u64::from_le_bytes(salt)))}
    #[test]fn checked_write_retry_keeps_prior_data(){
        let root=dir();let path=root.join("runs.json");let mut j=JournalStore{last:None,failure:None,read_blocked:false,path:Some(path.clone())};
        let a=Save::new("A".into(),1,0,0);let b=Save::new("B".into(),2,0,0);
        assert!(j.persist(&[a.clone()]));assert_eq!(profile::decode_slots(&load_native(&path).unwrap().unwrap()),vec![a.clone()]);
        let blocked=root.join("blocked");std::fs::write(&blocked,"not a directory").unwrap();j.path=Some(blocked.join("runs.json"));
        assert!(!j.persist(&[a.clone(),b.clone()]));assert_eq!(j.failure(),Some(Failure::Write));
        assert_eq!(profile::decode_slots(&load_native(&path).unwrap().unwrap()),vec![a.clone()]);
        j.path=Some(path.clone());assert!(j.persist(&[a.clone(),b.clone()]));assert_eq!(j.failure(),None);
        assert_eq!(profile::decode_slots(&load_native(&path).unwrap().unwrap()),vec![a,b]);let _=std::fs::remove_dir_all(root);
    }
    #[test]fn blocked_read_never_overwrites(){
        let root=dir();let path=root.join("runs.json");std::fs::create_dir_all(&root).unwrap();std::fs::write(&path,"broken").unwrap();
        let mut j=JournalStore{last:None,failure:Some(Failure::Read),read_blocked:true,path:Some(path.clone())};
        assert!(!j.persist(&[]));assert_eq!(std::fs::read_to_string(path).unwrap(),"broken");let _=std::fs::remove_dir_all(root);
    }
    #[test]fn migration_preserves_exact_source_banked_state_and_consumption(){
        let root=dir();let path=root.join("runs.json");
        let original=r#"[
  {"rules_version":28,"name":"Banked","seed":450,"difficulty":0,"assists":3,"meta":true,"start_xp":[0,0,20,30],"start_progression_points":4,"start_progression_levels":1,"events":[{"Action":[20,0]}]},
  {"rules_version":26,"name":"Older","seed":123,"difficulty":1,"assists":0,"events":[]},
  {"rules_version":31,"name":"Future","seed":1,"difficulty":1,"assists":0,"events":[]},
  {"name":"Unknown","seed":2,"difficulty":1,"assists":0},
  {"rules_version":29,"name":"Current","seed":450,"difficulty":1,"assists":0,"events":[]}
]"#;
        write_native(&path,original).unwrap();
        let (mut store,rows)=JournalStore::finish_load(load_native(&path),Some(path.clone()));
        assert!(store.writable());assert_eq!(rows.len(),5);
        let archive_path=root.join("runs-archive-v29-0.json");
        assert_eq!(load_native(&archive_path).unwrap().unwrap(),original);
        assert_eq!(load_native(&path).unwrap().unwrap(),original);
        assert!(rows[..4].iter().all(|s|s.archive_only&&!s.valid()&&!s.restore()));
        assert!(rows[1..4].iter().all(|s|s.migration_bank().is_none()));
        let (mut archives,mut active):(Vec<_>,Vec<_>)=rows.into_iter().partition(|s|s.archive_only);
        let original_bank=archives[0].clone();
        assert_eq!(original_bank.migration_bank(),Some(([0,0,20,30],4,1)));
        let mut new=original_bank.migration_fresh(451).unwrap();assert!(new.restore_new_run());
        assert_eq!(new.start_progression_points,4);assert_eq!(new.start_xp,[0,0,20,30]);assert_eq!(new.start_progression_levels,1);
        assert_eq!(drag_engine::session::de_f_status(159,0),4);
        assert_eq!(drag_engine::session::de_f_status(165,0),1);
        assert_eq!(drag_engine::session::de_f_status(46,0),0);
        archives[0].migration_claimed=true;active.push(new);
        assert!(store.persist_with_archives(&active,&archives));
        let (mut reloaded,rows)=JournalStore::finish_load(load_native(&path),Some(path.clone()));
        let (archives,active):(Vec<_>,Vec<_>)=rows.into_iter().partition(|s|s.archive_only);
        assert_eq!(archives.len(),4);assert_eq!(active.len(),2);
        assert!(archives[0].migration_bank().is_none());
        assert_eq!(archives[0].events,original_bank.events);
        assert_eq!(archives[0].incompatible_raw,original_bank.incompatible_raw);
        assert!(active[1].restore());assert_eq!(drag_engine::session::de_f_status(159,0),4);
        assert!(reloaded.persist_with_archives(&active,&archives));
        assert_eq!(load_native(&archive_path).unwrap().unwrap(),original);
        assert!(!root.join("runs-archive-v29-1.json").exists());
        let _=std::fs::remove_dir_all(root);
    }
    #[test]fn interrupted_archive_is_not_overwritten_and_exact_retry_is_reused(){
        let root=dir();let path=root.join("runs.json");
        let original=r#"[{"rules_version":28,"name":"Old","seed":5,"difficulty":1,"assists":0}]"#;
        write_native(&path,original).unwrap();
        let partial=root.join("runs-archive-v29-0.json");
        std::fs::write(&partial,&original[..12]).unwrap();
        let (store,_)=JournalStore::finish_load(load_native(&path),Some(path.clone()));
        assert!(store.writable());assert_eq!(load_native(&path).unwrap().unwrap(),original);
        assert_eq!(load_native(&partial).unwrap().unwrap(),&original[..12]);
        let exact=root.join("runs-archive-v29-1.json");
        assert_eq!(load_native(&exact).unwrap().unwrap(),original);
        let (store,_)=JournalStore::finish_load(load_native(&path),Some(path.clone()));
        assert!(store.writable());assert!(!root.join("runs-archive-v29-2.json").exists());
        assert_eq!(load_native(&partial).unwrap().unwrap(),&original[..12]);
        assert_eq!(load_native(&exact).unwrap().unwrap(),original);
        let _=std::fs::remove_dir_all(root);
    }
    #[test]fn migration_archive_failure_blocks_replacement_and_retry_never_overwrites(){
        let root=dir();let path=root.join("runs.json");
        let original=r#"[{"rules_version":28,"name":"Old","seed":5,"difficulty":1,"assists":0}]"#;
        write_native(&path,original).unwrap();
        let archive=root.join("runs-archive-v29-0.json");std::fs::create_dir(&archive).unwrap();
        let (mut store,old)=JournalStore::finish_load(load_native(&path),Some(path.clone()));
        assert!(!store.writable());assert_eq!(store.failure(),Some(Failure::Read));
        assert!(!store.persist_with_archives(&[Save::new("New".into(),3,1,0)],&old));
        assert_eq!(load_native(&path).unwrap().unwrap(),original);
        std::fs::remove_dir(&archive).unwrap();std::fs::write(&archive,"different prior archive").unwrap();
        let (store,_)=JournalStore::finish_load(load_native(&path),Some(path.clone()));
        assert!(store.writable());assert_eq!(load_native(&archive).unwrap().unwrap(),"different prior archive");
        assert_eq!(load_native(&root.join("runs-archive-v29-1.json")).unwrap().unwrap(),original);
        let _=std::fs::remove_dir_all(root);
    }

}
