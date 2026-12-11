use pretty_assertions::assert_eq;
use sigmaos_mkdir::{mkdir, MkdirOpts};
use std::fs;

fn tmpdir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("sigmkdir-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn creates_single_dir() {
    let base = tmpdir("a");
    let target = base.join("newdir");
    mkdir(target.to_str().unwrap(), &MkdirOpts::default()).unwrap();
    assert!(target.is_dir());
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn parents_creates_intermediate() {
    let base = tmpdir("b");
    let target = base.join("x/y/z");
    let o = MkdirOpts {
        parents: true,
        ..Default::default()
    };
    let created = mkdir(target.to_str().unwrap(), &o).unwrap();
    assert!(target.is_dir());
    assert_eq!(created.len(), 3);
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn fails_when_exists_without_parents() {
    let base = tmpdir("c");
    let target = base.join("dup");
    fs::create_dir(&target).unwrap();
    assert!(mkdir(target.to_str().unwrap(), &MkdirOpts::default()).is_err());
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn parents_ok_when_exists() {
    let base = tmpdir("d");
    let target = base.join("e/f");
    let o = MkdirOpts {
        parents: true,
        ..Default::default()
    };
    mkdir(target.to_str().unwrap(), &o).unwrap();
    mkdir(target.to_str().unwrap(), &o).unwrap(); // idempotent
    assert!(target.is_dir());
    let _ = fs::remove_dir_all(&base);
}
