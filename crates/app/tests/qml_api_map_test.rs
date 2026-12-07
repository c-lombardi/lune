//! The one relation nothing else in the tree states: which QML object a view
//! uses, which bridge declares that object, and which slice crate implements
//! it. `crates/app/qml/README.md` documents it; this test is what keeps the
//! document true.
//!
//! It reads the three sources and compares them:
//! - `crates/app/qml.transport/*.rs`, the CXX-Qt bridges: the only surface QML can name. An
//!   object's name is `#[qml_element = "Name"]` when given, else its `type`.
//! - `qml/**/*.qml`, the views: which objects each one actually mentions.
//! - `crates/app/qml/README.md`, the map: a view's row must list exactly the
//!   objects that view uses, and the object table must name a bridge that
//!   exists.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn app_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

struct Bridge {
    /// The name QML uses.
    object: String,
    /// The bridge file, relative to the crate, e.g. `qml.transport/player.rs`.
    file: String,
}

/// Every bridge that exposes a QML object.
fn bridges() -> Vec<Bridge> {
    let dir = app_dir().join("qml.transport");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    paths.sort();

    let mut bridges = Vec::new();
    for path in paths {
        let source = std::fs::read_to_string(&path).unwrap();
        let mut element: Option<Option<String>> = None;
        for line in source.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("#[qml_element") {
                let explicit = rest
                    .split_once("= \"")
                    .map(|(_, rest)| rest.split('"').next().unwrap_or_default().to_owned());
                element = Some(explicit);
            } else if let Some(rest) = line.strip_prefix("type ")
                && let Some((ident, _)) = rest.split_once(" = super::")
                && let Some(explicit) = element
            {
                bridges.push(Bridge {
                    object: explicit.unwrap_or_else(|| ident.to_owned()),
                    file: format!(
                        "qml.transport/{}",
                        path.file_name().unwrap().to_string_lossy()
                    ),
                });
                element = None;
            }
        }
    }
    bridges
}

/// The objects each view mentions, by QML path relative to `crates/app`.
fn used_objects(objects: &BTreeSet<String>) -> BTreeMap<String, BTreeSet<String>> {
    let root = app_dir().join("qml");
    let mut directories = vec![root.clone()];
    let mut views = BTreeMap::new();
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
                continue;
            }
            if !path.extension().is_some_and(|ext| ext == "qml") {
                continue;
            }
            let source = std::fs::read_to_string(&path).unwrap();
            let used = objects_in(&source, objects);
            let name = path
                .strip_prefix(&root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            views.insert(format!("qml/{name}"), used);
        }
    }
    views
}

/// The view rows of `README.md`: QML path to the objects it lists.
fn documented_views() -> BTreeMap<String, BTreeSet<String>> {
    let readme = std::fs::read_to_string(app_dir().join("qml/README.md")).unwrap();
    let mut rows = BTreeMap::new();
    let mut in_section = false;
    for line in readme.lines() {
        if line.starts_with("## ") {
            in_section = line.starts_with("## What each file uses");
            continue;
        }
        if !in_section {
            continue;
        }
        let Some(rest) = line.trim().strip_prefix("| `") else {
            continue;
        };
        let Some((path, rest)) = rest.split_once('`') else {
            continue;
        };
        if !path.ends_with(".qml") {
            continue;
        }
        let list = rest
            .trim()
            .trim_start_matches('|')
            .trim()
            .trim_end_matches('|')
            .trim();
        let objects = if list == "—" {
            BTreeSet::new()
        } else {
            list.split(',')
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .map(str::to_owned)
                .collect()
        };
        rows.insert(format!("qml/{path}"), objects);
    }
    rows
}

/// The objects a view mentions in code, not in comments or string literals.
fn objects_in(source: &str, objects: &BTreeSet<String>) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    for line in source.lines() {
        let code = code_of(line);
        for object in objects {
            let mut from = 0;
            while let Some(at) = code[from..].find(object.as_str()) {
                let start = from + at;
                let end = start + object.len();
                let before = code[..start].chars().next_back();
                let after = code[end..].chars().next();
                let standalone = !before.is_some_and(|c| c.is_alphanumeric() || c == '_')
                    && !after.is_some_and(|c| c.is_alphanumeric() || c == '_');
                if standalone {
                    used.insert(object.clone());
                    break;
                }
                from = end;
            }
        }
    }
    used
}

/// `line` without its `//` comment or its string literals: a label such as
/// `qsTr("Add to Queue")` names no object.
fn code_of(line: &str) -> String {
    let mut code = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '/' if chars.peek() == Some(&'/') => break,
            '"' | '\'' => {
                let quote = c;
                let mut escaped = false;
                for c in chars.by_ref() {
                    if escaped {
                        escaped = false;
                    } else if c == '\\' {
                        escaped = true;
                    } else if c == quote {
                        break;
                    }
                }
                code.push(' ');
            }
            _ => code.push(c),
        }
    }
    code
}

fn table(views: &BTreeMap<String, BTreeSet<String>>) -> String {
    let mut out = String::new();
    for (path, objects) in views {
        let list = if objects.is_empty() {
            "—".to_owned()
        } else {
            objects.iter().cloned().collect::<Vec<_>>().join(", ")
        };
        let path = path.strip_prefix("qml/").unwrap();
        out.push_str(&format!("| `{path}` | {list} |\n"));
    }
    out
}

#[test]
fn every_view_row_lists_the_objects_that_view_uses() {
    let bridges = bridges();
    let objects: BTreeSet<String> = bridges.iter().map(|b| b.object.clone()).collect();
    let computed = used_objects(&objects);
    let documented = documented_views();

    if computed != documented {
        let missing: Vec<_> = computed
            .keys()
            .filter(|p| !documented.contains_key(*p))
            .collect();
        let extra: Vec<_> = documented
            .keys()
            .filter(|p| !computed.contains_key(*p))
            .collect();
        let differing: Vec<_> = computed
            .iter()
            .filter(|(path, used)| {
                documented
                    .get(*path)
                    .is_some_and(|listed| *listed != **used)
            })
            .collect();
        panic!(
            "crates/app/qml/README.md does not match the QML and its bridges.\n\
             Missing rows: {missing:#?}\nUnexplained rows: {extra:#?}\n\
             Rows that differ: {differing:#?}\n\nThe rows it should hold:\n{}",
            table(&computed)
        );
    }
}

#[test]
fn the_object_table_names_only_real_bridges() {
    let readme = std::fs::read_to_string(app_dir().join("qml/README.md")).unwrap();
    let bridges = bridges();
    let by_object: BTreeMap<&str, &Bridge> =
        bridges.iter().map(|b| (b.object.as_str(), b)).collect();
    let mut in_section = false;
    let mut seen = 0;
    for line in readme.lines() {
        if line.starts_with("## ") {
            in_section = line.starts_with("## The object table");
            continue;
        }
        if !in_section {
            continue;
        }
        let Some(rest) = line.trim().strip_prefix("| `") else {
            continue;
        };
        let Some((object, rest)) = rest.split_once('`') else {
            continue;
        };
        let bridge_file = rest
            .trim()
            .trim_start_matches('|')
            .trim()
            .split('`')
            .nth(1)
            .unwrap_or_default();
        let bridge = by_object
            .get(object)
            .unwrap_or_else(|| panic!("`{object}` is not a bridge in qml.transport/"));
        assert_eq!(
            Path::new(&bridge.file),
            Path::new(bridge_file),
            "`{object}` is declared in {}",
            bridge.file
        );
        seen += 1;
    }
    assert_eq!(
        seen,
        bridges.len(),
        "the object table should list all {} bridges, listed {seen}",
        bridges.len()
    );
}

#[test]
fn every_documented_slice_exists() {
    let readme = std::fs::read_to_string(app_dir().join("qml/README.md")).unwrap();
    let mut in_section = false;
    for line in readme.lines() {
        if line.starts_with("## ") {
            in_section = line.starts_with("## The object table");
            continue;
        }
        if !in_section || !line.trim().starts_with("| `") {
            continue;
        }
        // A slice column looks like `qml.api/player`; `—` means none.
        let Some(cell) = line.trim().split('|').nth(3) else {
            continue;
        };
        let cell = cell.trim().trim_matches('`');
        if cell.is_empty() || cell == "—" {
            continue;
        }
        let path = app_dir().join(cell);
        assert!(
            path.is_dir(),
            "the object table names `{cell}`, which is not a directory"
        );
    }
}
