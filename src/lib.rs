//! mkdir — create directories.
#![forbid(unsafe_code)]

use std::fs;
use std::io;
use std::path::Path;

/// Options for mkdir.
#[derive(Debug, Default, Clone)]
pub struct MkdirOpts {
    pub parents: bool,
    pub verbose: bool,
    pub mode: Option<u32>,
}

/// Create directory `path`, creating parents if `opts.parents`.
pub fn mkdir(path: &str, opts: &MkdirOpts) -> io::Result<Vec<String>> {
    let mut created = Vec::new();
    if opts.parents {
        // create_dir_all doesn't report which were created; walk manually
        let p = Path::new(path);
        let mut missing: Vec<std::path::PathBuf> = Vec::new();
        let mut cur = p.to_path_buf();
        loop {
            if cur.exists() {
                break;
            }
            missing.push(cur.clone());
            if !cur.pop() {
                break;
            }
        }
        for d in missing.iter().rev() {
            fs::create_dir(d)?;
            if let Some(m) = opts.mode {
                set_mode(d, m)?;
            }
            created.push(d.to_string_lossy().into_owned());
        }
        return Ok(created);
    }
    fs::create_dir(path)?;
    if let Some(m) = opts.mode {
        set_mode(Path::new(path), m)?;
    }
    created.push(path.to_string());
    Ok(created)
}

#[cfg(unix)]
fn set_mode(p: &Path, mode: u32) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(p, fs::Permissions::from_mode(mode))
}

#[cfg(not(unix))]
fn set_mode(_p: &Path, _mode: u32) -> io::Result<()> {
    Ok(())
}
