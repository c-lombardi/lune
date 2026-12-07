//! A crate under `crates/app` is named for the access path its folder spells:
//! dots become `-`, a `.contracts` folder's `contracts` moves to the end, and
//! an app-level crate keeps `app-` in front. The inventory in
//! `ARCHITECTURE.md` is read off those folders, so a package named by hand is
//! a row the tree no longer supports. This test derives every name from its
//! path and fails on the first crate the formula does not explain.

use std::path::{Path, PathBuf};

fn app_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The package name the folder path spells, e.g.
/// `qml.api.domain.data.contracts/platform` -> `domain-data-platform-contracts`
/// and `core.contracts` -> `app-core-contracts`.
fn derived_name(relative: &str) -> String {
    let mut segments: Vec<&str> = relative
        .split(['/', '.'])
        .filter(|segment| !segment.is_empty())
        .collect();
    // A path under `qml.*` starts at the view's consumer, so `qml` is not part
    // of the package name; everything else is called by the rest of the app
    // and keeps `app-`.
    let app_level = segments.first() != Some(&"qml");
    if !app_level {
        segments.remove(0);
        // `qml.api` is a layer of its own (`api-columns`), but once the path
        // goes below it, `api` is the consumer and only what follows names the
        // package (`qml.api.domain/columns` is `domain-columns`).
        let layers = segments
            .iter()
            .filter(|segment| **segment != "contracts")
            .count();
        if segments.first() == Some(&"api") && layers > 2 {
            segments.remove(0);
        }
    }
    if let Some(at) = segments.iter().position(|segment| *segment == "contracts") {
        let contracts = segments.remove(at);
        segments.push(contracts);
    }
    let mut name: Vec<String> = segments
        .iter()
        .map(|segment| segment.replace('_', "-"))
        .collect();
    if app_level {
        name.insert(0, "app".to_owned());
    }
    name.join("-")
}

#[test]
fn a_package_name_is_the_path_with_dots_joined_and_contracts_last() {
    for (path, name) in [
        ("qml.api/columns", "api-columns"),
        ("qml.api.contracts/columns", "api-columns-contracts"),
        ("qml.api.domain/columns", "domain-columns"),
        ("qml.api.domain.contracts/track_selection", "domain-track-selection-contracts"),
        (
            "qml.api.domain.data.contracts/platform",
            "domain-data-platform-contracts",
        ),
        ("qml.api.domain.session/state", "domain-session-state"),
        ("core.contracts", "app-core-contracts"),
        ("helper.format", "app-helper-format"),
    ] {
        assert_eq!(derived_name(path), name, "{path}");
    }
}

/// The `[package] name` of a manifest. Every crate under `crates/app` declares
/// it literally; an inherited one would defeat the point of this test.
fn package_name(manifest: &Path) -> Option<String> {
    let text = std::fs::read_to_string(manifest).unwrap();
    let mut in_package = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_package = line == "[package]";
            continue;
        }
        if in_package && line.starts_with("name") {
            return line
                .split_once('=')
                .map(|(_, value)| value.trim().trim_matches('"').to_owned());
        }
    }
    None
}

/// Every crate manifest under `crates/app`, in path order. The root manifest,
/// `crates/app/Cargo.toml`, is the binary itself (`lune-app`): it sits at the
/// start of every path rather than on one, so it has no derived name.
fn manifests() -> Vec<PathBuf> {
    let root = app_dir();
    let mut directories = vec![root.clone()];
    let mut manifests = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy();
            if path.is_dir() {
                if !name.starts_with('.') && name != "target" {
                    directories.push(path);
                }
            } else if name == "Cargo.toml" && directory != root {
                manifests.push(path);
            }
        }
    }
    manifests.sort();
    manifests
}

#[test]
fn every_crate_is_named_for_its_path() {
    let root = app_dir();
    let mut checked = 0;
    let mut wrong = Vec::new();
    for manifest in manifests() {
        let directory = manifest.parent().unwrap();
        let relative = directory
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        let expected = derived_name(&relative);
        let actual = package_name(&manifest).unwrap_or_else(|| {
            format!("{relative}: no `[package] name` in {}", manifest.display())
        });
        checked += 1;
        if actual != expected {
            wrong.push(format!("{relative}: expected `{expected}`, found `{actual}`"));
        }
    }
    assert!(
        checked > 1,
        "found no crate manifests under {}",
        root.display()
    );
    assert!(
        wrong.is_empty(),
        "these crates are not named for their path:\n{}\n\n\
         Dots become `-`, `contracts` names the crate that layer exposes and \
         goes last, `_` becomes `-`, an app-level crate is prefixed `app-`, and \
         below `qml.api` the layer's own name is what the package starts with. \
         Rename the package, or move the folder to where its name says it lives.",
        wrong.join("\n")
    );
}
