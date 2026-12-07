use std::path::PathBuf;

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

/// Every `.qml` file under `../qml/`, role folders included: reading only the
/// top level would check nothing but `main.qml` and `Theme.qml`.
fn qml_sources() -> Vec<(PathBuf, String)> {
    let qml = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../qml");
    let mut directories = vec![qml];
    let mut sources = Vec::new();
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                directories.push(path);
            } else if path.extension().is_some_and(|ext| ext == "qml") {
                let source = std::fs::read_to_string(&path).unwrap();
                sources.push((path, source));
            }
        }
    }
    sources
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
