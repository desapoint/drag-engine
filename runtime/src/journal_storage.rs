//! Checked persistence boundary for the existing journal, independent of the
//! framework's best-effort preference/window-state storage. No schema changes.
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
        // A failed read must not be interpreted as an empty save collection;
        // never overwrite an unreadable or malformed journal during this session.
        let (last,blocked)=match raw{
            Ok(Some(s)) if serde_json::from_str::<Vec<serde_json::Value>>(&s).is_ok()=>(Some(s),false),
            Ok(None)=>(None,false),
            _=>(None,true),
        };
        let saves=last.as_deref().map(profile::decode_slots).unwrap_or_default();
        // On native, even a successful legacy read should become a checked
        // journal file at the next save, rather than being skipped as unchanged.
        #[cfg(not(target_arch="wasm32"))]
        let last=if path.as_ref().is_some_and(|p|p.is_file()){last}else{None};
        (Self{last,failure:blocked.then_some(Failure::Read),read_blocked:blocked,
            #[cfg(not(target_arch="wasm32"))] path},saves)
    }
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
}
