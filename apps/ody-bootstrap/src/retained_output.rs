//! Exact Ody-produced hook output references. Never trusts arbitrary host temporary paths.
use ody_domain::canonical_evidence::Sha256Digest;
use ody_project_system::codex_hook::CodexHookInput;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};
use std::{
    error::Error,
    fs::{self, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Box<dyn Error + Send + Sync>>;
const DIRECTORY: &str = ".xavi/codex-hooks/output-references";
static NEXT_TEMPORARY: AtomicU64 = AtomicU64::new(0);

fn directory(root: &Path, create: bool) -> Result<PathBuf> {
    if root.canonicalize()? != root || !fs::symlink_metadata(root)?.is_dir() {
        return Err("output root must be a plain canonical directory".into());
    }
    let mut current = root.to_path_buf();
    for part in DIRECTORY.split('/') {
        current.push(part);
        if create {
            match fs::create_dir(&current) {
                Ok(()) => (),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
                Err(e) => return Err(e.into()),
            }
        }
        if !fs::symlink_metadata(&current)?.is_dir() {
            return Err("output reference parent is not a plain directory".into());
        }
    }
    Ok(current)
}

fn path(root: &Path, id: &str) -> Result<PathBuf> {
    if id.len() != 64 || !id.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err("invalid output reference hash".into());
    }
    Ok(directory(root, false)?.join(format!("{id}.json")))
}

pub(crate) fn load(root: &Path, id: &str) -> Result<Value> {
    let path = path(root, id)?;
    if !fs::symlink_metadata(&path)?.file_type().is_file() {
        return Err("output reference is not a plain file".into());
    }
    let bytes = fs::read(path)?;
    if Sha256Digest::of_payload(&bytes).to_string() != id {
        return Err("retained output differs from its reference".into());
    }
    let value: Value = serde_json::from_slice(&bytes)?;
    if value["schema"] != "ody.hook-output.v1" || value["bootstrap_root"] != json!(root) {
        return Err("retained output belongs to a different workspace or schema".into());
    }
    let original = value["output"].as_str().ok_or("retained output is absent")?;
    if value["output_sha256"] != Sha256Digest::of_payload(original.as_bytes()).to_string() {
        return Err("retained output hash mismatch".into());
    }
    Ok(value)
}

pub(crate) fn matches_actor(value: &Value, input: &CodexHookInput) -> bool {
    value["session_id"] == input.runtime_session_id()
        && value.get("runtime_agent_id") == Some(&json!(input.observed_runtime_agent_id()))
}

pub(crate) fn valid_args(args: &[String]) -> bool {
    options(args).is_ok()
}
fn options(args: &[String]) -> Result<crate::CliOptions> {
    if args.first().map(String::as_str) != Some("read") {
        return Err("output supports read only".into());
    }
    let options = crate::CliOptions::parse(&args[1..])?;
    options.ensure_only(&["repo-root", "id", "max-bytes", "offset", "sha256"])?;
    for name in ["repo-root", "id", "max-bytes"] {
        options.required_non_blank(name)?;
    }
    options.required("max-bytes")?.parse::<usize>()?;
    if let Some(offset) = options.value("offset") {
        offset.parse::<usize>()?;
    }
    Ok(options)
}

pub(crate) fn command_matches_actor(
    args: &[String],
    root: &Path,
    input: &CodexHookInput,
) -> Result<bool> {
    let options = options(args)?;
    if Path::new(options.required("repo-root")?) != root {
        return Ok(false);
    }
    Ok(matches_actor(&load(root, options.required("id")?)?, input))
}

pub(crate) fn run(args: &[String]) -> Result<()> {
    let options = options(args)?;
    let value = load(Path::new(options.required("repo-root")?), options.required("id")?)?;
    let original = value["output"].as_str().ok_or("retained output is absent")?;
    println!(
        "{}",
        crate::work_assist::page(
            original,
            options.value("offset").unwrap_or("0").parse()?,
            options.value("sha256"),
            options.required("max-bytes")?.parse()?
        )?
    );
    Ok(())
}

pub(crate) fn decorate(
    root: &Path,
    input: &CodexHookInput,
    encoded: &[u8],
    executable: &Path,
) -> Result<Vec<u8>> {
    if encoded.len() < 8192 {
        return Ok(encoded.to_vec());
    }
    let mut response: Value = serde_json::from_slice(encoded)?;
    let Some(context) =
        response.pointer("/hookSpecificOutput/additionalContext").and_then(Value::as_str)
    else {
        return Ok(encoded.to_vec());
    };
    let argv = reference(root, input, encoded, executable)?;
    response["hookSpecificOutput"]["additionalContext"] = json!(format!(
        "Ody exact output reference: {argv}. If this response is truncated, use this standalone argv, then its next_offset and sha256 to read every missing byte. This is the Ody-produced response for this call; arbitrary host temporary paths are not authorized.\n{context}"
    ));
    Ok(serde_json::to_vec(&response)?)
}

/// Retains an Ody-produced response before a caller replaces only redundant context.
/// Storage is not a delivery receipt; the caller must preserve its original control on failure.
pub(crate) fn reference(
    root: &Path,
    input: &CodexHookInput,
    encoded: &[u8],
    executable: &Path,
) -> Result<Value> {
    let record = json!({"schema":"ody.hook-output.v1","bootstrap_root":root,
        "session_id":input.runtime_session_id(),"turn_id":input.runtime_turn_id(),
        "runtime_agent_id":input.observed_runtime_agent_id(),"event":input.event_name(),
        "tool_use_id":input.tool_activity().map(|t|t.call_id),
        "output_sha256":Sha256Digest::of_payload(encoded).to_string(),"output":std::str::from_utf8(encoded)?});
    let bytes = serde_json::to_vec(&record)?;
    let id = Sha256Digest::of_payload(&bytes).to_string();
    let parent = directory(root, true)?;
    let destination = parent.join(format!("{id}.json"));
    publish(root, &parent, &destination, &id, &bytes)?;
    Ok(json!([
        executable,
        "output",
        "read",
        "--repo-root",
        root,
        "--id",
        id,
        "--max-bytes",
        "4096"
    ]))
}

/// Publish only complete bytes; concurrent identical calls never observe a partial file.
fn publish(root: &Path, parent: &Path, destination: &Path, id: &str, bytes: &[u8]) -> Result<()> {
    match fs::symlink_metadata(destination) {
        Ok(_) => {
            load(root, id)?;
            return Ok(());
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => (),
        Err(error) => return Err(error.into()),
    }
    let mut opts = OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let (temporary, mut file) = loop {
        let temporary = parent.join(format!(
            ".pending-{}-{}",
            std::process::id(),
            NEXT_TEMPORARY.fetch_add(1, Ordering::Relaxed)
        ));
        match opts.open(&temporary) {
            Ok(file) => break (temporary, file),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error.into()),
        }
    };
    let result = (|| -> Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        match fs::hard_link(&temporary, destination) {
            Ok(()) => (),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                load(root, id)?;
            }
            Err(error) => return Err(error.into()),
        }
        Ok(())
    })();
    let cleanup = fs::remove_file(&temporary);
    result?;
    cleanup?;
    Ok(())
}
