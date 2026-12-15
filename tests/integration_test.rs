// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS mkdir port — binary-level
//! differential checks against GNU mkdir where deterministic, plus
//! unit coverage of mode_compile/mode_adjust.

use pretty_assertions::assert_eq;
use sigmaos_mkdir::{mode_adjust, mode_compile};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sigmkdir-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn mode_of(p: &Path) -> u32 {
    fs::metadata(p).unwrap().permissions().mode() & 0o7777
}

// ---------- mode_compile / mode_adjust ----------

#[test]
fn octal_mode_parses() {
    let ch = mode_compile(b"755").unwrap();
    let (m, bits) = mode_adjust(0o777, true, 0o022, &ch);
    assert_eq!(m, 0o755);
    assert_ne!(bits, 0);
}

#[test]
fn invalid_modes_rejected() {
    for bad in ["", "8", "u", "u,", "a=755", "77777", "u+8", "xyz"] {
        assert!(mode_compile(bad.as_bytes()).is_none(), "{}", bad);
    }
}

#[test]
fn symbolic_mode_adjust() {
    // u+rw on a directory base 0777 under umask 022 -> 0777 (GNU quirk).
    let ch = mode_compile(b"u+rw").unwrap();
    let (m, _) = mode_adjust(0o777, true, 0o022, &ch);
    assert_eq!(m, 0o777);
    // g=u copies the user's rwx bits onto the group: 0750 -> 0770.
    let ch = mode_compile(b"g=u").unwrap();
    let (m, _) = mode_adjust(0o750, true, 0, &ch);
    assert_eq!(m & 0o777, 0o770);
}

// ---------- binary behaviour ----------

fn gnu_mkdir(dir: &Path, args: &[&str]) -> (String, String, i32) {
    let o = Command::new("mkdir")
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.code().unwrap_or(-1),
    )
}

fn sig_mkdir(dir: &Path, args: &[&str]) -> (String, String, i32) {
    // Invoke via PATH so argv[0] is literally "mkdir" like GNU.
    let exe = env!("CARGO_BIN_EXE_mkdir");
    let bindir = Path::new(exe).parent().unwrap();
    let path = format!(
        "{}:{}",
        bindir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let o = Command::new("mkdir")
        .args(args)
        .current_dir(dir)
        .env("PATH", path)
        .output()
        .unwrap();
    (
        String::from_utf8_lossy(&o.stdout).into_owned(),
        String::from_utf8_lossy(&o.stderr).into_owned(),
        o.status.code().unwrap_or(-1),
    )
}

fn modes_of(dir: &Path) -> Vec<(String, u32)> {
    fn walk(dir: &Path, prefix: &str, v: &mut Vec<(String, u32)>) {
        for e in fs::read_dir(dir).unwrap() {
            let e = e.unwrap();
            let p = e.path();
            let rel = format!("{}/{}", prefix, e.file_name().to_string_lossy());
            let ft = e.file_type().unwrap();
            if ft.is_dir() {
                v.push((rel.clone(), mode_of(&p)));
                walk(&p, &rel, v);
            } else {
                v.push((rel, 0));
            }
        }
    }
    let mut v = Vec::new();
    walk(dir, "", &mut v);
    v.sort();
    v
}

fn assert_same(tag: &str, args: &[&str]) {
    let base = tmpdir(tag);
    let g = base.join("g");
    let s = base.join("s");
    fs::create_dir_all(&g).unwrap();
    fs::create_dir_all(&s).unwrap();
    // Seed identical fixtures.
    for d in [&g, &s] {
        fs::create_dir_all(d.join("seed/sub")).unwrap();
        fs::write(d.join("seed/file"), b"x").unwrap();
        fs::create_dir(d.join("exist")).unwrap();
        fs::set_permissions(d.join("exist"), fs::Permissions::from_mode(0o750)).unwrap();
    }
    let (go, ge, grc) = gnu_mkdir(&g, args);
    let (so, se, src) = sig_mkdir(&s, args);
    assert_eq!((go, ge, grc), (so, se, src), "args {:?}", args);
    assert_eq!(modes_of(&g), modes_of(&s), "tree modes args {:?}", args);
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn differential_matrix() {
    for args in [
        vec!["-p", "a/b/c"],
        vec!["-p", "a/b/c", "a/b/d"],
        vec!["-p", "exist/x"],
        vec!["-p", "seed/file/x"],
        vec!["-p", "./a/./b/../c"],
        vec!["-p", "a//b///c"],
        vec!["-p", "sub/../up"],
        vec!["a", "b", "c"],
        vec!["a", "a"],
        vec!["-p", "."],
        vec!["-v", "-p", "v1/v2/v3"],
        vec!["-v", "n1", "n2"],
        vec!["-m", "755", "mm"],
        vec!["-m", "u+rw", "mu"],
        vec!["-m", "1777", "ms"],
        vec!["-m", "bad", "mbad"],
        vec!["-p", "-m", "700", "exist"],
        vec!["-m", "700", "exist"],
        vec!["--parents", "--verbose", "pv/q"],
        vec!["-p", "-v", "exist/new"],
    ] {
        assert_same("dm", &args);
    }
}

#[test]
fn creates_directory_with_parents() {
    let base = tmpdir("basic");
    let t = base.join("x/y/z");
    let o = sigmaos_mkdir::EffOpts {
        parents: true,
        verbose: false,
        mode: 0o777,
        mode_bits: 0,
        umask_ancestor: 0o022,
        umask_self: 0o022,
    };
    sigmaos_mkdir::apply_umask(&o);
    assert!(sigmaos_mkdir::run(
        &[t.as_os_str().as_encoded_bytes().to_vec()],
        &o,
        b"mkdir"
    ));
    assert!(t.is_dir());
    let _ = fs::remove_dir_all(&base);
}
