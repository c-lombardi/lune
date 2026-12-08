//! The tree is the architecture, so this test reads the tree and the manifests
//! and fails when a module or a crate stops saying where it lives. It enforces
//! the rules `ARCHITECTURE.md` states, generally rather than by a list of known
//! names, so a folder added in the future is held to the same shape as the
//! ones here:
//!
//! - a contract folder is `<consumer>.<producer>.contracts`, its producer is
//!   the folder beside it, and its consumer chain names real folders;
//! - no contract is a `contract.rs`, and each one is either a module or a
//!   crate, never both;
//! - every dotted folder holding `mod.rs` is loaded by `main.rs` through
//!   `#[path]`, as the module its path spells, and re-exported by its layer as
//!   `contract`;
//! - a crate's dependencies point down: an implementation may name only the
//!   implementations at or below its own layer, and a `.contracts` crate may
//!   name only other contracts and the foundation crates;
//! - a module names another layer's `domain/` only where the module is a
//!   composition root or a Qt/OS adapter whose reason is recorded, so every
//!   other call goes through that layer's `contract`;
//! - every trait a contract declares is one row of `ARCHITECTURE.md`'s port
//!   map, and every row is one of those traits;
//! - a third-party crate's version lives in the root `[workspace.dependencies]`
//!   (or in the short platform-only list below), so a new dependency is a
//!   decision about the layer that adapts it, not a line in one manifest.
//!
//! `AGENTS.md` says what to do when one of these fails.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

fn app_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repo_root() -> PathBuf {
    app_dir()
        .parent()
        .and_then(Path::parent)
        .expect("crates/app is inside the workspace")
        .to_path_buf()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path)
        .unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

/// Every directory under `root`, sorted, skipping build output.
fn directories(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            if !path.is_dir() {
                continue;
            }
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            if name.starts_with('.') || name == "target" {
                continue;
            }
            pending.push(path.clone());
            found.push(path);
        }
    }
    found.sort();
    found
}

/// Every Rust file under `root`, sorted.
fn rust_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for directory in directories(root) {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

fn relative(path: &Path) -> String {
    path.strip_prefix(app_dir())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn repo_relative(path: &Path) -> String {
    path.strip_prefix(repo_root())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn folder_name(directory: &Path) -> String {
    directory
        .file_name()
        .unwrap()
        .to_string_lossy()
        .to_string()
}

/// Every `<consumer>...<producer>.contracts` folder under `crates/app`.
fn contract_folders() -> Vec<(String, PathBuf)> {
    directories(&app_dir())
        .into_iter()
        .filter(|path| folder_name(path).ends_with(".contracts"))
        .map(|path| (folder_name(&path), path))
        .collect()
}

/// The producer of a contract folder: the segment before `contracts`, which is
/// the folder beside it that owns the code. `qml.models.contracts` produces the
/// `models/` layer, so a prefix that is not itself a folder falls back to the
/// layer of that name at the app root.
fn producer_of(name: &str) -> String {
    let segments: Vec<&str> = name.split('.').collect();
    segments[segments.len() - 2].to_owned()
}

fn producer_dir(name: &str) -> Option<PathBuf> {
    let without_contracts = name.trim_end_matches(".contracts");
    let beside = app_dir().join(without_contracts);
    if beside.is_dir() {
        return Some(beside);
    }
    let layer = app_dir().join(producer_of(name));
    layer.is_dir().then_some(layer)
}

/// The Rust module a dotted folder is loaded as: `qml` is the consumer, not part
/// of the name, and the dots become underscores (`qml.models.contracts` is
/// `models_contracts`, `qml.transport` is `transport`).
fn module_name(folder: &str) -> String {
    folder
        .split('.')
        .filter(|segment| *segment != "qml")
        .collect::<Vec<_>>()
        .join("_")
}

#[derive(Debug)]
struct Slot {
    module: String,
    path: String,
}

/// Every `#[path = "…"]` + `mod …;` pair in `main.rs`.
fn main_slots() -> Vec<Slot> {
    let source = read(&app_dir().join("main.rs"));
    let mut slots = Vec::new();
    let mut pending: Option<String> = None;
    for line in source.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("#[path = \"") {
            pending = rest.split('"').next().map(str::to_owned);
            continue;
        }
        if let Some(rest) = line.strip_prefix("mod ") {
            let module = rest.trim_end_matches(';').trim().to_owned();
            if let Some(path) = pending.take() {
                slots.push(Slot { module, path });
            }
        }
    }
    slots
}

#[test]
fn a_contract_folder_is_named_for_its_consumer_and_producer() {
    let mut problems = Vec::new();
    let mut checked = 0;
    for (name, folder) in contract_folders() {
        checked += 1;
        let producer = producer_of(&name);
        let beside = app_dir().join(name.trim_end_matches(".contracts"));
        if !beside.is_dir() && !app_dir().join(&producer).exists() {
            problems.push(format!(
                "{name}/: `{producer}` is not a folder or file beside it; \
                 a contract is named for the layer that produces it"
            ));
        }
        let segments: Vec<&str> = name.split('.').collect();
        let consumers = &segments[..segments.len() - 2];
        if !consumers.is_empty() {
            // The consumers are one dotted name, not a nested path: `qml.api`
            // is the folder `crates/app/qml.api`, not `crates/app/qml/api`.
            let chain = consumers.join(".");
            if !app_dir().join(&chain).is_dir() {
                problems.push(format!(
                    "{name}/: `{chain}` is not a folder in this crate; the \
                     segments before the producer name its consumers"
                ));
            }
        }
        if folder.join("mod.rs").is_file() && folder.join("Cargo.toml").is_file() {
            problems.push(format!(
                "{name}/: a contract is a module or a crate, not both; \
                 drop one of `mod.rs` and `Cargo.toml`"
            ));
        }
    }
    assert!(checked >= 5, "found only {checked} contract folders");
    assert!(
        problems.is_empty(),
        "these contract folders do not name their consumer and producer:\n{}\n\n\
         A contract folder is `<consumers>.<producer>.contracts`: the segments \
         before the producer are the layers that call it, and the producer is \
         the folder it sits beside (`qml.models.contracts/` is what `qml` calls \
         of `models/`; `app.api.contracts` is at the app root because several \
         layers call `api`).",
        problems.join("\n")
    );
}

#[test]
fn no_contract_is_a_single_file() {
    let stale: Vec<String> = rust_files(&app_dir())
        .into_iter()
        .filter(|path| path.file_name().is_some_and(|name| name == "contract.rs"))
        .map(|path| relative(&path))
        .collect();
    assert!(
        stale.is_empty(),
        "a contract is a dotted folder beside its layer, never a `contract.rs`:\n{}\n\n\
         Move it to `<consumer>.<producer>.contracts/mod.rs`, load it in \
         `main.rs` through `#[path]`, and re-export it from the layer.",
        stale.join("\n")
    );
}

#[test]
fn every_dotted_module_is_loaded_by_main_as_the_module_its_path_spells() {
    let slots = main_slots();
    let mut problems = Vec::new();
    let mut checked = 0;
    for directory in directories(&app_dir()) {
        let name = folder_name(&directory);
        if !name.contains('.') || !directory.join("mod.rs").is_file() {
            continue;
        }
        checked += 1;
        let path = format!("{name}/mod.rs");
        let expected = module_name(&name);
        match slots.iter().find(|slot| slot.path == path) {
            None => problems.push(format!(
                "{name}/: `main.rs` does not load it; add \
                 `#[path = \"{path}\"]` and `mod {expected};`"
            )),
            Some(slot) if slot.module != expected => problems.push(format!(
                "{name}/: loaded as `mod {}`, but the path spells `mod {expected}` \
                 (`qml` is the consumer and the dots are underscores)",
                slot.module
            )),
            Some(_) => {}
        }
    }
    assert!(checked >= 5, "found only {checked} dotted modules");
    assert!(
        problems.is_empty(),
        "these dotted folders are not loaded the way their paths read:\n{}",
        problems.join("\n")
    );
}

#[test]
fn every_path_in_main_names_a_file() {
    let slots = main_slots();
    assert!(
        slots.len() >= 6,
        "`main.rs` should load the dotted modules through `#[path]`; found {}",
        slots.len()
    );
    let mut problems = Vec::new();
    for slot in slots {
        if !app_dir().join(&slot.path).is_file() {
            problems.push(format!(
                "#[path = \"{}\"] (mod {}): no such file",
                slot.path, slot.module
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "`main.rs` loads files that are not there:\n{}",
        problems.join("\n")
    );
}

#[test]
fn every_contract_is_re_exported_as_its_layers_contract() {
    let mut problems = Vec::new();
    let mut checked = 0;
    for (name, folder) in contract_folders() {
        if !folder.join("mod.rs").is_file() {
            continue;
        }
        let Some(producer) = producer_dir(&name) else {
            continue;
        };
        let layer = producer.join("mod.rs");
        if !layer.is_file() {
            problems.push(format!(
                "{name}/: its producer {} has no `mod.rs` to re-export it",
                relative(&producer)
            ));
            continue;
        }
        checked += 1;
        let expected = format!("{} as contract", module_name(&name));
        if !read(&layer).contains(&expected) {
            problems.push(format!(
                "{name}/: {} must re-export it as its `contract` \
                 (`pub(crate) use crate::{expected};`)",
                relative(&layer)
            ));
        }
    }
    assert!(checked >= 4, "checked only {checked} contracts");
    assert!(
        problems.is_empty(),
        "these contracts are not reachable as their layer's `contract`:\n{}",
        problems.join("\n")
    );
}

#[derive(Debug)]
struct Package {
    name: String,
    /// The folder the manifest sits in, relative to `crates/app`.
    path: String,
    /// `(crate, declared through the workspace)` for every dependency entry.
    dependencies: Vec<(String, bool)>,
}

/// The `[package] name` of a manifest, which every crate here declares literally.
fn package_name(manifest: &Path) -> Option<String> {
    let text = read(manifest);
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

/// Every dependency entry of a manifest, from `[dependencies]`,
/// `[dev-dependencies]`, `[build-dependencies]`, and the `[target.'…'.…]` forms.
fn dependencies(text: &str) -> Vec<(String, bool)> {
    let mut entries = Vec::new();
    let mut in_dependencies = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_dependencies = line.ends_with("dependencies]");
            continue;
        }
        if !in_dependencies || line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        // `crate.workspace = true` is the workspace form; `crate = { … }` is
        // the manifest's own version.
        let through_workspace = key.ends_with(".workspace") || value.contains("workspace");
        let name = key.trim_end_matches(".workspace").trim().to_owned();
        if !name.is_empty() {
            entries.push((name, through_workspace));
        }
    }
    entries
}

/// Every package under `crates/app`, including the binary at its root.
fn packages() -> Vec<Package> {
    let root = app_dir();
    let mut packages = Vec::new();
    for directory in directories(&root) {
        let manifest = directory.join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        packages.push(Package {
            name: package_name(&manifest).unwrap_or_default(),
            path: relative(&directory),
            dependencies: dependencies(&read(&manifest)),
        });
    }
    packages.sort_by(|left, right| left.path.cmp(&right.path));
    packages
}

/// The layers, from what QML calls down to what reaches the machine.
const LAYERS: [&str; 4] = ["api", "domain", "session", "data"];

/// The layer a crate's path belongs to, from its deepest layer segment:
/// `qml.api.domain.data/player` is `data` (3), `qml.api/player` is `api` (0).
fn layer_rank(path: &str) -> Option<usize> {
    path.split(['/', '.'])
        .rev()
        .find_map(|segment| LAYERS.iter().position(|layer| *layer == segment))
}

/// The crates a contract may name besides other contracts: core's vocabulary,
/// and an error type. Everything else is an adapter's job, not a contract's.
const CONTRACT_FOUNDATION: [&str; 3] = ["lune-core", "lune-pulse-cookie", "thiserror"];

#[test]
fn a_contract_names_only_contracts_and_foundations() {
    let packages = packages();
    let by_name: BTreeMap<&str, &Package> =
        packages.iter().map(|package| (package.name.as_str(), package)).collect();
    let mut problems = Vec::new();
    let mut checked = 0;
    for package in &packages {
        if !package.path.contains("contracts") {
            continue;
        }
        checked += 1;
        for (dependency, _) in &package.dependencies {
            if let Some(other) = by_name.get(dependency.as_str()) {
                if !other.path.contains("contracts") {
                    problems.push(format!(
                        "{}: names `{}` ({}), an implementation; a contract may name \
                         only contracts crates",
                        package.path, other.name, other.path
                    ));
                }
                continue;
            }
            if !CONTRACT_FOUNDATION.contains(&dependency.as_str()) {
                problems.push(format!(
                    "{}: names `{dependency}`; a contract carries no third-party or \
                     engine type. Put the adapter in a `domain/` layer and pass the \
                     contract's own types across (allowed: {})",
                    package.path,
                    CONTRACT_FOUNDATION.join(", ")
                ));
            }
        }
    }
    assert!(checked >= 20, "checked only {checked} contracts crates");
    assert!(
        problems.is_empty(),
        "these contracts reach past their boundary:\n{}",
        problems.join("\n")
    );
}

#[test]
fn an_implementation_depends_only_on_implementations_at_or_below_its_layer() {
    let packages = packages();
    let by_name: BTreeMap<&str, &Package> =
        packages.iter().map(|package| (package.name.as_str(), package)).collect();
    let mut problems = Vec::new();
    for package in &packages {
        let Some(own) = layer_rank(&package.path) else {
            continue;
        };
        if package.path.contains("contracts") {
            continue;
        }
        for (dependency, _) in &package.dependencies {
            let Some(other) = by_name.get(dependency.as_str()) else {
                continue;
            };
            if other.path.contains("contracts") {
                continue;
            }
            let Some(below) = layer_rank(&other.path) else {
                continue;
            };
            if below < own {
                problems.push(format!(
                    "{} ({} layer) names `{}` ({}), a layer above it; what a layer \
                     needs from above is a port it declares, which the layer above \
                     implements",
                    package.path, LAYERS[own], other.name, other.path
                ));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "these crates depend upward:\n{}",
        problems.join("\n")
    );
}

/// The layer a file of the `lune-app` binary belongs to: the folder it sits in,
/// or the layer a `.contracts` folder is named for. `None` for a file at the
/// app root, which belongs to no layer.
fn owner_of(path: &str) -> Option<String> {
    let (top, _) = path.split_once('/')?;
    let name = top.strip_suffix(".contracts").unwrap_or(top);
    name.rsplit('.').next().map(str::to_owned)
}

/// Every `crate::<layer>::domain` a source names, as the layer it reaches.
/// Comments are dropped, so a doc comment may still describe a path.
fn domains_named(source: &str) -> Vec<String> {
    let mut named = Vec::new();
    for line in source.lines() {
        let mut code = line.split("//").next().unwrap_or_default();
        while let Some(at) = code.find("crate::") {
            code = &code[at + "crate::".len()..];
            let chain: String = code
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == ':')
                .collect();
            let segments: Vec<&str> = chain.split("::").filter(|s| !s.is_empty()).collect();
            if segments.len() >= 2 && segments[1] == "domain" {
                named.push(segments[0].to_owned());
            }
        }
    }
    named
}

/// The sources of the `lune-app` binary: under `crates/app`, not inside a crate
/// of its own (there `crate::` names that crate), and not its tests, which may
/// name the real implementation.
fn app_sources() -> Vec<PathBuf> {
    rust_files(&app_dir())
        .into_iter()
        .filter(|path| {
            let rel = relative(path);
            if rel.starts_with("tests/") || rel.contains("/tests/") {
                return false;
            }
            let mut directory = path.parent();
            while let Some(dir) = directory {
                if dir == app_dir() {
                    return true;
                }
                if dir.join("Cargo.toml").is_file() {
                    return false;
                }
                directory = dir.parent();
            }
            false
        })
        .collect()
}

/// Files that name another layer's `domain/` on purpose, each with its reason.
/// One of these is a composition root, where an implementation is installed
/// into a port; the rest are Qt or OS adapters the layer above drives directly,
/// because the contract that would carry them cannot name Qt. One file per
/// entry, never a folder or a pattern, so a new reach is a decision.
const IMPLEMENTATION_REACH: [(&str, &str); 9] = [
    (
        "api/domain/library.rs",
        "composition root: it opens the library thread and starts the cover cache",
    ),
    (
        "api/domain/preferences.rs",
        "composition root: it applies the stored scheme through the platform adapter",
    ),
    (
        "api/domain/player/mod.rs",
        "composition root: the engine, the covers, and media keys meet here",
    ),
    (
        "api/domain/startup.rs",
        "composition root: the lock, the second instance, the session, and Qt",
    ),
    (
        "session/domain.rs",
        "the session's Qt side: it installs the library writer as the save sink",
    ),
    (
        "models/domain/albums.rs",
        "draws cover thumbnails: the cache queues a Qt-thread row update, which a Qt-free contract cannot carry",
    ),
    (
        "models/domain/album_grid.rs",
        "draws cover thumbnails: the cache queues a Qt-thread row update, which a Qt-free contract cannot carry",
    ),
    (
        "models/domain/queue.rs",
        "draws cover thumbnails: the cache queues a Qt-thread row update, which a Qt-free contract cannot carry",
    ),
    (
        "models/domain/track_properties.rs",
        "copies to the clipboard and reveals a file: the Qt and OS adapters, not a port",
    ),
];

#[test]
fn a_module_names_another_layers_domain_only_when_its_reason_is_recorded() {
    let allowed: BTreeMap<&str, &str> = IMPLEMENTATION_REACH.into_iter().collect();
    let mut problems = Vec::new();
    let mut reached: Vec<String> = Vec::new();
    for path in app_sources() {
        let rel = relative(&path);
        let owner = owner_of(&rel);
        for target in domains_named(&read(&path)) {
            if owner.as_deref() == Some(target.as_str()) {
                continue;
            }
            if !reached.contains(&rel) {
                reached.push(rel.clone());
            }
            if !allowed.contains_key(rel.as_str()) {
                problems.push(format!(
                    "{rel}: names `crate::{target}::domain`, another layer's \
                     implementation"
                ));
            }
        }
    }
    assert!(
        problems.is_empty(),
        "these modules reach past a contract into another layer's `domain/`:\n{}\n\n\
         Call `crate::<layer>::contract` instead: what a module needs from the \
         layer below crosses that layer's contract. A composition root that \
         installs an implementation, or a Qt or OS adapter the contract cannot \
         carry, is recorded in `IMPLEMENTATION_REACH` in this file with its \
         reason, one file per entry.",
        problems.join("\n")
    );
    let stale: Vec<&str> = allowed
        .keys()
        .copied()
        .filter(|path| !reached.iter().any(|reached| reached == path))
        .collect();
    assert!(
        stale.is_empty(),
        "`IMPLEMENTATION_REACH` records reaches that no longer happen; \
         drop the entry so the list keeps stating why each remaining one is \
         allowed:\n{}",
        stale.join("\n")
    );
}

/// The traits a source declares, by name: `pub trait X` and
/// `pub(crate) trait X`.
fn traits_in(source: &str) -> Vec<String> {
    let mut names = Vec::new();
    for line in source.lines() {
        let line = line.trim_start();
        let rest = line
            .strip_prefix("pub trait ")
            .or_else(|| line.strip_prefix("pub(crate) trait "));
        let Some(rest) = rest else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() {
            names.push(name);
        }
    }
    names
}

/// Every trait a contract declares, as `(name, file)`: from a `.contracts`
/// crate or folder, or from a crate's own `contracts/` folder (`src/contracts/`,
/// or a module's `contracts/`).
fn declared_ports() -> Vec<(String, String)> {
    let mut ports = Vec::new();
    for path in rust_files(&repo_root()) {
        let file = repo_relative(&path);
        let segments: Vec<&str> = file.split('/').collect();
        let inside_contracts = segments[..segments.len().saturating_sub(1)]
            .iter()
            .any(|segment| *segment == "contracts" || segment.ends_with(".contracts"));
        if !inside_contracts {
            continue;
        }
        for name in traits_in(&read(&path)) {
            ports.push((name, file.clone()));
        }
    }
    ports
}

/// The names in `ARCHITECTURE.md`'s port map: the first cell of every table row
/// under `## The ports`, which is the trait the row is about.
fn port_map() -> Vec<String> {
    let text = read(&repo_root().join("ARCHITECTURE.md"));
    let mut in_section = false;
    let mut names = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if let Some(heading) = line.strip_prefix("## ") {
            in_section = heading.trim() == "The ports";
            continue;
        }
        if !in_section {
            continue;
        }
        let Some(cell) = line.strip_prefix("| `") else {
            continue;
        };
        let name: String = cell.chars().take_while(|c| *c != '`').collect();
        if !name.is_empty() {
            names.push(name);
        }
    }
    names
}

#[test]
fn the_port_map_names_every_contract_trait_and_nothing_else() {
    let mut declared: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, file) in declared_ports() {
        declared.entry(name).or_default().push(file);
    }
    let mapped = port_map();
    let rows: BTreeSet<&String> = mapped.iter().collect();

    let mut problems = Vec::new();
    for (name, files) in &declared {
        if !rows.contains(name) {
            problems.push(format!(
                "{name} ({}) is declared but has no row in the port map",
                files.join(", ")
            ));
        }
    }
    for name in &rows {
        if !declared.contains_key(*name) {
            problems.push(format!(
                "the port map's row `{name}` names no trait in a contracts folder"
            ));
        }
    }
    let mut counted: BTreeMap<&String, usize> = BTreeMap::new();
    for name in &mapped {
        *counted.entry(name).or_default() += 1;
    }
    for (name, count) in &counted {
        if *count > 1 {
            problems.push(format!("the port map has {count} rows for `{name}`"));
        }
    }
    assert!(
        counted.len() >= 40,
        "the port map lists only {} traits; the map and this reader have drifted apart",
        counted.len()
    );
    assert!(
        problems.is_empty(),
        "the port map in `ARCHITECTURE.md` no longer matches the tree:\n{}\n\n\
         Every trait declared in a `.contracts` crate or folder, or in a crate's \
         `contracts/` folder, is one row of `## The ports` naming its contract, \
         its implementor, and the composition root that injects it, and no row \
         names anything else. Fix the map, or the contract, not this test.",
        problems.join("\n")
    );
}

/// Third-party crates whose version cannot live in the workspace table because
/// the dependency itself is platform-specific. Add one here only with a reason:
/// everywhere else a version belongs in the root `[workspace.dependencies]`, so
/// a new dependency is one decision about one layer.
const UNSHARED_THIRD_PARTY: [&str; 4] = ["windows", "embed-resource", "souvlaki", "dbus"];

#[test]
fn a_third_party_version_lives_in_the_workspace() {
    let packages = packages();
    let mut problems = Vec::new();
    for package in &packages {
        for (dependency, through_workspace) in &package.dependencies {
            if *through_workspace || UNSHARED_THIRD_PARTY.contains(&dependency.as_str()) {
                continue;
            }
            problems.push(format!(
                "{}: `{dependency}` declares its own version",
                package.path
            ));
        }
    }
    assert!(
        problems.is_empty(),
        "these crates pin a version outside the workspace table:\n{}\n\n\
         Add it to the root `[workspace.dependencies]` and name it with \
         `name.workspace = true` in the one crate that adapts it, so its version \
         is chosen once. A platform-only crate that cannot be shared goes in \
         `UNSHARED_THIRD_PARTY` in this file, with a reason.",
        problems.join("\n")
    );
}

#[test]
fn the_workspace_declares_every_app_package_besides_its_binary() {
    let workspace = read(&repo_root().join("Cargo.toml"));
    let declared: Vec<&str> = workspace
        .lines()
        .skip_while(|line| line.trim() != "[workspace.dependencies]")
        .skip(1)
        .take_while(|line| !line.trim().starts_with('['))
        .filter_map(|line| line.split_once('=').map(|(key, _)| key.trim()))
        .filter(|key| !key.is_empty() && !key.starts_with('#'))
        .collect();
    let mut problems = Vec::new();
    for package in packages() {
        if package.path == "." || package.name == "lune-app" {
            continue;
        }
        if !declared.contains(&package.name.as_str()) {
            problems.push(format!("{}: `{}` is not in the workspace table", package.path, package.name));
        }
    }
    assert!(
        problems.is_empty(),
        "these crates are not declared at the workspace, so no other crate can \
         name them by `name.workspace = true`:\n{}",
        problems.join("\n")
    );
}
