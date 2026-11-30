use clap::CommandFactory;
use proptest::prelude::*;

use super::*;

fn args(words: &[&str]) -> Result<Args, clap::Error> {
    Args::try_parse_from(std::iter::once("lune").chain(words.iter().copied()))
}

#[test]
fn each_library_has_its_own_thumbnails() {
    let config = |words: &[&str]| config_from(args(words).unwrap(), Instant::now()).unwrap();
    let default = config(&[]);
    let scratch = config(&["--db", "/tmp/lune-scratch.sqlite3"]);
    assert_eq!(
        scratch.thumbnail_dir,
        PathBuf::from("/tmp/lune-scratch.sqlite3.thumbnails")
    );
    assert_ne!(default.thumbnail_dir, scratch.thumbnail_dir);
}

#[test]
fn the_command_definition_is_valid() {
    Args::command().debug_assert();
}

#[test]
fn a_missing_path_an_unknown_option_or_a_stray_value_is_an_error() {
    for words in [
        &["--db"][..],
        &["--config"],
        &["--fullscreen"],
        &["song.flac"],
        &["--bench=yes"],
    ] {
        assert!(args(words).is_err(), "{words:?}");
    }
}

proptest! {
    #[test]
    fn db_config_and_bench_are_read_in_any_order_and_either_form(
        db in prop::option::of("/[a-z ]{1,8}\\.db"),
        config in prop::option::of("/[a-z ]{1,8}\\.toml"),
        bench: bool,
        joined: [bool; 2],
        order in Just(vec![0, 1, 2]).prop_shuffle(),
    ) {
        let option = |name: &str, value: &Option<String>, joined: bool| match value {
            None => vec![],
            Some(value) if joined => vec![format!("--{name}={value}")],
            Some(value) => vec![format!("--{name}"), value.clone()],
        };
        let groups = [
            option("db", &db, joined[0]),
            option("config", &config, joined[1]),
            if bench { vec!["--bench".to_owned()] } else { vec![] },
        ];
        let words: Vec<&str> = order.iter().flat_map(|&i| &groups[i]).map(String::as_str).collect();
        prop_assert_eq!(
            args(&words).unwrap(),
            Args {
                db_path: db.map(PathBuf::from),
                config_path: config.map(PathBuf::from),
                bench,
            }
        );
    }
}

#[test]
fn a_held_library_says_so_and_one_that_cant_be_locked_runs_with_a_warning() {
    let dir = crate::test_util::TempDir::new();
    let db = dir.path().join("library.sqlite3");
    let (lock, normal) = startup(lune_core::lock_library(&db));
    assert!(lock.is_some());
    assert_eq!(normal, Startup::Normal);
    assert_eq!(startup(lune_core::lock_library(&db)).1, Startup::InUse);

    // A file where the library's folder should be: no lock file can be made.
    let blocked = dir.write("not-a-folder", b"").join("library.sqlite3");
    let (lock, unlocked) = startup(lune_core::lock_library(&blocked));
    assert!(lock.is_none());
    assert!(
        matches!(&unlocked, Startup::Unlocked(warning) if warning.contains("two at once")),
        "{unlocked:?}"
    );
}

/// The attached tool tip shows text that looks like markup as rich text, so
/// one showing data could show a tag's HTML, or load an image from a URL in
/// it. `PlainToolTip` shows text as written. An attached one may only pick
/// between translated literals.
fn picks_only_literals(value: &str) -> bool {
    let mut shape = String::new();
    let mut rest = value.trim();
    while let Some(start) = rest.find("qsTr(\"") {
        let Some(len) = rest[start + 6..].find("\")") else {
            return false;
        };
        shape.push_str(&rest[..start]);
        shape.push('S');
        rest = &rest[start + 6 + len + 2..];
    }
    shape.push_str(rest);
    let is_name = |s: &str| {
        let s = s.strip_prefix('!').unwrap_or(s);
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
    };
    if shape == "S" {
        return true;
    }
    if let Some(condition) = shape.strip_suffix(" ? S : S") {
        return is_name(condition);
    }
    if let Some(index) = shape
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .and_then(|s| s.split_once("]["))
        .and_then(|(items, index)| items.split(", ").all(|i| i == "S").then_some(index))
    {
        return is_name(index);
    }
    false
}

#[test]
fn an_attached_tool_tip_may_only_pick_between_literals() {
    for (value, ok) in [
        (r#"qsTr("Next")"#, true),
        (r#"Player.playing ? qsTr("Pause") : qsTr("Play")"#, true),
        (r#"!checked ? qsTr("On") : qsTr("Off")"#, true),
        (
            r#"[qsTr("Off"), qsTr("All"), qsTr("One")][Player.repeat]"#,
            true,
        ),
        (r#"qsTr("Go to the album “%1”").arg(Player.album)"#, false),
        ("Player.album", false),
        (r#"qsTr("Album: ") + Player.album"#, false),
        (r#"Player.playing ? Player.title : qsTr("Play")"#, false),
        (r#"[qsTr("Off"), Player.album][Player.repeat]"#, false),
        (r#"qsTr("unclosed"#, false),
        ("", false),
    ] {
        assert_eq!(picks_only_literals(value), ok, "{value}");
    }
}

/// The first line using the style's tool tip other than attached, with a
/// text that picks between literals on one line. A `ToolTip { }` element,
/// `ToolTip.show()`, a text set from script, or one continued on the next
/// line could show data.
fn unsafe_tool_tip_line(source: &str) -> Option<&str> {
    let lines: Vec<&str> = source.lines().collect();
    for (i, &line) in lines.iter().enumerate() {
        let mut rest = line;
        while let Some(at) = rest.find("ToolTip") {
            let part_of_a_name = rest[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
            rest = &rest[at + "ToolTip".len()..];
            if part_of_a_name
                || [".visible:", ".delay:", ".timeout:"]
                    .iter()
                    .any(|allowed| rest.starts_with(allowed))
            {
                continue;
            }
            let continued = lines.get(i + 1).is_some_and(|next| {
                next.trim_start()
                    .starts_with(|c| "+-*/%?:&|.,([<>=!".contains(c))
            });
            match rest.strip_prefix(".text:") {
                Some(value) if picks_only_literals(value) && !continued => break,
                _ => return Some(line),
            }
        }
    }
    None
}

#[test]
fn only_an_attached_tool_tip_picking_between_literals_is_allowed() {
    for (source, unsafe_line) in [
        (
            "ToolTip.visible: hovered\nToolTip.text: qsTr(\"Next\")\n}",
            None,
        ),
        ("ToolTip.delay: 500\nToolTip.timeout: 2000", None),
        ("PlainToolTip {\n    text: Player.album\n}", None),
        (
            "ToolTip.text: Player.album",
            Some("ToolTip.text: Player.album"),
        ),
        (
            "ToolTip { text: Player.album }",
            Some("ToolTip { text: Player.album }"),
        ),
        (
            "    ToolTip {\n        text: Player.album",
            Some("    ToolTip {"),
        ),
        (
            "ToolTip.text = Player.title",
            Some("ToolTip.text = Player.title"),
        ),
        (
            "ToolTip.show(Player.title)",
            Some("ToolTip.show(Player.title)"),
        ),
        (
            "ToolTip.toolTip.text: Player.album",
            Some("ToolTip.toolTip.text: Player.album"),
        ),
        (
            "ToolTip.text: qsTr(\"Album: \")\n    + Player.album",
            Some("ToolTip.text: qsTr(\"Album: \")"),
        ),
    ] {
        assert_eq!(unsafe_tool_tip_line(source), unsafe_line, "{source}");
    }
}

fn qml_sources() -> Vec<(PathBuf, String)> {
    let qml = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("qml");
    std::fs::read_dir(qml)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "qml"))
        .map(|path| {
            let source = std::fs::read_to_string(&path).unwrap();
            (path, source)
        })
        .collect()
}

#[test]
fn no_tool_tip_but_the_plain_one_shows_data() {
    for (path, source) in qml_sources() {
        if path.ends_with("PlainToolTip.qml") {
            continue;
        }
        assert_eq!(unsafe_tool_tip_line(&source), None, "{}", path.display());
    }
}

#[test]
fn no_radio_button_but_the_plain_one_draws_its_own_dot() {
    for (path, source) in qml_sources() {
        if path.ends_with("PlainRadioButton.qml") {
            continue;
        }
        assert_eq!(
            element_line(&source, "RadioButton"),
            None,
            "{}",
            path.display()
        );
    }
}

#[test]
fn every_dialog_has_a_close_button() {
    for (path, source) in qml_sources() {
        if path.ends_with("AppDialog.qml") {
            continue;
        }
        assert_eq!(element_line(&source, "Dialog"), None, "{}", path.display());
    }
}

/// The first line, outside comments, that makes an element of type `name`:
/// plain or qualified (`T.RadioButton`), but not one whose name merely ends
/// in it (`PlainRadioButton`).
fn element_line<'a>(source: &'a str, name: &str) -> Option<&'a str> {
    source.lines().find(|line| {
        let code = line.split("//").next().unwrap_or_default();
        code.match_indices(name).any(|(at, _)| {
            let part_of_a_name = code[..at]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_ascii_alphanumeric() || c == '_');
            !part_of_a_name && code[at + name.len()..].trim_start().starts_with('{')
        })
    })
}

#[test]
fn an_element_is_found_by_its_type_alone() {
    for (source, found) in [
        ("RadioButton {", true),
        ("    RadioButton{", true),
        ("T.RadioButton {", true),
        ("Row { RadioButton { text: \"Quick\" } }", true),
        ("PlainRadioButton {", false),
        ("RadioButton.qml", false),
        ("// RadioButton {", false),
        ("Row {} // RadioButton {", false),
        ("checked: radioButton {", false),
    ] {
        assert_eq!(
            element_line(source, "RadioButton").is_some(),
            found,
            "{source}"
        );
    }
}

#[test]
fn no_button_tints_an_svg_icon() {
    for (path, source) in qml_sources() {
        let tinted = source
            .lines()
            .find(|line| {
                let code = line.split("//").next().unwrap_or_default();
                code.contains("icon.source")
            })
            .or_else(|| element_line(&source, "icon"));
        assert_eq!(tinted, None, "{}", path.display());
    }
}
