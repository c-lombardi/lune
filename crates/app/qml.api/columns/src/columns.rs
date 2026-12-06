use api_columns_contracts::{ColumnView, ColumnsApi};
use domain_columns_contracts::{ColumnSpec, ColumnsDomain};

/// The columns QML reads, as the domain defines them.
pub struct Columns {
    domain: Box<dyn ColumnsDomain>,
}

impl Columns {
    pub fn new(domain: Box<dyn ColumnsDomain>) -> Self {
        Self { domain }
    }

    fn views(columns: impl IntoIterator<Item = &'static ColumnSpec>) -> Vec<ColumnView> {
        columns.into_iter().map(view).collect()
    }
}

fn view(column: &ColumnSpec) -> ColumnView {
    ColumnView {
        id: column.column.name().to_owned(),
        title: column.title.to_owned(),
        menu_title: column.menu_title().to_owned(),
        align_right: column.align_right,
        marks_playing: column.marks_playing,
        primary: column.primary,
        hideable: column.hideable,
    }
}

impl ColumnsApi for Columns {
    fn all(&self) -> Vec<ColumnView> {
        Self::views(self.domain.columns())
    }

    fn hideable(&self) -> Vec<ColumnView> {
        Self::views(
            self.domain
                .columns()
                .iter()
                .filter(|column| column.hideable),
        )
    }

    fn spacing(&self) -> f64 {
        self.domain.spacing()
    }

    fn shown(&self, hidden: &[String]) -> Vec<ColumnView> {
        let hidden = self.domain.named(hidden);
        Self::views(self.domain.shown(&hidden))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use lune_core::SortColumn;

    use super::*;

    const TWO: [ColumnSpec; 2] = [
        ColumnSpec {
            column: SortColumn::Title,
            title: "Title",
            menu_title: None,
            align_right: false,
            marks_playing: false,
            primary: true,
            width: 120.0,
            max_share: None,
            hideable: false,
        },
        ColumnSpec {
            column: SortColumn::Artist,
            title: "Artist",
            menu_title: Some("Artist Name"),
            align_right: true,
            marks_playing: false,
            primary: false,
            width: 220.0,
            max_share: Some(0.25),
            hideable: true,
        },
    ];

    struct TwoColumns;

    impl ColumnsDomain for TwoColumns {
        fn columns(&self) -> &'static [ColumnSpec] {
            &TWO
        }

        fn spacing(&self) -> f64 {
            10.0
        }

        fn shown(&self, hidden: &BTreeSet<SortColumn>) -> Vec<&'static ColumnSpec> {
            TWO.iter()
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

    fn columns() -> Columns {
        Columns::new(Box::new(TwoColumns))
    }

    fn ids(views: &[ColumnView]) -> Vec<&str> {
        views.iter().map(|view| view.id.as_str()).collect()
    }

    #[test]
    fn all_lists_every_column_in_order() {
        assert_eq!(ids(&columns().all()), ["title", "artist"]);
    }

    #[test]
    fn a_view_carries_what_qml_shows() {
        let artist = &columns().all()[1];
        assert_eq!(artist.title, "Artist");
        assert_eq!(artist.menu_title, "Artist Name");
        assert!(artist.align_right);
        assert!(artist.hideable);
    }

    #[test]
    fn hideable_lists_only_the_columns_the_user_may_hide() {
        assert_eq!(ids(&columns().hideable()), ["artist"]);
    }

    #[test]
    fn shown_drops_the_named_columns_and_keeps_the_rest_in_order() {
        assert_eq!(ids(&columns().shown(&["artist".to_owned()])), ["title"]);
    }

    #[test]
    fn shown_ignores_names_the_domain_does_not_know() {
        assert_eq!(
            ids(&columns().shown(&["nope".to_owned()])),
            ["title", "artist"]
        );
    }

    #[test]
    fn spacing_comes_from_the_domain() {
        assert_eq!(columns().spacing(), 10.0);
    }
}
