//! Plain-file code capture. No Git checkout, symlink traversal or file writes.

use ody_application::services::code_change_evidence::SnapshotFile;
use ody_domain::project_report::DevelopmentEvidencePathV1;
use std::error::Error;
use std::fs;
use std::io::Read;
use std::path::{Component, Path};

/// Reads exact bytes within ProjectRoot, including explicit absence for new/deleted files.
pub fn capture(
    root: &Path,
    paths: &[String],
) -> Result<Vec<SnapshotFile>, Box<dyn Error + Send + Sync>> {
    if !fs::symlink_metadata(root)?.is_dir() || root.canonicalize()? != root {
        return Err("code capture requires a plain canonical project directory".into());
    }
    paths
        .iter()
        .map(|relative| {
            DevelopmentEvidencePathV1::new(relative.clone())?;
            let mut path = root.to_path_buf();
            let mut absent = false;
            for component in Path::new(relative).components() {
                let Component::Normal(name) = component else {
                    return Err("code capture path is not relative".into());
                };
                if name == ".git" || name == ".xavi" {
                    return Err("code capture cannot read system storage".into());
                }
                path.push(name);
                if absent {
                    continue;
                }
                match fs::symlink_metadata(&path) {
                    Ok(metadata) if metadata.file_type().is_symlink() => {
                        return Err("code capture cannot follow symlinks".into());
                    }
                    Ok(metadata) if path == root.join(relative) && metadata.is_file() => {}
                    Ok(metadata) if path != root.join(relative) && metadata.is_dir() => {}
                    Ok(_) => return Err("code capture requires a plain file".into()),
                    Err(error) if error.kind() == std::io::ErrorKind::NotFound => absent = true,
                    Err(error) => return Err(error.into()),
                }
            }
            if absent {
                return SnapshotFile::new(relative.clone(), None);
            }
            let expected = path.canonicalize()?;
            if expected != path {
                return Err("code capture path changed".into());
            }
            let mut file = fs::File::open(&path)?;
            let before = file.metadata()?;
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            let after = fs::symlink_metadata(&path)?;
            if !after.is_file()
                || after.file_type().is_symlink()
                || path.canonicalize()? != expected
                || before.len() != bytes.len() as u64
                || before.len() != after.len()
                || before.modified()? != after.modified()?
            {
                return Err("file changed during code capture".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if before.ino() != after.ino() || before.dev() != after.dev() {
                    return Err("file was replaced during code capture".into());
                }
            }
            SnapshotFile::new(relative.clone(), Some(&bytes))
        })
        .collect()
}
