use std::collections::BTreeSet;

use domain_columns_contracts::{ColumnSpec, ColumnsDomain};
use lune_core::SortColumn;

const PLAIN: ColumnSpec = ColumnSpec {
    column: SortColumn::Title,
    title: "",
    menu_title: None,
    align_right: false,
    marks_playing: false,
    primary: false,
    width: 0.0,
    max_share: None,
    hideable: false,
};

/// The space between columns, in pixels.
const SPACING: f64 = 10.0;

/// The columns Lune shows, in display order.
const COLUMNS: [ColumnSpec; 6] = [
    ColumnSpec {
        column: SortColumn::TrackNumber,
        title: "#",
        menu_title: Some("Track Number"),
        align_right: true,
        marks_playing: true,
        width: 32.0,
        ..PLAIN
    },
    ColumnSpec {
        column: SortColumn::Title,
        title: "Title",
        primary: true,
        width: 120.0,
        ..PLAIN
    },
    ColumnSpec {
        column: SortColumn::Artist,
        title: "Artist",
        width: 220.0,
        max_share: Some(0.25),
        hideable: true,
        ..PLAIN
    },
    ColumnSpec {
        column: SortColumn::FileType,
        title: "File Type",
        width: 76.0,
        hideable: true,
        ..PLAIN
    },
    ColumnSpec {
        column: SortColumn::BitRate,
        title: "Bit Rate",
        align_right: true,
        width: 72.0,
        hideable: true,
        ..PLAIN
    },
    ColumnSpec {
        column: SortColumn::Duration,
        title: "Time",
        align_right: true,
        width: 56.0,
        ..PLAIN
    },
];

/// The main pane's columns, in display order.
#[derive(Debug, Clone, Copy, Default)]
pub struct StandardColumnsDomain;

impl ColumnsDomain for StandardColumnsDomain {
    fn columns(&self) -> &'static [ColumnSpec] {
        &COLUMNS
    }

    fn spacing(&self) -> f64 {
        SPACING
    }

    fn shown(&self, hidden: &BTreeSet<SortColumn>) -> Vec<&'static ColumnSpec> {
        COLUMNS
            .iter()
            .filter(|column| !hidden.contains(&column.column))
            .collect()
    }

    fn named(&self, names: &[String]) -> BTreeSet<SortColumn> {
        names
            .iter()
            .filter_map(|name| SortColumn::from_name(name))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;
    use proptest::sample::select;

    use super::*;

    #[test]
    fn every_column_is_listed_once() {
        let mut listed: Vec<SortColumn> = COLUMNS.iter().map(|column| column.column).collect();
        listed.sort_unstable();
        assert_eq!(listed, SortColumn::ALL);
    }

    #[test]
    fn a_column_without_a_menu_title_uses_its_heading() {
        for column in &COLUMNS {
            match column.menu_title {
                Some(menu_title) => assert_eq!(column.menu_title(), menu_title),
                None => assert_eq!(column.menu_title(), column.title),
            }
        }
    }

    #[test]
    fn the_hideable_columns_keep_their_order() {
        let hideable: Vec<SortColumn> = COLUMNS
            .iter()
            .filter(|column| column.hideable)
            .map(|column| column.column)
            .collect();
        let shown = StandardColumnsDomain.shown(&BTreeSet::new());
        let filtered: Vec<SortColumn> = shown
            .iter()
            .filter(|column| column.hideable)
            .map(|column| column.column)
            .collect();
        assert_eq!(filtered, hideable);
    }

    #[test]
    fn names_it_does_not_know_are_left_out() {
        let named =
            StandardColumnsDomain.named(&[SortColumn::Artist.name().to_owned(), "nope".to_owned()]);
        assert_eq!(named, BTreeSet::from([SortColumn::Artist]));
    }

    proptest! {
        #[test]
        fn the_shown_columns_are_the_others_in_order(
            hidden in prop::collection::vec(
                prop_oneof![select(&SortColumn::ALL[..]).prop_map(|c| c.name().to_owned()), Just("nope".to_owned())],
                0..8,
            ),
        ) {
            let expected: Vec<&str> = COLUMNS
                .iter()
                .map(|column| column.column.name())
                .filter(|name| !hidden.iter().any(|h| h == name))
                .collect();
            let named = StandardColumnsDomain.named(&hidden);
            let shown: Vec<&str> = StandardColumnsDomain
                .shown(&named)
                .iter()
                .map(|column| column.column.name())
                .collect();
            prop_assert_eq!(shown, expected);
        }
    }
}
