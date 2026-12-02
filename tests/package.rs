//! What `cargo package` puts in the crate that crates.io gets: every
//! template, and nothing outside the `include` allowlist, such as the
//! nixpkgs sources direnv keeps in `.direnv/`.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

/// Praline's own folder.
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// The paths `cargo package` would ship, relative to [`root`].
fn packaged() -> Vec<String> {
    let cargo = env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let out = Command::new(cargo)
        .args(["package", "--list", "--allow-dirty"])
        .current_dir(root())
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// Every file under `dir`, relative to [`root`], with `/` separators.
fn files(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path: PathBuf = entry.unwrap().path();
        if path.is_dir() {
            out.extend(files(&path));
        } else {
            let relative = path.strip_prefix(root()).unwrap();
            out.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    out
}

#[test]
fn every_template_is_packaged() {
    let packaged = packaged();
    let missing: Vec<String> = files(&root().join("templates"))
        .into_iter()
        .filter(|path| !packaged.contains(path))
        .collect();
    assert!(missing.is_empty(), "left out of the crate: {missing:?}");
}

#[test]
fn nothing_outside_the_allowlist_is_packaged() {
    let stray: Vec<String> = packaged()
        .into_iter()
        .filter(|path| {
            let top_level = !path.contains('/');
            !(top_level || path.starts_with("src/") || path.starts_with("templates/"))
        })
        .collect();
    assert!(stray.is_empty(), "packaged by mistake: {stray:?}");
}
