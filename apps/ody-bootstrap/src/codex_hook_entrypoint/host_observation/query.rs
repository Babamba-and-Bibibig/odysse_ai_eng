//! Bounded attempts and nonblocking observation ownership. Never takes a cycle lock.
use super::*;
use ody_domain::raw_evidence::RawEvidenceAppend;
use std::fs::{self,File,OpenOptions};

#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct AttemptStart { number:u8, owner:String, background:bool, budget_ms:u64, retry_wait_ms:u64 }
#[derive(Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct AttemptFinish {
    transport:Option<ody_project_system::codex_app_server::CodexReadMetrics>,
    outcome:ObservationOutcome, elapsed_ms:u64, result_bytes:Option<usize>,
    spawned:Option<bool>, reaped:Option<bool>, owner_lost:bool,
}
#[derive(Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Finished { pub(super) outcome:ObservationOutcome, pub(super) attempts_used:u8, #[serde(default)] collection:Option<Value> }

impl ObservationContext {

    pub(in crate::codex_hook_entrypoint) fn observe_with_owner(
        &self,root:&Path,candidate:ObservationRequest,owner:Option<&ObservationLock>,
        mut execute:impl FnMut(&ObservationRequest,Duration,&mut dyn FnMut()->bool)->ObservationProcessResult,
        mut cancelled:impl FnMut()->bool,
    )->ObservationReceipt {
        if let Err(error)=candidate.validate() {
            return ObservationReceipt{outcome:ObservationOutcome::InvalidEvidence{reason:error.to_string(),source_sha256:None},
                recording:ObservationRecording::Unstored{error:error.to_string()},attempts_used:0,replayed:false,from_prior_invocation:false};
        }
        if let Some(cached)=self.0.borrow().receipts.get(&candidate.request_id) {
            let mut cached=cached.clone();cached.replayed=true;return cached;
        }
        // The first attempted observation starts this hook's common clock. No
        // recursive caller or DB-snapshot clear can renew it.
        if !candidate.background() {let _=self.remaining();}
        let mut last=ObservationOutcome::unavailable("unknown","observation has not started",false);
        let mut used=0;
        let result=(||->EntryResult<ObservationReceipt>{
            let store=store::Store::open(root)?;
            let request=store.prepare(&candidate)?;
            if let Some(final_record)=store.get(&request,"-finished",FINISH_KIND)? {
                let finished:Finished=serde_json::from_value(final_record)?;
                if finished.attempts_used>if request.background(){3}else{1} {return Err("observation final exceeds its attempt policy".into());}
                return Ok(receipt(&request,finished.outcome,finished.attempts_used,true,true));
            }
            let acquired=if owner.is_none(){ObservationLock::acquire(root,&request.identity.installation_id,request.background())?}else{None};
            let Some(owner)=owner.or(acquired.as_ref()) else {
                return Ok(receipt(&request,ObservationOutcome::unavailable("unknown","observation lane is busy; request remains pending",true),0,false,false));
            };
            if owner.installation!=request.identity.installation_id || owner.background!=request.background(){return Err("observation lane differs from request".into());}
            // A winner may have finished before our successful try-lock.
            if let Some(final_record)=store.get(&request,"-finished",FINISH_KIND)? {
                let finished:Finished=serde_json::from_value(final_record)?;
                return Ok(receipt(&request,finished.outcome,finished.attempts_used,true,true));
            }
            let invocation=Instant::now();
            let maximum=if request.background(){3}else{1};
            let mut previous_spent=0_u64;
            let mut last_attempt=None;
            // Recover only after the nonblocking OS lock proves there is no
            // live owner. A Started row always consumes its original attempt.
            for number in 1..=maximum {
                let start=store.get(&request,&format!("-attempt-{number}-start"),START_KIND)?;
                let finished=store.get(&request,&format!("-attempt-{number}-finish"),ATTEMPT_KIND)?;
                let Some(start)=start else {
                    if finished.is_some(){return Err("observation attempt finish has no start".into());}
                    continue;
                };
                if number!=used+1 {return Err("observation attempts are not contiguous".into());}
                if last_attempt.as_ref().is_some_and(|attempt:&AttemptFinish|!retryable(&attempt.outcome)) {
                    return Err("observation retried a nonretryable outcome".into());
                }
                let start:AttemptStart=serde_json::from_value(start)?;
                if start.number!=number || start.background!=request.background() || start.owner.is_empty()
                    || start.budget_ms==0 || start.budget_ms>if request.background(){3000}else{2000}
                    || start.retry_wait_ms>match number{1=>0,2=>100,_=>300}
                {return Err("observation attempt policy differs".into());}
                let finish=if let Some(finished)=finished {serde_json::from_value::<AttemptFinish>(finished)?} else {
                    let finish=AttemptFinish{outcome:ObservationOutcome::unavailable("unknown","observation owner ended before recording its outcome",true),
                        transport:None,
                        elapsed_ms:start.budget_ms,result_bytes:None,spawned:None,reaped:None,owner_lost:true};
                    store.put(&request,&format!("-attempt-{number}-finish"),ATTEMPT_KIND,serde_json::to_value(&finish)?)?;
                    finish
                };
                previous_spent=previous_spent.saturating_add(finish.elapsed_ms).saturating_add(start.retry_wait_ms);
                last=finish.outcome.clone();used=number;last_attempt=Some(finish);
            }
            loop {
                if used==maximum || last_attempt.as_ref().is_some_and(|attempt|!retryable(&attempt.outcome)) {break;}
                // End may stop a foreground authority query immediately. Already
                // requested historical collection may finish one attempt; End
                // never starts another background retry.
                if (!request.background() || used>0) && cancelled() {
                    last=ObservationOutcome::Cancelled{reason:"observation owner requested stop or its installation is unavailable".into()};break;
                }
                let remaining=if request.background() {
                    Duration::from_millis(10_000_u64.saturating_sub(previous_spent)).saturating_sub(invocation.elapsed()).min(self.background_remaining())
                } else {self.remaining()};
                let wait_ms=if used==0{0}else{jitter(used)};
                let budget=remaining.saturating_sub(Duration::from_millis(wait_ms))
                    .min(Duration::from_millis(if request.background(){3000}else{2000}));
                if budget.as_millis()==0 {
                    if request.background() && self.background_remaining().is_zero(){
                        return Ok(receipt(&request,ObservationOutcome::unavailable("unknown","background invocation budget exhausted; request remains pending",true),used,false,false));
                    }
                    last=ObservationOutcome::unavailable("unknown","aggregate observation budget exhausted",true);break;
                }
                let number=used+1;
                let start=AttemptStart{number,owner:owner_nonce(),background:request.background(),
                    budget_ms:budget.as_millis() as u64,retry_wait_ms:wait_ms};
                if !matches!(store.put(&request,&format!("-attempt-{number}-start"),START_KIND,serde_json::to_value(&start)?)?,RawEvidenceAppend::Appended(_)) {
                    return Err("observation start replay cannot authorize another child".into());
                }
                used=number;
                if wait_ms>0 {std::thread::sleep(Duration::from_millis(wait_ms));}
                // Request/Started persistence and jitter cannot reset a deadline.
                let now_remaining=if request.background() {
                    Duration::from_millis(10_000_u64.saturating_sub(previous_spent)).saturating_sub(invocation.elapsed()).min(self.background_remaining())
                } else {self.remaining()};
                let no_background_cancel=&mut ||false;
                let cancel:&mut dyn FnMut()->bool=if request.background(){no_background_cancel}else{&mut cancelled};
                let result=if now_remaining.is_zero(){ObservationProcessResult{
                    transport:None,
                    outcome:ObservationOutcome::unavailable("spawn","observation budget exhausted before spawn",true),
                    elapsed_ms:0,result_bytes:0,spawned:false,reaped:true,
                }}else{execute(&request,budget.min(now_remaining),cancel)};
                last=if result.spawned && !result.reaped {
                    ObservationOutcome::unavailable("reap","read helper was not confirmed reaped",false)
                }else{result.outcome};
                let finish=AttemptFinish{outcome:last.clone(),elapsed_ms:result.elapsed_ms,result_bytes:Some(result.result_bytes),
                    transport:result.transport,
                    spawned:Some(result.spawned),reaped:Some(result.reaped),owner_lost:false};
                store.put(&request,&format!("-attempt-{number}-finish"),ATTEMPT_KIND,serde_json::to_value(&finish)?)?;
                last_attempt=Some(finish);
            }
            let collection=if request.background() {
                match &last {
                    ObservationOutcome::Observed{value}=>{
                        let items=value.as_array().ok_or("activity observation lacks selected items")?;
                        match activity_trace::collect_request(root,&request,items) {
                            Ok(collected)=>{
                                let value=serde_json::to_value(&collected)?;
                                last=if collected.status=="complete"{ObservationOutcome::Observed{value:value.clone()}}
                                    else{ObservationOutcome::unavailable("store",collected.reason.unwrap_or_default(),false)};
                                Some(value)
                            },
                            Err(error)=>{
                                last=ObservationOutcome::InvalidEvidence{reason:error.to_string(),source_sha256:None};
                                Some(json!({"status":"uncollected","item_refs":[],"missing_range":"requested turn","reason":error.to_string()}))
                            },
                        }
                    },
                    _=>Some(json!({"status":"uncollected","item_refs":[],"missing_range":"requested turn","next_trigger":"next actual control event"})),
                }
            }else{None};
            store.put(&request,"-finished",FINISH_KIND,serde_json::to_value(Finished{outcome:last.clone(),attempts_used:used,collection})?)?;
            Ok(receipt(&request,last.clone(),used,false,true))
        })();
        let receipt=result.unwrap_or_else(|error|ObservationReceipt{outcome:last,recording:ObservationRecording::Unstored{error:error.to_string()},attempts_used:used,replayed:false,from_prior_invocation:false});
        self.0.borrow_mut().receipts.insert(candidate.request_id,receipt.clone());
        receipt
    }
}
fn receipt(request:&ObservationRequest,outcome:ObservationOutcome,attempts_used:u8,replayed:bool,finished:bool)->ObservationReceipt {
    ObservationReceipt{outcome,recording:ObservationRecording::Stored{request_ref:request.request_id.clone(),
        final_ref:finished.then(||format!("{}-finished",request.request_id))},attempts_used,replayed,from_prior_invocation:replayed}
}
fn retryable(outcome:&ObservationOutcome)->bool {matches!(outcome,ObservationOutcome::Unavailable{retryable:true,..})}
fn owner_nonce()->String {
    let nanos=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    format!("{}-{nanos}",std::process::id())
}
fn jitter(used:u8)->u64 {
    // Timing entropy only chooses a bounded delay; it supplies no authority.
    let digest=Sha256Digest::of_payload(owner_nonce().as_bytes()).to_string();
    u64::from_str_radix(&digest[..8],16).unwrap_or(0)%if used==1{101}else{301}
}

pub(in crate::codex_hook_entrypoint) struct ObservationLock{file:File,installation:String,background:bool}
impl Drop for ObservationLock {fn drop(&mut self){let _=fs2::FileExt::unlock(&self.file);}}
impl ObservationLock {
    pub(super) fn acquire(root:&Path,installation:&str,background:bool)->EntryResult<Option<Self>> {
        #[cfg(unix)]
        use std::os::unix::fs::{DirBuilderExt,MetadataExt,OpenOptionsExt,PermissionsExt};
        if installation.len()!=64 || !installation.bytes().all(|b|b.is_ascii_hexdigit()) {return Err("invalid observation lock installation".into());}
        let base=root.join(".xavi/host-observation-locks");
        let directory=base.join(installation);
        for path in [&base,&directory] {
            let mut builder=fs::DirBuilder::new();
            #[cfg(unix)] builder.mode(0o700);
            match builder.create(path) {Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(e.into())}
            let metadata=fs::symlink_metadata(path)?;
            if !metadata.is_dir() || metadata.file_type().is_symlink() || fs::canonicalize(path)?!=*path {return Err("observation lock directory differs".into());}
            #[cfg(unix)] if metadata.permissions().mode()&0o077!=0 {return Err("observation lock directory must be private".into());}
        }
        let path=directory.join(if background{"background.lock"}else{"foreground.lock"});
        let mut options=OpenOptions::new();options.read(true).write(true).create(true).truncate(false);
        #[cfg(unix)] options.mode(0o600);
        if fs::symlink_metadata(&path).is_ok_and(|m|!m.is_file() || m.file_type().is_symlink()) {return Err("observation lock is not a plain file".into());}
        let file=options.open(&path)?;
        let metadata=fs::symlink_metadata(&path)?;
        if !metadata.is_file() || metadata.file_type().is_symlink(){return Err("observation lock changed".into());}
        #[cfg(unix)] {
            let opened=file.metadata()?;
            if metadata.nlink()!=1 || metadata.permissions().mode()&0o077!=0
                || (metadata.dev(),metadata.ino())!=(opened.dev(),opened.ino()) {return Err("observation lock identity differs".into());}
        }
        match fs2::FileExt::try_lock_exclusive(&file) {
            Ok(())=>Ok(Some(Self{file,installation:installation.into(),background})),Err(e) if e.kind()==std::io::ErrorKind::WouldBlock=>Ok(None),Err(e)=>Err(e.into()),
        }
    }
}
